//! The preview deliberately never calls SecureStorage or reads production
//! account files. Authentication uses the existing TFL OAuth registration,
//! browser-based Microsoft device flow, and a memory-only Minecraft session.
use launchwerk::auth::{MinecraftUser, microsoft::MicrosoftAuth, oauth::{LoginControl, LOGIN_TIMEOUT}};
use crate::backend::{Command, Event};
use async_channel::{Receiver, Sender};
use zeroize::Zeroizing;

// Reuse the application's own public client identifier, not CLI credentials.
// Source: src-tauri/src/core/microsoft_identity.rs. Keep aligned with the RC8 identity.
const TFL_CLIENT_ID: &str = "40fffa46-b69c-4ae1-9410-16f74d7847fd";

pub struct Session(pub MinecraftUser);
impl Drop for Session { fn drop(&mut self) { self.0.forget_tokens(); } }

pub async fn login(rx: &Receiver<Command>, tx: &Sender<Event>) -> Result<Session, String> {
    let control = LoginControl::new(LOGIN_TIMEOUT, |_| {});
    let worker_control = control.clone();
    let target = tx.clone();
    let mut job = tokio::task::spawn_blocking(move || {
        let auth = MicrosoftAuth::new(TFL_CLIENT_ID.into());
        let device = auth.get_device_code().map_err(|e| e.to_string())?;
        let secret = Zeroizing::new(device.device_code);
        worker_control.check().map_err(|e| e.to_string())?;
        target.send_blocking(Event::AuthDevice { code: device.user_code, url: device.verification_uri })
            .map_err(|_| "AUTH_CANCELLED".to_string())?;
        let mut user = auth.device_login(&secret, device.interval, device.expires_in, &worker_control).map_err(|e| e.to_string())?;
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
    if session.0.cached_session_valid_at(now) { return Ok(()); }
    let refresh = Zeroizing::new(session.0.refresh_token.clone().ok_or("Inicia sesión de nuevo")?);
    let mut user = tokio::task::spawn_blocking(move || MicrosoftAuth::new(TFL_CLIENT_ID.into())
        .refresh_token(&refresh).map_err(|e| e.to_string()))
        .await.map_err(|_| "Error de renovación".to_string())??;
    user.session_only = true;
    if user.uuid != session.0.uuid { user.forget_tokens(); return Err("La identidad de Microsoft cambió; inicia sesión de nuevo".into()); }
    *session = Session(user);
    Ok(())
}
