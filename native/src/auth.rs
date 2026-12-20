//! The preview deliberately never calls SecureStorage or reads production
//! account files. Authentication uses the existing TFL OAuth registration,
//! browser-based Microsoft device flow, and a memory-only Minecraft session.
//!
//! Remote Mojang skin/cape fetching strictly validates `https://textures.minecraft.net/...`
//! and bounded image sizes off the UI thread.
use crate::backend::{Command, Event};
use async_channel::{Receiver, Sender};
use image::RgbaImage;
use launchwerk::auth::{
    MinecraftUser,
    microsoft::MicrosoftAuth,
    oauth::{LOGIN_TIMEOUT, LoginControl},
};
use std::time::Duration;
use zeroize::Zeroizing;

// Reuse the application's own public client identifier, not CLI credentials.
// Source: src-tauri/src/core/microsoft_identity.rs. Keep aligned with the RC8 identity.
const TFL_CLIENT_ID: &str = "40fffa46-b69c-4ae1-9410-16f74d7847fd";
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
                    // Wait for blocking network calls to observe the cancellation.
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
        && parsed.query().is_none()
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

/// Fetches the authenticated Microsoft account's official Mojang skin & active cape.
pub async fn fetch_mojang_cosmetics(session: &Session) -> Result<RemoteCosmetics, String> {
    let token = session.0.access_token.trim();
    if token.is_empty() {
        return Err("Sesión Microsoft sin token".into());
    }
    let http = reqwest::Client::builder()
        .timeout(Duration::from_secs(10))
        .redirect(reqwest::redirect::Policy::none())
        .user_agent("TFLClient-GPUI/0.16.0")
        .build()
        .map_err(|e| e.to_string())?;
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
    let skin_bytes = http
        .get(&skin_url)
        .send()
        .await
        .map_err(|e| e.to_string())?
        .error_for_status()
        .map_err(|e| e.to_string())?
        .bytes()
        .await
        .map_err(|e| e.to_string())?;
    if skin_bytes.len() > TEXTURE_LIMIT {
        return Err("La skin descargada supera el límite".into());
    }
    let skin = crate::character::decode_skin_png(&skin_bytes)?;

    let mut cape = None;
    if let Some(cape_url) = json["capes"]
        .as_array()
        .and_then(|arr| arr.iter().find(|c| c["state"].as_str() == Some("ACTIVE")))
        .and_then(|c| c["url"].as_str())
        .and_then(safe_texture_url)
        && let Ok(resp) = http.get(&cape_url).send().await
        && resp.status().is_success()
        && let Ok(bytes) = resp.bytes().await
        && bytes.len() <= TEXTURE_LIMIT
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
}
