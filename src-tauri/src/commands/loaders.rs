//! Resolución automática de la versión de loader "recomendada" para una
//! versión de Minecraft — el usuario elige Fabric/Forge/NeoForge/Quilt en
//! Crear Instancia, nunca una versión de loader a mano.
use crate::core::{get_json_retrying, get_text_retrying};
use aqua::{FabricBatch, QuiltBatch};
use serde::Deserialize;
use tauri::command;

#[command]
pub async fn get_fabric_loader(mc_version: String) -> Result<String, String> {
    FabricBatch::resolve_latest_loader(&mc_version)
        .await
        .map_err(|e| e.to_string())
}

#[command]
pub async fn get_quilt_loader(mc_version: String) -> Result<String, String> {
    QuiltBatch::resolve_latest_loader(&mc_version)
        .await
        .map_err(|e| e.to_string())
}

#[derive(Debug, Deserialize)]
struct ForgePromotions {
    promos: std::collections::HashMap<String, String>,
}

#[command]
pub async fn get_forge_version(mc_version: String) -> Result<String, String> {
    let promos: ForgePromotions = get_json_retrying(
        "https://files.minecraftforge.net/net/minecraftforge/forge/promotions_slim.json",
    )
    .await?;

    promos
        .promos
        .get(&format!("{mc_version}-recommended"))
        .or_else(|| promos.promos.get(&format!("{mc_version}-latest")))
        .cloned()
        .ok_or_else(|| format!("No hay build de Forge para Minecraft {mc_version}"))
}

/// NeoForge versiona como `<mc_minor>.<mc_patch>.<build>` (ej. MC 1.21.1 →
/// NeoForge 21.1.x). No hay API de "recomendado"; se toma el build más
/// alto listado en el maven que matchea ese prefijo.
#[command]
pub async fn get_neoforge_version(mc_version: String) -> Result<String, String> {
    let prefix = neoforge_prefix(&mc_version)
        .ok_or_else(|| format!("Minecraft {mc_version} no es compatible con NeoForge"))?;

    let xml = get_text_retrying(
        "https://maven.neoforged.net/releases/net/neoforged/neoforge/maven-metadata.xml",
    )
    .await?;

    let mut candidates: Vec<String> = xml
        .split("<version>")
        .skip(1)
        .filter_map(|chunk| chunk.split("</version>").next())
        .map(str::to_string)
        .filter(|v| v.starts_with(&prefix) && !v.contains('-')) // sin beta/rc
        .collect();

    candidates.sort_by(|a, b| version_key(a).cmp(&version_key(b)));

    candidates
        .pop()
        .ok_or_else(|| format!("No hay build de NeoForge para Minecraft {mc_version}"))
}

fn neoforge_prefix(mc_version: &str) -> Option<String> {
    let rest = mc_version.strip_prefix("1.")?;
    let mut parts = rest.splitn(2, '.');
    let minor = parts.next()?;
    let patch = parts.next().unwrap_or("0");
    Some(format!("{minor}.{patch}."))
}

fn version_key(v: &str) -> Vec<u32> {
    v.split('.').filter_map(|p| p.parse().ok()).collect()
}

#[command]
pub async fn get_loader_versions(
    mc_version: String,
    loader: String,
) -> Result<Vec<String>, String> {
    if mc_version.is_empty()
        || mc_version.len() > 80
        || !mc_version
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'-' || b == b'_')
    {
        return Err("Invalid Minecraft version".into());
    }
    let mut versions = match loader.as_str() {
        "vanilla" => return Ok(vec![]),
        "fabric" | "quilt" => {
            let root = if loader == "fabric" {
                "https://meta.fabricmc.net/v2/versions/loader"
            } else {
                "https://meta.quiltmc.org/v3/versions/loader"
            };
            let rows: Vec<serde_json::Value> =
                get_json_retrying(&format!("{root}/{mc_version}")).await?;
            let mut rows: Vec<_> = rows
                .into_iter()
                .filter_map(|r| {
                    let v = r["loader"]["version"].as_str()?.to_string();
                    let stable = r["loader"]["stable"].as_bool().unwrap_or(!v.contains('-'));
                    Some((stable, v))
                })
                .collect();
            rows.sort_by_key(|r| !r.0);
            rows.into_iter().map(|(_, v)| v).collect::<Vec<_>>()
        }
        "forge" => {
            let xml = get_text_retrying(
                "https://maven.minecraftforge.net/net/minecraftforge/forge/maven-metadata.xml",
            )
            .await?;
            let prefix = format!("{mc_version}-");
            {
                let mut v: Vec<String> = xml
                    .split("<version>")
                    .skip(1)
                    .filter_map(|s| {
                        s.split("</version>")
                            .next()?
                            .strip_prefix(&prefix)
                            .map(str::to_string)
                    })
                    .collect();
                v.sort_by(|a, b| version_key(b).cmp(&version_key(a)));
                v
            }
        }
        "neoforge" => {
            let prefix = if mc_version.starts_with("1.") {
                neoforge_prefix(&mc_version)
            } else {
                let mut pieces = mc_version.split('.');
                let a = pieces.next().unwrap_or("");
                let b = pieces.next().unwrap_or("");
                let c = pieces.next().unwrap_or("0");
                Some(format!("{a}.{b}.{c}."))
            }
            .ok_or("Unsupported NeoForge version")?;
            let xml = get_text_retrying(
                "https://maven.neoforged.net/releases/net/neoforged/neoforge/maven-metadata.xml",
            )
            .await?;
            let mut v: Vec<_> = xml
                .split("<version>")
                .skip(1)
                .filter_map(|s| s.split("</version>").next())
                .filter(|v| v.starts_with(&prefix))
                .map(str::to_string)
                .collect();
            v.sort_by(|a, b| {
                a.contains('-')
                    .cmp(&b.contains('-'))
                    .then_with(|| version_key(b).cmp(&version_key(a)))
            });
            v
        }
        _ => return Err("Unsupported custom loader".into()),
    };
    versions.retain(|v| {
        !v.is_empty()
            && v.len() < 128
            && v.bytes()
                .all(|b| b.is_ascii_alphanumeric() || b".-+_".contains(&b))
    });
    let mut seen = std::collections::HashSet::new();
    versions.retain(|v| seen.insert(v.clone()));
    if versions.is_empty() {
        return Err(format!(
            "No compatible {loader} builds for Minecraft {mc_version}"
        ));
    }
    Ok(versions)
}
