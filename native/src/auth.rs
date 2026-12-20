//! Microsoft device-flow authentication (memory-only for preview) + public Mojang
//! cosmetic skin/cape lookup for both online and offline accounts.
//!
//! Remote textures strictly validate `https://textures.minecraft.net/texture/...`
//! and bounded image sizes off the UI thread.
use crate::backend::{Command, Event};
use async_channel::{Receiver, Sender};
use base64::Engine;
use image::RgbaImage;
use launchwerk::auth::{
    MinecraftUser,
    microsoft::MicrosoftAuth,
    oauth::{LOGIN_TIMEOUT, LoginControl},
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    path::Path,
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use zeroize::Zeroizing;

const TFL_CLIENT_ID: &str = "40fffa46-b69c-4ae1-9410-16f74d7847fd";
const PROFILE_LIMIT: usize = 64 * 1024;
const TEXTURE_LIMIT: usize = 512 * 1024;

pub struct Session(pub MinecraftUser);
impl Drop for Session {
    fn drop(&mut self) {
        self.0.forget_tokens();
    }
}

pub async fn login(rx: &Receiver<Command>, tx: &Sender<Event>) -> Result<Session, String> {
    let control = LoginControl::new(LOGIN_TIMEOUT, |_| {});
    let worker_control = control.clone();
    let target = tx.clone();
    let mut job = tokio::task::spawn_blocking(move || {
        let auth = MicrosoftAuth::new(TFL_CLIENT_ID.into());
        let device = auth.get_device_code().map_err(|e| e.to_string())?;
        let secret = Zeroizing::new(device.device_code);
        worker_control.check().map_err(|e| e.to_string())?;
        target
            .send_blocking(Event::AuthDevice {
                code: device.user_code,
                url: device.verification_uri,
            })
            .map_err(|_| "AUTH_CANCELLED".to_string())?;
        let mut user = auth
            .device_login(&secret, device.interval, device.expires_in, &worker_control)
            .map_err(|e| e.to_string())?;
        user.session_only = true;
        Ok::<_, String>(Session(user))
    });
    loop {
        tokio::select! {
            result = &mut job => return result.map_err(|_| "Error interno de autenticación".to_string())?,
            cmd = rx.recv() => match cmd {
                Ok(Command::CancelLogin) | Err(_) => {
                    control.cancel();
                    let _ = job.await;
                    return Err("Inicio de sesión cancelado".into());
                },
                _ => { let _ = tx.try_send(Event::Notice("Espera a que termine el inicio de sesión".into())); }
            }
        }
    }
}

pub async fn refresh(session: &mut Session) -> Result<(), String> {
    let now = crate::model::now().max(0) as u64;
    if session.0.cached_session_valid_at(now) {
        return Ok(());
    }
    let refresh = Zeroizing::new(session.0.refresh_token.clone().ok_or("Inicia sesión de nuevo")?);
    let mut user = tokio::task::spawn_blocking(move || {
        MicrosoftAuth::new(TFL_CLIENT_ID.into())
            .refresh_token(&refresh)
            .map_err(|e| e.to_string())
    })
    .await
    .map_err(|_| "Error de renovación".to_string())??;
    user.session_only = true;
    if user.uuid != session.0.uuid {
        user.forget_tokens();
        return Err("La identidad de Microsoft cambió; inicia sesión de nuevo".into());
    }
    *session = Session(user);
    Ok(())
}

fn safe_texture_url(raw: &str) -> Option<String> {
    let upgraded = if let Some(rest) = raw.strip_prefix("http://textures.minecraft.net/") {
        format!("https://textures.minecraft.net/{rest}")
    } else {
        raw.to_owned()
    };
    let parsed = url::Url::parse(&upgraded).ok()?;
    if parsed.scheme() == "https"
        && parsed.host_str() == Some("textures.minecraft.net")
        && parsed.port().is_none()
        && parsed.username().is_empty()
        && parsed.password().is_none()
        && parsed.query().is_none()
        && parsed.fragment().is_none()
        && parsed.path().starts_with("/texture/")
    {
        Some(parsed.to_string())
    } else {
        None
    }
}

pub struct RemoteCosmetics {
    pub skin: RgbaImage,
    pub cape: Option<RgbaImage>,
    pub slim: bool,
}

#[derive(Serialize, Deserialize)]
struct CachedCosmetics {
    schema: u32,
    fetched_at: u64,
    found: bool,
    slim: bool,
    skin_b64: Option<String>,
    cape_b64: Option<String>,
}

fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn cache_file(cache_dir: &Path, username: &str) -> std::path::PathBuf {
    let digest = Sha256::digest(username.to_ascii_lowercase().as_bytes());
    let name: String = digest.iter().map(|b| format!("{b:02x}")).collect();
    cache_dir.join("character-cache-v1").join(format!("{name}.json"))
}

fn build_http() -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .timeout(Duration::from_secs(6))
        .redirect(reqwest::redirect::Policy::none())
        .user_agent("TFLClient-GPUI/0.16.0")
        .build()
        .map_err(|e| e.to_string())
}

async fn bounded_get(http: &reqwest::Client, url: &str, limit: usize) -> Result<Vec<u8>, String> {
    let mut resp = http
        .get(url)
        .send()
        .await
        .map_err(|_| "Servicio de skins no disponible".to_string())?;
    if !resp.status().is_success() {
        return Err(format!("HTTP {}", resp.status()));
    }
    if resp.content_length().is_some_and(|l| l > limit as u64) {
        return Err("Respuesta demasiado grande".into());
    }
    let mut out = Vec::new();
    while let Some(chunk) = resp.chunk().await.map_err(|e| e.to_string())? {
        if out.len().saturating_add(chunk.len()) > limit {
            return Err("Respuesta demasiado grande".into());
        }
        out.extend_from_slice(&chunk);
    }
    Ok(out)
}

pub fn parse_public_profile_textures(raw: &[u8]) -> Result<(String, Option<String>, bool), String> {
    let json: serde_json::Value =
        serde_json::from_slice(raw).map_err(|_| "Perfil público inválido".to_string())?;
    let prop = json["properties"]
        .as_array()
        .and_then(|arr| arr.iter().find(|p| p["name"] == "textures"))
        .and_then(|p| p["value"].as_str())
        .ok_or("El perfil no tiene texturas")?;
    if prop.len() > PROFILE_LIMIT {
        return Err("Texturas demasiado grandes".into());
    }
    let decoded = base64::engine::general_purpose::STANDARD
        .decode(prop)
        .map_err(|_| "Base64 de texturas inválido".to_string())?;
    let tex: serde_json::Value =
        serde_json::from_slice(&decoded).map_err(|_| "JSON de texturas inválido".to_string())?;
    let skin_obj = &tex["textures"]["SKIN"];
    let skin_url = skin_obj["url"]
        .as_str()
        .and_then(safe_texture_url)
        .ok_or("URL de skin no permitida")?;
    let slim = skin_obj["metadata"]["model"].as_str() == Some("slim");
    let cape_url = tex["textures"]["CAPE"]["url"]
        .as_str()
        .and_then(safe_texture_url);
    Ok((skin_url, cape_url, slim))
}

/// Fetches a premium Mojang skin & cape by username (works for both Microsoft and offline
/// accounts that use a real premium username), with disk caching in `shared/character-cache-v1`.
pub async fn fetch_public_cosmetics_by_username(
    username: &str,
    cache_dir: &Path,
) -> Result<RemoteCosmetics, String> {
    let name = username.trim();
    if !(3..=16).contains(&name.len()) || !name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') {
        return Err("Nombre sin perfil público de Mojang".into());
    }
    let path = cache_file(cache_dir, name);
    if let Ok(bytes) = tokio::fs::read(&path).await
        && let Ok(cached) = serde_json::from_slice::<CachedCosmetics>(&bytes)
        && cached.schema == 1
    {
        let ttl = if cached.found { 600 } else { 60 };
        if now_secs().saturating_sub(cached.fetched_at) < ttl {
            if !cached.found {
                return Err("Sin skin pública en Mojang".into());
            }
            if let Some(skin_b64) = &cached.skin_b64
                && let Ok(skin_raw) = base64::engine::general_purpose::STANDARD.decode(skin_b64)
                && let Ok(skin) = crate::character::decode_skin_png(&skin_raw)
            {
                let cape = cached
                    .cape_b64
                    .as_deref()
                    .and_then(|b| base64::engine::general_purpose::STANDARD.decode(b).ok())
                    .and_then(|r| crate::character::decode_cape_png(&r).ok());
                return Ok(RemoteCosmetics {
                    skin,
                    cape,
                    slim: cached.slim,
                });
            }
        }
    }

    let http = build_http()?;
    let lookup_url = format!("https://api.mojang.com/users/profiles/minecraft/{name}");
    let id_res = bounded_get(&http, &lookup_url, PROFILE_LIMIT).await;
    let Ok(id_bytes) = id_res else {
        save_cache(&path, false, false, None, None).await;
        return Err("No se encontró perfil premium en Mojang".into());
    };
    let id_json: serde_json::Value = match serde_json::from_slice(&id_bytes) {
        Ok(v) => v,
        Err(_) => {
            save_cache(&path, false, false, None, None).await;
            return Err("Respuesta de Mojang inválida".into());
        }
    };
    let Some(uuid_raw) = id_json["id"].as_str() else {
        save_cache(&path, false, false, None, None).await;
        return Err("Nombre no registrado en Mojang".into());
    };
    let Ok(parsed_uuid) = uuid::Uuid::parse_str(uuid_raw) else {
        return Err("UUID de Mojang inválido".into());
    };
    let uuid_simple = parsed_uuid.simple().to_string();

    let session_url = format!("https://sessionserver.mojang.com/session/minecraft/profile/{uuid_simple}");
    let profile_bytes = bounded_get(&http, &session_url, PROFILE_LIMIT).await?;
    let (skin_url, cape_url, slim) = parse_public_profile_textures(&profile_bytes)?;
    let skin_bytes = bounded_get(&http, &skin_url, TEXTURE_LIMIT).await?;
    let skin = crate::character::decode_skin_png(&skin_bytes)?;

    let mut cape_bytes_opt = None;
    let mut cape = None;
    if let Some(url) = cape_url
        && let Ok(bytes) = bounded_get(&http, &url, TEXTURE_LIMIT).await
        && let Ok(img) = crate::character::decode_cape_png(&bytes)
    {
        cape = Some(img);
        cape_bytes_opt = Some(bytes);
    }

    let b64 = base64::engine::general_purpose::STANDARD;
    save_cache(
        &path,
        true,
        slim,
        Some(b64.encode(&skin_bytes)),
        cape_bytes_opt.as_deref().map(|b| b64.encode(b)),
    )
    .await;

    Ok(RemoteCosmetics { skin, cape, slim })
}

async fn save_cache(
    path: &Path,
    found: bool,
    slim: bool,
    skin_b64: Option<String>,
    cape_b64: Option<String>,
) {
    if let Some(parent) = path.parent() {
        let _ = tokio::fs::create_dir_all(parent).await;
    }
    let payload = CachedCosmetics {
        schema: 1,
        fetched_at: now_secs(),
        found,
        slim,
        skin_b64,
        cape_b64,
    };
    if let Ok(bytes) = serde_json::to_vec(&payload) {
        let _ = tokio::fs::write(path, bytes).await;
    }
}

/// Fetches the authenticated Microsoft account's official Mojang skin & active cape.
pub async fn fetch_mojang_cosmetics(session: &Session) -> Result<RemoteCosmetics, String> {
    let token = session.0.access_token.trim();
    if token.is_empty() {
        return Err("Sesión Microsoft sin token".into());
    }
    let http = build_http()?;
    let json: serde_json::Value = http
        .get("https://api.minecraftservices.com/minecraft/profile")
        .bearer_auth(token)
        .send()
        .await
        .map_err(|e| e.to_string())?
        .error_for_status()
        .map_err(|e| format!("Mojang devolvió error: {e}"))?
        .json()
        .await
        .map_err(|e| e.to_string())?;
    let active_skin = json["skins"]
        .as_array()
        .and_then(|arr| arr.iter().find(|s| s["state"].as_str() == Some("ACTIVE")))
        .ok_or("La cuenta no tiene una skin activa en Mojang")?;
    let slim = active_skin["variant"].as_str() == Some("SLIM");
    let skin_url = active_skin["url"]
        .as_str()
        .and_then(safe_texture_url)
        .ok_or("URL de skin no permitida")?;
    let skin_bytes = bounded_get(&http, &skin_url, TEXTURE_LIMIT).await?;
    let skin = crate::character::decode_skin_png(&skin_bytes)?;

    let mut cape = None;
    if let Some(cape_url) = json["capes"]
        .as_array()
        .and_then(|arr| arr.iter().find(|c| c["state"].as_str() == Some("ACTIVE")))
        .and_then(|c| c["url"].as_str())
        .and_then(safe_texture_url)
        && let Ok(bytes) = bounded_get(&http, &cape_url, TEXTURE_LIMIT).await
    {
        cape = crate::character::decode_cape_png(&bytes).ok();
    }
    Ok(RemoteCosmetics { skin, cape, slim })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn texture_url_validation() {
        assert!(safe_texture_url("http://textures.minecraft.net/texture/abc123").is_some());
        assert!(safe_texture_url("https://textures.minecraft.net/texture/abc123").is_some());
        assert!(safe_texture_url("https://textures.minecraft.net.evil/texture/abc").is_none());
        assert!(safe_texture_url("https://textures.minecraft.net/texture/abc?token=x").is_none());
        assert!(safe_texture_url("https://textures.minecraft.net:8080/texture/abc").is_none());
    }

    #[test]
    fn parse_public_profile_json() {
        let tex_json = serde_json::json!({
            "textures": {
                "SKIN": {
                    "url": "http://textures.minecraft.net/texture/0123456789abcdef",
                    "metadata": { "model": "slim" }
                }
            }
        });
        let prop = base64::engine::general_purpose::STANDARD
            .encode(serde_json::to_vec(&tex_json).unwrap());
        let profile = serde_json::json!({
            "properties": [{ "name": "textures", "value": prop }]
        });
        let (skin_url, cape_url, slim) =
            parse_public_profile_textures(&serde_json::to_vec(&profile).unwrap()).unwrap();
        assert_eq!(skin_url, "https://textures.minecraft.net/texture/0123456789abcdef");
        assert!(cape_url.is_none());
        assert!(slim);
    }
}
