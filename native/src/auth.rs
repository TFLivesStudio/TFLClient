//! Microsoft device-flow authentication with OS keyring persistence and smart
//! near-expiry refresh (ported from `fix/microsoft-session-refresh`, `b5b137b`),
//! plus public Mojang cosmetic skin/cape lookup for online and offline accounts.
//!
//! Remote textures strictly validate `https://textures.minecraft.net/texture/...`
//! and bounded image sizes off the UI thread.
use crate::backend::{Command, Event};
use async_channel::{Receiver, Sender};
use base64::Engine;
use image::RgbaImage;
use launchwerk::auth::{
    AccountType, MinecraftUser,
    microsoft::MicrosoftAuth,
    oauth::{LOGIN_TIMEOUT, LoginControl},
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    path::{Path, PathBuf},
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use zeroize::Zeroizing;

const TFL_CLIENT_ID: &str = "40fffa46-b69c-4ae1-9410-16f74d7847fd";
const PROFILE_LIMIT: usize = 64 * 1024;
const TEXTURE_LIMIT: usize = 512 * 1024;
const SESSION_META_FILE: &str = "microsoft-session.json";
/// Renew only when the stored Minecraft token is close to expiry.
const REFRESH_WINDOW_SECS: u64 = 300;
/// One short retry before reporting a temporary failure.
const REFRESH_RETRY_DELAY_SECS: u64 = 1;

pub struct Session(pub MinecraftUser);
impl Drop for Session {
    fn drop(&mut self) {
        self.0.forget_tokens();
    }
}

fn session_meta_path(root: &Path) -> PathBuf {
    root.join(SESSION_META_FILE)
}

fn save_session_meta(root: &Path, user: &MinecraftUser) {
    if user.session_only || user.user_type != AccountType::Microsoft {
        return;
    }
    if let Ok(bytes) = serde_json::to_vec_pretty(user) {
        let _ = std::fs::write(session_meta_path(root), bytes);
    }
}

/// Restores the persisted Microsoft profile metadata from disk and its tokens
/// from the OS keyring (`windows_native_keyring_store` / Keychain / Secret Service)
/// without contacting Microsoft on startup.
pub fn restore_session(root: &Path) -> Option<Session> {
    let raw = std::fs::read(session_meta_path(root)).ok()?;
    let mut user: MinecraftUser = serde_json::from_slice(&raw).ok()?;
    if user.user_type != AccountType::Microsoft || user.session_only {
        return None;
    }
    if user.requires_reauthorization(TFL_CLIENT_ID) {
        return None;
    }
    if user.load_tokens().is_err() {
        user.forget_tokens();
        return None;
    }
    Some(Session(user))
}

/// Removes persisted non-secret profile metadata and deletes tokens from the OS keyring.
pub fn clear_session(root: &Path, session: Option<Session>) {
    let _ = std::fs::remove_file(session_meta_path(root));
    if let Some(s) = session {
        let _ = s.0.discard_persistent_tokens();
    }
}

fn cached_token_fresh(user: &MinecraftUser, now: u64) -> bool {
    !user.access_token.is_empty()
        && user
            .access_token_expires_at
            .is_some_and(|expiry| expiry > now.saturating_add(REFRESH_WINDOW_SECS))
}

fn is_transient(code: &str) -> bool {
    matches!(
        code,
        "NETWORK_ERROR" | "AUTH_SERVICE_UNAVAILABLE" | "AUTH_RATE_LIMITED"
    )
}

fn can_use_cached(user: &MinecraftUser, code: &str, now: u64) -> bool {
    is_transient(code) && user.cached_session_valid_at(now)
}

fn safe_auth_code(raw: &str) -> String {
    let lower = raw.to_ascii_lowercase();
    if lower.contains("429") || lower.contains("rate limit") || lower.contains("too many requests") {
        "AUTH_RATE_LIMITED".into()
    } else if lower.contains("reauthentication_required")
        || lower.contains("invalid_grant")
        || lower.contains("expired")
        || lower.contains("revoked")
    {
        "REAUTHENTICATION_REQUIRED".into()
    } else if lower.contains("xbox") && lower.contains("family") {
        "XBOX_FAMILY_RESTRICTION".into()
    } else if lower.contains("xbox") && lower.contains("profile") {
        "XBOX_PROFILE_REQUIRED".into()
    } else if lower.contains("xsts") {
        "XBOX_XSTS_ERROR".into()
    } else if lower.contains("xbox") {
        "XBOX_LIVE_ERROR".into()
    } else if lower.contains("minecraft") && lower.contains("profile") {
        "MINECRAFT_PROFILE_ERROR".into()
    } else if lower.contains("minecraft") {
        "MINECRAFT_SERVICES_ERROR".into()
    } else if lower.contains("500")
        || lower.contains("502")
        || lower.contains("503")
        || lower.contains("504")
        || lower.contains("unavailable")
    {
        "AUTH_SERVICE_UNAVAILABLE".into()
    } else if lower.contains("timeout")
        || lower.contains("dns")
        || lower.contains("connection")
        || lower.contains("network")
    {
        "NETWORK_ERROR".into()
    } else {
        raw.to_owned()
    }
}

fn session_message(code: &str, english: bool) -> String {
    let pair = match code {
        "REAUTHENTICATION_REQUIRED" => (
            "Tu sesión de Microsoft caducó o fue revocada. Vuelve a iniciar sesión en Ajustes → Cuentas.",
            "Your Microsoft session expired or was revoked. Sign in again in Settings → Accounts.",
        ),
        "XBOX_PROFILE_REQUIRED" | "XBOX_FAMILY_RESTRICTION" => (
            "Xbox no pudo autorizar esta cuenta. Revisa su perfil y restricciones, y renueva la sesión en Ajustes → Cuentas.",
            "Xbox could not authorize this account. Review its profile and restrictions, then sign in again in Settings → Accounts.",
        ),
        "XBOX_LIVE_ERROR" | "XBOX_XSTS_ERROR" => (
            "Xbox no pudo verificar esta cuenta ahora mismo. Reintenta en unos minutos; si sigue igual, renueva la sesión en Ajustes → Cuentas.",
            "Xbox could not verify this account right now. Retry in a few minutes; if it persists, sign in again in Settings → Accounts.",
        ),
        "AUTH_RATE_LIMITED" => (
            "Microsoft está limitando solicitudes por ahora. Espera un minuto y reintenta; tu sesión sigue guardada.",
            "Microsoft is limiting requests for now. Wait a minute and retry; your session is still saved.",
        ),
        "MINECRAFT_SERVICES_ERROR" | "MINECRAFT_PROFILE_ERROR" => (
            "Minecraft no pudo validar la sesión ahora mismo. Reintenta en unos minutos; tu sesión sigue guardada.",
            "Minecraft could not validate the session right now. Retry in a few minutes; your session is still saved.",
        ),
        "NETWORK_ERROR" | "AUTH_SERVICE_UNAVAILABLE" => (
            "No pudimos contactar con Microsoft ahora mismo. Comprueba tu conexión y reintenta; tu sesión sigue guardada.",
            "Could not reach Microsoft right now. Check your connection and retry; your session is still saved.",
        ),
        _ => return code.to_owned(),
    };
    if english { pair.1.into() } else { pair.0.into() }
}

pub async fn login(
    root: &Path,
    rx: &Receiver<Command>,
    tx: &Sender<Event>,
) -> Result<Session, String> {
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
        user.microsoft_client_id = Some(TFL_CLIENT_ID.into());
        user.session_only = false;
        // Persist tokens in OS vault; if the OS has no keyring store, fall back to memory-only.
        if user.save_tokens().is_err() {
            user.session_only = true;
        }
        Ok::<_, String>(Session(user))
    });
    loop {
        tokio::select! {
            result = &mut job => {
                let session = result.map_err(|_| "Error interno de autenticación".to_string())??;
                save_session_meta(root, &session.0);
                return Ok(session);
            }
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

pub async fn refresh(
    root: &Path,
    session: &mut Session,
    english: bool,
) -> Result<(), String> {
    if session.0.requires_reauthorization(TFL_CLIENT_ID) {
        return Err(session_message("REAUTHENTICATION_REQUIRED", english));
    }
    let now = now_secs();
    if cached_token_fresh(&session.0, now) {
        return Ok(());
    }
    let refresh_tok = Zeroizing::new(
        session
            .0
            .refresh_token
            .clone()
            .ok_or_else(|| session_message("REAUTHENTICATION_REQUIRED", english))?,
    );
    let mut attempt = 0;
    let result = loop {
        let token = refresh_tok.clone();
        let res = tokio::task::spawn_blocking(move || {
            MicrosoftAuth::new(TFL_CLIENT_ID.into())
                .refresh_token(&token)
                .map_err(|e| safe_auth_code(&e.to_string()))
        })
        .await
        .map_err(|_| "LOCAL_STORAGE_ERROR".to_string())?;
        match res {
            Err(code) if is_transient(&code) && attempt == 0 => {
                attempt += 1;
                tokio::time::sleep(Duration::from_secs(REFRESH_RETRY_DELAY_SECS)).await;
            }
            other => break other,
        }
    };
    let checked_at = now_secs();
    let mut user = match result {
        Ok(u) => u,
        Err(code) if can_use_cached(&session.0, &code, checked_at) => {
            return Ok(());
        }
        Err(code) => return Err(session_message(&code, english)),
    };
    if user.uuid != session.0.uuid {
        user.forget_tokens();
        return Err(if english {
            "Microsoft account identity changed; sign in again.".into()
        } else {
            "La identidad de Microsoft cambió; inicia sesión de nuevo.".into()
        });
    }
    user.microsoft_client_id = Some(TFL_CLIENT_ID.into());
    user.session_only = session.0.session_only;
    if !user.session_only && user.save_tokens().is_ok() {
        save_session_meta(root, &user);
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

    #[test]
    fn valid_cached_token_is_reused_without_contacting_microsoft() {
        let mut user =
            MinecraftUser::premium("Fixture".into(), "id".into(), "fixture".into(), None);
        assert!(!cached_token_fresh(&user, 1_000));
        user.access_token_expires_at = Some(10_000);
        assert!(cached_token_fresh(&user, 1_000));
        assert!(cached_token_fresh(&user, 9_699));
        assert!(!cached_token_fresh(&user, 9_700));
        assert!(!cached_token_fresh(&user, 10_000));
        user.access_token.clear();
        assert!(!cached_token_fresh(&user, 1_000));
    }

    #[test]
    fn temporary_service_failures_keep_a_valid_session_and_clear_message() {
        let mut user =
            MinecraftUser::premium("Fixture".into(), "id".into(), "fixture".into(), None);
        user.access_token_expires_at = Some(2_000);
        assert!(can_use_cached(&user, "AUTH_RATE_LIMITED", 1_000));
        assert!(can_use_cached(&user, "AUTH_SERVICE_UNAVAILABLE", 1_000));
        assert!(!can_use_cached(&user, "AUTH_RATE_LIMITED", 1_950));
        assert!(!can_use_cached(&user, "MINECRAFT_SERVICES_ERROR", 1_000));
        assert!(session_message("AUTH_RATE_LIMITED", false).contains("sesión sigue guardada"));
        assert!(!session_message("MINECRAFT_SERVICES_ERROR", false).contains("Vuelve a iniciar sesión"));
    }
}
