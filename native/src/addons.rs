//! Declarative `.tfl` ZIP addons manager (themes, scenes, languages).
//! Packages are purely declarative data with strict size/entry/path limits and
//! immutable version directories for clean one-click rollback.
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    fs,
    io::Read,
    path::{Path, PathBuf},
};

use crate::model::Store;

const MAX_PACKAGE_BYTES: u64 = 12 * 1024 * 1024;
const MAX_EXPANDED_BYTES: u64 = 16 * 1024 * 1024;
const MAX_ENTRIES: usize = 25;
const MAX_ADDONS: usize = 20;

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AddonTheme {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub tokens: BTreeMap<String, String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AddonScene {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub background: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AddonLanguage {
    pub locale: String,
    pub name: String,
    #[serde(default)]
    pub flag: String,
    #[serde(default)]
    pub messages: BTreeMap<String, serde_json::Value>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AddonManifest {
    #[serde(default)]
    pub schema_version: u32,
    pub id: String,
    pub name: String,
    pub author: String,
    pub version: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub themes: Vec<AddonTheme>,
    #[serde(default)]
    pub scenes: Vec<AddonScene>,
    #[serde(default)]
    pub languages: Vec<AddonLanguage>,
}

#[derive(Debug, Clone)]
pub struct AddonInspection {
    pub path: PathBuf,
    pub digest: String,
    pub manifest: AddonManifest,
    #[allow(dead_code)]
    pub installed_version: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InstalledAddon {
    pub id: String,
    pub name: String,
    pub version: String,
    pub author: String,
    pub description: String,
    pub enabled: bool,
    pub digest: String,
    pub previous_version: Option<String>,
    pub manifest: AddonManifest,
}

fn registry_path(store: &Store) -> PathBuf {
    store.addons_dir().join("registry.json")
}

fn safe_id(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 64
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_' || b == b'.')
}

fn safe_zip_entry(name: &str) -> bool {
    !name.is_empty()
        && !name.starts_with('/')
        && !name.starts_with('\\')
        && !name.contains('\0')
        && Path::new(name)
            .components()
            .all(|c| matches!(c, std::path::Component::Normal(_)))
}

fn sha256_bytes(bytes: &[u8]) -> String {
    let mut h = Sha256::new();
    h.update(bytes);
    format!("{:x}", h.finalize())
}

pub fn list_addons(store: &Store) -> Vec<InstalledAddon> {
    let p = registry_path(store);
    let Ok(raw) = fs::read(&p) else {
        return Vec::new();
    };
    serde_json::from_slice(&raw).unwrap_or_default()
}

fn save_registry(store: &Store, list: &[InstalledAddon]) -> Result<(), String> {
    fs::create_dir_all(store.addons_dir()).map_err(|e| e.to_string())?;
    let bytes = serde_json::to_vec_pretty(list).map_err(|e| e.to_string())?;
    fs::write(registry_path(store), bytes).map_err(|e| e.to_string())
}

pub fn inspect_package(store: &Store, path: &Path) -> Result<AddonInspection, String> {
    let meta = fs::metadata(path).map_err(|e| format!("No se pudo leer el archivo .tfl: {e}"))?;
    if meta.len() > MAX_PACKAGE_BYTES {
        return Err("El addon supera el límite de 12 MB".into());
    }
    let raw = fs::read(path).map_err(|e| e.to_string())?;
    let digest = sha256_bytes(&raw);
    let cursor = std::io::Cursor::new(&raw);
    let mut zip = zip::ZipArchive::new(cursor).map_err(|e| format!("Archivo .tfl inválido: {e}"))?;
    if zip.len() > MAX_ENTRIES {
        return Err("El addon contiene demasiados archivos (máximo 25)".into());
    }
    let mut total_size = 0u64;
    let mut manifest_bytes = None;
    for i in 0..zip.len() {
        let mut entry = zip.by_index(i).map_err(|e| e.to_string())?;
        let name = entry.name().map_err(|e| e.to_string())?.into_owned();
        if !safe_zip_entry(&name) {
            return Err(format!("Ruta insegura dentro del addon: {name}"));
        }
        total_size = total_size.saturating_add(entry.size());
        if total_size > MAX_EXPANDED_BYTES {
            return Err("El addon descomprimido supera el límite de 16 MB".into());
        }
        if name == "manifest.json" {
            let mut buf = Vec::new();
            entry.read_to_end(&mut buf).map_err(|e| e.to_string())?;
            manifest_bytes = Some(buf);
        }
    }
    let mbytes = manifest_bytes.ok_or("El paquete .tfl no incluye manifest.json")?;
    let manifest: AddonManifest =
        serde_json::from_slice(&mbytes).map_err(|e| format!("manifest.json inválido: {e}"))?;
    if !safe_id(&manifest.id) || !safe_id(&manifest.version) || manifest.name.trim().is_empty() {
        return Err("El addon tiene id, nombre o versión inválidos".into());
    }
    let installed_version = list_addons(store)
        .into_iter()
        .find(|a| a.id == manifest.id)
        .map(|a| a.version);
    Ok(AddonInspection {
        path: path.to_path_buf(),
        digest,
        manifest,
        installed_version,
    })
}

pub fn install_package(
    store: &Store,
    path: &Path,
    expected_digest: &str,
) -> Result<Vec<InstalledAddon>, String> {
    let inspection = inspect_package(store, path)?;
    if inspection.digest != expected_digest {
        return Err("El archivo .tfl cambió desde la inspección; vuelve a seleccionarlo".into());
    }
    let mut list = list_addons(store);
    let existing_idx = list.iter().position(|a| a.id == inspection.manifest.id);
    if existing_idx.is_none() && list.len() >= MAX_ADDONS {
        return Err("Se alcanzó el límite máximo de 20 addons instalados".into());
    }

    let pkg_dir = store
        .addons_dir()
        .join("packages")
        .join(&inspection.manifest.id)
        .join(&inspection.manifest.version);
    fs::create_dir_all(&pkg_dir).map_err(|e| e.to_string())?;
    let raw = fs::read(path).map_err(|e| e.to_string())?;
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(raw)).map_err(|e| e.to_string())?;
    for i in 0..zip.len() {
        let mut entry = zip.by_index(i).map_err(|e| e.to_string())?;
        if entry.is_dir() {
            continue;
        }
        let name = entry.name().map_err(|e| e.to_string())?.into_owned();
        if !safe_zip_entry(&name) {
            return Err(format!("Ruta insegura en .tfl: {name}"));
        }
        let dest = pkg_dir.join(&name);
        if let Some(parent) = dest.parent() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let mut out = Vec::new();
        entry.read_to_end(&mut out).map_err(|e| e.to_string())?;
        fs::write(&dest, out).map_err(|e| e.to_string())?;
    }

    if let Some(idx) = existing_idx {
        let prev = list[idx].version.clone();
        let enabled = list[idx].enabled;
        list[idx] = InstalledAddon {
            id: inspection.manifest.id.clone(),
            name: inspection.manifest.name.clone(),
            version: inspection.manifest.version.clone(),
            author: inspection.manifest.author.clone(),
            description: inspection.manifest.description.clone(),
            enabled,
            digest: inspection.digest,
            previous_version: if prev != inspection.manifest.version {
                Some(prev)
            } else {
                list[idx].previous_version.clone()
            },
            manifest: inspection.manifest,
        };
    } else {
        list.push(InstalledAddon {
            id: inspection.manifest.id.clone(),
            name: inspection.manifest.name.clone(),
            version: inspection.manifest.version.clone(),
            author: inspection.manifest.author.clone(),
            description: inspection.manifest.description.clone(),
            enabled: false,
            digest: inspection.digest,
            previous_version: None,
            manifest: inspection.manifest,
        });
    }
    save_registry(store, &list)?;
    Ok(list)
}

pub fn set_addon_enabled(store: &Store, id: &str, enabled: bool) -> Result<Vec<InstalledAddon>, String> {
    let mut list = list_addons(store);
    let item = list
        .iter_mut()
        .find(|a| a.id == id)
        .ok_or("Addon no encontrado")?;
    item.enabled = enabled;
    save_registry(store, &list)?;
    Ok(list)
}

pub fn rollback_addon(store: &Store, id: &str) -> Result<Vec<InstalledAddon>, String> {
    let mut list = list_addons(store);
    let item = list
        .iter_mut()
        .find(|a| a.id == id)
        .ok_or("Addon no encontrado")?;
    let Some(prev) = item.previous_version.take() else {
        return Err("Este addon no tiene una versión anterior para revertir".into());
    };
    let manifest_path = store
        .addons_dir()
        .join("packages")
        .join(&item.id)
        .join(&prev)
        .join("manifest.json");
    let raw = fs::read(&manifest_path)
        .map_err(|_| "No se encontró el paquete de la versión anterior".to_string())?;
    let manifest: AddonManifest = serde_json::from_slice(&raw).map_err(|e| e.to_string())?;
    item.name = manifest.name.clone();
    item.version = manifest.version.clone();
    item.author = manifest.author.clone();
    item.description = manifest.description.clone();
    item.manifest = manifest;
    save_registry(store, &list)?;
    Ok(list)
}

pub fn remove_addon(store: &Store, id: &str) -> Result<Vec<InstalledAddon>, String> {
    let mut list = list_addons(store);
    list.retain(|a| a.id != id);
    let dir = store.addons_dir().join("packages").join(id);
    if dir.exists() {
        let _ = fs::remove_dir_all(&dir);
    }
    save_registry(store, &list)?;
    Ok(list)
}

pub fn enabled_themes(addons: &[InstalledAddon]) -> Vec<(String, String, u32)> {
    let mut out = Vec::new();
    for a in addons.iter().filter(|a| a.enabled) {
        for t in &a.manifest.themes {
            let accent = t
                .tokens
                .get("accent")
                .or_else(|| t.tokens.get("--accent"))
                .and_then(|s| u32::from_str_radix(s.trim().trim_start_matches('#'), 16).ok())
                .unwrap_or(0x3b82f6);
            out.push((format!("{}:{}", a.id, t.id), t.name.clone(), accent));
        }
    }
    out
}

pub fn enabled_languages(addons: &[InstalledAddon]) -> Vec<(String, String, BTreeMap<String, String>)> {
    let mut out = Vec::new();
    for a in addons.iter().filter(|a| a.enabled) {
        for l in &a.manifest.languages {
            let mut msgs = BTreeMap::new();
            for (k, v) in &l.messages {
                if let Some(s) = v.as_str() {
                    msgs.insert(k.clone(), s.to_owned());
                }
            }
            out.push((l.locale.clone(), l.name.clone(), msgs));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn make_tfl(dir: &Path, id: &str, version: &str) -> PathBuf {
        let p = dir.join(format!("{id}-{version}.tfl"));
        let file = fs::File::create(&p).unwrap();
        let mut zw = zip::ZipWriter::new(file);
        zw.start_file("manifest.json", zip::write::SimpleFileOptions::default()).unwrap();
        let manifest = serde_json::json!({
            "schemaVersion": 1,
            "id": id,
            "name": "Test Theme Pack",
            "author": "QA",
            "version": version,
            "description": "Declarative test addon",
            "themes": [{ "id": "emerald", "name": "Emerald Night", "tokens": { "accent": "#10b981" } }]
        });
        zw.write_all(serde_json::to_string(&manifest).unwrap().as_bytes()).unwrap();
        zw.finish().unwrap();
        p
    }

    #[test]
    fn inspect_install_enable_update_rollback_remove() {
        let tmp = tempfile::tempdir().unwrap();
        let store = Store::new(tmp.path().join("profile")).unwrap();
        let v1 = make_tfl(tmp.path(), "demo-addon", "1.0.0");
        let insp = inspect_package(&store, &v1).unwrap();
        assert_eq!(insp.manifest.id, "demo-addon");
        let list = install_package(&store, &v1, &insp.digest).unwrap();
        assert_eq!(list.len(), 1);
        assert!(!list[0].enabled);

        let list = set_addon_enabled(&store, "demo-addon", true).unwrap();
        assert!(list[0].enabled);
        assert_eq!(enabled_themes(&list).len(), 1);

        let v2 = make_tfl(tmp.path(), "demo-addon", "2.0.0");
        let insp2 = inspect_package(&store, &v2).unwrap();
        let list = install_package(&store, &v2, &insp2.digest).unwrap();
        assert_eq!(list[0].version, "2.0.0");
        assert_eq!(list[0].previous_version.as_deref(), Some("1.0.0"));

        let list = rollback_addon(&store, "demo-addon").unwrap();
        assert_eq!(list[0].version, "1.0.0");

        let list = remove_addon(&store, "demo-addon").unwrap();
        assert!(list.is_empty());
    }
}
