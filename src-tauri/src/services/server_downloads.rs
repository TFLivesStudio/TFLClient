//! Resolución del jar de servidor a descargar por tipo (Vanilla/Paper/
//! Purpur) — separado de `services/launcher.rs`, que es todo sobre el lado
//! *cliente* (auth, assets, libraries). Un servidor solo necesita un único
//! jar autocontenido; no hay nada más que preparar de antemano.
use crate::core::get_json_retrying;
use crate::services::instance_manager::ServerType;
use serde::Deserialize;

pub struct ServerDownloadInfo {
    pub sha1: Option<String>,
    pub url: String,
    pub filename: String,
    pub build_label: String,
}

#[derive(Deserialize)]
struct MojangManifestEntry {
    id: String,
    #[serde(rename = "type")]
    kind: String,
    url: String,
}

#[derive(Deserialize)]
struct MojangManifest {
    versions: Vec<MojangManifestEntry>,
}

#[derive(Deserialize)]
struct MojangDownloadEntry {
    sha1: String,
    url: String,
}

#[derive(Deserialize)]
struct MojangDownloads {
    server: Option<MojangDownloadEntry>,
}

#[derive(Deserialize)]
struct MojangVersionDetail {
    downloads: MojangDownloads,
}

async fn resolve_vanilla(mc_version: &str) -> Result<ServerDownloadInfo, String> {
    let manifest: MojangManifest = get_json_retrying(aqua::MOJANG_MANIFEST_URL).await?;
    let entry = manifest
        .versions
        .iter()
        .find(|v| v.id == mc_version)
        .ok_or_else(|| format!("Versión de Minecraft \"{mc_version}\" no encontrada"))?;
    let detail: MojangVersionDetail = get_json_retrying(&entry.url).await?;
    let server = detail.downloads.server.ok_or_else(|| {
        format!("Mojang no publicó server.jar para la versión {mc_version} (pasa con versiones muy viejas)")
    })?;
    Ok(ServerDownloadInfo {
        sha1: Some(server.sha1),
        url: server.url,
        filename: "server.jar".into(),
        build_label: mc_version.into(),
    })
}

#[derive(Deserialize)]
struct PaperDownloadEntry {
    name: String,
    url: String,
}

#[derive(Deserialize)]
struct PaperDownloads {
    #[serde(rename = "server:default")]
    server_default: Option<PaperDownloadEntry>,
}

#[derive(Deserialize)]
struct PaperBuild {
    id: u32,
    downloads: PaperDownloads,
}

async fn resolve_paper(mc_version: &str) -> Result<ServerDownloadInfo, String> {
    let url = format!("https://fill.papermc.io/v3/projects/paper/versions/{mc_version}/builds");
    let builds: Vec<PaperBuild> = get_json_retrying(&url)
        .await
        .map_err(|_| format!("No hay builds de Paper para la versión {mc_version}"))?;
    // Vienen del más nuevo al más viejo (confirmado contra la API real).
    let build = builds
        .first()
        .ok_or_else(|| format!("No hay builds de Paper para la versión {mc_version}"))?;
    let dl = build
        .downloads
        .server_default
        .as_ref()
        .ok_or_else(|| "Ese build de Paper no tiene jar de servidor publicado".to_string())?;
    Ok(ServerDownloadInfo {
        sha1: None,
        url: dl.url.clone(),
        filename: dl.name.clone(),
        build_label: format!("Paper build {}", build.id),
    })
}

#[derive(Deserialize)]
struct PurpurBuilds {
    latest: String,
}

#[derive(Deserialize)]
struct PurpurVersionInfo {
    builds: PurpurBuilds,
}

async fn resolve_purpur(mc_version: &str) -> Result<ServerDownloadInfo, String> {
    let info_url = format!("https://api.purpurmc.org/v2/purpur/{mc_version}");
    let info: PurpurVersionInfo = get_json_retrying(&info_url)
        .await
        .map_err(|_| format!("No hay builds de Purpur para la versión {mc_version}"))?;
    let build = info.builds.latest;
    Ok(ServerDownloadInfo {
        sha1: None,
        url: format!("https://api.purpurmc.org/v2/purpur/{mc_version}/{build}/download"),
        filename: format!("purpur-{mc_version}-{build}.jar"),
        build_label: format!("Purpur build {build}"),
    })
}

pub async fn resolve_server_download(
    server_type: ServerType,
    mc_version: &str,
) -> Result<ServerDownloadInfo, String> {
    match server_type {
        ServerType::Vanilla => resolve_vanilla(mc_version).await,
        ServerType::Paper => resolve_paper(mc_version).await,
        ServerType::Purpur => resolve_purpur(mc_version).await,
        _ => Err("Este software requiere preparación mediante MCJars".into()),
    }
}

#[derive(Deserialize)]
struct PaperProjectVersions {
    versions: std::collections::HashMap<String, Vec<String>>,
}

#[derive(Deserialize)]
struct PurpurProject {
    versions: Vec<String>,
}

/// Versiones de Minecraft con build disponible para ese software de
/// servidor — no todas las versiones vanilla tienen Paper/Purpur (se
/// tardan en salir, o directamente nunca para versiones muy nuevas/viejas).
pub async fn list_server_versions(server_type: ServerType) -> Result<Vec<String>, String> {
    match server_type {
        ServerType::Vanilla => {
            let manifest: MojangManifest = get_json_retrying(aqua::MOJANG_MANIFEST_URL).await?;
            Ok(manifest
                .versions
                .into_iter()
                .filter(|v| v.kind == "release")
                .map(|v| v.id)
                .collect())
        }
        ServerType::Paper => {
            let data: PaperProjectVersions =
                get_json_retrying("https://fill.papermc.io/v3/projects/paper").await?;
            // Cada value es [versión_completa, ...release_candidates] — solo
            // la primera es la release real, las demás son pre-releases/rc
            // de esa misma versión, no queremos listarlas como si fueran
            // otra versión de Minecraft distinta.
            let mut versions: Vec<String> = data
                .versions
                .into_values()
                .filter_map(|builds| builds.into_iter().find(|v| !v.contains('-')))
                .collect();
            versions.sort_by(|a, b| b.cmp(a));
            Ok(versions)
        }
        ServerType::Purpur => {
            let data: PurpurProject =
                get_json_retrying("https://api.purpurmc.org/v2/purpur").await?;
            let mut versions = data.versions;
            versions.reverse();
            Ok(versions)
        }
        _ => list_mcjars_versions(server_type).await,
    }
}

const MCJARS: &str = "https://mcjars.app/api/v3/builds/types";
async fn list_mcjars_versions(kind: ServerType) -> Result<Vec<String>, String> {
    let ty = kind.mcjars().ok_or("Tipo MCJars inválido")?;
    let mut result = Vec::new();
    for page in 1..=12 {
        let data: serde_json::Value =
            get_json_retrying(&format!("{MCJARS}/{ty}/versions?per_page=200&page={page}")).await?;
        let rows = data["versions"]["data"]
            .as_array()
            .ok_or("Respuesta de versiones MCJars inválida")?;
        for row in rows {
            if let Some(id) = row["latest"]["version_id"]
                .as_str()
                .or_else(|| row["id"].as_str())
            {
                if !result.iter().any(|v| v == id) {
                    result.push(id.to_string());
                }
            }
        }
        if rows.len() < 200 {
            break;
        }
    }
    if result.is_empty() {
        return Err("No hay versiones disponibles en MCJars".into());
    }
    Ok(result)
}
#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub(crate) enum InstallStep {
    Download {
        url: String,
        file: String,
        size: u64,
        sha256: Option<String>,
        sha512: Option<String>,
        sha1: Option<String>,
    },
    Unzip {
        file: String,
        location: String,
    },
    Remove {
        location: String,
    },
}
#[derive(Debug, Deserialize)]
pub(crate) struct McjarsBuild {
    pub name: String,
    pub installation: Vec<Vec<InstallStep>>,
}
pub(crate) async fn mcjars_build(kind: ServerType, version: &str) -> Result<McjarsBuild, String> {
    let ty = kind.mcjars().ok_or("Tipo MCJars inválido")?;
    if version.is_empty()
        || version.len() > 80
        || version.contains("..")
        || !version
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b".-_+".contains(&b))
    {
        return Err("Versión MCJars inválida".into());
    }
    let data: serde_json::Value =
        get_json_retrying(&format!("{MCJARS}/{ty}/versions/{version}/latest")).await?;
    let build = &data["build"];
    if build["version_id"].as_str() != Some(version) || build["type"].as_str() != Some(ty) {
        return Err("MCJars devolvió un software o versión inesperados".into());
    }
    serde_json::from_value(build.clone()).map_err(|e| format!("Plan MCJars inválido: {e}"))
}
