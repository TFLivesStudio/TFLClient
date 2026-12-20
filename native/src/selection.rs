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
#[serde(deny_unknown_fields)]
pub struct ReleaseDownload {
    kind: String,
    repository: String,
    tag: String,
    asset: String,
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
    pub download: Option<ReleaseDownload>,
    #[serde(default, alias = "assetName")]
    pub asset: Option<String>,
    #[serde(default)]
    pub platforms: Option<Vec<String>>,
    #[serde(default, alias = "architectures")]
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
    path.len() <= 300
        && (path.starts_with("mods/") || path.starts_with("config/"))
        && path.split('/').all(|s| {
            !s.starts_with('.')
                && !s.is_empty()
                && !s.ends_with('.')
                && s.trim() == s
                && s.chars().all(|c| c.is_ascii_alphanumeric() || ".-_+()@ ".contains(c))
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
        // Large jars can take minutes on slow links. Bound connection and idle
        // time independently, as in the RC8 Selection transport.
        .connect_timeout(Duration::from_secs(15))
        .read_timeout(Duration::from_secs(30))
        .redirect(reqwest::redirect::Policy::custom(|attempt| {
            let url = attempt.url();
            if attempt.previous().len() < 5
                && url.scheme() == "https"
                && url.port().is_none()
                && url.username().is_empty()
                && url.password().is_none()
                && matches!(url.host_str(), Some("raw.githubusercontent.com" | "github.com"
                    | "objects.githubusercontent.com" | "release-assets.githubusercontent.com"
                    | "github-releases.githubusercontent.com"))
            {
                attempt.follow()
            } else {
                attempt.error("Redirección de TFL Selection no permitida")
            }
        }))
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
        && cat.schema_version == 2
        && cat.distribution_repository == DISTRIBUTION_REPOSITORY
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
    if !valid_digest(expected_sha256) || !valid_release_segment(tag, 240) {
        return Err("Identificador de publicación de TFL Selection inválido".into());
    }
    let cache = selection_cache_dir(store);
    fs::create_dir_all(&cache).map_err(|e| e.to_string())?;
    let m_path = cache.join(format!("manifest-{expected_sha256}.json"));
    let s_path = cache.join(format!("manifest-{expected_sha256}.sig"));
    let (raw, sig) = if let (Ok(bytes), Ok(signature)) = (fs::read(&m_path), fs::read(&s_path))
        && bytes.len() <= MAX_MANIFEST_BYTES
        && sha256_hex(&bytes) == expected_sha256
        && verify_ed25519(&bytes, &signature).is_ok()
    {
        (bytes, signature)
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
    validate_manifest(&m, tag)?;
    Ok(m)
}

fn valid_digest(hash: &str) -> bool {
    hash.len() == 64 && hash.bytes().all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase())
}

fn valid_release_segment(s: &str, max_len: usize) -> bool {
    s.len() <= max_len
        && s.as_bytes().first().is_some_and(u8::is_ascii_alphanumeric)
        && s.bytes().all(|c| c.is_ascii_alphanumeric() || b".-_+".contains(&c))
}

fn validate_manifest(m: &SelectionManifest, tag: &str) -> Result<(), String> {
    if m.schema_version != 2 || m.pack_id != PACK_ID
        || m.effective_repo() != DISTRIBUTION_REPOSITORY
        || m.effective_tag() != tag
        || tag != format!("selection-{}-v{}", m.target_id, m.release)
        || semver::Version::parse(&m.release).is_err()
        || !SUPPORTED_LOADERS.contains(&m.effective_loader().0)
        || m.files.is_empty() || m.files.len() > 5000
    {
        return Err("El manifiesto no coincide con la publicación de TFL Selection".into());
    }
    crate::model::validate_version(&m.minecraft.version)?;
    crate::model::validate_version(m.effective_loader().1)?;
    let mut paths = HashSet::new();
    let mut total = 0_u64;
    for f in &m.files {
        total = total.saturating_add(f.bytes);
        if !safe_rel_path(&f.path)
            || !paths.insert(f.path.to_ascii_lowercase())
            || !(1..=2_147_483_647).contains(&f.bytes)
            || total > 4 * 1024 * 1024 * 1024
            || !matches!(f.mode.as_str(), "managed" | "seed-if-absent")
            || (f.path.starts_with("mods/") && (!is_managed_mode(&f.mode)
                || f.path.split('/').count() != 2 || !f.path.to_ascii_lowercase().ends_with(".jar")))
        {
            return Err(format!("Archivo de TFL Selection inválido: {}", f.id));
        }
        manifest_file_url(m, f)?;
    }
    Ok(())
}

fn manifest_file_url(m: &SelectionManifest, f: &ManifestFile) -> Result<String, String> {
    let asset = format!("sha256-{}.bin", f.sha256);
    if !valid_digest(&f.sha256) || f.asset.as_deref() != Some(asset.as_str()) {
        return Err(format!("Identidad de archivo inválida: {}", f.id));
    }
    // Upstream-direct entries are not redistributed by TFLClientSelection.
    // Their assetName still identifies the content but is not a download URL.
    if let Some(d) = &f.download {
        let mut parts = d.repository.split('/');
        let valid_repo = matches!((parts.next(), parts.next(), parts.next()), (Some(owner), Some(repo), None)
            if [owner, repo].iter().all(|s| !s.is_empty() && *s != "." && *s != ".."
                && s.bytes().all(|c| c.is_ascii_alphanumeric() || b"._-".contains(&c))));
        if d.kind != "github-release" || !valid_repo
            || !valid_release_segment(&d.tag, 120) || !valid_release_segment(&d.asset, 200)
        {
            return Err(format!("Origen de descarga inválido: {}", f.id));
        }
        return Ok(format!("https://github.com/{}/releases/download/{}/{}", d.repository, d.tag, d.asset));
    }
    let tag = m.effective_tag();
    if m.effective_repo() != DISTRIBUTION_REPOSITORY || !valid_release_segment(&tag, 240) {
        return Err("Publicación de TFL Selection no permitida".into());
    }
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
    use tokio::io::AsyncWriteExt;

    let url = manifest_file_url(m, f)?;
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
    let mut response = client
        .get(&url)
        .send()
        .await
        .map_err(|e| format!("Error descargando {}: {}", f.id, e.without_url()))?
        .error_for_status()
        .map_err(|e| format!("Error HTTP en {}: {}", f.id, e.without_url()))?;
    if response.content_length().is_some_and(|n| n != f.bytes) {
        return Err(format!("Tamaño inválido para {}", f.id));
    }
    let tmp = blobs.join(format!("{}.part", uuid::Uuid::new_v4()));
    let result = async {
        let mut out = tokio::fs::OpenOptions::new().create_new(true).write(true)
            .open(&tmp).await.map_err(|e| e.to_string())?;
        let mut hash = Sha256::new();
        let mut size = 0_u64;
        while let Some(chunk) = response.chunk().await
            .map_err(|e| format!("Error descargando {}: {}", f.id, e.without_url()))?
        {
            size = size.saturating_add(chunk.len() as u64);
            if size > f.bytes {
                return Err(format!("Descarga demasiado grande para {}", f.id));
            }
            hash.update(&chunk);
            out.write_all(&chunk).await.map_err(|e| e.to_string())?;
        }
        if size != f.bytes || format!("{:x}", hash.finalize()) != f.sha256 {
            return Err(format!("No se pudo verificar la descarga de {}", f.id));
        }
        out.flush().await.map_err(|e| e.to_string())?;
        drop(out);
        tokio::fs::rename(&tmp, &dest).await.map_err(|e| e.to_string())
    }.await;
    if let Err(e) = result {
        let _ = tokio::fs::remove_file(tmp).await;
        return Err(e);
    }
    Ok(dest)
}

/// Only retry a previous partial download or repair the same Selection target.
/// Never replace a different instance sharing the requested folder name.
fn existing_selection(store: &Store, name: &str, target_id: &str, channel: &str) -> Result<Option<Instance>, String> {
    let dir = store.path(name)?;
    if !dir.join("instance.tfl.json").try_exists().map_err(|e| e.to_string())? {
        return Ok(None);
    }
    let old = store.get(name)?;
    if let Some(selection) = old.extra.get("selection")
        && selection["target_id"].as_str() == Some(target_id)
        && selection["channel"].as_str() == Some(channel)
    {
        Ok(Some(old))
    } else {
        Err("Ya existe otra instancia con este nombre".into())
    }
}

fn install_file(dir: &Path, f: &ManifestFile, blob: &Path) -> Result<(), String> {
    let mut parent = dir.to_owned();
    crate::model::require_plain_dir(&parent)?;
    let mut parts = f.path.split('/').peekable();
    while let Some(segment) = parts.next() {
        if parts.peek().is_none() { break; }
        parent.push(segment);
        match fs::create_dir(&parent) {
            Ok(()) => (),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => (),
            Err(e) => return Err(e.to_string()),
        }
        crate::model::require_plain_dir(&parent)?;
    }
    let dest = dir.join(&f.path);
    if !is_managed_mode(&f.mode) && dest.try_exists().map_err(|e| e.to_string())? {
        return Ok(());
    }
    let tmp = parent.join(format!("{}.part", uuid::Uuid::new_v4()));
    let result = fs::copy(blob, &tmp).and_then(|_| fs::rename(&tmp, &dest));
    if let Err(e) = result {
        let _ = fs::remove_file(tmp);
        return Err(format!("No se pudo instalar {}: {e}", f.id));
    }
    Ok(())
}

pub async fn install_target(
    store: &Store,
    instance_name: &str,
    target_id: &str,
    channel: &str,
    on_progress: impl Fn(String, u64, u64) + Send + Sync,
) -> Result<Instance, String> {
    crate::model::validate_name(instance_name)?;
    existing_selection(store, instance_name, target_id, channel)?;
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
        .ok_or("Canal no disponible para este cliente")?;
    let manifest = fetch_manifest(store, &ptr.tag, &ptr.manifest_sha256).await?;
    if manifest.target_id != target_id || manifest.release != ptr.release
        || manifest.minecraft.version != target.minecraft_version
        || manifest.effective_loader().0 != target.loader
    {
        return Err("El manifiesto no coincide con el cliente seleccionado".into());
    }

    let files: Vec<&ManifestFile> = manifest.files.iter().filter(|f| file_applies(f)).collect();
    let total = files.len() as u64;
    let client = http_client()?;
    let mut managed = Vec::new();
    let mut seeded = Vec::new();
    let mut blobs = Vec::with_capacity(files.len());
    for (idx, f) in files.iter().enumerate() {
        on_progress(
            format!("Descargando {} ({}/{total})", f.id, idx + 1),
            idx as u64,
            total,
        );
        blobs.push(download_blob(&client, store, &manifest, f).await?);
    }

    // A network failure must leave the instance untouched. Verified blobs
    // already in the cache will be reused on the next attempt.
    let old = existing_selection(store, instance_name, target_id, channel)?;
    let inst_dir = store.path(instance_name)?;
    fs::create_dir_all(&inst_dir).map_err(|e| e.to_string())?;
    for (f, blob) in files.iter().zip(&blobs) {
        install_file(&inst_dir, f, blob)?;
        if is_managed_mode(&f.mode) {
            managed.push(f.path.clone());
        } else {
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
    crate::model::atomic_json(&inst_dir.join(LOCKFILE_NAME), &lock)?;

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
    let mut extra = old.as_ref().map(|i| i.extra.clone()).unwrap_or_default();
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
        uuid: old.as_ref().map(|i| i.uuid.clone()).unwrap_or_else(|| uuid::Uuid::new_v4().to_string()),
        name: instance_name.to_owned(),
        mc_version: manifest.minecraft.version,
        loader,
        loader_version: Some(loader_ver),
        launch_version_id,
        last_played: old.as_ref().map_or(0, |i| i.last_played),
        last_activity: crate::model::now(),
        play_time_secs: old.as_ref().map_or(0, |i| i.play_time_secs),
        min_memory: old.as_ref().and_then(|i| i.min_memory),
        max_memory: old.as_ref().and_then(|i| i.max_memory),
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
        let beta = cat.targets[0].channels.beta.as_ref().unwrap();
        assert_eq!(sha256_hex(MANIFEST), beta.manifest_sha256);
        validate_manifest(&man, &beta.tag).unwrap();
    }

    #[test]
    fn published_release_uses_both_upstream_and_selection_assets() {
        let m: SelectionManifest = serde_json::from_slice(MANIFEST).unwrap();
        let url = |id: &str| {
            let file = m.files.iter().find(|f| f.id == id).unwrap();
            manifest_file_url(&m, file).unwrap()
        };
        assert_eq!(url("argentum"), "https://github.com/QuicksilverMC/Argentum/releases/download/v1.0.2/argentum-1.0.2.jar");
        assert_eq!(url("osl"), "https://github.com/OrnitheMC/ornithe-standard-libraries/releases/download/v0.22.2/ornithe-standard-libraries-0.22.2.jar");
        assert_eq!(url("sarcio"), "https://github.com/QuicksilverMC/Sarcio/releases/download/v1.1.1/Sarcio-1.1.1.jar");
        assert_eq!(m.files.iter().filter(|f| f.download.is_some()).count(), 5);
        let amplio = m.files.iter().find(|f| f.id == "amplio").unwrap();
        assert_eq!(url("amplio"), format!("https://github.com/{DISTRIBUTION_REPOSITORY}/releases/download/{}/sha256-{}.bin", m.effective_tag(), amplio.sha256));
    }

    #[test]
    fn reject_malformed_origins_paths_and_digest_before_network_io() {
        let m: SelectionManifest = serde_json::from_slice(MANIFEST).unwrap();
        let mut f = m.files.iter().find(|f| f.download.is_some()).unwrap().clone();
        for bad in ["../owner", "owner/../repo", "owner/repo?url=", "owner%2Frepo/name"] {
            f.download.as_mut().unwrap().repository = bad.into();
            assert!(manifest_file_url(&m, &f).is_err());
        }
        f.download = None;
        f.sha256 = "../../path".into();
        assert!(manifest_file_url(&m, &f).is_err());
        assert!(!safe_rel_path("config/../instance.tfl.json"));
        assert!(!safe_rel_path("mods/f.jar:stream"));
        assert!(!safe_rel_path("mods/dir\\bad.jar"));
        assert!(validate_manifest(&m, "other-release").is_err());
    }

    #[test]
    fn repair_preserves_seeded_config_and_replaces_managed_mods() {
        let m: SelectionManifest = serde_json::from_slice(MANIFEST).unwrap();
        let tmp = tempfile::tempdir().unwrap();
        let blob = tmp.path().join("blob");
        let config = m.files.iter().find(|f| f.mode == "seed-if-absent").unwrap();
        let managed = m.files.iter().find(|f| f.mode == "managed").unwrap();
        for bytes in [b"initial", b"updated"] {
            fs::write(&blob, bytes).unwrap();
            install_file(tmp.path(), config, &blob).unwrap();
            install_file(tmp.path(), managed, &blob).unwrap();
        }
        assert_eq!(fs::read(tmp.path().join(&config.path)).unwrap(), b"initial");
        assert_eq!(fs::read(tmp.path().join(&managed.path)).unwrap(), b"updated");
    }

    #[test]
    fn unrelated_instance_cannot_be_replaced_by_selection() {
        let tmp = tempfile::tempdir().unwrap();
        let store = Store::new(tmp.path().to_path_buf()).unwrap();
        let old = store.create("Local".into(), "1.8.9".into(), Loader::Vanilla, None, "1.8.9".into()).unwrap();
        assert!(existing_selection(&store, "Local", "mc-1.8.9-ornithe", "beta").is_err());
        assert_eq!(store.get("Local").unwrap().uuid, old.uuid);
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
