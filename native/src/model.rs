//! Preview state and the existing RC8 instance manifest format.
use serde::{Deserialize, Serialize};
use std::{
    fs, io,
    path::{Path, PathBuf},
    sync::LazyLock,
};
use sysinfo::{MemoryRefreshKind, RefreshKind, System};
use uuid::Uuid;

// Query RAM once, independently of the optional Home inventory. Free memory
// changes continuously, so use the physical total reported by the OS.
static PHYSICAL_MEMORY_MB: LazyLock<Option<u32>> = LazyLock::new(|| {
    let system = System::new_with_specifics(
        RefreshKind::new().with_memory(MemoryRefreshKind::new().with_ram()),
    );
    detected_limit(system.total_memory())
});

fn detected_limit(bytes: u64) -> Option<u32> {
    let mb = (bytes / 1_048_576).min(u32::MAX as u64) as u32;
    (mb != 0).then_some(mb)
}

pub fn detected_memory_mb() -> Option<u32> {
    *PHYSICAL_MEMORY_MB
}

pub fn host_memory_mb() -> u32 {
    // Server creation requires at least 1 GiB. If detection fails, retain
    // only the launcher's default heap as a conservative temporary limit.
    detected_memory_mb().unwrap_or(2048).max(1024)
}

#[cfg(test)]
pub fn memory_presets() -> Vec<Option<u32>> {
    let ceiling = host_memory_mb();
    std::iter::once(None)
        .chain(
            [1, 2, 4, 6, 8, 12, 16, 24, 32, 48, 64, 96, 128]
                .into_iter()
                .map(|gb| gb * 1024)
                .take_while(|&mb| mb < ceiling)
                .map(Some),
        )
        .chain(std::iter::once(Some(ceiling)))
        .collect()
}

fn bounded_heap(min: u32, max: u32, ceiling: u32) -> (u32, u32) {
    let max = max.clamp(512, ceiling);
    (min.clamp(512, max), max)
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, Default, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Loader {
    #[default]
    Vanilla,
    Fabric,
    Quilt,
    Forge,
    NeoForge,
    #[serde(rename = "ornithe-gen2")]
    OrnitheGen2,
}

impl Loader {
    pub fn label(self) -> &'static str {
        match self {
            Self::Vanilla => "Vanilla",
            Self::Fabric => "Fabric",
            Self::Quilt => "Quilt",
            Self::Forge => "Forge",
            Self::NeoForge => "NeoForge",
            Self::OrnitheGen2 => "Ornithe Gen2",
        }
    }
    pub fn modrinth_id(self) -> Option<&'static str> {
        match self {
            Self::Fabric => Some("fabric"),
            Self::Quilt => Some("quilt"),
            Self::Forge => Some("forge"),
            Self::NeoForge => Some("neoforge"),
            Self::Vanilla | Self::OrnitheGen2 => None,
        }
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
    #[serde(default)]
    pub last_played: i64,
    #[serde(default)]
    pub last_activity: i64,
    #[serde(default)]
    pub play_time_secs: u64,
    #[serde(default)]
    pub min_memory: Option<u32>,
    #[serde(default)]
    pub max_memory: Option<u32>,
    /// Preserve forward-compatible metadata, including Selection identity and
    /// server information; unsupported instances are visible but never launched.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl Instance {
    /// Imported instance overrides can come from a larger machine. Apply a
    /// local limit at launch without rewriting the original manifest.
    pub fn launch_memory(&self, prefs: &Preferences) -> (u32, u32) {
        bounded_heap(
            self.min_memory.unwrap_or(prefs.min_memory_mb),
            self.max_memory.unwrap_or(prefs.memory_mb),
            host_memory_mb(),
        )
    }

    pub fn is_server(&self) -> bool {
        self.extra.get("server_type").is_some_and(|v| !v.is_null())
    }
    pub fn is_supported(&self) -> bool {
        !self.is_server() && self.extra.get("preparation").is_none_or(|v| v.is_null())
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, Default)]
pub enum Theme {
    #[default]
    Dark,
    Light,
    Oled,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct SavedServer {
    pub id: String,
    pub name: String,
    pub address: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct SessionRecord {
    pub instance_uuid: String,
    pub instance_name: String,
    pub mc_version: String,
    pub started_at: i64,
    pub duration_secs: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ArchivedInstance {
    pub folder: String,
    pub name: String,
    pub mc_version: String,
    pub loader: Loader,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Preferences {
    pub username: String,
    pub offline_accounts: Vec<String>,
    pub language: String,
    pub theme: Theme,
    pub accent: u32,
    pub min_memory_mb: u32,
    pub memory_mb: u32,
    pub jvm_args: String,
    pub env_vars: String,
    pub jre8_path: String,
    pub jre17_path: String,
    pub jre21_path: String,
    pub jre25_path: String,
    pub font_family: String,
    pub pixel_readable: bool,
    pub compact_density: bool,
    pub minimal_cards: bool,
    pub multi_instance_warning: bool,
    pub auto_updates: bool,
    pub beta_updates: bool,
    pub pixel: bool,
    pub advanced_mode: bool,
    pub slim_model: bool,
    pub home_servers: bool,
    pub home_activity: bool,
    pub home_system: bool,
    pub home_quick: bool,
    pub dusk: bool,
    pub background_id: String,
    pub addon_theme: String,
    pub console_font_size: u8,
    pub console_wrap: bool,
    pub console_follow: bool,
    pub favorite_servers: Vec<SavedServer>,
    pub sessions: Vec<SessionRecord>,
}

/// Split user-entered arguments without shell expansion. Backslashes in
/// Windows paths are literal. Quotes may occur in the middle of an argument.
fn split_launch_options(input: &str) -> Result<Vec<String>, String> {
    let mut args = Vec::new();
    let mut arg = String::new();
    let mut quoted = false;
    for c in input.chars() {
        match c {
            '"' => quoted = !quoted,
            '\0' => return Err("Carácter inválido en la configuración de Java".into()),
            c if c.is_whitespace() && !quoted => {
                if !arg.is_empty() { args.push(std::mem::take(&mut arg)); }
            }
            c => arg.push(c),
        }
    }
    if quoted { return Err("Cierra las comillas en la configuración de Java".into()); }
    if !arg.is_empty() { args.push(arg); }
    Ok(args)
}

impl Preferences {
    pub fn java_arguments(&self) -> Result<Vec<String>, String> {
        split_launch_options(&self.jvm_args)
    }

    pub fn java_environment(&self) -> Result<Vec<(String, String)>, String> {
        split_launch_options(&self.env_vars)?.into_iter().map(|entry| {
            let (key, value) = entry.split_once('=').ok_or("Usa NOMBRE=valor para cada variable")?;
            if key.is_empty() || !key.bytes().enumerate().all(|(i,b)|
                b == b'_' || b.is_ascii_alphabetic() || (i > 0 && b.is_ascii_digit()))
            {
                return Err("Nombre de variable de entorno inválido".into());
            }
            Ok((key.to_owned(), value.to_owned()))
        }).collect()
    }
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            username: "Player".into(),
            offline_accounts: vec!["Player".into()],
            language: "es-419".into(),
            theme: Theme::Dark,
            accent: 0x3b82f6,
            min_memory_mb: 1024,
            memory_mb: 2048.min(host_memory_mb()),
            jvm_args: String::new(),
            env_vars: String::new(),
            jre8_path: String::new(),
            jre17_path: String::new(),
            jre21_path: String::new(),
            jre25_path: String::new(),
            font_family: "inter".into(),
            pixel_readable: true,
            compact_density: false,
            minimal_cards: false,
            multi_instance_warning: true,
            auto_updates: true,
            beta_updates: false,
            pixel: true,
            advanced_mode: true,
            slim_model: false,
            home_servers: true,
            home_activity: true,
            home_system: true,
            home_quick: true,
            dusk: false,
            background_id: "animated:eldervale".into(),
            addon_theme: String::new(),
            console_font_size: 12,
            console_wrap: true,
            console_follow: true,
            favorite_servers: Vec::new(),
            sessions: Vec::new(),
        }
    }
}

impl Preferences {
    pub fn record_session(&mut self, inst: &Instance, started_at: i64, duration_secs: u64) {
        self.sessions.push(SessionRecord {
            instance_uuid: inst.uuid.clone(),
            instance_name: inst.name.clone(),
            mc_version: inst.mc_version.clone(),
            started_at,
            duration_secs,
        });
        if self.sessions.len() > 250 {
            let drain = self.sessions.len() - 250;
            self.sessions.drain(0..drain);
        }
    }

    pub fn ensure_account_listed(&mut self, name: &str) {
        if validate_username(name).is_ok()
            && !self
                .offline_accounts
                .iter()
                .any(|a| a.eq_ignore_ascii_case(name))
        {
            self.offline_accounts.push(name.to_owned());
            if self.offline_accounts.len() > 16 {
                self.offline_accounts.truncate(16);
            }
        }
    }
}

#[derive(Clone, Debug)]
pub struct Store {
    pub root: PathBuf,
}

impl Store {
    pub fn preview() -> Result<Self, String> {
        let dirs = directories::BaseDirs::new()
            .ok_or("No se encontró el directorio de datos de usuario")?;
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
    pub fn instances(&self) -> PathBuf {
        self.root.join("instances")
    }
    pub fn shared(&self) -> PathBuf {
        self.root.join("shared")
    }
    pub fn archived_dir(&self) -> PathBuf {
        self.root.join("archived")
    }
    pub fn addons_dir(&self) -> PathBuf {
        self.root.join("addons")
    }
    pub fn prefs(&self) -> Result<Preferences, String> {
        let path = self.root.join("preview-settings.json");
        match fs::read(path) {
            Ok(bytes) => {
                let mut p: Preferences = serde_json::from_slice(&bytes).map_err(err)?;
                (p.min_memory_mb, p.memory_mb) =
                    bounded_heap(p.min_memory_mb, p.memory_mb, host_memory_mb());
                if validate_username(&p.username).is_err() {
                    p.username = "Player".into();
                }
                p.offline_accounts
                    .retain(|n| validate_username(n).is_ok());
                let active = p.username.clone();
                p.ensure_account_listed(&active);
                if p.accent > 0xffffff {
                    p.accent = 0x3b82f6;
                }
                p.favorite_servers
                    .retain(|s| !s.name.trim().is_empty() && validate_server_address(&s.address).is_ok());
                if p.background_id.is_empty() {
                    p.background_id = if p.dusk {
                        "static:dusk".into()
                    } else {
                        "animated:eldervale".into()
                    };
                }
                p.dusk = p.background_id != "animated:eldervale";
                Ok(p)
            }
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Preferences::default()),
            Err(e) => Err(err(e)),
        }
    }
    pub fn backgrounds_dir(&self) -> PathBuf {
        self.shared().join("backgrounds")
    }
    pub fn save_prefs(&self, prefs: &Preferences) -> Result<(), String> {
        validate_username(&prefs.username)?;
        if !(512..=host_memory_mb()).contains(&prefs.memory_mb)
            || !(512..=prefs.memory_mb).contains(&prefs.min_memory_mb)
        {
            return Err("RAM fuera de rango".into());
        }
        if prefs.jvm_args.contains('\0') || prefs.env_vars.contains('\0') {
            return Err("Caracteres inválidos en opciones de Java".into());
        }
        atomic_json(&self.root.join("preview-settings.json"), prefs)
    }
    pub fn path(&self, name: &str) -> Result<PathBuf, String> {
        validate_name(name)?;
        let path = self.instances().join(name);
        if path.exists() || fs::symlink_metadata(&path).is_ok() {
            require_plain_dir(&path)?;
        }
        Ok(path)
    }
    pub fn get(&self, name: &str) -> Result<Instance, String> {
        let manifest = self.path(name)?.join("instance.tfl.json");
        let meta = fs::symlink_metadata(&manifest).map_err(err)?;
        if !meta.is_file() || meta.file_type().is_symlink() {
            return Err("Manifiesto inseguro".into());
        }
        let mut value: Instance =
            serde_json::from_slice(&fs::read(manifest).map_err(err)?).map_err(err)?;
        if value.name != name {
            return Err("El manifiesto no coincide con la carpeta".into());
        }
        if self.path(name)?.join("selection.lock.json").exists()
            && !value.extra.get("selection").is_some_and(|v| !v.is_null())
        {
            value
                .extra
                .insert("selection".into(), serde_json::json!({"unmigrated": true}));
        }
        Ok(value)
    }
    pub fn list(&self) -> Result<Vec<Instance>, String> {
        let mut values = Vec::new();
        for entry in fs::read_dir(self.instances()).map_err(err)? {
            let entry = entry.map_err(err)?;
            if let Some(name) = entry.file_name().to_str()
                && let Ok(instance) = self.get(name)
            {
                values.push(instance);
            }
        }
        values.sort_by(|a, b| {
            b.last_activity
                .max(b.last_played)
                .cmp(&a.last_activity.max(a.last_played))
                .then(a.name.cmp(&b.name))
        });
        Ok(values)
    }
    pub fn create_server(
        &self,
        name: String,
        mc_version: String,
        server_type: &str,
        server_jar: String,
        memory_mb: u32,
    ) -> Result<Instance, String> {
        validate_name(&name)?;
        validate_version(&mc_version)?;
        if !(1024..=host_memory_mb()).contains(&memory_mb) {
            return Err("RAM fuera de rango".into());
        }
        let dir = self.path(&name)?;
        fs::create_dir_all(&dir).map_err(err)?;
        let mut extra = serde_json::Map::new();
        extra.insert("server_type".into(), serde_json::json!(server_type));
        extra.insert("server_jar".into(), serde_json::json!(server_jar));
        let now_ts = now();
        let instance = Instance {
            uuid: Uuid::new_v4().to_string(),
            name,
            mc_version: mc_version.clone(),
            loader: Loader::Vanilla,
            loader_version: None,
            launch_version_id: mc_version,
            last_played: 0,
            last_activity: now_ts,
            play_time_secs: 0,
            min_memory: Some(1024.min(memory_mb)),
            max_memory: Some(memory_mb),
            extra,
        };
        self.save_instance(&instance)?;
        Ok(instance)
    }
    pub fn save_instance(&self, instance: &Instance) -> Result<(), String> {
        atomic_json(&self.path(&instance.name)?.join("instance.tfl.json"), instance)
    }
    pub fn create(
        &self,
        name: String,
        version: String,
        loader: Loader,
        loader_version: Option<String>,
        launch_id: String,
    ) -> Result<Instance, String> {
        validate_name(&name)?;
        validate_version(&version)?;
        validate_version(&launch_id)?;
        if let Some(v) = &loader_version {
            validate_version(v)?;
        }
        let path = self.path(&name)?;
        fs::create_dir(&path).map_err(|e| format!("No se pudo crear la instancia: {e}"))?;
        let value = Instance {
            uuid: Uuid::new_v4().to_string(),
            name,
            mc_version: version,
            loader,
            loader_version,
            launch_version_id: launch_id,
            last_played: 0,
            last_activity: 0,
            play_time_secs: 0,
            min_memory: None,
            max_memory: None,
            extra: Default::default(),
        };
        if let Err(e) = self.save_instance(&value) {
            let _ = fs::remove_dir(path);
            return Err(e);
        }
        Ok(value)
    }
    pub fn update_instance(
        &self,
        name: &str,
        new_name: String,
        memory: Option<u32>,
        min_memory: Option<u32>,
    ) -> Result<Instance, String> {
        validate_name(&new_name)?;
        if memory.is_some_and(|v| !(512..=host_memory_mb()).contains(&v))
            || min_memory.is_some_and(|v| !(512..=memory.unwrap_or_else(host_memory_mb)).contains(&v))
        {
            return Err("RAM fuera de rango".into());
        }
        let mut value = self.get(name)?;
        if value.extra.get("preparation").is_some_and(|v| !v.is_null()) {
            return Err("Esta instancia no está migrada".into());
        }
        let old = self.path(name)?;
        let new = self.path(&new_name)?;
        if name != new_name {
            if new.exists() {
                return Err("Ya existe una instancia con ese nombre".into());
            }
            fs::rename(&old, &new).map_err(err)?;
        }
        value.name = new_name;
        value.min_memory = min_memory;
        value.max_memory = memory;
        if let Err(e) = self.save_instance(&value) {
            if old != new {
                let _ = fs::rename(new, old);
            }
            return Err(e);
        }
        Ok(value)
    }
    pub fn duplicate_instance(&self, name: &str) -> Result<Instance, String> {
        let mut value = self.get(name)?;
        if !value.is_supported() {
            return Err("Esta instancia no está migrada".into());
        }
        let src = self.path(name)?;
        let mut candidate = format!("{name} (Copia)");
        let mut n = 2usize;
        while self.instances().join(&candidate).exists() || candidate.len() > 80 {
            if n > 20 || name.len() > 68 {
                candidate = format!("Copia-{}", &Uuid::new_v4().to_string()[..8]);
                break;
            }
            candidate = format!("{name} (Copia {n})");
            n += 1;
        }
        let dest = self.path(&candidate)?;
        copy_dir_plain(&src, &dest)?;
        value.uuid = Uuid::new_v4().to_string();
        value.name = candidate;
        value.last_played = 0;
        value.last_activity = 0;
        value.play_time_secs = 0;
        if let Err(e) = self.save_instance(&value) {
            let _ = fs::remove_dir_all(&dest);
            return Err(e);
        }
        Ok(value)
    }
    /// Reversible archival rather than a recursive destructive delete.
    pub fn archive_instance(&self, name: &str) -> Result<PathBuf, String> {
        let value = self.get(name)?;
        if value.extra.get("preparation").is_some_and(|v| !v.is_null()) {
            return Err("Esta instancia no está migrada".into());
        }
        let archived = self.archived_dir();
        fs::create_dir_all(&archived).map_err(err)?;
        require_plain_dir(&archived)?;
        let dest = archived.join(format!("{}-{}", value.name, Uuid::new_v4()));
        fs::rename(self.path(name)?, &dest).map_err(err)?;
        Ok(dest)
    }
    pub fn list_archived(&self) -> Result<Vec<ArchivedInstance>, String> {
        let archived = self.archived_dir();
        if !archived.is_dir() {
            return Ok(Vec::new());
        }
        require_plain_dir(&archived)?;
        let mut out = Vec::new();
        for entry in fs::read_dir(&archived).map_err(err)? {
            let entry = entry.map_err(err)?;
            let folder = entry.file_name().to_string_lossy().into_owned();
            let path = entry.path();
            if !path.is_dir() || require_plain_dir(&path).is_err() {
                continue;
            }
            let manifest = path.join("instance.tfl.json");
            if let Ok(bytes) = fs::read(&manifest)
                && let Ok(inst) = serde_json::from_slice::<Instance>(&bytes)
            {
                out.push(ArchivedInstance {
                    folder,
                    name: inst.name,
                    mc_version: inst.mc_version,
                    loader: inst.loader,
                });
            }
        }
        out.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
        Ok(out)
    }
    pub fn restore_archived(&self, folder: &str) -> Result<Instance, String> {
        if folder.is_empty()
            || folder == "."
            || folder == ".."
            || folder.chars().any(|c| c.is_control() || "/\\".contains(c))
        {
            return Err("Carpeta archivada inválida".into());
        }
        let archived = self.archived_dir();
        require_plain_dir(&archived)?;
        let src = archived.join(folder);
        require_plain_dir(&src)?;
        let manifest = src.join("instance.tfl.json");
        let mut inst: Instance =
            serde_json::from_slice(&fs::read(&manifest).map_err(err)?).map_err(err)?;
        let mut target_name = inst.name.clone();
        if validate_name(&target_name).is_err() || self.instances().join(&target_name).exists() {
            target_name = format!("{} (Restaurada)", inst.name.chars().take(60).collect::<String>());
            if self.instances().join(&target_name).exists() {
                target_name = format!("Restaurada-{}", &Uuid::new_v4().to_string()[..8]);
            }
        }
        let dest = self.path(&target_name)?;
        fs::rename(&src, &dest).map_err(err)?;
        inst.name = target_name;
        if let Err(e) = self.save_instance(&inst) {
            let _ = fs::rename(&dest, &src);
            return Err(e);
        }
        Ok(inst)
    }
}

fn copy_dir_plain(src: &Path, dest: &Path) -> Result<(), String> {
    require_plain_dir(src)?;
    fs::create_dir_all(dest).map_err(err)?;
    for entry in fs::read_dir(src).map_err(err)? {
        let entry = entry.map_err(err)?;
        let path = entry.path();
        let meta = fs::symlink_metadata(&path).map_err(err)?;
        if meta.file_type().is_symlink() {
            continue;
        }
        let target = dest.join(entry.file_name());
        if meta.is_dir() {
            copy_dir_plain(&path, &target)?;
        } else if meta.is_file() {
            fs::copy(&path, &target).map_err(err)?;
        }
    }
    Ok(())
}

pub(crate) fn require_plain_dir(path: &Path) -> Result<(), String> {
    let meta = fs::symlink_metadata(path).map_err(err)?;
    if !meta.is_dir() || meta.file_type().is_symlink() {
        return Err("Carpeta insegura".into());
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if meta.file_attributes() & 0x400 != 0 {
            return Err("No se permiten enlaces de directorio".into());
        }
    }
    Ok(())
}

pub fn validate_name(name: &str) -> Result<(), String> {
    let upper = name.split('.').next().unwrap_or_default().to_ascii_uppercase();
    let reserved = matches!(upper.as_str(), "CON" | "PRN" | "AUX" | "NUL")
        || (upper.len() == 4
            && (upper.starts_with("COM") || upper.starts_with("LPT"))
            && upper.as_bytes()[3].is_ascii_digit());
    if name.is_empty()
        || name.len() > 80
        || name.trim() != name
        || name.ends_with('.')
        || name == "."
        || name == ".."
        || reserved
        || name
            .chars()
            .any(|c| c.is_control() || "/\\:*?\"<>|".contains(c))
    {
        return Err("Nombre de instancia inválido".into());
    }
    Ok(())
}

pub fn validate_version(version: &str) -> Result<(), String> {
    if version.is_empty()
        || version.len() > 128
        || version == "."
        || version == ".."
        || version.ends_with('.')
        || !version
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b".-+_".contains(&b))
    {
        return Err("Versión inválida".into());
    }
    Ok(())
}

pub fn validate_username(name: &str) -> Result<(), String> {
    if !(3..=16).contains(&name.len())
        || !name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
    {
        return Err("El nombre de cuenta debe tener 3–16 caracteres: letras, números o _".into());
    }
    Ok(())
}

pub fn validate_server_address(addr: &str) -> Result<(), String> {
    let trimmed = addr.trim();
    if trimmed.is_empty()
        || trimmed.len() > 128
        || trimmed
            .chars()
            .any(|c| c.is_whitespace() || c.is_control() || "/\\?#".contains(c))
    {
        return Err("Dirección de servidor inválida".into());
    }
    Ok(())
}

pub fn now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs() as i64)
}

/// Format unix timestamp as YYYY-MM-DD HH:MM UTC without extra crates.
pub fn format_date(ts: i64) -> String {
    if ts <= 0 {
        return "—".into();
    }
    let days = ts.div_euclid(86400);
    let secs = ts.rem_euclid(86400);
    let h = secs / 3600;
    let m = (secs % 3600) / 60;
    // Howard Hinnant civil-from-days algorithm.
    let z = days + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = (z - era * 146097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = if month <= 2 { y + 1 } else { y };
    format!("{year:04}-{month:02}-{d:02} {h:02}:{m:02}")
}

fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}

pub(crate) fn atomic_json<T: Serialize>(path: &Path, data: &T) -> Result<(), String> {
    let tmp = path.with_extension(format!("{}.tmp", Uuid::new_v4()));
    let result = (|| {
        use std::io::Write;
        let mut file = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&tmp)
            .map_err(err)?;
        file.write_all(&serde_json::to_vec_pretty(data).map_err(err)?)
            .map_err(err)?;
        file.sync_all().map_err(err)?;
        drop(file);
        fs::rename(&tmp, path).map_err(err)?;
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_file(tmp);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn launch_options_keep_windows_paths_and_values_private_on_error() {
        let mut prefs = Preferences::default();
        prefs.jvm_args = r#"-Droot="C:\Mis juegos" -XX:+UseG1GC"#.into();
        assert_eq!(prefs.java_arguments().unwrap(), [r"-Droot=C:\Mis juegos", "-XX:+UseG1GC"]);
        prefs.env_vars = r#"FOO="a b" BAR=x=y"#.into();
        assert_eq!(prefs.java_environment().unwrap(), vec![("FOO".into(), "a b".into()), ("BAR".into(), "x=y".into())]);
        prefs.env_vars = "1bad=secret".into();
        assert!(!prefs.java_environment().unwrap_err().contains("secret"));
        prefs.jvm_args = "\"missing".into();
        assert!(prefs.java_arguments().is_err());
    }

    #[test]
    fn physical_heap_limits_use_the_actual_device_size() {
        assert_eq!(detected_limit(0), None);
        assert_eq!(detected_limit(32_527 * 1_048_576 + 512), Some(32_527));
        assert_eq!(bounded_heap(1024, 65536, 65536), (1024, 65536));
        assert_eq!(bounded_heap(8192, 16384, 7631), (7631, 7631));
        assert_eq!(bounded_heap(512, 512, 32768), (512, 512));
        assert_eq!(bounded_heap(4096, 1024, 8192), (1024, 1024));
    }

    #[test]
    fn heap_limit_roundtrips_and_bounds_imported_instances() {
        let temp = tempfile::tempdir().unwrap();
        let store = Store::new(temp.path().join("profile")).unwrap();
        let limit = host_memory_mb();
        let mut prefs = Preferences::default();
        prefs.memory_mb = limit;
        store.save_prefs(&prefs).unwrap();
        assert_eq!(store.prefs().unwrap().memory_mb, limit);
        assert_eq!(memory_presets().last(), Some(&Some(limit)));
        let overflow = limit.checked_add(1).unwrap();
        prefs.memory_mb = overflow;
        assert!(store.save_prefs(&prefs).is_err());
        assert!(store.create_server(
            "Test".into(), "1.21.1".into(), "paper", "server.jar".into(), overflow
        ).is_err());
        assert!(!store.path("Test").unwrap().exists());
        let mut instance = store
            .create("Test".into(), "1.21.1".into(), Loader::Vanilla, None, "1.21.1".into())
            .unwrap();
        assert!(store.update_instance("Test", "Test".into(), Some(overflow), None).is_err());
        instance.min_memory = Some(overflow);
        instance.max_memory = Some(overflow);
        assert_eq!(instance.launch_memory(&prefs), (limit, limit));
        assert_eq!(instance.max_memory, Some(overflow));
    }

    #[test]
    fn manifest_roundtrip_and_duplicate_guard() {
        let temp = tempfile::tempdir().unwrap();
        let store = Store::new(temp.path().join("profile")).unwrap();
        let instance = store
            .create("My world".into(), "1.21.1".into(), Loader::Vanilla, None, "1.21.1".into())
            .unwrap();
        assert_eq!(store.list().unwrap()[0].uuid, instance.uuid);
        assert!(store
            .create(instance.name.clone(), "1.21.1".into(), Loader::Vanilla, None, "1.21.1".into())
            .is_err());
        let mut prefs = Preferences::default();
        prefs.theme = Theme::Oled;
        store.save_prefs(&prefs).unwrap();
        prefs.memory_mb = 4096.min(host_memory_mb());
        store.save_prefs(&prefs).unwrap();
        assert_eq!(store.prefs().unwrap().memory_mb, prefs.memory_mb);
    }

    #[test]
    fn update_duplicate_archive_and_restore() {
        let temp = tempfile::tempdir().unwrap();
        let store = Store::new(temp.path().join("profile")).unwrap();
        store
            .create("Origin".into(), "1.21.1".into(), Loader::Vanilla, None, "1.21.1".into())
            .unwrap();
        fs::write(store.path("Origin").unwrap().join("world.marker"), "keep").unwrap();
        let dup = store.duplicate_instance("Origin").unwrap();
        assert_eq!(
            fs::read_to_string(store.path(&dup.name).unwrap().join("world.marker")).unwrap(),
            "keep"
        );
        let heap = 4096.min(host_memory_mb());
        store.update_instance("Origin", "Renamed".into(), Some(heap), Some(512)).unwrap();
        assert_eq!(store.get("Renamed").unwrap().min_memory, Some(512));
        assert!(store.update_instance("Renamed", "Invalid".into(), Some(1024), Some(2048)).is_err());
        assert!(store.get("Origin").is_err());
        assert_eq!(store.get("Renamed").unwrap().max_memory, Some(heap));
        let archived = store.archive_instance("Renamed").unwrap();
        assert_eq!(fs::read_to_string(archived.join("world.marker")).unwrap(), "keep");
        let list = store.list_archived().unwrap();
        assert_eq!(list.len(), 1);
        let restored = store.restore_archived(&list[0].folder).unwrap();
        assert_eq!(restored.name, "Renamed");
        assert_eq!(
            fs::read_to_string(store.path("Renamed").unwrap().join("world.marker")).unwrap(),
            "keep"
        );
    }

    #[test]
    fn reject_unsafe_paths_and_names() {
        for name in ["..", ".", "CON", "NUL.txt", "abc.", " abc", "a/b", "a\\b", "X:"] {
            assert!(validate_name(name).is_err(), "{name}");
        }
        for id in ["..", "../root", "a/b", "abc."] {
            assert!(validate_version(id).is_err());
        }
        assert!(validate_username("bad name").is_err());
        assert!(validate_username("Player_42").is_ok());
        assert!(validate_server_address("mc.hypixel.net").is_ok());
        assert!(validate_server_address("bad server/path").is_err());
    }

    #[test]
    fn format_date_utc() {
        assert_eq!(format_date(0), "—");
        assert_eq!(format_date(1729000000), "2024-10-15 13:46");
    }
}
