//! CurseForge mod discovery and explicitly selected compatible downloads.
//! API keys are session-only or provided through the process environment.
//! Replace only explicitly selected, verified versions of the same project.
use crate::services::{content, instance_manager};
use content::types::{ContentFile, ContentKind};
use serde::{Deserialize, Serialize};
use std::sync::Mutex;

static SESSION_KEY: Mutex<Option<String>> = Mutex::new(None);
fn api_key() -> Result<String, String> {
    SESSION_KEY
        .lock()
        .map_err(|_| "Credential store unavailable")?
        .clone()
        .or_else(|| std::env::var("TFL_CURSEFORGE_API_KEY").ok())
        .filter(|s| !s.trim().is_empty())
        .ok_or_else(|| "CURSEFORGE_KEY_REQUIRED".into())
}
#[tauri::command]
pub fn set_curseforge_session_key(key: String) -> Result<(), String> {
    let key = key.trim();
    if key.len() > 512 || !key.bytes().all(|b| b.is_ascii_graphic()) {
        return Err("Invalid CurseForge API key".into());
    }
    *SESSION_KEY
        .lock()
        .map_err(|_| "Credential store unavailable")? = if key.is_empty() {
        None
    } else {
        Some(key.to_string())
    };
    Ok(())
}
fn loader_id(loader: &str) -> Result<u8, String> {
    match loader {
        "forge" => Ok(1),
        "fabric" => Ok(4),
        "quilt" => Ok(5),
        "neoforge" => Ok(6),
        _ => Err("Unsupported CurseForge loader".into()),
    }
}
async fn api(
    path: &str,
    params: &[(&str, String)],
    key: &str,
) -> Result<serde_json::Value, String> {
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(25))
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .map_err(|_| "CurseForge HTTP client unavailable")?;
    let mut endpoint = url::Url::parse(&format!("https://api.curseforge.com/v1/{path}"))
        .map_err(|_| "Invalid CurseForge endpoint")?;
    if !params.is_empty() {
        endpoint
            .query_pairs_mut()
            .extend_pairs(params.iter().map(|(name, value)| (*name, value.as_str())));
    }
    let mut credential =
        reqwest::header::HeaderValue::from_str(key).map_err(|_| "Invalid CurseForge API key")?;
    credential.set_sensitive(true);
    let mut res = client
        .get(endpoint)
        .header("x-api-key", credential)
        .send()
        .await
        .map_err(|_| "CurseForge network error")?;
    let status = res.status();
    if !status.is_success() {
        return Err(match status.as_u16() {
            401 | 403 => "CurseForge rejected the API key or access".into(),
            429 => {
                let wait = res
                    .headers()
                    .get("retry-after")
                    .and_then(|h| h.to_str().ok())
                    .and_then(|s| s.parse::<u64>().ok())
                    .unwrap_or(60);
                format!("CurseForge rate limit. Retry in {wait} s.")
            }
            _ => format!("CurseForge HTTP {status}"),
        });
    }
    let mut body = Vec::new();
    while let Some(chunk) = res.chunk().await.map_err(|_| "CurseForge network error")? {
        if body.len() + chunk.len() > 8 * 1024 * 1024 {
            return Err("Oversized CurseForge response".into());
        }
        body.extend_from_slice(&chunk);
    }
    serde_json::from_slice(&body).map_err(|_| "Invalid CurseForge response".into())
}
#[derive(Serialize)]
pub struct CurseHit {
    id: u64,
    title: String,
    description: String,
    icon_url: Option<String>,
    downloads: u64,
    slug: String,
}
#[derive(Serialize)]
pub struct CursePage {
    hits: Vec<CurseHit>,
    total: u64,
}
#[tauri::command]
pub async fn search_curseforge_mods(
    query: String,
    mc_version: String,
    loader: String,
    offset: u32,
    category_id: Option<u64>,
) -> Result<CursePage, String> {
    let key = api_key()?;
    let mut params = vec![
        ("gameId", "432".into()),
        ("classId", "6".into()),
        ("gameVersion", mc_version),
        ("modLoaderType", loader_id(&loader)?.to_string()),
        ("searchFilter", query.chars().take(200).collect()),
        ("index", offset.min(9950).to_string()),
        ("pageSize", "20".into()),
        ("sortField", "6".into()),
        ("sortOrder", "desc".into()),
    ];
    if let Some(id) = category_id {
        params.push(("categoryId", id.to_string()));
    }
    let data = api("mods/search", &params, &key).await?;
    let hits = data["data"]
        .as_array()
        .ok_or("Invalid CurseForge search response")?
        .iter()
        .filter_map(|v| {
            Some(CurseHit {
                id: v["id"].as_u64()?,
                title: v["name"].as_str()?.into(),
                description: v["summary"].as_str().unwrap_or("").into(),
                icon_url: v["logo"]["thumbnailUrl"]
                    .as_str()
                    .filter(|s| s.starts_with("https://"))
                    .map(str::to_string),
                downloads: v["downloadCount"].as_u64().unwrap_or(0),
                slug: v["slug"]
                    .as_str()
                    .filter(|s| {
                        s.bytes()
                            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
                    })?
                    .into(),
            })
        })
        .collect();
    Ok(CursePage {
        hits,
        total: data["pagination"]["totalCount"].as_u64().unwrap_or(0),
    })
}
#[path = "curseforge_store.rs"]
mod store;
use crate::services::worlds::{no_link, valid_name};
use store::Record;
const MAX_SIZE: u64 = 512 * 1024 * 1024;
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawFile {
    id: u64,
    game_id: u64,
    mod_id: u64,
    is_available: bool,
    display_name: String,
    file_name: String,
    download_url: Option<String>,
    file_length: u64,
    hashes: Vec<FileHash>,
    dependencies: Vec<Dependency>,
    game_versions: Vec<String>,
    #[serde(default)]
    is_server_pack: bool,
}
#[derive(Deserialize)]
struct FileHash {
    value: String,
    algo: u8,
}
#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct Dependency {
    mod_id: u64,
    relation_type: u8,
}
#[derive(Serialize)]
pub struct CurseFile {
    id: u64,
    name: String,
    filename: String,
    direct: bool,
    manual: bool,
    reason: Option<String>,
    installed_id: Option<u64>,
}
impl RawFile {
    fn sha1(&self) -> Option<String> {
        let mut hashes = self.hashes.iter().filter(|h| h.algo == 1);
        let hash = &hashes.next()?.value;
        (hashes.next().is_none() && hash.len() == 40 && hash.bytes().all(|b| b.is_ascii_hexdigit()))
            .then(|| hash.to_ascii_lowercase())
    }
    fn compatible(&self, id: u64, mc: &str, loader: &str) -> bool {
        self.id != 0
            && self.mod_id == id
            && self.game_id == 432
            && self.is_available
            && !self.is_server_pack
            && self.game_versions.iter().any(|v| v == mc)
            && self
                .game_versions
                .iter()
                .any(|v| v.eq_ignore_ascii_case(loader))
    }
    fn check(&self, records: &[Record], mc: &str, loader: &str) -> Result<(), String> {
        if self.sha1().is_none() {
            return Err("No unambiguous SHA-1".into());
        }
        if !(1..=MAX_SIZE).contains(&self.file_length) || !safe_mod_filename(&self.file_name) {
            return Err("Invalid or oversized mod file".into());
        }
        for r in records {
            if r.project_id == self.mod_id {
                if r.disabled {
                    return Err("Enable the installed version before updating".into());
                }
                if r.file_id == self.id {
                    return Err("Already installed".into());
                }
            } else if !r.disabled
                && r.dependencies
                    .iter()
                    .any(|d| d.relation_type == 5 && d.mod_id == self.mod_id)
            {
                return Err(format!(
                    "Incompatible with CurseForge project {}",
                    r.project_id
                ));
            }
        }
        for dep in &self.dependencies {
            let installed = records
                .iter()
                .find(|r| r.project_id == dep.mod_id && !r.disabled);
            match dep.relation_type {
                3 if !installed.is_some_and(|r| {
                    r.mc_version == mc && r.loader == loader && r.project_id != self.mod_id
                }) =>
                {
                    return Err(format!(
                        "Install and enable compatible CurseForge project {} first",
                        dep.mod_id
                    ));
                }
                5 if installed.is_some() => {
                    return Err(format!(
                        "Incompatible with CurseForge project {}",
                        dep.mod_id
                    ));
                }
                1..=6 => (),
                _ => return Err("Unknown dependency type".into()),
            }
        }
        Ok(())
    }
    fn direct(&self, distribution: bool) -> bool {
        distribution
            && self
                .download_url
                .as_deref()
                .is_some_and(content::download::allowed_curseforge_url)
    }
}
fn safe_mod_filename(name: &str) -> bool {
    valid_name(name).is_ok()
        && !name.starts_with('.')
        && !content::filesystem::is_unsafe_filename(name)
        && name.to_ascii_lowercase().ends_with(".jar")
        && !content::filesystem::is_auxiliary_jar(name)
}
async fn files(
    project_id: u64,
    mc_version: &str,
    loader: &str,
    key: &str,
) -> Result<(bool, Vec<RawFile>), String> {
    let loader_type = loader_id(loader)?;
    let project = api(&format!("mods/{project_id}"), &[], key).await?;
    let p = &project["data"];
    if p["id"] != project_id || p["gameId"] != 432 || p["classId"] != 6 || p["isAvailable"] != true
    {
        return Err("Unavailable Minecraft mod".into());
    }
    let raw = api(
        &format!("mods/{project_id}/files"),
        &[
            ("gameVersion", mc_version.into()),
            ("modLoaderType", loader_type.to_string()),
            ("pageSize", "50".into()),
        ],
        key,
    )
    .await?;
    let all: Vec<RawFile> = serde_json::from_value(raw["data"].clone())
        .map_err(|_| "Invalid CurseForge files response")?;
    Ok((
        p["allowModDistribution"] == true,
        all.into_iter()
            .filter(|f| f.compatible(project_id, mc_version, loader))
            .collect(),
    ))
}
#[tauri::command]
pub async fn get_curseforge_mod_files(
    instance_name: String,
    project_id: u64,
) -> Result<Vec<CurseFile>, String> {
    let instance = instance_manager::get_instance(&instance_name).await?;
    content::ensure_mutable(&instance_name, ContentKind::Mod).await?;
    let key = api_key()?;
    let mc = &instance.mc_version;
    let loader = instance.loader.as_str();
    let (distribution, files) = files(project_id, mc, loader, &key).await?;
    let records = store::load(&instance.dir()).await?;
    let installed_id = records
        .iter()
        .find(|r| r.project_id == project_id)
        .map(|r| r.file_id);
    Ok(files
        .into_iter()
        .map(|f| {
            let error = f.check(&records, mc, loader).err();
            let direct = error.is_none() && f.direct(distribution);
            let manual = error.is_none() && !direct;
            let reason = error.or_else(|| {
                manual.then(|| "Direct download unavailable. Use the official project page.".into())
            });
            CurseFile {
                id: f.id,
                name: f.display_name,
                filename: f.file_name,
                direct,
                manual,
                reason,
                installed_id,
            }
        })
        .collect())
}
#[tauri::command]
pub async fn install_curseforge_mod(
    instance_name: String,
    project_id: u64,
    file_id: u64,
    replace_file_id: Option<u64>,
) -> Result<(), String> {
    install(instance_name, project_id, file_id, replace_file_id, None).await
}
#[tauri::command]
pub async fn import_curseforge_mod(
    instance_name: String,
    project_id: u64,
    file_id: u64,
    replace_file_id: Option<u64>,
    path: String,
) -> Result<(), String> {
    install(
        instance_name,
        project_id,
        file_id,
        replace_file_id,
        Some(path),
    )
    .await
}
async fn install(
    instance_name: String,
    project_id: u64,
    file_id: u64,
    replace_file_id: Option<u64>,
    path: Option<String>,
) -> Result<(), String> {
    let _maintenance = crate::services::maintenance::operation()?;
    let _mutation = content::mutation_lock(&instance_name).await;
    content::ensure_mutable(&instance_name, ContentKind::Mod).await?;
    let instance = instance_manager::get_instance(&instance_name).await?;
    let key = api_key()?;
    let mc = &instance.mc_version;
    let loader = instance.loader.as_str();
    let (distribution, files) = files(project_id, mc, loader, &key).await?;
    let f = files
        .into_iter()
        .find(|v| v.id == file_id)
        .ok_or("No compatible CurseForge file")?;
    let root = instance.dir();
    let dir = root.join("mods");
    let records = store::load(&root).await?;
    f.check(&records, mc, loader)?;
    if path.is_none() && !f.direct(distribution) {
        return Err("Download not permitted".into());
    }
    let old = records.iter().find(|r| r.project_id == project_id);
    if old.map(|r| r.file_id) != replace_file_id {
        return Err("Installed version changed. Reload versions.".into());
    }
    // Imported instance metadata is not proof of a file’s identity.
    for r in &records {
        let required = f
            .dependencies
            .iter()
            .any(|d| d.relation_type == 3 && d.mod_id == r.project_id);
        if r.project_id != project_id && !required {
            continue;
        }
        let data = api(
            &format!("mods/{}/files/{}", r.project_id, r.file_id),
            &[],
            &key,
        )
        .await?;
        let release: RawFile = serde_json::from_value(data["data"].clone())
            .map_err(|_| "Cannot verify installed release")?;
        if !r.matches(&release) || (required && !release.compatible(r.project_id, mc, loader)) {
            return Err(format!("Cannot verify CurseForge project {}", r.project_id));
        }
        if required {
            store::verify(&dir, r).await?;
        }
    }
    let expected = f.sha1().ok_or("Missing SHA-1")?;
    tokio::fs::create_dir_all(&dir)
        .await
        .map_err(|_| "Cannot create mods folder")?;
    no_link(&dir)?;
    let stage = root.join(format!(".tfl-curseforge-{}", uuid::Uuid::new_v4()));
    tokio::fs::create_dir(&stage)
        .await
        .map_err(|_| "Cannot stage CurseForge installation")?;
    let staged = stage.join(&f.file_name);
    let result = async {
        if let Some(source) = path {
            import_verified(
                std::path::Path::new(&source),
                &stage,
                &f.file_name,
                f.file_length,
                &expected,
            )
            .await?;
        } else {
            let file = ContentFile {
                url: f.download_url.ok_or("Download not permitted")?,
                filename: f.file_name.clone(),
                primary: true,
                sha1: Some(expected.clone()),
                sha512: None,
                size: Some(f.file_length),
            };
            content::download::download_curseforge_file(&stage, &file).await?;
        }
        let new = Record {
            project_id,
            file_id,
            filename: f.file_name,
            sha1: expected,
            size: f.file_length,
            mc_version: mc.clone(),
            loader: loader.into(),
            dependencies: f.dependencies,
            disabled: false,
        };
        store::publish(&root, &stage, records, new).await
    }
    .await;
    let _ = tokio::fs::remove_file(staged).await;
    // Non-recursive: never discard the only backup after a failed restore.
    let _ = tokio::fs::remove_dir(stage).await;
    result
}
async fn import_verified(
    source: &std::path::Path,
    dir: &std::path::Path,
    filename: &str,
    size: u64,
    expected: &str,
) -> Result<(), String> {
    use sha1::{Digest, Sha1};
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    if !safe_mod_filename(filename) || !(1..=MAX_SIZE).contains(&size) {
        return Err("Invalid mod filename or size".into());
    }
    no_link(source)?;
    let meta = tokio::fs::metadata(source)
        .await
        .map_err(|_| "Cannot read selected file")?;
    if !meta.is_file() || meta.len() != size {
        return Err("Selected file size does not match CurseForge".into());
    }
    let dest = dir.join(filename);
    if dest.exists() || dir.join(format!("{filename}.disabled")).exists() {
        return Err("A file with this name already exists".into());
    }
    let tmp = dir.join(format!(".tfl-import-{}", uuid::Uuid::new_v4()));
    let result = async {
        let mut input = tokio::fs::File::open(source)
            .await
            .map_err(|_| "Cannot open selected file")?;
        let mut output = tokio::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&tmp)
            .await
            .map_err(|_| "Cannot create staging file")?;
        let mut hash = Sha1::new();
        let mut count = 0u64;
        let mut buf = [0u8; 65536];
        loop {
            let n = input
                .read(&mut buf)
                .await
                .map_err(|_| "Cannot read selected file")?;
            if n == 0 {
                break;
            }
            count += n as u64;
            if count > size {
                return Err("Selected file size changed".to_string());
            }
            hash.update(&buf[..n]);
            output
                .write_all(&buf[..n])
                .await
                .map_err(|_| "Cannot write staging file")?;
        }
        if count != size || hex::encode(hash.finalize()) != expected {
            return Err("Selected file does not match CurseForge SHA-1".into());
        }
        output
            .flush()
            .await
            .map_err(|_| "Cannot flush staging file")?;
        drop(output);
        // A hard link fails if the destination exists: never replace a mod.
        tokio::fs::hard_link(&tmp, &dest)
            .await
            .map_err(|_| "Cannot publish verified file without overwriting")?;
        Ok(())
    }
    .await;
    let _ = tokio::fs::remove_file(&tmp).await;
    result
}

#[tauri::command]
pub async fn get_curseforge_categories() -> Result<Vec<serde_json::Value>, String> {
    let key = api_key()?;
    let response = api(
        "categories",
        &[("gameId", "432".into()), ("classId", "6".into())],
        &key,
    )
    .await?;
    let mut rows: Vec<_> = response["data"]
        .as_array()
        .ok_or("Invalid CurseForge categories")?
        .iter()
        .filter(|v| {
            v["isClass"].as_bool() != Some(true) && v["id"].is_u64() && v["name"].is_string()
        })
        .cloned()
        .collect();
    rows.sort_by(|a, b| {
        a["displayIndex"]
            .as_i64()
            .unwrap_or(i64::MAX)
            .cmp(&b["displayIndex"].as_i64().unwrap_or(i64::MAX))
            .then_with(|| a["name"].as_str().cmp(&b["name"].as_str()))
    });
    Ok(rows
        .into_iter()
        .map(|v| serde_json::json!({"id":v["id"],"name":v["name"]}))
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    fn file() -> RawFile {
        serde_json::from_value(serde_json::json!({
     "id":42,"gameId":432,"modId":1,"isAvailable":true,"displayName":"Release","fileName":"mod.jar",
     "downloadUrl":"https://edge.forgecdn.net/files/mod.jar","fileLength":3,
     "hashes":[{"algo":1,"value":content::filesystem::sha1_hex(b"new").to_uppercase()}],
     "dependencies":[],"gameVersions":["1.21","Fabric"]
    })).unwrap()
    }
    fn record(project_id: u64, file_id: u64, filename: &str, bytes: &[u8]) -> Record {
        Record {
            project_id,
            file_id,
            filename: filename.into(),
            sha1: content::filesystem::sha1_hex(bytes),
            size: bytes.len() as u64,
            mc_version: "1.21".into(),
            loader: "fabric".into(),
            dependencies: vec![],
            disabled: false,
        }
    }
    #[test]
    fn loader_mapping() {
        assert_eq!(loader_id("fabric").unwrap(), 4);
        assert_eq!(loader_id("neoforge").unwrap(), 6);
        assert!(loader_id("vanilla").is_err());
    }
    #[test]
    fn restrictions_and_hashes() {
        let mut f = file();
        assert!(f.compatible(1, "1.21", "fabric"));
        assert!(!f.compatible(1, "1.21", "forge"));
        assert!(!f.compatible(1, "1.20", "fabric"));
        f.is_available = false;
        assert!(!f.compatible(1, "1.21", "fabric"));
        assert!(f.direct(true));
        assert!(!f.direct(false));
        f.download_url = None;
        assert!(!f.direct(true));
        assert_eq!(f.sha1().unwrap(), content::filesystem::sha1_hex(b"new"));
        f.hashes.push(FileHash {
            value: "a".repeat(40),
            algo: 1,
        });
        assert!(f.check(&[], "1.21", "fabric").is_err());
        for name in [
            "../escape.jar",
            "NUL.jar",
            "mod.jar:ads.jar",
            "mod-dev.jar",
            ".jar",
            "mod.zip",
        ] {
            assert!(!safe_mod_filename(name));
        }
    }
    #[test]
    fn dependencies_use_active_compatible_projects_in_both_directions() {
        let mut f = file();
        f.dependencies.push(Dependency {
            mod_id: 2,
            relation_type: 3,
        });
        let mut records = [record(2, 2, "lib.jar", b"lib")];
        assert!(f.check(&[], "1.21", "fabric").is_err());
        assert!(f.check(&records, "1.21", "fabric").is_ok());
        assert!(f.check(&records, "1.21", "forge").is_err());
        records[0].disabled = true;
        assert!(f.check(&records, "1.21", "fabric").is_err());
        records[0].disabled = false;
        f.dependencies[0].relation_type = 5;
        assert!(f.check(&records, "1.21", "fabric").is_err());
        f.dependencies.clear();
        records[0].dependencies.push(Dependency {
            mod_id: 1,
            relation_type: 5,
        });
        assert!(f.check(&records, "1.21", "fabric").is_err());
    }
    #[tokio::test]
    async fn verified_import_update_and_rollback() {
        let root = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
        let dir = root.join("mods");
        let stage = root.join("stage");
        fs::create_dir_all(&dir).unwrap();
        fs::create_dir(&stage).unwrap();
        let source = root.join("download.jar");
        fs::write(&source, b"old").unwrap();
        let old = record(1, 41, "old.jar", b"old");
        assert!(
            import_verified(&source, &stage, "old.jar", 3, &file().sha1().unwrap())
                .await
                .is_err()
        );
        assert!(!stage.join("old.jar").exists());
        import_verified(&source, &stage, "old.jar", 3, &old.sha1)
            .await
            .unwrap();
        store::publish(&root, &stage, vec![], old).await.unwrap();
        let records = store::load(&root).await.unwrap();
        assert_eq!(records[0].file_id, 41);
        // Missing staged replacement must restore both the previous file and identity.
        assert!(
            store::publish(&root, &stage, records, record(1, 42, "mod.jar", b"new"))
                .await
                .is_err()
        );
        assert_eq!(fs::read(dir.join("old.jar")).unwrap(), b"old");
        let records = store::load(&root).await.unwrap();
        assert_eq!(records[0].file_id, 41);
        fs::write(stage.join("mod.jar"), b"new").unwrap();
        store::publish(&root, &stage, records, record(1, 42, "mod.jar", b"new"))
            .await
            .unwrap();
        assert!(!dir.join("old.jar").exists());
        let records = store::load(&root).await.unwrap();
        assert!(records[0].matches(&file()));
        fs::remove_file(stage.join("mod.jar")).unwrap();
        fs::write(dir.join("mod.jar"), b"bad").unwrap();
        assert!(store::verify(&dir, &records[0]).await.is_err());
        fs::rename(dir.join("mod.jar"), dir.join("mod.jar.disabled")).unwrap();
        assert!(store::load(&root).await.unwrap()[0].disabled);
        fs::remove_dir_all(root).unwrap();
    }
}
