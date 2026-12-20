//! Preview state and the existing RC8 instance manifest format.
use serde::{Deserialize, Serialize};
use std::{fs, io, path::{Path, PathBuf}};
use uuid::Uuid;

#[derive(Clone, Copy, Debug, Serialize, Deserialize, Default, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Loader {
    #[default] Vanilla,
    Fabric,
    Quilt,
    Forge,
    NeoForge,
    #[serde(rename = "ornithe-gen2")] OrnitheGen2,
}
impl Loader {
    pub fn label(self) -> &'static str {
        match self { Self::Vanilla => "Vanilla", Self::Fabric => "Fabric", Self::Quilt => "Quilt",
            Self::Forge => "Forge", Self::NeoForge => "NeoForge", Self::OrnitheGen2 => "Ornithe Gen2" }
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Instance {
    pub uuid: String,
    pub name: String,
    pub mc_version: String,
    pub loader: Loader,
    pub loader_version: Option<String>,
    pub launch_version_id: String,
    #[serde(default)] pub last_played: i64,
    #[serde(default)] pub last_activity: i64,
    #[serde(default)] pub play_time_secs: u64,
    #[serde(default)] pub min_memory: Option<u32>,
    #[serde(default)] pub max_memory: Option<u32>,
    // Preserve forward-compatible metadata, including Selection identity and
    // server information; unsupported instances are visible but never launched.
    #[serde(flatten)] pub extra: serde_json::Map<String, serde_json::Value>,
}
impl Instance {
    pub fn is_supported(&self) -> bool {
        self.extra.get("server_type").is_none_or(|v| v.is_null()) &&
        self.extra.get("selection").is_none_or(|v| v.is_null()) &&
        self.extra.get("preparation").is_none_or(|v| v.is_null()) &&
        self.loader != Loader::OrnitheGen2
    }
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, Default)]
pub enum Theme { #[default] Dark, Light, Oled }
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Preferences {
    pub username: String,
    pub theme: Theme,
    pub accent: u32,
    pub memory_mb: u32,
    pub pixel: bool,
    pub home_servers: bool,
    pub home_activity: bool,
    pub home_system: bool,
    pub home_quick: bool,
    pub dusk: bool,
}
impl Default for Preferences {
    fn default() -> Self { Self { username: "Player".into(), theme: Theme::Dark, accent: 0x3b82f6, memory_mb: 2048, pixel: true, home_servers: true, home_activity: true, home_system: true, home_quick: true, dusk: false } }
}
#[derive(Clone, Debug)]
pub struct Store { pub root: PathBuf }
impl Store {
    pub fn preview() -> Result<Self, String> {
        let dirs = directories::BaseDirs::new().ok_or("No se encontró el directorio de datos de usuario")?;
        // Do not read TFL_DATA_DIR: a preview must not touch any live profile.
        Self::new(dirs.data_local_dir().join("TFLClient-GPUI-Preview"))
    }
    pub fn new(root: PathBuf) -> Result<Self, String> {
        let store = Self { root };
        for path in [&store.root, &store.instances(), &store.shared()] {
            fs::create_dir_all(path).map_err(err)?;
            require_plain_dir(path)?;
        }
        Ok(store)
    }
    pub fn instances(&self) -> PathBuf { self.root.join("instances") }
    pub fn shared(&self) -> PathBuf { self.root.join("shared") }
    pub fn prefs(&self) -> Result<Preferences, String> {
        let path = self.root.join("preview-settings.json");
        match fs::read(path) {
            Ok(bytes) => {
                let mut p: Preferences = serde_json::from_slice(&bytes).map_err(err)?;
                p.memory_mb = p.memory_mb.clamp(1024, 8192);
                if validate_username(&p.username).is_err() { p.username = "Player".into(); }
                if p.accent > 0xffffff { p.accent = 0x3b82f6; }
                Ok(p)
            }
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Preferences::default()),
            Err(e) => Err(err(e)),
        }
    }
    pub fn save_prefs(&self, prefs: &Preferences) -> Result<(), String> {
        validate_username(&prefs.username)?;
        if !(1024..=8192).contains(&prefs.memory_mb) { return Err("RAM fuera de rango".into()); }
        atomic_json(&self.root.join("preview-settings.json"), prefs)
    }
    pub fn path(&self, name: &str) -> Result<PathBuf, String> {
        validate_name(name)?;
        let path = self.instances().join(name);
        if path.exists() || fs::symlink_metadata(&path).is_ok() { require_plain_dir(&path)?; }
        Ok(path)
    }
    pub fn get(&self, name: &str) -> Result<Instance, String> {
        let manifest = self.path(name)?.join("instance.tfl.json");
        let meta = fs::symlink_metadata(&manifest).map_err(err)?;
        if !meta.is_file() || meta.file_type().is_symlink() { return Err("Manifiesto inseguro".into()); }
        let mut value: Instance = serde_json::from_slice(&fs::read(manifest).map_err(err)?).map_err(err)?;
        if value.name != name { return Err("El manifiesto no coincide con la carpeta".into()); }
        if self.path(name)?.join("selection.lock.json").exists() && !value.extra.get("selection").is_some_and(|v| !v.is_null()) {
            value.extra.insert("selection".into(), serde_json::json!({"unmigrated": true}));
        }
        Ok(value)
    }
    pub fn list(&self) -> Result<Vec<Instance>, String> {
        let mut values = Vec::new();
        for entry in fs::read_dir(self.instances()).map_err(err)? {
            let entry = entry.map_err(err)?;
            if let Some(name) = entry.file_name().to_str() {
                if let Ok(instance) = self.get(name) { values.push(instance); }
            }
        }
        values.sort_by(|a,b| b.last_activity.max(b.last_played).cmp(&a.last_activity.max(a.last_played)).then(a.name.cmp(&b.name)));
        Ok(values)
    }
    pub fn save_instance(&self, instance: &Instance) -> Result<(), String> {
        atomic_json(&self.path(&instance.name)?.join("instance.tfl.json"), instance)
    }
    pub fn create(&self, name: String, version: String, loader: Loader, loader_version: Option<String>, launch_id: String) -> Result<Instance, String> {
        validate_name(&name)?;
        validate_version(&version)?;
        validate_version(&launch_id)?;
        if let Some(v) = &loader_version { validate_version(v)?; }
        let path = self.path(&name)?;
        fs::create_dir(&path).map_err(|e| format!("No se pudo crear la instancia: {e}"))?;
        let value = Instance { uuid: Uuid::new_v4().to_string(), name, mc_version: version, loader, loader_version,
            launch_version_id: launch_id, last_played: 0, last_activity: 0, play_time_secs: 0,
            min_memory: None, max_memory: None, extra: Default::default() };
        if let Err(e) = self.save_instance(&value) { let _ = fs::remove_dir(path); return Err(e); }
        Ok(value)
    }
    pub fn update_instance(&self, name: &str, new_name: String, memory: Option<u32>) -> Result<Instance, String> {
        validate_name(&new_name)?;
        if memory.is_some_and(|v| !(1024..=8192).contains(&v)) { return Err("RAM fuera de rango".into()); }
        let mut value = self.get(name)?;
        if !value.is_supported() { return Err("Esta instancia no está migrada".into()); }
        let old = self.path(name)?;
        let new = self.path(&new_name)?;
        if name != new_name {
            if new.exists() { return Err("Ya existe una instancia con ese nombre".into()); }
            fs::rename(&old, &new).map_err(err)?;
        }
        value.name = new_name;
        value.min_memory = None;
        value.max_memory = memory;
        if let Err(e) = self.save_instance(&value) {
            if old != new { let _ = fs::rename(new, old); }
            return Err(e);
        }
        Ok(value)
    }
    // Reversible archival rather than a recursive destructive delete.
    pub fn archive_instance(&self, name: &str) -> Result<PathBuf, String> {
        let value = self.get(name)?;
        if !value.is_supported() { return Err("Esta instancia no está migrada".into()); }
        let archived = self.root.join("archived");
        fs::create_dir_all(&archived).map_err(err)?;
        require_plain_dir(&archived)?;
        let dest = archived.join(format!("{}-{}", value.name, Uuid::new_v4()));
        fs::rename(self.path(name)?, &dest).map_err(err)?;
        Ok(dest)
    }
}
pub(crate) fn require_plain_dir(path: &Path) -> Result<(), String> {
    let meta = fs::symlink_metadata(path).map_err(err)?;
    if !meta.is_dir() || meta.file_type().is_symlink() { return Err("Carpeta insegura".into()); }
    #[cfg(windows)] {
        use std::os::windows::fs::MetadataExt;
        if meta.file_attributes() & 0x400 != 0 { return Err("No se permiten enlaces de directorio".into()); }
    }
    Ok(())
}
pub fn validate_name(name: &str) -> Result<(), String> {
    let upper = name.split('.').next().unwrap_or_default().to_ascii_uppercase();
    let reserved = matches!(upper.as_str(), "CON" | "PRN" | "AUX" | "NUL") ||
        (upper.len() == 4 && (upper.starts_with("COM") || upper.starts_with("LPT")) && upper.as_bytes()[3].is_ascii_digit());
    if name.is_empty() || name.len() > 80 || name.trim() != name || name.ends_with('.') ||
        name == "." || name == ".." || reserved || name.chars().any(|c| c.is_control() || "/\\:*?\"<>|".contains(c)) {
        return Err("Nombre de instancia inválido".into());
    }
    Ok(())
}
pub fn validate_version(version: &str) -> Result<(), String> {
    if version.is_empty() || version.len() > 128 || version == "." || version == ".." ||
        version.ends_with('.') || !version.bytes().all(|b| b.is_ascii_alphanumeric() || b".-+_".contains(&b)) {
        return Err("Versión inválida".into());
    }
    Ok(())
}
pub fn validate_username(name: &str) -> Result<(), String> {
    if !(3..=16).contains(&name.len()) || !name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') {
        return Err("El nombre de cuenta debe tener 3–16 caracteres: letras, números o _".into());
    }
    Ok(())
}
pub fn now() -> i64 { std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64) }
fn err(e: impl std::fmt::Display) -> String { e.to_string() }
fn atomic_json<T: Serialize>(path: &Path, data: &T) -> Result<(), String> {
    let tmp = path.with_extension(format!("{}.tmp", Uuid::new_v4()));
    let result = (|| {
        use std::io::Write;
        let mut file = fs::OpenOptions::new().write(true).create_new(true).open(&tmp).map_err(err)?;
        file.write_all(&serde_json::to_vec_pretty(data).map_err(err)?).map_err(err)?;
        file.sync_all().map_err(err)?;
        drop(file);
        fs::rename(&tmp, path).map_err(err)?;
        Ok(())
    })();
    if result.is_err() { let _ = fs::remove_file(tmp); }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn manifest_roundtrip_and_duplicate_guard() {
        let temp = tempfile::tempdir().unwrap();
        let store = Store::new(temp.path().join("profile")).unwrap();
        let instance = store.create("My world".into(), "1.21.1".into(), Loader::Vanilla, None, "1.21.1".into()).unwrap();
        assert_eq!(store.list().unwrap()[0].uuid, instance.uuid);
        assert!(store.create(instance.name.clone(), "1.21.1".into(), Loader::Vanilla, None, "1.21.1".into()).is_err());
        let mut prefs = Preferences::default();
        prefs.theme = Theme::Oled;
        store.save_prefs(&prefs).unwrap();
        prefs.memory_mb = 4096;
        store.save_prefs(&prefs).unwrap();
        assert_eq!(store.prefs().unwrap().memory_mb, 4096);
    }
    #[test] fn update_and_archive_preserve_the_world() {
        let temp = tempfile::tempdir().unwrap();
        let store = Store::new(temp.path().join("profile")).unwrap();
        store.create("Origin".into(), "1.21.1".into(), Loader::Vanilla, None, "1.21.1".into()).unwrap();
        fs::write(store.path("Origin").unwrap().join("world.marker"), "keep").unwrap();
        store.update_instance("Origin", "Renamed".into(), Some(4096)).unwrap();
        assert!(store.get("Origin").is_err());
        assert_eq!(store.get("Renamed").unwrap().max_memory, Some(4096));
        let archived = store.archive_instance("Renamed").unwrap();
        assert_eq!(fs::read_to_string(archived.join("world.marker")).unwrap(), "keep");
        assert!(store.list().unwrap().is_empty());
    }
    #[test] fn reject_unsafe_paths_and_names() {
        for name in ["..", ".", "CON", "NUL.txt", "abc.", " abc", "a/b", "a\\b", "X:"] { assert!(validate_name(name).is_err(), "{name}"); }
        for id in ["..", "../root", "a/b", "abc."] { assert!(validate_version(id).is_err()); }
        assert!(validate_username("bad name").is_err());
        assert!(validate_username("Player_42").is_ok());
    }
}

