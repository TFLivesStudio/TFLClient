//! Credential provenance is checked before refresh. No identity switching or raw errors.
use crate::{core::microsoft_identity, services::SettingsManager};
use launchwerk::auth::{AccountType, MinecraftUser, microsoft::MicrosoftAuth};
use std::sync::LazyLock;
pub(crate) static ACCOUNT_SESSION_LOCK: LazyLock<tokio::sync::Mutex<()>> =
    LazyLock::new(|| tokio::sync::Mutex::new(()));

pub async fn active_user_fresh() -> Result<MinecraftUser, String> {
    fresh_session()
        .await
        .map_err(|code| session_message(&code, SettingsManager::read().language.as_str() == "en"))
}
fn session_message(code: &str, english: bool) -> String {
    let pair = match code {
        "NETWORK_ERROR" | "AUTH_SERVICE_UNAVAILABLE" => (
            "No se pudo verificar la sesión por un problema de conexión. Reintenta cuando tengas conexión.",
            "Your session could not be verified because of a connection problem. Retry when online.",
        ),
        "SECURE_STORE_UNAVAILABLE"
        | "SESSION_KEY_MISSING"
        | "SESSION_KEY_INVALID"
        | "SESSION_DECRYPTION_FAILED" => (
            "No se pudo acceder a las credenciales. Desbloquea el almacén seguro del sistema o renueva la sesión en Ajustes → Cuentas.",
            "Credentials could not be accessed. Unlock the system secure store or sign in again in Settings → Accounts.",
        ),
        "MINECRAFT_APP_NOT_APPROVED" => (
            "Minecraft rechazó el registro de la aplicación (403 Invalid app registration). El responsable del launcher debe confirmar su aprobación.",
            "Minecraft rejected the application registration (403 Invalid app registration). The launcher maintainer must confirm its approval.",
        ),
        "MINECRAFT_PROFILE_REQUIRED" | "MINECRAFT_PROFILE_INVALID" => (
            "Esta cuenta no tiene un perfil de Minecraft Java válido. Comprueba su licencia y renueva la sesión.",
            "This account has no valid Minecraft Java profile. Check its license and sign in again.",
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
        "LOCAL_STORAGE_ERROR" => (
            "No se pudieron guardar los datos de la sesión. Comprueba los permisos y el espacio disponible.",
            "Session data could not be saved. Check permissions and free disk space.",
        ),
        _ => (
            "La sesión de Microsoft necesita atención. Vuelve a iniciar sesión en Ajustes → Cuentas.",
            "Your Microsoft session needs attention. Sign in again in Settings → Accounts.",
        ),
    };
    if english {
        pair.1.into()
    } else {
        pair.0.into()
    }
}
/// Renew only when the stored Minecraft token is close to expiry.
const REFRESH_WINDOW_SECS: u64 = 300;
/// One short retry before reporting a temporary failure.
const REFRESH_RETRY_DELAY_SECS: u64 = 1;
fn unix_now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(u64::MAX)
}
/// The Minecraft access token lasts hours. Reuse it while it is still valid
/// instead of calling Microsoft on every launch.
fn cached_token_fresh(user: &MinecraftUser, now: u64) -> bool {
    !user.access_token.is_empty()
        && user
            .access_token_expires_at
            .is_some_and(|expiry| expiry > now.saturating_add(REFRESH_WINDOW_SECS))
}
/// Network failures, rate limits and server outages are not session problems.
fn is_transient(code: &str) -> bool {
    matches!(
        code,
        "NETWORK_ERROR" | "AUTH_SERVICE_UNAVAILABLE" | "AUTH_RATE_LIMITED"
    )
}
fn can_use_cached(user: &MinecraftUser, code: &str, now: u64) -> bool {
    is_transient(code) && user.cached_session_valid_at(now)
}
/// A refresh must never silently swap which Minecraft account is signed in:
/// if Microsoft's refresh grant returns a different profile UUID than the one
/// stored, the session is rejected (`ACCOUNT_MISMATCH`), not adopted.
fn is_account_mismatch(stored_uuid: &str, refreshed_uuid: &str) -> bool {
    stored_uuid != refreshed_uuid
}
async fn fresh_session() -> Result<MinecraftUser, String> {
    let _guard = ACCOUNT_SESSION_LOCK.lock().await;
    let mut user = SettingsManager::read().get_user();
    microsoft_identity::scope_user(&mut user);
    if user.user_type == AccountType::Cracked {
        return Ok(user);
    }
    let copy = user.clone();
    user = tokio::task::spawn_blocking(move || {
        let mut user = copy;
        user.load_tokens().map(|_| user)
    })
    .await
    .map_err(|_| "LOCAL_STORAGE_ERROR".to_string())?
    .map_err(|e| crate::services::microsoft_login::safe_error(&e.to_string()))?;
    if user.user_type == AccountType::Microsoft {
        let identity = microsoft_identity::configured()?;
        if user.requires_reauthorization(&identity.client_id) {
            return Err("REAUTHENTICATION_REQUIRED".into());
        }
        let now = unix_now();
        if cached_token_fresh(&user, now) {
            return Ok(user);
        }
        let refresh = user
            .refresh_token
            .clone()
            .ok_or("REAUTHENTICATION_REQUIRED")?;
        let mut attempt = 0;
        let result = loop {
            let client_id = identity.client_id.clone();
            let token = refresh.clone();
            let result = tokio::task::spawn_blocking(move || {
                MicrosoftAuth::new(client_id).refresh_token(&token)
            })
            .await
            .map_err(|_| "LOCAL_STORAGE_ERROR".to_string())?
            .map_err(|e| crate::services::microsoft_login::safe_error(&e.to_string()));
            match result {
                Err(code) if is_transient(&code) && attempt == 0 => {
                    attempt += 1;
                    tokio::time::sleep(std::time::Duration::from_secs(
                        REFRESH_RETRY_DELAY_SECS,
                    ))
                    .await;
                }
                other => break other,
            }
        };
        let checked_at = unix_now();
        let mut fresh = match result {
            Ok(user) => user,
            Err(code) if can_use_cached(&user, &code, checked_at) => {
                crate::core::emit(crate::core::AppEvent::AuthSessionNotice {
                    reason: "cached_valid_session".into(),
                });
                return Ok(user);
            }
            Err(code) => return Err(code),
        };
        if is_account_mismatch(&user.uuid, &fresh.uuid) {
            return Err("ACCOUNT_MISMATCH".into());
        }
        fresh.session_only = user.session_only;
        microsoft_identity::scope_user(&mut fresh);
        let copy = fresh.clone();
        tokio::task::spawn_blocking(move || copy.save_tokens())
            .await
            .map_err(|_| "LOCAL_STORAGE_ERROR".to_string())?
            .map_err(|_| "SECURE_STORE_UNAVAILABLE".to_string())?;
        user = fresh;
    }
    SettingsManager::write(|s| {
        if let Some(stored) = s.user.iter_mut().find(|u| u.uuid == user.uuid) {
            *stored = user.clone();
        }
    })
    .map_err(|_| "LOCAL_STORAGE_ERROR".to_string())?;
    SettingsManager::save()
        .await
        .map_err(|_| "LOCAL_STORAGE_ERROR".to_string())?;
    Ok(user)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_known_valid_cached_sessions_survive_transient_network_failure() {
        let mut user =
            MinecraftUser::premium("Fixture".into(), "id".into(), "not-real".into(), None);
        assert!(!can_use_cached(&user, "NETWORK_ERROR", 1000));
        user.access_token_expires_at = Some(2000);
        assert!(can_use_cached(&user, "NETWORK_ERROR", 1000));
        assert!(!can_use_cached(&user, "NETWORK_ERROR", 1950));
        assert!(!can_use_cached(&user, "REAUTHENTICATION_REQUIRED", 1000));
        assert!(!can_use_cached(&user, "MINECRAFT_APP_NOT_APPROVED", 1000));
        assert!(session_message("MINECRAFT_APP_NOT_APPROVED", false).contains("403"));
    }

    #[test]
    fn refreshing_a_different_microsoft_account_is_rejected_not_swapped() {
        assert!(is_account_mismatch("uuid-a", "uuid-b"));
        assert!(!is_account_mismatch("uuid-a", "uuid-a"));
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
