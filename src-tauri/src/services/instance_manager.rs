use crate::core::PathManager;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LoaderKind {
    Vanilla,
    Fabric,
    Forge,
    NeoForge,
    Quilt,
    #[serde(rename = "ornithe-gen2")]
    OrnitheGen2,
}

/// Software de servidor Minecraft — distinto de `LoaderKind`, que es sobre
/// el lado *cliente* (mods). Una instancia de servidor nunca tiene mods de
/// Fabric/Forge/etc, así que no comparte el mismo enum.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ServerType {
    Vanilla,
    Paper,
    Purpur,
    Folia,
    Divinemc,
    Leaf,
    Mohist,
    Arclight,
    Fabric,
    Neoforge,
    Forge,
}

impl ServerType {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Vanilla => "vanilla",
            Self::Paper => "paper",
            Self::Purpur => "purpur",
            Self::Folia => "folia",
            Self::Divinemc => "divinemc",
            Self::Leaf => "leaf",
            Self::Mohist => "mohist",
            Self::Arclight => "arclight",
            Self::Fabric => "fabric",
            Self::Neoforge => "neoforge",
            Self::Forge => "forge",
        }
    }
    pub fn mcjars(self) -> Option<&'static str> {
        match self {
            Self::Vanilla | Self::Paper | Self::Purpur => None,
            Self::Folia => Some("FOLIA"),
            Self::Divinemc => Some("DIVINEMC"),
            Self::Leaf => Some("LEAF"),
            Self::Mohist => Some("MOHIST"),
            Self::Arclight => Some("ARCLIGHT"),
            Self::Fabric => Some("FABRIC"),
            Self::Neoforge => Some("NEOFORGE"),
            Self::Forge => Some("FORGE"),
        }
    }
    pub fn parse(s: &str) -> Option<Self> {
        match s.to_lowercase().as_str() {
            "vanilla" => Some(Self::Vanilla),
            "paper" => Some(Self::Paper),
            "purpur" => Some(Self::Purpur),
            "folia" => Some(Self::Folia),
            "divinemc" => Some(Self::Divinemc),
            "leaf" => Some(Self::Leaf),
            "mohist" => Some(Self::Mohist),
            "arclight" => Some(Self::Arclight),
            "fabric" => Some(Self::Fabric),
            "neoforge" => Some(Self::Neoforge),
            "forge" => Some(Self::Forge),
            _ => None,
        }
    }
}

impl LoaderKind {
    pub fn parse(s: &str) -> Option<Self> {
        match s.to_lowercase().as_str() {
            "vanilla" => Some(Self::Vanilla),
            "fabric" => Some(Self::Fabric),
            "forge" => Some(Self::Forge),
            "neoforge" => Some(Self::NeoForge),
            "quilt" => Some(Self::Quilt),
            "ornithe-gen2" | "ornithe" => Some(Self::OrnitheGen2),
            _ => None,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Vanilla => "vanilla",
            Self::Fabric => "fabric",
            Self::Forge => "forge",
            Self::NeoForge => "neoforge",
            Self::Quilt => "quilt",
            Self::OrnitheGen2 => "ornithe-gen2",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SelectionIdentity {
    pub target_id: String,
    pub channel: String,
    pub release: String,
    pub manifest_sha256: String,
    pub installed_at: String,
    #[serde(default)]
    pub shader_support: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstanceData {
    pub uuid: String,
    pub name: String,
    /// Versión base de Minecraft (ej. "1.21.1"), siempre la vanilla.
    pub mc_version: String,
    pub loader: LoaderKind,
    /// `None` para Vanilla. Guardado aparte de `launch_version_id` para no
    /// tener que reparsear el id combinado al relanzar.
    #[serde(default)]
    pub loader_version: Option<String>,
    /// Version id a lanzar — igual a `mc_version` en Vanilla, o el id
    /// combinado del loader (ej. "fabric-loader-0.15.11-1.21.1") en el
    /// resto. Se resuelve una vez al crear la instancia, no en cada launch,
    /// para no pegarle a las APIs de Fabric/Forge/NeoForge cada vez.
    pub launch_version_id: String,
    #[serde(default)]
    pub last_played: i64,
    /// Launch, successful foreground use or close; never a resource sample.
    #[serde(default)]
    pub last_activity: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub preparation: Option<String>,
    /// Segundos acumulados con el juego abierto (suma de todas las sesiones
    /// terminadas). Instancias anteriores a este campo arrancan en 0.
    #[serde(default)]
    pub play_time_secs: u64,
    #[serde(default)]
    pub min_memory: Option<u32>,
    #[serde(default)]
    pub max_memory: Option<u32>,
    /// `Some` marca esta instancia como servidor Minecraft, no cliente —
    /// cambia qué pestañas muestra el frontend (Plugins/Worlds/Archivos/
    /// Consola con comandos en vez de Mods/Shaders/Capturas) y qué se
    /// lanza (java -jar server.jar directo, sin auth ni assets de cliente).
    /// `None` para instancias normales, el caso de siempre — instancias
    /// creadas antes de esto quedan como cliente por default.
    #[serde(default)]
    pub server_type: Option<ServerType>,
    /// Nombre del jar del servidor ya descargado en la carpeta de la
    /// instancia (ej. "paper-1.21.1-133.jar") — solo con `server_type`
    /// `Some`, es lo que se lanza con `java -jar`.
    #[serde(default)]
    pub server_jar: Option<String>,
    /// Build/versión específica descargada — solo informativo para
    /// mostrar en Detalles (ej. "Paper build 133"), no afecta el launch.
    #[serde(default)]
    pub server_build: Option<String>,
    /// Installation provenance, hydrated from the Selection lock, never inferred from a loader.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub selection: Option<SelectionIdentity>,
}

impl InstanceData {
    pub fn dir(&self) -> PathBuf {
        PathManager::get().get_instance_dir().join(&self.name)
    }

    fn manifest_path(&self) -> PathBuf {
        self.dir().join("instance.tfl.json")
    }

    pub async fn save(&self) -> std::io::Result<()> {
        tokio::fs::create_dir_all(self.dir()).await?;
        let json = serde_json::to_string_pretty(self)?;
        let tmp = self.dir().join(format!(".instance-{}.tmp", Uuid::new_v4()));
        tokio::fs::write(&tmp, json).await?;
        if let Err(e) = tokio::fs::rename(&tmp, self.manifest_path()).await {
            let _ = tokio::fs::remove_file(tmp).await;
            return Err(e);
        }
        Ok(())
    }
}

pub(crate) fn valid_instance_name(name: &str) -> Result<(), String> {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return Err("El nombre de la instancia no puede estar vacío".into());
    }
    if trimmed.chars().any(|c| "/\\:*?\"<>|".contains(c)) {
        return Err("El nombre de la instancia tiene caracteres inválidos".into());
    }
    // "." y ".." no tienen separadores de path, así que pasaban el chequeo
    // de arriba — pero `dir()` los junta directo a `instances/` sin
    // resolverlos, y `delete_instance` corre `remove_dir_all` sobre eso: un
    // nombre "." apunta a la carpeta `instances/` entera (borraría TODAS
    // las instancias), y ".." a su directorio padre.
    if trimmed == "." || trimmed == ".." {
        return Err("El nombre de la instancia no puede ser \".\" ni \"..\"".into());
    }
    Ok(())
}

pub async fn create_instance(
    name: String,
    mc_version: String,
    loader: LoaderKind,
    loader_version: Option<String>,
    launch_version_id: String,
) -> Result<InstanceData, String> {
    create_instance_full(
        name,
        mc_version,
        loader,
        loader_version,
        launch_version_id,
        None,
        None,
        None,
    )
    .await
}

/// Variante completa usada por instancias de servidor — `create_instance`
/// sigue existiendo tal cual para no tocar todos sus call-sites de cliente.
pub async fn create_instance_full(
    name: String,
    mc_version: String,
    loader: LoaderKind,
    loader_version: Option<String>,
    launch_version_id: String,
    server_type: Option<ServerType>,
    server_jar: Option<String>,
    server_build: Option<String>,
) -> Result<InstanceData, String> {
    valid_instance_name(&name)?;
    let data = InstanceData {
        uuid: Uuid::new_v4().to_string(),
        name,
        mc_version,
        loader,
        loader_version,
        launch_version_id,
        last_played: 0,
        last_activity: 0,
        preparation: (server_type.is_some() && server_jar.is_none()).then(|| "preparing".into()),
        play_time_secs: 0,
        min_memory: None,
        max_memory: None,
        server_type,
        server_jar,
        server_build,
        selection: None,
    };
    if data.dir().exists() {
        return Err("Ya existe una instancia con ese nombre".into());
    }
    tokio::fs::create_dir(data.dir())
        .await
        .map_err(|e| format!("No se pudo reservar la carpeta de instancia: {e}"))?;
    if let Err(error) = data.save().await {
        // Only remove the fresh, empty reservation. It may already contain other files.
        let _ = tokio::fs::remove_dir(data.dir()).await;
        return Err(error.to_string());
    }
    Ok(data)
}

pub async fn list_instances() -> Vec<InstanceData> {
    let dir = PathManager::get().get_instance_dir();
    let mut out = Vec::new();
    let Ok(mut entries) = tokio::fs::read_dir(dir).await else {
        return out;
    };
    while let Ok(Some(entry)) = entries.next_entry().await {
        let manifest = entry.path().join("instance.tfl.json");
        if let Ok(raw) = tokio::fs::read_to_string(&manifest).await
            && let Ok(mut data) = serde_json::from_str::<InstanceData>(&raw)
        {
            data.selection =
                crate::services::selection::installer::identity_from_lock(&entry.path())
                    .or(data.selection);
            if entry.file_name().to_string_lossy() == data.name
                && valid_instance_name(&data.name).is_ok()
            {
                data.last_activity = data.last_activity.max(data.last_played);
                out.push(data);
            }
        }
    }
    out
}

pub async fn get_instance(name: &str) -> Result<InstanceData, String> {
    valid_instance_name(name)?;
    let manifest = PathManager::get()
        .get_instance_dir()
        .join(name)
        .join("instance.tfl.json");
    let raw = tokio::fs::read_to_string(&manifest)
        .await
        .map_err(|_| "Instancia no encontrada".to_string())?;
    let mut data: InstanceData = serde_json::from_str(&raw).map_err(|e| e.to_string())?;
    if data.name != name {
        return Err("El nombre del manifiesto no coincide con la carpeta de instancia".into());
    }
    data.last_activity = data.last_activity.max(data.last_played);
    data.selection =
        crate::services::selection::installer::identity_from_lock(&data.dir()).or(data.selection);
    Ok(data)
}

pub async fn delete_instance(name: &str) -> Result<(), String> {
    let _guard = crate::services::content::mutation_lock(name).await;
    crate::services::worlds::ensure_stopped(name)?;
    if get_instance(name)
        .await?
        .preparation
        .as_deref()
        .is_some_and(|s| matches!(s, "preparing" | "downloading"))
    {
        return Err("Cancela la preparación en Actividades antes de eliminar la instancia".into());
    }
    valid_instance_name(name)?;
    let dir = PathManager::get().get_instance_dir().join(name);
    tokio::fs::remove_dir_all(&dir)
        .await
        .map_err(|e| e.to_string())
}

pub async fn rename_instance(old_name: &str, new_name: String) -> Result<InstanceData, String> {
    let _guard = crate::services::content::mutation_lock(old_name).await;
    crate::services::worlds::ensure_stopped(old_name)?;
    valid_instance_name(&new_name)?;
    let mut data = get_instance(old_name).await?;
    if data
        .preparation
        .as_deref()
        .is_some_and(|s| matches!(s, "preparing" | "downloading"))
    {
        return Err(
            "Espera o cancela la preparación en Actividades antes de renombrar la instancia".into(),
        );
    }
    if old_name == new_name {
        return Ok(data);
    }
    let new_dir = PathManager::get().get_instance_dir().join(&new_name);
    if new_dir.exists() {
        return Err("Ya existe una instancia con ese nombre".into());
    }
    tokio::fs::rename(data.dir(), &new_dir)
        .await
        .map_err(|e| e.to_string())?;
    data.name = new_name;
    data.save().await.map_err(|e| e.to_string())?;
    Ok(data)
}

/// Copia recursiva síncrona — corre en spawn_blocking, una instancia puede
/// pesar cientos de MB (mods, resource packs, mundos) y tokio::fs no trae
/// un equivalente recursivo propio.
fn copy_dir_recursive(from: &std::path::Path, to: &std::path::Path) -> std::io::Result<()> {
    std::fs::create_dir_all(to)?;
    for entry in std::fs::read_dir(from)? {
        let entry = entry?;
        let src = entry.path();
        let dst = to.join(entry.file_name());
        if src.is_dir() {
            copy_dir_recursive(&src, &dst)?;
        } else {
            std::fs::copy(&src, &dst)?;
        }
    }
    Ok(())
}

/// Primer nombre libre de la forma "{base} (copia)", "{base} (copia 2)", ...
async fn free_copy_name(base: &str) -> String {
    let instance_dir = PathManager::get().get_instance_dir();
    let mut candidate = format!("{base} (copia)");
    let mut n = 2u32;
    while instance_dir.join(&candidate).exists() {
        candidate = format!("{base} (copia {n})");
        n += 1;
    }
    candidate
}

/// Duplica una instancia entera (mods, config, mundos, todo) — nombre nuevo
/// generado solo ("{nombre} (copia)", sin pedirle nada al usuario), mismo
/// uuid NO se reusa (instancia realmente independiente, no un alias de la
/// original).
pub async fn duplicate_instance(source_name: &str) -> Result<InstanceData, String> {
    let source = get_instance(source_name).await?;
    if crate::services::selection::installer::is_selection_instance(&source.dir()) {
        return Err("Instala otra copia del cliente desde TFL Selection para conservar su procedencia oficial.".into());
    }
    let new_name = free_copy_name(source_name).await;
    let dest_dir = PathManager::get().get_instance_dir().join(&new_name);
    let source_dir = source.dir();
    let dest_dir_clone = dest_dir.clone();
    tokio::task::spawn_blocking(move || copy_dir_recursive(&source_dir, &dest_dir_clone))
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| e.to_string())?;

    let mut data = source;
    data.uuid = Uuid::new_v4().to_string();
    data.name = new_name;
    data.last_played = 0;
    data.play_time_secs = 0;
    data.save().await.map_err(|e| e.to_string())?;
    Ok(data)
}

pub async fn update_instance_memory(
    name: &str,
    min_memory: Option<u32>,
    max_memory: Option<u32>,
) -> Result<InstanceData, String> {
    // A diferencia de `update_settings` (que sí corrige min>max), esto
    // guardaba lo que llegara tal cual — un override por instancia con
    // min > max hace que la JVM rechace `-Xms` mayor que `-Xmx` y el juego
    // ni arranca, sin ningún mensaje claro de por qué.
    if let (Some(mn), Some(mx)) = (min_memory, max_memory) {
        if mn > mx {
            return Err("La memoria mínima no puede ser mayor que la máxima".into());
        }
    }
    let mut data = get_instance(name).await?;
    data.min_memory = min_memory;
    data.max_memory = max_memory;
    data.save().await.map_err(|e| e.to_string())?;
    Ok(data)
}

pub async fn mark_last_played(name: &str) -> Result<(), String> {
    let mut data = get_instance(name).await?;
    data.last_played = now_secs();
    data.last_activity = data.last_played;
    data.save().await.map_err(|e| e.to_string())
}

pub async fn mark_activity(name: &str) -> Result<(), String> {
    let mut data = get_instance(name).await?;
    data.last_activity = now_secs();
    data.save().await.map_err(|e| e.to_string())
}

/// Suma el tiempo de una sesión terminada. Recarga la instancia del disco
/// (no usa una copia vieja) para no pisar otros cambios hechos mientras se
/// jugaba, como renombrar la RAM.
pub async fn add_play_time(name: &str, secs: u64) -> Result<(), String> {
    if secs == 0 {
        return Ok(());
    }
    let mut data = get_instance(name).await?;
    data.play_time_secs = data.play_time_secs.saturating_add(secs);
    data.last_activity = now_secs();
    data.save().await.map_err(|e| e.to_string())
}

fn now_secs() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

use aqua::{FabricBatch, QuiltBatch};

/// Id de versión que el launcher usa para lanzar una instancia con ese
/// loader — mismo formato que arma `resolve_loader` para la versión más
/// reciente, para cuando la versión del loader se conoce de antemano (ej.
/// un `.mrpack` que fija una versión exacta).
pub(crate) fn launch_version_id(mc_version: &str, loader: LoaderKind, lv: &str) -> String {
    match loader {
        LoaderKind::Vanilla => mc_version.to_string(),
        LoaderKind::Fabric => format!("fabric-loader-{lv}-{mc_version}"),
        LoaderKind::Quilt => format!("quilt-loader-{lv}-{mc_version}"),
        LoaderKind::Forge => format!("{mc_version}-forge-{lv}"),
        LoaderKind::NeoForge => format!("{mc_version}-neoforge-{lv}"),
        LoaderKind::OrnitheGen2 => format!("fabric-loader-{lv}-{mc_version}-ornithe-gen2"),
    }
}

pub(crate) async fn resolve_loader(
    mc_version: &str,
    loader: LoaderKind,
) -> Result<(Option<String>, String), String> {
    match loader {
        LoaderKind::Vanilla => Ok((None, mc_version.to_string())),
        LoaderKind::Fabric => {
            let lv = FabricBatch::resolve_latest_loader(mc_version)
                .await
                .map_err(|e| e.to_string())?;
            let id = format!("fabric-loader-{lv}-{mc_version}");
            Ok((Some(lv), id))
        }
        LoaderKind::Quilt => {
            let lv = QuiltBatch::resolve_latest_loader(mc_version)
                .await
                .map_err(|e| e.to_string())?;
            let id = format!("quilt-loader-{lv}-{mc_version}");
            Ok((Some(lv), id))
        }
        LoaderKind::Forge => {
            let lv = crate::commands::loaders::get_forge_version(mc_version.to_string()).await?;
            let id = format!("{mc_version}-forge-{lv}");
            Ok((Some(lv), id))
        }
        LoaderKind::NeoForge => {
            let lv = crate::commands::loaders::get_neoforge_version(mc_version.to_string()).await?;
            let id = format!("{mc_version}-neoforge-{lv}");
            Ok((Some(lv), id))
        }
        LoaderKind::OrnitheGen2 => {
            let lv = "0.20.1".to_string();
            let id = format!("fabric-loader-{lv}-{mc_version}-ornithe-gen2");
            Ok((Some(lv), id))
        }
    }
}

pub async fn create_resolved(
    name: String,
    mc_version: String,
    loader: String,
) -> Result<InstanceData, String> {
    valid_instance_name(&name)?;
    let loader = LoaderKind::parse(&loader).ok_or("Unknown loader")?;
    let (loader_version, launch_version_id) = resolve_loader(&mc_version, loader).await?;
    create_instance(name, mc_version, loader, loader_version, launch_version_id).await
}

pub async fn create_with_loader_version(
    name: String,
    mc_version: String,
    loader: String,
    requested: Option<String>,
) -> Result<InstanceData, String> {
    let Some(version) = requested else {
        return create_resolved(name, mc_version, loader).await;
    };
    valid_instance_name(&name)?;
    let kind = LoaderKind::parse(&loader).ok_or("Unknown loader")?;
    let available =
        crate::commands::loaders::get_loader_versions(mc_version.clone(), loader).await?;
    if !available.contains(&version) {
        return Err("Selected loader version is not compatible".into());
    }
    let id = launch_version_id(&mc_version, kind, &version);
    create_instance(name, mc_version, kind, Some(version), id).await
}
