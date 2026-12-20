//! Pure-Rust Minecraft Server Directory, TCP Server List Ping (SLP),
//! 11-engine server version/jar downloader, and loader version lookup.
//! Ported from `src/react/serverDirectory.ts`, `src-tauri/src/commands/favorite_servers.rs`,
//! `src-tauri/src/services/server_downloads.rs`, and `src-tauri/src/commands/loaders.rs`.
use base64::Engine;
use image::RgbaImage;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::HashSet,
    io::Read,
    net::UdpSocket,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpStream,
};

pub const PUBLIC_DIRECTORY: &[(&str, &str, &str)] = &[
    ("Hypixel", "mc.hypixel.net", "en"),
    ("Wynncraft", "play.wynncraft.com", "en"),
    ("UniversoCraft", "mc.universocraft.com", "es"),
    ("MCC Island", "play.mccisland.net", "en"),
    ("CubeCraft", "play.cubecraft.net", "en"),
    ("Infection", "play.infection.fun", "es"),
    ("Regorland", "regorland.net", "es"),
    ("Complex Gaming", "hub.mc-complex.com", "en"),
    ("Monumenta", "play.monumenta.gg", "en"),
    ("Diosesmon", "mc.diosesmon.net", "es"),
    ("DiosesMC", "diosesmc.net", "es"),
    ("Origin Realms", "play.originrealms.com", "en"),
    ("MunchyMC", "munchymc.com", "en"),
    ("Blurkit", "mc.blurkit.net", "es"),
    ("Minebosh", "minebosh.net", "es"),
    ("PikaNetwork", "play.pika-network.net", "en"),
    ("JartexNetwork", "play.jartexnetwork.com", "en"),
    ("SpookMC", "spookmc.net", "es"),
    ("Librecraft", "mc.librecraft.com", "es"),
    ("Minehut", "mc.minehut.com", "en"),
    ("Purple Prison", "purpleprison.net", "en"),
    ("HyCraft", "mc.hycraft.us", "es"),
    ("2b2t", "2b2t.org", "en"),
    ("HopLite", "hoplite.gg", "en"),
];

pub const SPOTLIGHT_COVERS: &[&str] = &["26.3", "1.19.4", "1.21.4", "1.18.2"];

#[derive(Clone, Debug)]
pub struct ServerPingStatus {
    pub address: String,
    pub online: bool,
    pub latency_ms: Option<u64>,
    pub players_online: Option<u32>,
    pub players_max: Option<u32>,
    pub version: Option<String>,
    pub motd: Option<String>,
    pub favicon_bgra: Option<RgbaImage>,
}

impl ServerPingStatus {
    pub fn offline(address: String) -> Self {
        Self {
            address,
            online: false,
            latency_ms: None,
            players_online: None,
            players_max: None,
            version: None,
            motd: None,
            favicon_bgra: None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ServerEngine {
    Vanilla,
    Paper,
    Purpur,
    Folia,
    DivineMC,
    Leaf,
    Mohist,
    Arclight,
    Fabric,
    NeoForge,
    Forge,
}

impl ServerEngine {
    pub const ALL: [Self; 11] = [
        Self::Vanilla,
        Self::Paper,
        Self::Purpur,
        Self::Folia,
        Self::DivineMC,
        Self::Leaf,
        Self::Mohist,
        Self::Arclight,
        Self::Fabric,
        Self::NeoForge,
        Self::Forge,
    ];

    pub fn id(self) -> &'static str {
        match self {
            Self::Vanilla => "vanilla",
            Self::Paper => "paper",
            Self::Purpur => "purpur",
            Self::Folia => "folia",
            Self::DivineMC => "divinemc",
            Self::Leaf => "leaf",
            Self::Mohist => "mohist",
            Self::Arclight => "arclight",
            Self::Fabric => "fabric",
            Self::NeoForge => "neoforge",
            Self::Forge => "forge",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Vanilla => "Vanilla",
            Self::Paper => "Paper",
            Self::Purpur => "Purpur",
            Self::Folia => "Folia",
            Self::DivineMC => "DivineMC",
            Self::Leaf => "Leaf",
            Self::Mohist => "Mohist",
            Self::Arclight => "Arclight",
            Self::Fabric => "Fabric",
            Self::NeoForge => "NeoForge",
            Self::Forge => "Forge",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Vanilla => "Servidor oficial de Minecraft",
            Self::Paper => "Plugins Bukkit/Spigot/Paper",
            Self::Purpur => "Fork configurable de Paper",
            Self::Folia => "Multihilo por regiones",
            Self::DivineMC => "Fork de Purpur",
            Self::Leaf => "Fork de Paper enfocado en rendimiento",
            Self::Mohist => "Híbrido Forge + Bukkit",
            Self::Arclight => "Híbrido mods + plugins",
            Self::Fabric => "Mods Fabric",
            Self::NeoForge => "Mods NeoForge",
            Self::Forge => "Mods Forge",
        }
    }

    pub fn mcjars_id(self) -> Option<&'static str> {
        match self {
            Self::Folia => Some("FOLIA"),
            Self::DivineMC => Some("DIVINEMC"),
            Self::Leaf => Some("LEAF"),
            Self::Mohist => Some("MOHIST"),
            Self::Arclight => Some("ARCLIGHT"),
            Self::Fabric => Some("FABRIC"),
            Self::NeoForge => Some("NEOFORGE"),
            Self::Forge => Some("FORGE"),
            Self::Vanilla | Self::Paper | Self::Purpur => None,
        }
    }
}

pub fn parse_address(address: &str) -> Result<(String, u16), String> {
    let address = address.trim();
    if let Ok(ip) = address.parse::<std::net::Ipv6Addr>() {
        return Ok((ip.to_string(), 25565));
    }
    if let Some(rest) = address.strip_prefix('[') {
        let (host, suffix) = rest.split_once(']').ok_or("Dirección IPv6 inválida")?;
        let ip = host
            .parse::<std::net::Ipv6Addr>()
            .map_err(|_| "Dirección IPv6 inválida")?;
        let port = if suffix.is_empty() {
            25565
        } else {
            suffix
                .strip_prefix(':')
                .and_then(|p| p.parse::<u16>().ok())
                .filter(|p| *p > 0)
                .ok_or("Puerto inválido")?
        };
        return Ok((ip.to_string(), port));
    }
    let (host, port) = match address.rsplit_once(':') {
        Some((h, p)) => (
            h,
            p.parse::<u16>().map_err(|_| "Puerto inválido".to_string())?,
        ),
        None => (address, 25565),
    };
    let valid_host = !host.is_empty()
        && host.len() <= 253
        && host
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-' || c == '_');
    if !valid_host || port == 0 {
        return Err("La dirección del servidor no es válida".into());
    }
    Ok((host.to_string(), port))
}

pub fn write_varint(buf: &mut Vec<u8>, value: i32) {
    let mut v = value as u32;
    loop {
        if v & !0x7F == 0 {
            buf.push(v as u8);
            return;
        }
        buf.push((v & 0x7F) as u8 | 0x80);
        v >>= 7;
    }
}

async fn read_varint(stream: &mut TcpStream) -> Result<i32, String> {
    let mut result: u32 = 0;
    for shift in 0..5 {
        let mut byte = [0u8; 1];
        stream
            .read_exact(&mut byte)
            .await
            .map_err(|e| e.to_string())?;
        result |= ((byte[0] & 0x7F) as u32) << (7 * shift);
        if byte[0] & 0x80 == 0 {
            return Ok(result as i32);
        }
    }
    Err("VarInt demasiado largo".into())
}

pub fn framed_packet(payload: Vec<u8>) -> Vec<u8> {
    let mut out = Vec::with_capacity(payload.len() + 5);
    write_varint(&mut out, payload.len() as i32);
    out.extend(payload);
    out
}

pub fn strip_color_codes(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        if c == '§' {
            chars.next();
        } else {
            out.push(c);
        }
    }
    out
}

fn flatten_description(value: &serde_json::Value) -> String {
    match value {
        serde_json::Value::String(s) => s.clone(),
        serde_json::Value::Object(o) => {
            let mut out = o
                .get("text")
                .and_then(|t| t.as_str())
                .unwrap_or("")
                .to_string();
            if let Some(extra) = o.get("extra").and_then(|e| e.as_array()) {
                for part in extra {
                    out.push_str(&flatten_description(part));
                }
            }
            out
        }
        serde_json::Value::Array(a) => a.iter().map(flatten_description).collect(),
        _ => String::new(),
    }
}

fn decode_favicon(status: &serde_json::Value) -> Option<RgbaImage> {
    let data = status.get("favicon")?.as_str()?;
    if data.len() > 24 * 1024 {
        return None;
    }
    let png = base64::engine::general_purpose::STANDARD
        .decode(data.strip_prefix("data:image/png;base64,")?)
        .ok()?;
    let header = b"\x89PNG\r\n\x1a\n\x00\x00\x00\x0dIHDR\x00\x00\x00\x40\x00\x00\x00\x40";
    if !png.starts_with(header) {
        return None;
    }
    let mut img = image::load_from_memory_with_format(&png, image::ImageFormat::Png)
        .ok()?
        .to_rgba8();
    // Convert RGBA -> BGRA for GPUI RenderImage.
    for px in img.pixels_mut() {
        px.0.swap(0, 2);
    }
    Some(img)
}

pub async fn ping_server(address: &str) -> ServerPingStatus {
    let Ok((host, port)) = parse_address(address) else {
        return ServerPingStatus::offline(address.to_owned());
    };
    let res = tokio::time::timeout(Duration::from_secs(4), ping_inner(&host, port, address)).await;
    match res {
        Ok(Ok(status)) => status,
        _ => ServerPingStatus::offline(address.to_owned()),
    }
}

async fn ping_inner(host: &str, port: u16, original: &str) -> Result<ServerPingStatus, String> {
    let mut stream = tokio::time::timeout(Duration::from_secs(3), TcpStream::connect((host, port)))
        .await
        .map_err(|_| "timeout".to_string())?
        .map_err(|e| e.to_string())?;
    let mut handshake = Vec::new();
    write_varint(&mut handshake, 0x00);
    write_varint(&mut handshake, 765);
    write_varint(&mut handshake, host.len() as i32);
    handshake.extend_from_slice(host.as_bytes());
    handshake.extend_from_slice(&port.to_be_bytes());
    write_varint(&mut handshake, 1);
    let mut request = framed_packet(handshake);
    request.extend(framed_packet(vec![0x00]));
    stream.write_all(&request).await.map_err(|e| e.to_string())?;

    let _packet_len = read_varint(&mut stream).await?;
    let packet_id = read_varint(&mut stream).await?;
    if packet_id != 0x00 {
        return Err("Respuesta inesperada".into());
    }
    let str_len = read_varint(&mut stream).await?;
    if !(0..=1_500_000).contains(&str_len) {
        return Err("JSON inválido".into());
    }
    let mut buf = vec![0u8; str_len as usize];
    stream.read_exact(&mut buf).await.map_err(|e| e.to_string())?;
    let json: serde_json::Value = serde_json::from_slice(&buf).map_err(|e| e.to_string())?;

    // Measure RTT with SLP Ping (0x01).
    let mut ping_pkt = vec![0x01];
    ping_pkt.extend_from_slice(&42_i64.to_be_bytes());
    let start = Instant::now();
    let latency_ms = if stream.write_all(&framed_packet(ping_pkt)).await.is_ok() {
        let mut resp = [0u8; 10];
        if stream.read_exact(&mut resp).await.is_ok() {
            Some(start.elapsed().as_millis() as u64)
        } else {
            None
        }
    } else {
        None
    };

    let motd = json
        .get("description")
        .map(flatten_description)
        .map(|s| strip_color_codes(&s).trim().to_owned())
        .filter(|s| !s.is_empty());
    let version = json["version"]["name"]
        .as_str()
        .map(strip_color_codes)
        .map(|s| s.trim().to_owned())
        .filter(|s| !s.is_empty());
    let players_online = json["players"]["online"].as_u64().map(|n| n as u32);
    let players_max = json["players"]["max"].as_u64().map(|n| n as u32);
    let favicon_bgra = decode_favicon(&json);

    Ok(ServerPingStatus {
        address: original.to_owned(),
        online: true,
        latency_ms,
        players_online,
        players_max,
        version,
        motd,
        favicon_bgra,
    })
}

pub fn detect_local_ip() -> Option<String> {
    let socket = UdpSocket::bind("0.0.0.0:0").ok()?;
    socket.connect("8.8.8.8:80").ok()?;
    socket.local_addr().ok().map(|addr| addr.ip().to_string())
}

pub fn read_server_port(dir: &Path) -> u16 {
    let Ok(content) = std::fs::read_to_string(dir.join("server.properties")) else {
        return 25565;
    };
    for line in content.lines() {
        let line = line.trim();
        if let Some(rest) = line.strip_prefix("server-port=")
            && let Ok(port) = rest.trim().parse::<u16>()
            && port > 0
        {
            return port;
        }
    }
    25565
}

pub fn is_eula_accepted(dir: &Path) -> bool {
    std::fs::read_to_string(dir.join("eula.txt"))
        .ok()
        .is_some_and(|text| {
            text.lines()
                .any(|l| l.trim().eq_ignore_ascii_case("eula=true"))
        })
}

pub fn write_eula(dir: &Path, accepted: bool) -> Result<(), String> {
    let content = format!(
        "# Configuración gestionada por TFL Client\neula={}\n",
        if accepted { "true" } else { "false" }
    );
    std::fs::write(dir.join("eula.txt"), content).map_err(|e| e.to_string())
}

pub fn read_server_properties(dir: &Path) -> String {
    std::fs::read_to_string(dir.join("server.properties")).unwrap_or_default()
}

pub fn write_server_properties(dir: &Path, content: &str) -> Result<(), String> {
    if content.len() > 256 * 1024 || content.contains('\0') {
        return Err("Contenido de server.properties inválido".into());
    }
    std::fs::write(dir.join("server.properties"), content).map_err(|e| e.to_string())
}

fn http_client() -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .timeout(Duration::from_secs(30))
        .user_agent("TFLClient-GPUI/0.16.0")
        .build()
        .map_err(|e| e.to_string())
}

fn version_key(v: &str) -> Vec<u32> {
    v.split('.').filter_map(|p| p.parse().ok()).collect()
}

fn neoforge_prefix(mc_version: &str) -> Option<String> {
    if let Some(rest) = mc_version.strip_prefix("1.") {
        let mut parts = rest.splitn(2, '.');
        let minor = parts.next()?;
        let patch = parts.next().unwrap_or("0");
        Some(format!("{minor}.{patch}."))
    } else {
        let mut pieces = mc_version.split('.');
        let a = pieces.next()?;
        let b = pieces.next()?;
        let c = pieces.next().unwrap_or("0");
        Some(format!("{a}.{b}.{c}."))
    }
}

/// Fetches loader versions for Fabric, Quilt, Forge, or NeoForge dynamically.
pub async fn fetch_loader_versions(
    mc_version: &str,
    loader: crate::model::Loader,
) -> Result<Vec<String>, String> {
    use crate::model::Loader;
    let http = http_client()?;
    let mut versions = match loader {
        Loader::Vanilla | Loader::OrnitheGen2 => return Ok(Vec::new()),
        Loader::Fabric | Loader::Quilt => {
            let root = if loader == Loader::Fabric {
                "https://meta.fabricmc.net/v2/versions/loader"
            } else {
                "https://meta.quiltmc.org/v3/versions/loader"
            };
            let rows: Vec<serde_json::Value> = http
                .get(format!("{root}/{mc_version}"))
                .send()
                .await
                .map_err(|e| e.to_string())?
                .error_for_status()
                .map_err(|e| format!("Sin builds para {mc_version}: {e}"))?
                .json()
                .await
                .map_err(|e| e.to_string())?;
            let mut rows: Vec<(bool, String)> = rows
                .into_iter()
                .filter_map(|r| {
                    let v = r["loader"]["version"].as_str()?.to_owned();
                    let stable = r["loader"]["stable"].as_bool().unwrap_or(!v.contains('-'));
                    Some((stable, v))
                })
                .collect();
            rows.sort_by_key(|r| !r.0);
            rows.into_iter().map(|(_, v)| v).collect()
        }
        Loader::Forge => {
            let xml = http
                .get("https://maven.minecraftforge.net/net/minecraftforge/forge/maven-metadata.xml")
                .send()
                .await
                .map_err(|e| e.to_string())?
                .error_for_status()
                .map_err(|e| e.to_string())?
                .text()
                .await
                .map_err(|e| e.to_string())?;
            let prefix = format!("{mc_version}-");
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
        Loader::NeoForge => {
            let prefix = neoforge_prefix(mc_version).ok_or("Versión no compatible con NeoForge")?;
            let xml = http
                .get("https://maven.neoforged.net/releases/net/neoforged/neoforge/maven-metadata.xml")
                .send()
                .await
                .map_err(|e| e.to_string())?
                .error_for_status()
                .map_err(|e| e.to_string())?
                .text()
                .await
                .map_err(|e| e.to_string())?;
            let mut v: Vec<String> = xml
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
    };
    versions.retain(|v| {
        !v.is_empty()
            && v.len() < 128
            && v.bytes()
                .all(|b| b.is_ascii_alphanumeric() || b".-+_".contains(&b))
    });
    let mut seen = HashSet::new();
    versions.retain(|v| seen.insert(v.clone()));
    if versions.is_empty() {
        return Err(format!(
            "No hay versiones compatibles de {} para {mc_version}",
            loader.label()
        ));
    }
    Ok(versions)
}

#[derive(Deserialize)]
struct PaperProjectVersions {
    versions: std::collections::HashMap<String, Vec<String>>,
}

#[derive(Deserialize)]
struct PurpurProject {
    versions: Vec<String>,
}

pub async fn list_server_versions(engine: ServerEngine) -> Result<Vec<String>, String> {
    let http = http_client()?;
    match engine {
        ServerEngine::Vanilla => {
            let manifest: serde_json::Value = http
                .get(aqua::MOJANG_MANIFEST_URL)
                .send()
                .await
                .map_err(|e| e.to_string())?
                .error_for_status()
                .map_err(|e| e.to_string())?
                .json()
                .await
                .map_err(|e| e.to_string())?;
            Ok(manifest["versions"]
                .as_array()
                .ok_or("Catálogo inválido")?
                .iter()
                .filter(|v| v["type"].as_str() == Some("release"))
                .filter_map(|v| v["id"].as_str().map(str::to_string))
                .collect())
        }
        ServerEngine::Paper => {
            let data: PaperProjectVersions = http
                .get("https://fill.papermc.io/v3/projects/paper")
                .send()
                .await
                .map_err(|e| e.to_string())?
                .error_for_status()
                .map_err(|e| e.to_string())?
                .json()
                .await
                .map_err(|e| e.to_string())?;
            let mut versions: Vec<String> = data
                .versions
                .into_values()
                .filter_map(|builds| builds.into_iter().find(|v| !v.contains('-')))
                .collect();
            versions.sort_by(|a, b| version_key(b).cmp(&version_key(a)));
            Ok(versions)
        }
        ServerEngine::Purpur => {
            let data: PurpurProject = http
                .get("https://api.purpurmc.org/v2/purpur")
                .send()
                .await
                .map_err(|e| e.to_string())?
                .error_for_status()
                .map_err(|e| e.to_string())?
                .json()
                .await
                .map_err(|e| e.to_string())?;
            let mut versions = data.versions;
            versions.reverse();
            Ok(versions)
        }
        other => {
            let ty = other.mcjars_id().ok_or("Motor no soportado")?;
            let mut result = Vec::new();
            for page in 1..=6 {
                let data: serde_json::Value = http
                    .get(format!(
                        "https://mcjars.app/api/v3/builds/types/{ty}/versions?per_page=200&page={page}"
                    ))
                    .send()
                    .await
                    .map_err(|e| e.to_string())?
                    .error_for_status()
                    .map_err(|e| e.to_string())?
                    .json()
                    .await
                    .map_err(|e| e.to_string())?;
                let rows = data["versions"]["data"]
                    .as_array()
                    .ok_or("Respuesta MCJars inválida")?;
                for row in rows {
                    if let Some(id) = row["latest"]["version_id"]
                        .as_str()
                        .or_else(|| row["id"].as_str())
                        && !result.iter().any(|v| v == id)
                    {
                        result.push(id.to_owned());
                    }
                }
                if rows.len() < 200 {
                    break;
                }
            }
            if result.is_empty() {
                return Err(format!("No hay versiones disponibles para {}", other.label()));
            }
            Ok(result)
        }
    }
}

fn safe_relative_path(raw: &str) -> Result<PathBuf, String> {
    let clean = raw.replace('\\', "/");
    let mut out = PathBuf::new();
    for seg in clean.split('/') {
        if seg.is_empty() || seg == "." {
            continue;
        }
        if seg == ".." || seg.contains(':') || seg.contains('\0') {
            return Err("Ruta insegura en instalación de servidor".into());
        }
        out.push(seg);
    }
    if out.as_os_str().is_empty() {
        return Err("Ruta vacía".into());
    }
    Ok(out)
}

async fn download_file(
    http: &reqwest::Client,
    url: &str,
    dest: &Path,
    expected_sha256: Option<&str>,
) -> Result<(), String> {
    if !url.starts_with("https://") {
        return Err("URL de descarga no segura".into());
    }
    if let Some(parent) = dest.parent() {
        tokio::fs::create_dir_all(parent)
            .await
            .map_err(|e| e.to_string())?;
    }
    let bytes = http
        .get(url)
        .send()
        .await
        .map_err(|e| e.to_string())?
        .error_for_status()
        .map_err(|e| e.to_string())?
        .bytes()
        .await
        .map_err(|e| e.to_string())?;
    if bytes.len() > 256 * 1024 * 1024 {
        return Err("Archivo de servidor demasiado grande".into());
    }
    if let Some(sha) = expected_sha256 {
        let actual: String = Sha256::digest(&bytes)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        if !actual.eq_ignore_ascii_case(sha) {
            return Err("SHA-256 del servidor no coincide".into());
        }
    }
    tokio::fs::write(dest, &bytes)
        .await
        .map_err(|e| e.to_string())
}

/// Downloads the server JAR (and runs MCJars installation steps when needed) into `dest_dir`.
/// Returns the server JAR filename.
pub async fn download_server_jar(
    engine: ServerEngine,
    mc_version: &str,
    dest_dir: &Path,
) -> Result<String, String> {
    tokio::fs::create_dir_all(dest_dir)
        .await
        .map_err(|e| e.to_string())?;
    let http = http_client()?;
    match engine {
        ServerEngine::Vanilla => {
            let manifest: serde_json::Value = http
                .get(aqua::MOJANG_MANIFEST_URL)
                .send()
                .await
                .map_err(|e| e.to_string())?
                .error_for_status()
                .map_err(|e| e.to_string())?
                .json()
                .await
                .map_err(|e| e.to_string())?;
            let entry_url = manifest["versions"]
                .as_array()
                .and_then(|arr| arr.iter().find(|v| v["id"].as_str() == Some(mc_version)))
                .and_then(|v| v["url"].as_str())
                .ok_or("Versión no encontrada en Mojang")?;
            let detail: serde_json::Value = http
                .get(entry_url)
                .send()
                .await
                .map_err(|e| e.to_string())?
                .error_for_status()
                .map_err(|e| e.to_string())?
                .json()
                .await
                .map_err(|e| e.to_string())?;
            let dl_url = detail["downloads"]["server"]["url"]
                .as_str()
                .ok_or("Esta versión de Mojang no incluye server.jar")?;
            download_file(&http, dl_url, &dest_dir.join("server.jar"), None).await?;
            Ok("server.jar".into())
        }
        ServerEngine::Paper => {
            let builds: serde_json::Value = http
                .get(format!(
                    "https://fill.papermc.io/v3/projects/paper/versions/{mc_version}/builds"
                ))
                .send()
                .await
                .map_err(|e| e.to_string())?
                .error_for_status()
                .map_err(|e| format!("Sin builds de Paper para {mc_version}: {e}"))?
                .json()
                .await
                .map_err(|e| e.to_string())?;
            let dl = &builds
                .as_array()
                .and_then(|a| a.first())
                .ok_or("No hay builds de Paper")?["downloads"]["server:default"];
            let name = dl["name"].as_str().unwrap_or("paper.jar").to_owned();
            let url = dl["url"]
                .as_str()
                .ok_or("Build de Paper sin URL de descarga")?;
            let safe = safe_relative_path(&name)?;
            download_file(&http, url, &dest_dir.join(&safe), None).await?;
            Ok(name)
        }
        ServerEngine::Purpur => {
            let info: serde_json::Value = http
                .get(format!("https://api.purpurmc.org/v2/purpur/{mc_version}"))
                .send()
                .await
                .map_err(|e| e.to_string())?
                .error_for_status()
                .map_err(|e| format!("Sin builds de Purpur para {mc_version}: {e}"))?
                .json()
                .await
                .map_err(|e| e.to_string())?;
            let build = info["builds"]["latest"]
                .as_str()
                .ok_or("Build de Purpur no disponible")?;
            let filename = format!("purpur-{mc_version}-{build}.jar");
            let url = format!("https://api.purpurmc.org/v2/purpur/{mc_version}/{build}/download");
            download_file(&http, &url, &dest_dir.join(&filename), None).await?;
            Ok(filename)
        }
        other => {
            let ty = other.mcjars_id().ok_or("Motor no soportado")?;
            let url = format!("https://mcjars.app/api/v3/builds/types/{ty}/versions/{mc_version}/latest");
            let data: serde_json::Value = http
                .get(&url)
                .send()
                .await
                .map_err(|e| e.to_string())?
                .error_for_status()
                .map_err(|e| format!("Sin builds de {} para {mc_version}: {e}", other.label()))?
                .json()
                .await
                .map_err(|e| e.to_string())?;
            let build = &data["build"];
            let mut jar_name = "server.jar".to_owned();
            if let Some(steps_groups) = build["installation"].as_array() {
                for group in steps_groups {
                    if let Some(steps) = group.as_array() {
                        for step in steps {
                            match step["type"].as_str() {
                                Some("download") => {
                                    let f = step["file"].as_str().ok_or("Paso sin archivo")?;
                                    let u = step["url"].as_str().ok_or("Paso sin URL")?;
                                    let sha256 = step["sha256"].as_str();
                                    let rel = safe_relative_path(f)?;
                                    if f.ends_with(".jar") && !f.contains('/') {
                                        jar_name = f.to_owned();
                                    }
                                    download_file(&http, u, &dest_dir.join(rel), sha256).await?;
                                }
                                Some("unzip") => {
                                    let f = step["file"].as_str().ok_or("Unzip sin archivo")?;
                                    let loc = step["location"].as_str().unwrap_or(".");
                                    let zip_path = dest_dir.join(safe_relative_path(f)?);
                                    let target_base = if loc == "." || loc.is_empty() {
                                        dest_dir.to_path_buf()
                                    } else {
                                        dest_dir.join(safe_relative_path(loc)?)
                                    };
                                    let file = std::fs::File::open(&zip_path).map_err(|e| e.to_string())?;
                                    let mut archive = zip::ZipArchive::new(file).map_err(|e| e.to_string())?;
                                    for i in 0..archive.len() {
                                        let mut entry = archive.by_index(i).map_err(|e| e.to_string())?;
                                        let name = entry.name().map_err(|e| e.to_string())?.to_owned();
                                        let rel = safe_relative_path(&name)?;
                                        let out = target_base.join(rel);
                                        if entry.is_dir() {
                                            std::fs::create_dir_all(&out).map_err(|e| e.to_string())?;
                                        } else {
                                            if let Some(p) = out.parent() {
                                                std::fs::create_dir_all(p).map_err(|e| e.to_string())?;
                                            }
                                            let mut bytes = Vec::new();
                                            entry.by_ref().take(128 * 1024 * 1024).read_to_end(&mut bytes).map_err(|e| e.to_string())?;
                                            std::fs::write(&out, &bytes).map_err(|e| e.to_string())?;
                                        }
                                    }
                                }
                                Some("remove") => {
                                    if let Some(loc) = step["location"].as_str()
                                        && let Ok(rel) = safe_relative_path(loc)
                                    {
                                        let target = dest_dir.join(rel);
                                        if target.is_file() {
                                            let _ = std::fs::remove_file(target);
                                        } else if target.is_dir() {
                                            let _ = std::fs::remove_dir_all(target);
                                        }
                                    }
                                }
                                _ => {}
                            }
                        }
                    }
                }
            }
            Ok(jar_name)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strip_codes_and_parse_address() {
        assert_eq!(strip_color_codes("§aHello §lWorld§r!"), "Hello World!");
        assert_eq!(parse_address("mc.hypixel.net").unwrap(), ("mc.hypixel.net".into(), 25565));
        assert_eq!(parse_address("play.test:25577").unwrap(), ("play.test".into(), 25577));
        assert!(parse_address("bad host/path").is_err());
        assert!(parse_address("host:0").is_err());
    }

    #[test]
    fn packet_framing_and_safe_paths() {
        let pkt = framed_packet(vec![0x00]);
        assert_eq!(pkt, vec![0x01, 0x00]);
        assert!(safe_relative_path("../evil.jar").is_err());
        assert_eq!(safe_relative_path("plugins/test.jar").unwrap(), PathBuf::from("plugins/test.jar"));
        assert_eq!(PUBLIC_DIRECTORY.len(), 24);
        assert_eq!(ServerEngine::ALL.len(), 11);
    }
}
