//! Native Modrinth API v2 explorer & safe `.mrpack` importer.
//! Enforces HTTPS Modrinth CDN URLs, SHA-512 verification, and zip path-traversal guards.
pub mod browser;

use crate::content::Kind;
use crate::model::{self, Loader, Store, require_plain_dir};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha512};
use std::{
    fs, io,
    path::{Component, Path, PathBuf},
    time::Duration,
};
use uuid::Uuid;

const MODRINTH_API: &str = "https://api.modrinth.com/v2";
const USER_AGENT: &str = "TFLivesStudio/TFLClient-GPUI/0.16.0 (https://github.com/TFLivesStudio/TFLClient)";

#[derive(Clone, Debug, Deserialize)]
pub struct SearchHit {
    pub project_id: String,
    pub slug: String,
    pub title: String,
    pub description: String,
    #[serde(default)]
    pub author: String,
    #[serde(default)]
    pub downloads: u64,
    #[serde(default)]
    pub icon_url: Option<String>,
}

#[derive(Deserialize)]
struct SearchResponse {
    hits: Vec<SearchHit>,
}

#[derive(Deserialize)]
struct ProjectVersion {
    files: Vec<VersionFile>,
}

#[derive(Deserialize)]
struct VersionFile {
    url: String,
    filename: String,
    #[serde(default)]
    primary: bool,
    hashes: VersionHashes,
}

#[derive(Deserialize)]
struct VersionHashes {
    #[serde(default)]
    sha512: Option<String>,
}

#[derive(Deserialize)]
struct MrpackIndex {
    name: String,
    #[serde(default)]
    dependencies: std::collections::BTreeMap<String, String>,
    #[serde(default)]
    files: Vec<MrpackFile>,
}

#[derive(Deserialize)]
struct MrpackFile {
    path: String,
    #[serde(default)]
    hashes: MrpackHashes,
    #[serde(default)]
    downloads: Vec<String>,
    #[serde(default)]
    file_size: u64,
}

#[derive(Deserialize, Default)]
struct MrpackHashes {
    #[serde(default)]
    sha512: Option<String>,
}

pub(crate) fn client() -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .connect_timeout(Duration::from_secs(12))
        .read_timeout(Duration::from_secs(30))
        .user_agent(USER_AGENT)
        .build()
        .map_err(|e| e.to_string())
}

fn hex_lower(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0xf) as usize] as char);
    }
    out
}

fn allowed_modrinth_url(raw: &str) -> Result<url::Url, String> {
    let parsed = url::Url::parse(raw).map_err(|_| "URL de descarga inválida".to_string())?;
    let host = parsed.host_str().unwrap_or_default();
    if parsed.scheme() != "https" || !matches!(host, "cdn.modrinth.com" | "cdn-raw.modrinth.com") {
        return Err(format!("Origen no permitido para descarga: {host}"));
    }
    Ok(parsed)
}

fn safe_relative(raw: &str) -> Result<PathBuf, String> {
    let p = Path::new(raw);
    if p.is_absolute() {
        return Err(format!("Ruta absoluta no permitida: {raw}"));
    }
    let mut out = PathBuf::new();
    for comp in p.components() {
        match comp {
            Component::Normal(seg) => {
                let s = seg.to_str().ok_or("Nombre de archivo inválido")?;
                if s.is_empty() || s.contains(':') || s.chars().any(|c| c.is_control()) {
                    return Err(format!("Componente inseguro: {s}"));
                }
                out.push(seg);
            }
            Component::CurDir => {}
            _ => return Err(format!("Ruta fuera de la instancia: {raw}")),
        }
    }
    if out.as_os_str().is_empty() {
        return Err("Ruta vacía".into());
    }
    Ok(out)
}

fn safe_filename(name: &str) -> Result<(), String> {
    if name.is_empty()
        || name.len() > 200
        || name == "."
        || name == ".."
        || name.chars().any(|c| c.is_control() || "/\\:*?\"<>|".contains(c))
    {
        return Err("Nombre de archivo de Modrinth inválido".into());
    }
    Ok(())
}

fn search_facets(mc_version: &str, loader: Loader, kind: Kind) -> Vec<Vec<String>> {
    let project_type = match kind {
        Kind::Mods => "mod",
        Kind::Resources => "resourcepack",
        Kind::Shaders => "shader",
    };
    let mut facets: Vec<Vec<String>> = vec![vec![format!("project_type:{project_type}")]];
    if !mc_version.is_empty() {
        facets.push(vec![format!("versions:{mc_version}")]);
    }
    if kind == Kind::Mods
        && let Some(id) = loader.modrinth_id()
    {
        facets.push(vec![format!("categories:{id}")]);
    }
    facets
}

pub async fn search(
    query: &str,
    mc_version: &str,
    loader: Loader,
    kind: Kind,
) -> Result<Vec<SearchHit>, String> {
    let facets = search_facets(mc_version, loader, kind);
    let facets_json = serde_json::to_string(&facets).map_err(|e| e.to_string())?;
    let mut endpoint = url::Url::parse(&format!("{MODRINTH_API}/search")).map_err(|e| e.to_string())?;
    endpoint
        .query_pairs_mut()
        .append_pair("query", query.trim())
        .append_pair("limit", "20")
        .append_pair("facets", &facets_json);
    let resp = client()?
        .get(endpoint)
        .send()
        .await
        .map_err(|e| format!("Error conectando con Modrinth: {e}"))?
        .error_for_status()
        .map_err(|e| format!("Modrinth respondió error: {e}"))?;
    let parsed: SearchResponse = resp.json().await.map_err(|e| e.to_string())?;
    Ok(parsed.hits)
}

async fn download_verified(
    http: &reqwest::Client,
    url: &str,
    expected_sha512: Option<&str>,
    dest: &Path,
) -> Result<(), String> {
    use tokio::io::AsyncWriteExt;
    let expected = expected_sha512
        .filter(|hash| hash.len() == 128 && hash.bytes().all(|b| b.is_ascii_hexdigit()))
        .ok_or("Falta el SHA-512 del archivo")?;
    let mut response = http.get(allowed_modrinth_url(url)?)
        .send().await.map_err(|e| e.to_string())?
        .error_for_status().map_err(|e| e.to_string())?;
    if !response.status().is_success() {
        return Err("Redirección no permitida en la descarga".into());
    }
    let parent = dest.parent().ok_or("Ruta de descarga inválida")?;
    fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    require_plain_dir(parent)?;
    let tmp = parent.join(format!(".{}.partial", Uuid::new_v4()));
    let mut output = tokio::fs::File::create_new(&tmp).await.map_err(|e| e.to_string())?;
    let result: Result<(), String> = async {
        let mut total = 0u64;
        let mut hash = Sha512::new();
        while let Some(chunk) = response.chunk().await.map_err(|e| e.to_string())? {
            total += chunk.len() as u64;
            if total > 256 * 1024 * 1024 {
                return Err("El archivo supera el límite de 256 MB".into());
            }
            hash.update(&chunk);
            output.write_all(&chunk).await.map_err(|e| e.to_string())?;
        }
        if total == 0 || !hex_lower(&hash.finalize()).eq_ignore_ascii_case(expected) {
            return Err("La verificación SHA-512 falló, archivo descartado".into());
        }
        output.flush().await.map_err(|e| e.to_string())?;
        output.sync_all().await.map_err(|e| e.to_string())?;
        drop(output);
        // Publish without replacing a file another download may have just installed.
        tokio::fs::hard_link(&tmp, dest).await.map_err(|e| e.to_string())
    }.await;
    let _ = tokio::fs::remove_file(tmp).await;
    result
}

pub async fn install_project(
    store: &Store,
    instance_name: &str,
    kind: Kind,
    project_id: &str,
) -> Result<String, String> {
    if !project_id
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
        || project_id.is_empty()
    {
        return Err("ID de proyecto inválido".into());
    }
    let inst = store.get(instance_name)?;
    let target_dir = crate::content::writable_folder(store, instance_name, kind)?;
    let mut endpoint =
        url::Url::parse(&format!("{MODRINTH_API}/project/{project_id}/version"))
            .map_err(|e| e.to_string())?;
    {
        let mut q = endpoint.query_pairs_mut();
        q.append_pair("game_versions", &serde_json::to_string(&vec![&inst.mc_version]).unwrap());
        if kind == Kind::Mods
            && let Some(loader_id) = inst.loader.modrinth_id()
        {
            q.append_pair("loaders", &serde_json::to_string(&vec![loader_id]).unwrap());
        }
    }
    let http = client()?;
    let versions: Vec<ProjectVersion> = http
        .get(endpoint)
        .send()
        .await
        .map_err(|e| e.to_string())?
        .error_for_status()
        .map_err(|e| e.to_string())?
        .json()
        .await
        .map_err(|e| e.to_string())?;
    let version = versions
        .first()
        .ok_or("No hay una versión compatible con esta instancia")?;
    let file = version
        .files
        .iter()
        .find(|f| f.primary)
        .or_else(|| version.files.first())
        .ok_or("La versión no tiene archivos")?;
    safe_filename(&file.filename)?;
    crate::content::valid_name(&file.filename, kind)?;
    if file.filename.to_ascii_lowercase().ends_with(".disabled") {
        return Err("Extensión de descarga no permitida".into());
    }
    let dest = target_dir.join(&file.filename);
    if dest.exists() || target_dir.join(format!("{}.disabled", file.filename)).exists() {
        return Err(format!("{} ya está instalado", file.filename));
    }
    download_verified(&http, &file.url, file.hashes.sha512.as_deref(), &dest).await?;
    Ok(file.filename.clone())
}

#[allow(dead_code)]
#[derive(Clone, Debug, Serialize)]
pub struct ImportSummary {
    pub instance_name: String,
    pub files_downloaded: usize,
}

/// Imports a Modrinth `.mrpack` safely into the isolated preview profile.
pub async fn import_mrpack(
    store: &Store,
    mrpack_path: &Path,
    on_progress: impl Fn(String, u64, u64),
) -> Result<model::Instance, String> {
    let meta = fs::symlink_metadata(mrpack_path).map_err(|e| e.to_string())?;
    if !meta.is_file() || meta.file_type().is_symlink() || meta.len() > 1024 * 1024 * 1024 {
        return Err("Archivo .mrpack inválido o demasiado grande".into());
    }
    let file = fs::File::open(mrpack_path).map_err(|e| e.to_string())?;
    let mut zip = zip::ZipArchive::new(file).map_err(|_| "El archivo no es un ZIP/.mrpack válido")?;
    let index: MrpackIndex = {
        let mut entry = zip
            .by_name("modrinth.index.json")
            .map_err(|_| "Falta modrinth.index.json en el paquete")?;
        let mut buf = String::new();
        io::Read::read_to_string(&mut entry, &mut buf).map_err(|e| e.to_string())?;
        serde_json::from_str(&buf).map_err(|e| format!("Índice .mrpack inválido: {e}"))?
    };
    let mc_version = index
        .dependencies
        .get("minecraft")
        .cloned()
        .ok_or("El modpack no especifica versión de Minecraft")?;
    model::validate_version(&mc_version)?;
    let (loader, loader_version) = if let Some(v) = index.dependencies.get("fabric-loader") {
        (Loader::Fabric, Some(v.clone()))
    } else if let Some(v) = index.dependencies.get("quilt-loader") {
        (Loader::Quilt, Some(v.clone()))
    } else if let Some(v) = index.dependencies.get("neoforge") {
        (Loader::NeoForge, Some(v.clone()))
    } else if let Some(v) = index.dependencies.get("forge") {
        (Loader::Forge, Some(v.clone()))
    } else {
        (Loader::Vanilla, None)
    };
    if let Some(v) = &loader_version {
        model::validate_version(v)?;
    }
    let sanitized: String = index
        .name
        .chars()
        .filter(|c| !c.is_control() && !"/\\:*?\"<>|".contains(*c))
        .take(64)
        .collect::<String>()
        .trim()
        .trim_end_matches('.')
        .to_owned();
    let mut inst_name = if sanitized.is_empty() || model::validate_name(&sanitized).is_err() {
        format!("Modpack-{}", &Uuid::new_v4().to_string()[..6])
    } else {
        sanitized
    };
    let base_name = inst_name.clone();
    let mut suffix = 2usize;
    while store.instances().join(&inst_name).exists() {
        inst_name = format!("{base_name} ({suffix})");
        suffix += 1;
        if suffix > 50 {
            return Err("No se encontró un nombre libre para importar".into());
        }
    }
    let launch_id = match loader {
        Loader::Vanilla => mc_version.clone(),
        Loader::Fabric => format!("fabric-loader-{}-{mc_version}", loader_version.as_deref().unwrap_or_default()),
        Loader::Quilt => format!("quilt-loader-{}-{mc_version}", loader_version.as_deref().unwrap_or_default()),
        Loader::Forge => format!("{mc_version}-forge-{}", loader_version.as_deref().unwrap_or_default()),
        Loader::NeoForge => format!("{mc_version}-neoforge-{}", loader_version.as_deref().unwrap_or_default()),
        Loader::OrnitheGen2 => return Err("Loader no soportado".into()),
    };
    let inst = store.create(inst_name.clone(), mc_version, loader, loader_version, launch_id)?;
    let inst_dir = store.path(&inst_name)?;
    require_plain_dir(&inst_dir)?;

    // Download declared files with strict host + SHA-512 validation.
    let http = client()?;
    let total = index.files.len() as u64;
    for (idx, f) in index.files.iter().enumerate() {
        if f.file_size > 256 * 1024 * 1024 {
            continue;
        }
        let rel = safe_relative(&f.path)?;
        let Some(dl_url) = f.downloads.iter().find(|u| allowed_modrinth_url(u).is_ok()) else {
            continue;
        };
        on_progress(format!("Descargando {}", f.path), idx as u64 + 1, total.max(1));
        if let Err(e) = download_verified(&http, dl_url, f.hashes.sha512.as_deref(), &inst_dir.join(rel)).await {
            let _ = store.archive_instance(&inst_name);
            return Err(format!("Error descargando {}: {e}", f.path));
        }
    }

    // Extract overrides/ and client-overrides/ safely.
    for i in 0..zip.len() {
        let mut entry = zip.by_index(i).map_err(|e| e.to_string())?;
        if entry.is_dir() {
            continue;
        }
        let raw_name = entry.name().map_err(|e| e.to_string())?.to_owned();
        let rel_str = if let Some(s) = raw_name.strip_prefix("overrides/") {
            s
        } else if let Some(s) = raw_name.strip_prefix("client-overrides/") {
            s
        } else {
            continue;
        };
        let Ok(rel) = safe_relative(rel_str) else {
            continue;
        };
        let dest = inst_dir.join(rel);
        if let Some(parent) = dest.parent() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let mut out = fs::File::create(&dest).map_err(|e| e.to_string())?;
        io::copy(&mut entry, &mut out).map_err(|e| e.to_string())?;
    }
    Ok(inst)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn explorer_scopes_project_type_and_only_filters_mods_by_loader() {
        for (kind, ty) in [(Kind::Mods, "mod"), (Kind::Resources, "resourcepack"), (Kind::Shaders, "shader")] {
            let facets = search_facets("1.21.1", Loader::Fabric, kind);
            assert_eq!(facets[0], vec![format!("project_type:{ty}")]);
            assert_eq!(facets[1], vec!["versions:1.21.1"]);
            assert_eq!(facets.len(), if kind == Kind::Mods { 3 } else { 2 });
        }
    }

    #[test]
    fn guards_block_traversal_and_untrusted_hosts() {
        assert!(safe_relative("../evil.jar").is_err());
        assert!(safe_relative("/etc/passwd").is_err());
        assert!(safe_relative("mods/sodium.jar").is_ok());
        assert!(allowed_modrinth_url("https://cdn.modrinth.com/data/x/y.jar").is_ok());
        assert!(allowed_modrinth_url("https://evil.example/y.jar").is_err());
        assert!(allowed_modrinth_url("http://cdn.modrinth.com/data/x/y.jar").is_err());
    }
}
