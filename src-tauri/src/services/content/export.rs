//! Exportación sin redistribución implícita de binarios. El índice enlaza
//! archivos verificados. Los overrides solo contienen configuración de texto.

use super::ContentService;
use crate::services::worlds::{archive_rel, atomic_replace_file, no_link};
use sha1::{Digest, Sha1};
use sha2::Sha512;
use std::{
    fs,
    io::{Read, Write},
    path::Path,
};

use super::providers::ContentProvider;
use super::types::ContentVersion;
use crate::core::PathManager;
use crate::services::instance_manager;

use serde::Serialize;
use std::collections::{HashMap, HashSet};

#[derive(Serialize)]
struct MrpackIndexFile {
    path: String,
    hashes: HashMap<String, String>,
    env: HashMap<String, String>,
    downloads: Vec<String>,
    #[serde(rename = "fileSize")]
    file_size: u64,
}

#[derive(Serialize)]
struct MrpackIndex {
    game: String,
    #[serde(rename = "formatVersion")]
    format_version: u32,
    #[serde(rename = "versionId")]
    version_id: String,
    name: String,
    summary: Option<String>,
    files: Vec<MrpackIndexFile>,
    dependencies: HashMap<String, String>,
}

fn loader_dependency_key(loader: instance_manager::LoaderKind) -> Option<&'static str> {
    match loader {
        instance_manager::LoaderKind::Fabric => Some("fabric-loader"),
        instance_manager::LoaderKind::Forge => Some("forge"),
        instance_manager::LoaderKind::NeoForge => Some("neoforge"),
        instance_manager::LoaderKind::Quilt => Some("quilt-loader"),
        instance_manager::LoaderKind::OrnitheGen2 => Some("fabric-loader"),
        instance_manager::LoaderKind::Vanilla => None,
    }
}

/// Entrada del índice para un mod que resolvió contra el proveedor. `None`
/// si no se puede referenciar por URL con su hash.
fn index_entry(filename: &str, sha1: &str, version: &ContentVersion) -> Option<MrpackIndexFile> {
    let file = version.files.iter().find(|f| f.has_sha1(sha1))?;
    let sha1 = file.sha1.clone()?;
    let mut hashes = HashMap::new();
    hashes.insert("sha1".to_string(), sha1);
    if let Some(sha512) = file.sha512.clone() {
        hashes.insert("sha512".to_string(), sha512);
    }
    Some(MrpackIndexFile {
        path: format!("mods/{filename}"),
        hashes,
        env: HashMap::from([
            ("client".to_string(), "required".to_string()),
            ("server".to_string(), "required".to_string()),
        ]),
        downloads: vec![file.url.clone()],
        file_size: file.size.unwrap_or(0),
    })
}

/// Nombre de archivo seguro a partir del nombre de la instancia.
fn safe_export_name(name: &str) -> String {
    name.chars()
        .map(|c| {
            if c.is_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect()
}

struct Asset {
    path: String,
    sha1: String,
    sha512: String,
    size: u64,
}
#[derive(Default)]
struct Plan {
    assets: Vec<Asset>,
    config: Vec<(String, String)>,
    names: HashSet<String>,
    bytes: u64,
}

fn io(e: std::io::Error) -> String {
    e.to_string()
}
fn scan(root: &Path, folder: &str, plan: &mut Plan) -> Result<(), String> {
    let dir = root.join(folder);
    match fs::symlink_metadata(&dir) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound && !folder.contains('/') => {
            return Ok(());
        }
        Err(e) => return Err(io(e)),
        Ok(_) => no_link(&dir)?,
    }
    for item in fs::read_dir(dir).map_err(io)? {
        let item = item.map_err(io)?;
        let name = item
            .file_name()
            .into_string()
            .map_err(|_| "Nombre no UTF-8")?;
        let rel = format!("{folder}/{name}");
        let path = root.join(archive_rel(&rel)?);
        no_link(&path)?;
        if !plan.names.insert(rel.to_lowercase())
            || plan.names.len() > 10000
            || rel.matches('/').count() > 32
        {
            return Err(format!("Ruta duplicada o límite excedido: {rel}"));
        }
        let meta = fs::symlink_metadata(&path).map_err(io)?;
        if meta.is_dir() && rel.starts_with("config/") {
            scan(root, &rel, plan)?;
            continue;
        }
        if !meta.is_file() {
            return Err(format!(
                "No se puede exportar {rel}: se requiere un archivo regular identificado."
            ));
        }
        let mut file = fs::File::open(&path).map_err(io)?;
        if rel.starts_with("config/") {
            let ext = path
                .extension()
                .and_then(|v| v.to_str())
                .unwrap_or("")
                .to_ascii_lowercase();
            if !matches!(
                ext.as_str(),
                "json"
                    | "json5"
                    | "toml"
                    | "cfg"
                    | "conf"
                    | "properties"
                    | "txt"
                    | "yaml"
                    | "yml"
                    | "ini"
                    | "xml"
                    | "snbt"
                    | "hocon"
            ) {
                return Err(format!(
                    "Contenido sin autorización en {rel}. Solo se admite configuración de texto."
                ));
            }
            let mut value = String::new();
            file.take(32 * 1024 * 1024 - plan.bytes + 1)
                .read_to_string(&mut value)
                .map_err(|_| format!("Configuración no textual: {rel}"))?;
            plan.bytes += value.len() as u64;
            if plan.bytes > 32 * 1024 * 1024
                || value.contains(char::from(0))
                || value.starts_with("PK") && value.as_bytes().get(2) == Some(&3)
            {
                return Err(format!("Configuración binaria o excesiva: {rel}"));
            }
            plan.config.push((rel, value));
        } else {
            let mut a = Sha1::new();
            let mut b = Sha512::new();
            let mut buf = [0u8; 65536];
            let mut size = 0u64;
            loop {
                let n = file.read(&mut buf).map_err(io)?;
                if n == 0 {
                    break;
                }
                size += n as u64;
                if size > 1024 * 1024 * 1024 {
                    return Err(format!("Archivo demasiado grande: {rel}"));
                }
                a.update(&buf[..n]);
                b.update(&buf[..n]);
            }
            plan.assets.push(Asset {
                path: rel,
                sha1: hex::encode(a.finalize()),
                sha512: hex::encode(b.finalize()),
                size,
            });
        }
    }
    Ok(())
}

fn inventory(root: &Path) -> Result<Plan, String> {
    no_link(root)?;
    let mut plan = Plan::default();
    for folder in ["mods", "resourcepacks", "shaderpacks", "config"] {
        scan(root, folder, &mut plan)?;
    }
    let provenance = root.join(".tfl-curseforge.json");
    if provenance.try_exists().map_err(io)? {
        no_link(&provenance)?;
        #[derive(serde::Deserialize)]
        struct Record {
            sha1: String,
        }
        let records: Vec<Record> = serde_json::from_reader(
            fs::File::open(provenance)
                .map_err(io)?
                .take(4 * 1024 * 1024),
        )
        .map_err(|_| "Metadatos de CurseForge no válidos")?;
        let blocked: Vec<_> = plan
            .assets
            .iter()
            .filter(|a| records.iter().any(|r| r.sha1.eq_ignore_ascii_case(&a.sha1)))
            .map(|a| a.path.as_str())
            .collect();
        if !blocked.is_empty() {
            return Err(format!(
                "CurseForge: sin permiso de redistribución para {}",
                blocked.join(", ")
            ));
        }
    }
    Ok(plan)
}

fn verified_entry(asset: &Asset, v: &ContentVersion) -> Option<MrpackIndexFile> {
    let mut entry = index_entry(&asset.path, &asset.sha1, v)?;
    let url = url::Url::parse(entry.downloads.first()?).ok()?;
    if url.scheme() != "https"
        || url.host_str() != Some("cdn.modrinth.com")
        || url.port().is_some()
        || !url.username().is_empty()
        || url.password().is_some()
        || entry.file_size != asset.size
        || !entry
            .hashes
            .get("sha512")?
            .eq_ignore_ascii_case(&asset.sha512)
    {
        return None;
    }
    entry.path = asset.path.clone();
    Some(entry)
}

fn build_mrpack_zip(
    index: &MrpackIndex,
    config: Vec<(String, String)>,
) -> std::io::Result<Vec<u8>> {
    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let options = zip::write::SimpleFileOptions::default();
    zip.start_file("modrinth.index.json", options)?;
    serde_json::to_writer_pretty(&mut zip, index).map_err(std::io::Error::other)?;
    for (path, data) in config {
        zip.start_file(format!("overrides/{path}"), options)?;
        zip.write_all(data.as_bytes())?;
    }
    Ok(zip.finish()?.into_inner())
}

impl<P: ContentProvider> ContentService<P> {
    /// Exporta la instancia como un .mrpack real y portable — cualquier
    /// launcher compatible con el formato (incluido este) puede instalarlo.
    /// Devuelve la ruta del archivo generado.
    pub async fn export_mrpack(&self, instance_name: &str) -> Result<String, String> {
        let name = safe_export_name(instance_name);
        let path = PathManager::get()
            .get_shared_dir()
            .join("exports")
            .join(format!("{name}-{}.mrpack", uuid::Uuid::new_v4()));
        self.export_mrpack_to(instance_name, &path).await
    }
    pub async fn export_mrpack_to(
        &self,
        instance_name: &str,
        export_path: &std::path::Path,
    ) -> Result<String, String> {
        let _guard = super::mutation_lock(instance_name).await;
        super::ensure_mutable(instance_name, super::types::ContentKind::Mod).await?;
        let instance = instance_manager::get_instance(instance_name).await?;
        if instance.server_type.is_some() {
            return Err("Exporta el servidor con el formato de servidor de TFL Client".into());
        }
        let instance_dir = instance.dir();

        let plan = tokio::task::spawn_blocking(move || inventory(&instance_dir))
            .await
            .map_err(|e| e.to_string())??;
        let mut index_files = Vec::new();
        let mut blocked = Vec::new();
        for chunk in plan.assets.chunks(100) {
            let hashes: Vec<_> = chunk.iter().map(|a| a.sha1.clone()).collect();
            let resolved = self.provider.versions_from_hashes(&hashes).await?;
            for asset in chunk {
                match resolved
                    .get(&asset.sha1)
                    .and_then(|v| verified_entry(asset, v))
                {
                    Some(entry) => index_files.push(entry),
                    None => blocked.push(asset.path.as_str()),
                }
            }
        }
        if !blocked.is_empty() {
            return Err(format!(
                "No se exportó el paquete. Sin referencia verificada de Modrinth ni permiso de redistribución: {}",
                blocked.join(", ")
            ));
        }
        let mut dependencies = HashMap::new();
        dependencies.insert("minecraft".to_string(), instance.mc_version.clone());
        if let (Some(loader_version), Some(key)) = (
            &instance.loader_version,
            loader_dependency_key(instance.loader),
        ) {
            dependencies.insert(key.to_string(), loader_version.clone());
        }

        let export_id = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let index = MrpackIndex {
            game: "minecraft".into(),
            format_version: 1,
            version_id: format!("tfl-export-{export_id}"),
            name: instance.name.clone(),
            summary: None,
            files: index_files,
            dependencies,
        };

        let dest = export_path.to_owned();
        let bytes = tokio::task::spawn_blocking(move || build_mrpack_zip(&index, plan.config))
            .await
            .map_err(|e| e.to_string())?
            .map_err(io)?;
        tokio::task::spawn_blocking(move || {
            if let Some(parent) = dest.parent() {
                fs::create_dir_all(parent).map_err(io)?;
            }
            atomic_replace_file(&dest, &bytes)
        })
        .await
        .map_err(|e| e.to_string())??;
        Ok(export_path.to_string_lossy().to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::services::content::types::ContentFile;

    fn version_with(file: ContentFile) -> ContentVersion {
        ContentVersion {
            id: "v".into(),
            project_id: "p".into(),
            name: "n".into(),
            version_number: String::new(),
            date_published: String::new(),
            changelog: None,
            files: vec![file],
            dependencies: vec![],
        }
    }

    fn file(sha1: Option<&str>, sha512: Option<&str>) -> ContentFile {
        ContentFile {
            url: "https://cdn.example/a.jar".into(),
            filename: "a.jar".into(),
            primary: true,
            sha1: sha1.map(String::from),
            sha512: sha512.map(String::from),
            size: Some(10),
        }
    }

    #[test]
    fn resolved_mod_is_referenced_by_url_and_hashes() {
        let v = version_with(file(Some("aaa"), Some("bbb")));
        let entry = index_entry("a.jar", "aaa", &v).unwrap();
        assert_eq!(entry.path, "mods/a.jar");
        assert_eq!(entry.hashes["sha1"], "aaa");
        assert_eq!(entry.hashes["sha512"], "bbb");
        assert_eq!(entry.downloads, vec!["https://cdn.example/a.jar"]);
        assert_eq!(entry.file_size, 10);
    }

    #[test]
    fn mismatched_hash_has_no_index_entry() {
        let v = version_with(file(Some("aaa"), None));
        assert!(index_entry("a.jar", "otro", &v).is_none());
    }

    #[test]
    fn export_name_keeps_only_safe_characters() {
        assert_eq!(safe_export_name("Mi Pack: v1/2"), "Mi_Pack__v1_2");
        assert_eq!(safe_export_name("ok-name_1"), "ok-name_1");
    }

    #[test]
    fn replace_and_reopen_portable_pack_without_embedding_mod_bytes() {
        let root = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
        fs::create_dir_all(root.join("config")).unwrap();
        fs::write(root.join("config/app.toml"), "enabled=true").unwrap();
        let dest = root.join("pack.mrpack");
        fs::write(&dest, b"old").unwrap();
        let mut f = file(Some("aaa"), Some("bbb"));
        f.url = "https://cdn.modrinth.com/data/a.jar".into();
        let index = MrpackIndex {
            game: "minecraft".into(),
            format_version: 1,
            version_id: "test".into(),
            name: "test".into(),
            summary: None,
            files: vec![index_entry("a.jar", "aaa", &version_with(f)).unwrap()],
            dependencies: HashMap::from([("minecraft".into(), "1.21.1".into())]),
        };
        let bytes = build_mrpack_zip(&index, inventory(&root).unwrap().config).unwrap();
        atomic_replace_file(&dest, &bytes).unwrap();
        let mut zip = zip::ZipArchive::new(fs::File::open(&dest).unwrap()).unwrap();
        assert_eq!(zip.len(), 2);
        let manifest: serde_json::Value =
            serde_json::from_reader(zip.by_name("modrinth.index.json").unwrap()).unwrap();
        assert_eq!(manifest["files"][0]["path"], "mods/a.jar");
        let mut config = String::new();
        zip.by_name("overrides/config/app.toml")
            .unwrap()
            .read_to_string(&mut config)
            .unwrap();
        assert_eq!(config, "enabled=true");
        drop(zip);
        assert!(atomic_replace_file(&root.join("config"), &bytes).is_err());
        assert_eq!(fs::read_dir(&root).unwrap().count(), 2);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn refuse_unverified_assets_and_disguised_archives() {
        let root = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
        fs::create_dir_all(root.join("mods")).unwrap();
        fs::write(root.join("mods/unknown.JAR"), b"unknown").unwrap();
        let plan = inventory(&root).unwrap();
        assert_eq!(plan.assets.len(), 1);
        assert!(plan.config.is_empty());
        let a = &plan.assets[0];
        let mut f = file(Some(&a.sha1), Some(&a.sha512));
        f.size = Some(a.size);
        assert!(verified_entry(a, &version_with(f.clone())).is_none());
        f.url = "https://cdn.modrinth.com/data/example.jar".into();
        assert!(verified_entry(a, &version_with(f.clone())).is_some());
        f.sha512 = Some("wrong".into());
        assert!(verified_entry(a, &version_with(f)).is_none());
        fs::write(
            root.join(".tfl-curseforge.json"),
            format!(r#"[{{"sha1":"{}"}}]"#, a.sha1),
        )
        .unwrap();
        assert!(inventory(&root).err().unwrap().contains("CurseForge"));
        fs::remove_file(root.join(".tfl-curseforge.json")).unwrap();
        fs::create_dir(root.join("config")).unwrap();
        fs::write(root.join("config/file.txt"), b"PK\x03\x04").unwrap();
        assert!(inventory(&root).is_err());
        fs::remove_dir_all(root).unwrap();
    }
}
