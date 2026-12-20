//! Pure-Rust TFL Selection v2 signed catalog, Ed25519 verification (`ed25519-dalek`),
//! atomic installer, integrity verifier, repair, and update checker.
//! Zero Tauri dependencies.
use base64::Engine;
use ed25519_dalek::{Signature, Verifier, VerifyingKey};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::HashSet,
    fs,
    io::Read,
    path::{Path, PathBuf},
    time::Duration,
};

use crate::model::{Instance, Loader, Store};

pub const PACK_ID: &str = "tfl-selection";
pub const DISTRIBUTION_REPOSITORY: &str = "TFLivesStudio/TFLClientSelection";
pub const CATALOG_URL: &str =
    "https://raw.githubusercontent.com/TFLivesStudio/TFLClientSelection/main/catalog/current.json";
pub const CATALOG_SIG_URL: &str =
    "https://raw.githubusercontent.com/TFLivesStudio/TFLClientSelection/main/catalog/current.json.sig";
pub const TRUSTED_KEY_B64: &str = "EfZhA1AVSumBvuI40hQ2o54C5zFGK8jRV/a05PCf/kg=";
pub const SUPPORTED_LOADERS: &[&str] = &["ornithe-gen2", "fabric"];
pub const LOCKFILE_NAME: &str = "selection.lock.json";
const MAX_CATALOG_BYTES: usize = 256 * 1024;
const MAX_MANIFEST_BYTES: usize = 2 * 1024 * 1024;

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ChannelPointer {
    pub release: String,
    pub tag: String,
    pub manifest_sha256: String,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize, PartialEq, Eq)]
pub struct Channels {
    pub stable: Option<ChannelPointer>,
    pub beta: Option<ChannelPointer>,
    pub dev: Option<ChannelPointer>,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CatalogTarget {
    pub target_id: String,
    pub minecraft_version: String,
    pub loader: String,
    pub channels: Channels,
    pub display_name: Option<String>,
    pub summary: Option<String>,
    pub sort_order: Option<u32>,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Catalog {
    pub schema_version: u32,
    pub pack_id: String,
    pub generation: u64,
    pub distribution_repository: String,
    pub targets: Vec<CatalogTarget>,
}

#[derive(Debug, Clone)]
pub struct SelectionChannelView {
    pub channel: String,
    pub release: String,
    pub tag: String,
    pub manifest_sha256: String,
}

#[derive(Debug, Clone)]
pub struct SelectionTargetView {
    pub target_id: String,
    pub minecraft_version: String,
    pub loader: String,
    pub display_name: String,
    pub summary: String,
    pub supported: bool,
    pub channels: Vec<SelectionChannelView>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ManifestDistribution {
    pub repository: String,
    #[serde(default)]
    pub tag: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ManifestMinecraft {
    pub version: String,
    #[serde(default)]
    pub loader: Option<String>,
    #[serde(default)]
    pub loader_version: Option<String>,
    pub java_major: u32,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ManifestLoader {
    #[serde(rename = "type")]
    pub kind: String,
    pub version: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ManifestFile {
    pub id: String,
    pub path: String,
    pub sha256: String,
    pub bytes: u64,
    #[serde(default, alias = "installPolicy")]
    pub mode: String,
    pub url: Option<String>,
    #[serde(default, alias = "assetName")]
    pub asset: Option<String>,
    #[serde(default)]
    pub platforms: Option<Vec<String>>,
    #[serde(default)]
    pub arches: Option<Vec<String>>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SelectionManifest {
    pub schema_version: u32,
    pub pack_id: String,
    pub target_id: String,
    pub release: String,
    #[serde(default)]
    pub tag: Option<String>,
    #[serde(default)]
    pub distribution_repository: Option<String>,
    #[serde(default)]
    pub distribution: Option<ManifestDistribution>,
    pub minecraft: ManifestMinecraft,
    #[serde(default)]
    pub loader: Option<ManifestLoader>,
    #[serde(default)]
    pub shader_support: bool,
    pub files: Vec<ManifestFile>,
}

impl SelectionManifest {
    fn effective_repo(&self) -> &str {
        self.distribution
            .as_ref()
            .map(|d| d.repository.as_str())
            .or(self.distribution_repository.as_deref())
            .unwrap_or(DISTRIBUTION_REPOSITORY)
    }

    fn effective_tag(&self) -> String {
        self.distribution
            .as_ref()
            .and_then(|d| d.tag.clone())
            .or_else(|| self.tag.clone())
            .unwrap_or_else(|| format!("selection-{}-v{}", self.target_id, self.release))
    }

    fn effective_loader(&self) -> (&str, &str) {
        if let Some(l) = &self.loader {
            (l.kind.as_str(), l.version.as_str())
        } else {
            (
                self.minecraft.loader.as_deref().unwrap_or("fabric"),
                self.minecraft.loader_version.as_deref().unwrap_or(""),
            )
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SelectionLockfile {
    pub schema_version: u32,
    pub pack_id: String,
    pub target_id: String,
    pub channel: String,
    pub release: String,
    pub manifest_sha256: String,
    pub installed_at: String,
    pub managed_files: Vec<String>,
    pub seeded_files: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct IntegrityReport {
    pub is_valid: bool,
    pub missing: Vec<String>,
    pub corrupted: Vec<String>,
    pub foreign_mods: Vec<String>,
}

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct SelectionUpdateInfo {
    pub current_release: String,
    pub latest_release: String,
    pub channel: String,
    pub target_id: String,
}

fn current_platform() -> &'static str {
    if cfg!(target_os = "windows") {
        "windows"
    } else if cfg!(target_os = "macos") {
        "macos"
    } else {
        "linux"
    }
}

fn current_arch() -> &'static str {
    if cfg!(target_arch = "aarch64") {
        "arm64"
    } else {
        "x64"
    }
}

pub fn verify_ed25519(message: &[u8], sig_file: &[u8]) -> Result<(), String> {
    let sig_text = std::str::from_utf8(sig_file)
        .map_err(|_| "Firma Ed25519 no es UTF-8 válido".to_string())?
        .trim();
    let sig_bytes = base64::engine::general_purpose::STANDARD
        .decode(sig_text)
        .map_err(|_| "Firma Ed25519 malformada".to_string())?;
    let sig_arr: [u8; 64] = sig_bytes
        .try_into()
        .map_err(|_| "Tamaño de firma Ed25519 inválido".to_string())?;
    let pub_bytes = base64::engine::general_purpose::STANDARD
        .decode(TRUSTED_KEY_B64)
        .map_err(|_| "Clave pública interna inválida".to_string())?;
    let pub_arr: [u8; 32] = pub_bytes
        .try_into()
        .map_err(|_| "Tamaño de clave pública inválido".to_string())?;
    let key = VerifyingKey::from_bytes(&pub_arr)
        .map_err(|e| format!("Clave Ed25519 inválida: {e}"))?;
    let sig = Signature::from_bytes(&sig_arr);
    key.verify(message, &sig)
        .map_err(|_| "La firma Ed25519 no coincide con la clave de confianza".into())
}

fn sha256_hex(bytes: &[u8]) -> String {
    let mut h = Sha256::new();
    h.update(bytes);
    format!("{:x}", h.finalize())
}

fn sha256_file(path: &Path) -> Result<(String, u64), std::io::Error> {
    let mut f = fs::File::open(path)?;
    let mut hasher = Sha256::new();
    let mut total = 0u64;
    let mut buf = [0u8; 32 * 1024];
    loop {
        let n = f.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
        total += n as u64;
    }
    Ok((format!("{:x}", hasher.finalize()), total))
}

fn safe_rel_path(path: &str) -> bool {
    if path.is_empty() || path.starts_with('/') || path.starts_with('\\') || path.contains('\0') {
        return false;
    }
    Path::new(path).components().all(|c| {
        matches!(c, std::path::Component::Normal(_))
    })
}

fn file_applies(f: &ManifestFile) -> bool {
    let plat = current_platform();
    let arch = current_arch();
    let plat_ok = f
        .platforms
        .as_ref()
        .is_none_or(|p| p.is_empty() || p.iter().any(|x| x.eq_ignore_ascii_case(plat)));
    let arch_ok = f
        .arches
        .as_ref()
        .is_none_or(|a| a.is_empty() || a.iter().any(|x| x.eq_ignore_ascii_case(arch)));
    plat_ok && arch_ok
}

fn is_managed_mode(mode: &str) -> bool {
    mode.is_empty() || mode.eq_ignore_ascii_case("managed")
}

fn http_client() -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .timeout(Duration::from_secs(30))
        .user_agent("TFLClient-GPUI/0.16.0")
        .build()
        .map_err(|e| e.to_string())
}

fn selection_catalog_dir(store: &Store) -> PathBuf {
    store.shared().join("selection_catalog")
}

fn selection_cache_dir(store: &Store) -> PathBuf {
    store.shared().join("selection_cache")
}

fn catalog_to_views(catalog: &Catalog) -> Vec<SelectionTargetView> {
    let mut targets = catalog.targets.clone();
    targets.sort_by_key(|t| (t.sort_order.unwrap_or(999), t.minecraft_version.clone()));
    targets
        .into_iter()
        .filter_map(|t| {
            let mut channels = Vec::new();
            if let Some(st) = t.channels.stable {
                channels.push(SelectionChannelView {
                    channel: "stable".into(),
                    release: st.release,
                    tag: st.tag,
                    manifest_sha256: st.manifest_sha256,
                });
            }
            if let Some(bt) = t.channels.beta {
                channels.push(SelectionChannelView {
                    channel: "beta".into(),
                    release: bt.release,
                    tag: bt.tag,
                    manifest_sha256: bt.manifest_sha256,
                });
            }
            if channels.is_empty() {
                return None;
            }
            let supported = SUPPORTED_LOADERS.contains(&t.loader.as_str());
            let display_name = t
                .display_name
                .unwrap_or_else(|| format!("TFLClient {}", t.minecraft_version));
            let summary = t
                .summary
                .unwrap_or_else(|| format!("Cliente optimizado {} ({})", t.minecraft_version, t.loader));
            Some(SelectionTargetView {
                target_id: t.target_id,
                minecraft_version: t.minecraft_version,
                loader: t.loader,
                display_name,
                summary,
                supported,
                channels,
            })
        })
        .collect()
}

pub async fn fetch_catalog(store: &Store, force: bool) -> Result<Vec<SelectionTargetView>, String> {
    let dir = selection_catalog_dir(store);
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let cat_path = dir.join("current.json");
    let sig_path = dir.join("current.json.sig");

    if !force
        && let Ok(meta) = fs::metadata(&cat_path)
        && let Ok(modified) = meta.modified()
        && modified.elapsed().is_ok_and(|d| d < Duration::from_secs(15 * 60))
        && let (Ok(raw), Ok(sig)) = (fs::read(&cat_path), fs::read(&sig_path))
        && verify_ed25519(&raw, &sig).is_ok()
        && let Ok(cat) = serde_json::from_slice::<Catalog>(&raw)
        && cat.pack_id == PACK_ID
    {
        return Ok(catalog_to_views(&cat));
    }

    let client = http_client()?;
    let raw = client
        .get(CATALOG_URL)
        .send()
        .await
        .map_err(|e| format!("No se pudo descargar catálogo: {e}"))?
        .error_for_status()
        .map_err(|e| format!("Catálogo devolvió error: {e}"))?
        .bytes()
        .await
        .map_err(|e| e.to_string())?;
    if raw.len() > MAX_CATALOG_BYTES {
        return Err("Catálogo excede tamaño máximo permitido".into());
    }
    let sig = client
        .get(CATALOG_SIG_URL)
        .send()
        .await
        .map_err(|e| format!("No se pudo descargar firma: {e}"))?
        .error_for_status()
        .map_err(|e| format!("Firma devolvió error: {e}"))?
        .bytes()
        .await
        .map_err(|e| e.to_string())?;
    verify_ed25519(&raw, &sig)?;
    let cat: Catalog = serde_json::from_slice(&raw).map_err(|e| format!("Catálogo inválido: {e}"))?;
    if cat.schema_version != 2
        || cat.pack_id != PACK_ID
        || cat.distribution_repository != DISTRIBUTION_REPOSITORY
    {
        return Err("Identidad del catálogo TFL Selection inválida".into());
    }
    // Monotonic generation protection against rollback attacks
    if let (Ok(old_raw), Ok(old_sig)) = (fs::read(&cat_path), fs::read(&sig_path))
        && verify_ed25519(&old_raw, &old_sig).is_ok()
        && let Ok(old_cat) = serde_json::from_slice::<Catalog>(&old_raw)
        && cat.generation < old_cat.generation
    {
        return Err("Se rechazó un catálogo más antiguo que el verificado localmente".into());
    }
    let _ = fs::write(&cat_path, &raw);
    let _ = fs::write(&sig_path, &sig);
    Ok(catalog_to_views(&cat))
}

async fn fetch_manifest(
    store: &Store,
    tag: &str,
    expected_sha256: &str,
) -> Result<SelectionManifest, String> {
    let cache = selection_cache_dir(store);
    fs::create_dir_all(&cache).map_err(|e| e.to_string())?;
    let m_path = cache.join(format!("manifest-{expected_sha256}.json"));
    let s_path = cache.join(format!("manifest-{expected_sha256}.sig"));
    let (raw, sig) = if m_path.is_file() && s_path.is_file() {
        (
            fs::read(&m_path).map_err(|e| e.to_string())?,
            fs::read(&s_path).map_err(|e| e.to_string())?,
        )
    } else {
        let client = http_client()?;
        let base = format!("https://github.com/{DISTRIBUTION_REPOSITORY}/releases/download/{tag}");
        let raw = client
            .get(format!("{base}/manifest.json"))
            .send()
            .await
            .map_err(|e| format!("Error descargando manifest: {e}"))?
            .error_for_status()
            .map_err(|e| e.to_string())?
            .bytes()
            .await
            .map_err(|e| e.to_string())?
            .to_vec();
        let sig = client
            .get(format!("{base}/manifest.json.sig"))
            .send()
            .await
            .map_err(|e| format!("Error descargando firma del manifest: {e}"))?
            .error_for_status()
            .map_err(|e| e.to_string())?
            .bytes()
            .await
            .map_err(|e| e.to_string())?
            .to_vec();
        if raw.len() > MAX_MANIFEST_BYTES {
            return Err("Manifest excede límite de tamaño".into());
        }
        verify_ed25519(&raw, &sig)?;
        if sha256_hex(&raw) != expected_sha256 {
            return Err("SHA-256 del manifest no coincide con el catálogo firmado".into());
        }
        let _ = fs::write(&m_path, &raw);
        let _ = fs::write(&s_path, &sig);
        (raw, sig)
    };
    verify_ed25519(&raw, &sig)?;
    if sha256_hex(&raw) != expected_sha256 {
        return Err("SHA-256 del manifest cacheado no coincide".into());
    }
    let m: SelectionManifest =
        serde_json::from_slice(&raw).map_err(|e| format!("Manifest inválido: {e}"))?;
    if semver::Version::parse(&m.release).is_err() {
        return Err("Versión semver del manifest inválida".into());
    }
    Ok(m)
}

fn manifest_file_url(m: &SelectionManifest, f: &ManifestFile) -> Result<String, String> {
    if let Some(u) = &f.url
        && u.starts_with("https://")
    {
        return Ok(u.clone());
    }
    let tag = m.effective_tag();
    let asset = f.asset.as_deref().unwrap_or(f.id.as_str());
    Ok(format!(
        "https://github.com/{}/releases/download/{tag}/{asset}",
        m.effective_repo()
    ))
}

async fn download_blob(
    client: &reqwest::Client,
    store: &Store,
    m: &SelectionManifest,
    f: &ManifestFile,
) -> Result<PathBuf, String> {
    let blobs = selection_cache_dir(store).join("blobs");
    fs::create_dir_all(&blobs).map_err(|e| e.to_string())?;
    let dest = blobs.join(&f.sha256);
    if dest.is_file()
        && let Ok((h, len)) = sha256_file(&dest)
        && h == f.sha256
        && len == f.bytes
    {
        return Ok(dest);
    }
    let url = manifest_file_url(m, f)?;
    let bytes = client
        .get(&url)
        .send()
        .await
        .map_err(|e| format!("Error descargando {}: {e}", f.id))?
        .error_for_status()
        .map_err(|e| format!("Error HTTP en {}: {e}", f.id))?
        .bytes()
        .await
        .map_err(|e| e.to_string())?;
    if bytes.len() as u64 != f.bytes {
        return Err(format!("Tamaño inválido para {}", f.id));
    }
    if sha256_hex(&bytes) != f.sha256 {
        return Err(format!("SHA-256 corrupto para {}", f.id));
    }
    fs::write(&dest, &bytes).map_err(|e| e.to_string())?;
    Ok(dest)
}

pub async fn install_target(
    store: &Store,
    instance_name: &str,
    target_id: &str,
    channel: &str,
    on_progress: impl Fn(String, u64, u64) + Send + Sync,
) -> Result<Instance, String> {
    crate::model::validate_name(instance_name)?;
    let targets = fetch_catalog(store, false).await?;
    let target = targets
        .into_iter()
        .find(|t| t.target_id == target_id)
        .ok_or("No se encontró ese cliente en el catálogo de TFL Selection")?;
    if !target.supported {
        return Err("Este cliente requiere un loader aún no soportado".into());
    }
    let ptr = target
        .channels
        .iter()
        .find(|c| c.channel == channel)
        .or_else(|| target.channels.first())
        .ok_or("Canal no disponible para este cliente")?;
    let manifest = fetch_manifest(store, &ptr.tag, &ptr.manifest_sha256).await?;
    let inst_dir = store.path(instance_name)?;
    fs::create_dir_all(&inst_dir).map_err(|e| e.to_string())?;

    let files: Vec<&ManifestFile> = manifest.files.iter().filter(|f| file_applies(f)).collect();
    let total = files.len() as u64;
    let client = http_client()?;
    let mut managed = Vec::new();
    let mut seeded = Vec::new();
    for (idx, f) in files.iter().enumerate() {
        if !safe_rel_path(&f.path) {
            return Err(format!("Ruta insegura en manifest: {}", f.path));
        }
        on_progress(
            format!("Descargando {} ({}/{total})", f.id, idx + 1),
            idx as u64,
            total,
        );
        let blob = download_blob(&client, store, &manifest, f).await?;
        let target_path = inst_dir.join(&f.path);
        if let Some(parent) = target_path.parent() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        if is_managed_mode(&f.mode) {
            fs::copy(&blob, &target_path).map_err(|e| e.to_string())?;
            managed.push(f.path.clone());
        } else {
            if !target_path.exists() {
                fs::copy(&blob, &target_path).map_err(|e| e.to_string())?;
            }
            seeded.push(f.path.clone());
        }
    }

    let now_str = crate::model::now().to_string();
    let lock = SelectionLockfile {
        schema_version: 1,
        pack_id: PACK_ID.into(),
        target_id: target.target_id.clone(),
        channel: ptr.channel.clone(),
        release: manifest.release.clone(),
        manifest_sha256: ptr.manifest_sha256.clone(),
        installed_at: now_str.clone(),
        managed_files: managed,
        seeded_files: seeded,
    };
    fs::write(
        inst_dir.join(LOCKFILE_NAME),
        serde_json::to_vec_pretty(&lock).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;

    let (loader_kind, loader_ver) = {
        let (k, v) = manifest.effective_loader();
        (k.to_owned(), v.to_owned())
    };
    let loader = match loader_kind.as_str() {
        "ornithe-gen2" => Loader::OrnitheGen2,
        _ => Loader::Fabric,
    };
    let launch_version_id = match loader {
        Loader::OrnitheGen2 => format!(
            "fabric-loader-{}-{}-ornithe-gen2",
            loader_ver, manifest.minecraft.version
        ),
        _ => format!("fabric-loader-{}-{}", loader_ver, manifest.minecraft.version),
    };
    let mut extra = serde_json::Map::new();
    extra.insert(
        "selection".into(),
        serde_json::json!({
            "target_id": target.target_id,
            "channel": ptr.channel,
            "release": manifest.release,
            "manifest_sha256": ptr.manifest_sha256,
            "installed_at": now_str,
            "shader_support": manifest.shader_support,
        }),
    );
    let instance = Instance {
        uuid: uuid::Uuid::new_v4().to_string(),
        name: instance_name.to_owned(),
        mc_version: manifest.minecraft.version,
        loader,
        loader_version: Some(loader_ver),
        launch_version_id,
        last_played: 0,
        last_activity: crate::model::now(),
        play_time_secs: 0,
        min_memory: None,
        max_memory: None,
        extra,
    };
    store.save_instance(&instance)?;
    on_progress(format!("TFL Selection instalado: {instance_name}"), total, total);
    Ok(instance)
}

pub fn read_lockfile(dir: &Path) -> Result<SelectionLockfile, String> {
    let bytes = fs::read(dir.join(LOCKFILE_NAME)).map_err(|e| e.to_string())?;
    serde_json::from_slice(&bytes).map_err(|e| e.to_string())
}

pub async fn verify_integrity(store: &Store, dir: &Path) -> Result<IntegrityReport, String> {
    let lock = read_lockfile(dir)?;
    let tag = format!("selection-{}-v{}", lock.target_id, lock.release);
    let manifest = fetch_manifest(store, &tag, &lock.manifest_sha256).await?;
    let mut missing = Vec::new();
    let mut corrupted = Vec::new();
    for f in manifest.files.iter().filter(|f| file_applies(f) && is_managed_mode(&f.mode)) {
        if !safe_rel_path(&f.path) {
            continue;
        }
        let p = dir.join(&f.path);
        match sha256_file(&p) {
            Ok((h, len)) if h == f.sha256 && len == f.bytes => {}
            Ok(_) => corrupted.push(f.path.clone()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => missing.push(f.path.clone()),
            Err(e) => return Err(e.to_string()),
        }
    }
    let mut foreign_mods = Vec::new();
    let qdir = dir.join("quarantine");
    if let Ok(rd) = fs::read_dir(&qdir) {
        for entry in rd.flatten() {
            foreign_mods.push(entry.file_name().to_string_lossy().into_owned());
        }
    }
    Ok(IntegrityReport {
        is_valid: missing.is_empty() && corrupted.is_empty(),
        missing,
        corrupted,
        foreign_mods,
    })
}

pub async fn repair_selection(store: &Store, instance_name: &str) -> Result<(), String> {
    let dir = store.path(instance_name)?;
    let lock = read_lockfile(&dir)?;
    let _ = install_target(store, instance_name, &lock.target_id, &lock.channel, |_, _, _| {}).await?;
    Ok(())
}

pub async fn check_update(
    store: &Store,
    instance_name: &str,
) -> Result<Option<SelectionUpdateInfo>, String> {
    let dir = store.path(instance_name)?;
    let lock = read_lockfile(&dir)?;
    let targets = fetch_catalog(store, true).await?;
    let Some(t) = targets.into_iter().find(|x| x.target_id == lock.target_id) else {
        return Ok(None);
    };
    let Some(ptr) = t.channels.iter().find(|c| c.channel == lock.channel) else {
        return Ok(None);
    };
    if ptr.release != lock.release || ptr.manifest_sha256 != lock.manifest_sha256 {
        Ok(Some(SelectionUpdateInfo {
            current_release: lock.release,
            latest_release: ptr.release.clone(),
            channel: lock.channel,
            target_id: lock.target_id,
        }))
    } else {
        Ok(None)
    }
}

/// Quarantine foreign mods, verify integrity, and return the Java major required by the signed manifest.
pub async fn prepare_for_launch(store: &Store, dir: &Path) -> Result<u8, String> {
    let lock = read_lockfile(dir)?;
    let tag = format!("selection-{}-v{}", lock.target_id, lock.release);
    let manifest = fetch_manifest(store, &tag, &lock.manifest_sha256).await?;
    let allowed: HashSet<String> = manifest
        .files
        .iter()
        .filter(|f| file_applies(f) && is_managed_mode(&f.mode))
        .filter_map(|f| Path::new(&f.path).file_name()?.to_str().map(|s| s.to_ascii_lowercase()))
        .collect();
    let mods_dir = dir.join("mods");
    if mods_dir.is_dir() {
        let qdir = dir.join("quarantine");
        for entry in fs::read_dir(&mods_dir).map_err(|e| e.to_string())?.flatten() {
            let p = entry.path();
            if p.is_file()
                && let Some(ext) = p.extension().and_then(|e| e.to_str())
                && (ext.eq_ignore_ascii_case("jar") || ext.eq_ignore_ascii_case("disabled"))
            {
                let fname = entry.file_name().to_string_lossy().into_owned();
                if !allowed.contains(&fname.to_ascii_lowercase()) {
                    fs::create_dir_all(&qdir).map_err(|e| e.to_string())?;
                    let _ = fs::rename(&p, qdir.join(format!("{}-{fname}", uuid::Uuid::new_v4())));
                }
            }
        }
    }
    let report = verify_integrity(store, dir).await?;
    if !report.is_valid {
        return Err("El cliente necesita reparación en TFL Selection antes de iniciar.".into());
    }
    u8::try_from(manifest.minecraft.java_major)
        .map_err(|_| "Versión de Java no soportada por este cliente".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    const CATALOG: &[u8] = include_bytes!("../../src-tauri/src/services/selection/testdata/catalog.json");
    const CATALOG_SIG: &[u8] = include_bytes!("../../src-tauri/src/services/selection/testdata/catalog.json.sig");
    const MANIFEST: &[u8] = include_bytes!("../../src-tauri/src/services/selection/testdata/manifest-1.8.9.json");
    const MANIFEST_SIG: &[u8] = include_bytes!("../../src-tauri/src/services/selection/testdata/manifest-1.8.9.json.sig");

    #[test]
    fn real_signed_catalog_and_manifest_verify_with_ed25519_dalek() {
        verify_ed25519(CATALOG, CATALOG_SIG).expect("catalog sig");
        verify_ed25519(MANIFEST, MANIFEST_SIG).expect("manifest sig");
        let cat: Catalog = serde_json::from_slice(CATALOG).expect("parse catalog");
        assert_eq!(cat.pack_id, PACK_ID);
        assert!(!catalog_to_views(&cat).is_empty());
        let man: SelectionManifest = serde_json::from_slice(MANIFEST).expect("parse manifest");
        assert_eq!(man.minecraft.version, "1.8.9");
    }

    #[test]
    fn rejects_tampered_bytes_and_bad_paths() {
        let mut tampered = CATALOG.to_vec();
        tampered[0] ^= 0x01;
        assert!(verify_ed25519(&tampered, CATALOG_SIG).is_err());
        assert!(!safe_rel_path("../evil.jar"));
        assert!(!safe_rel_path("/etc/passwd"));
        assert!(safe_rel_path("mods/example.jar"));
    }
}
