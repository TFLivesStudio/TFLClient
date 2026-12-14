//! Agregar contenido por archivo local.
//!
//! Usa el mismo diálogo nativo que `pick_image_file` (instance.rs) — por eso
//! el frontend solo ofrece esto cuando `settings.native_dialog_mode ===
//! 'manual'` (ver NativeDialogModePrompt.svelte y
//! docs/history/legacy/CHANGELOG_macos-dialog-crash-java26.txt para el porqué).
//! Acá no hay bloqueo del lado Rust: el
//! gate es una decisión de UX que vive en el frontend/Ajustes.

use super::filesystem::is_unsafe_filename;
use super::types::ContentKind;
use crate::services::instance_manager::ServerType;
use tauri::AppHandle;
use tauri_plugin_dialog::DialogExt;

/// Diálogo nativo de "elegir archivos" con selección múltiple, filtrado a
/// una extensión — separado de la copia en sí para que el bloqueo del
/// diálogo (síncrono) no retenga nada del lado de la instancia.
pub fn pick_files(app: &AppHandle, extension: &str, filter_label: &str) -> Vec<String> {
    app.dialog()
        .file()
        .add_filter(filter_label, &[extension])
        .blocking_pick_files()
        .map(|files| {
            files
                .into_iter()
                .filter_map(|f| f.into_path().ok())
                .map(|p| p.to_string_lossy().to_string())
                .collect()
        })
        .unwrap_or_default()
}

/// Nombre de archivo a copiar si `source` tiene la extensión pedida y un
/// nombre seguro (mismo criterio que `download_single_file`).
fn accepted_filename<'a>(source: &'a std::path::Path, ext: &str) -> Option<&'a str> {
    let matches_ext = source
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.eq_ignore_ascii_case(ext))
        .unwrap_or(false);
    if !matches_ext {
        return None;
    }
    let filename = source.file_name().and_then(|f| f.to_str())?;
    if is_unsafe_filename(filename) {
        return None;
    }
    Some(filename)
}

/// Copia cada archivo elegido a la carpeta del tipo dentro de la instancia,
/// filtrando por extensión y nombre de archivo seguro. Sigue de largo si un
/// archivo puntual falla, no aborta el resto — devuelve cuántos se copiaron
/// de verdad.
pub async fn add_local_files(
    instance_name: &str,
    kind: ContentKind,
    paths: Vec<String>,
) -> Result<u32, String> {
    let _maintenance = crate::services::maintenance::operation()?;
    let _mutation = super::mutation_lock(instance_name).await;
    let instance = super::ensure_content_mutable(instance_name, kind).await?;
    let dest_dir = instance.dir().join(kind.subdir());
    tokio::fs::create_dir_all(&dest_dir)
        .await
        .map_err(|e| e.to_string())?;

    let mut count = 0u32;
    for path_str in paths {
        let source = std::path::PathBuf::from(&path_str);
        let Some(filename) = accepted_filename(&source, kind.extension()) else {
            continue;
        };
        let destination = dest_dir.join(filename);
        if destination.is_symlink() || source == destination || !source.is_file() {
            continue;
        }
        if let Some(engine) = instance.server_type {
            if destination.exists() {
                continue;
            }
            let staged = dest_dir.join(format!(".tfl-local-{}", uuid::Uuid::new_v4()));
            if tokio::fs::copy(&source, &staged).await.is_ok()
                && validate_server_jar(staged.clone(), engine).await.is_ok()
                && tokio::fs::rename(&staged, &destination).await.is_ok()
            {
                count += 1;
            } else {
                let _ = tokio::fs::remove_file(&staged).await;
            }
            continue;
        }
        if tokio::fs::copy(&source, destination).await.is_ok() {
            count += 1;
        }
    }
    Ok(count)
}

fn declares_folia_support(text: &str) -> bool {
    let mut keys = text
        .lines()
        .filter_map(|line| line.strip_prefix("folia-supported:"));
    keys.next().is_some_and(|value| {
        value
            .split('#')
            .next()
            .unwrap_or_default()
            .trim()
            .eq_ignore_ascii_case("true")
    }) && keys.next().is_none()
}

pub(crate) async fn validate_server_jar(
    path: std::path::PathBuf,
    engine: ServerType,
) -> Result<(), String> {
    tokio::task::spawn_blocking(move || {
        use std::io::Read;
        let file = std::fs::File::open(path).map_err(|e| e.to_string())?;
        let mut zip = zip::ZipArchive::new(file).map_err(|_| "JAR no válido")?;
        let descriptor = |zip: &mut zip::ZipArchive<std::fs::File>, key: &str| -> Option<String> {
            let entry = zip.by_name(key).ok()?;
            let mut text = String::new();
            entry.take(262145).read_to_string(&mut text).ok()?;
            (text.len() <= 262144).then_some(text)
        };
        let supported = match engine {
            ServerType::Fabric => descriptor(&mut zip, "fabric.mod.json")
                .and_then(|s| serde_json::from_str::<serde_json::Value>(&s).ok())
                .is_some_and(|v| {
                    v["id"].is_string()
                        && matches!(v["environment"].as_str(), None | Some("*" | "server"))
                }),
            ServerType::Forge => {
                zip.index_for_name("META-INF/mods.toml").is_some()
                    || zip.index_for_name("mcmod.info").is_some()
            }
            ServerType::Neoforge => {
                zip.index_for_name("META-INF/neoforge.mods.toml").is_some()
                    || descriptor(&mut zip, "META-INF/mods.toml")
                        .is_some_and(|s| s.contains("neoforge"))
            }
            ServerType::Folia => descriptor(&mut zip, "paper-plugin.yml")
                .or_else(|| descriptor(&mut zip, "plugin.yml"))
                .is_some_and(|text| declares_folia_support(&text)),
            ServerType::Paper | ServerType::Purpur | ServerType::Divinemc | ServerType::Leaf => {
                zip.index_for_name("plugin.yml").is_some()
                    || zip.index_for_name("paper-plugin.yml").is_some()
            }
            _ => false,
        };
        if supported {
            Ok(())
        } else {
            Err(format!(
                "El JAR no declara compatibilidad con {}",
                engine.as_str()
            ))
        }
    })
    .await
    .map_err(|e| e.to_string())?
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn folia_requires_explicit_root_opt_in() {
        assert!(declares_folia_support(
            "name: Demo\nfolia-supported: true # supported"
        ));
        for yaml in [
            "name: Demo",
            "folia-supported: false",
            "  folia-supported: true",
            "# folia-supported: true",
            "folia-supported: true\nfolia-supported: false",
        ] {
            assert!(!declares_folia_support(yaml));
        }
    }

    #[test]
    fn only_files_with_the_right_extension_are_accepted() {
        assert_eq!(
            accepted_filename(Path::new("/tmp/Mod.JAR"), "jar"),
            Some("Mod.JAR")
        );
        assert_eq!(accepted_filename(Path::new("/tmp/pack.zip"), "jar"), None);
        assert_eq!(accepted_filename(Path::new("/tmp/noext"), "jar"), None);
    }

    #[test]
    fn filenames_with_dot_dot_are_rejected() {
        assert_eq!(accepted_filename(Path::new("/tmp/a..b.jar"), "jar"), None);
    }
}
