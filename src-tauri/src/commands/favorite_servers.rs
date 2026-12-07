//! Servidores favoritos: una lista guardada de direcciones con su estado en
//! vivo (si responde, MOTD, jugadores, versión, latencia) vía el "Server List
//! Ping" estándar de Minecraft — el mismo que usa la pantalla de Multijugador
//! del juego, sin depender de ningún servicio de terceros.

use crate::core::PathManager;
use base64::{engine::general_purpose::STANDARD, Engine};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::time::{Duration, Instant};
use tauri::command;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

const DEFAULT_PORT: u16 = 25565;
const CONNECT_TIMEOUT: Duration = Duration::from_secs(4);
const IO_TIMEOUT: Duration = Duration::from_secs(4);
const MAX_RESPONSE_BYTES: usize = 2 * 1024 * 1024;
const MAX_FAVORITES: usize = 50;
static MUTATION: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct FavoriteServer {
    pub id: String,
    pub name: String,
    pub address: String,
}

fn favorites_path() -> PathBuf {
    PathManager::get()
        .get_settings_dir()
        .join("favorite_servers.tfl")
}

async fn load_favorites() -> Vec<FavoriteServer> {
    match tokio::fs::read_to_string(favorites_path()).await {
        Ok(raw) => serde_json::from_str(&raw).unwrap_or_default(),
        Err(_) => Vec::new(),
    }
}

async fn save_favorites(list: &[FavoriteServer]) -> Result<(), String> {
    let json = serde_json::to_string_pretty(list).map_err(|e| e.to_string())?;
    let path = favorites_path();
    let tmp = path.with_extension("tmp");
    tokio::fs::write(&tmp, json)
        .await
        .map_err(|e| e.to_string())?;
    tokio::fs::rename(tmp, path)
        .await
        .map_err(|e| e.to_string())
}

async fn load_for_mutation() -> Result<Vec<FavoriteServer>, String> {
    match tokio::fs::read_to_string(favorites_path()).await {
        Ok(raw) => serde_json::from_str(&raw)
            .map_err(|_| "No se pudo leer la lista de favoritos. El archivo se conservó.".into()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(vec![]),
        Err(e) => Err(e.to_string()),
    }
}

/// `host` o `host:puerto` → (host, puerto). Solo caracteres de nombre de
/// host: la dirección termina en una conexión TCP saliente, no debe poder
/// llevar nada raro.
pub(crate) fn parse_address(address: &str) -> Result<(String, u16), String> {
    let address = address.trim();
    if let Ok(ip) = address.parse::<std::net::Ipv6Addr>() {
        return Ok((ip.to_string(), DEFAULT_PORT));
    }
    if let Some(rest) = address.strip_prefix('[') {
        let (host, suffix) = rest.split_once(']').ok_or("Dirección IPv6 inválida")?;
        let ip = host
            .parse::<std::net::Ipv6Addr>()
            .map_err(|_| "Dirección IPv6 inválida")?;
        let port = if suffix.is_empty() {
            DEFAULT_PORT
        } else {
            suffix
                .strip_prefix(':')
                .and_then(|p| p.parse::<u16>().ok())
                .filter(|p| *p > 0)
                .ok_or("El puerto de la dirección no es válido")?
        };
        return Ok((ip.to_string(), port));
    }
    let (host, port) = match address.rsplit_once(':') {
        Some((h, p)) => (
            h,
            p.parse::<u16>()
                .map_err(|_| "El puerto de la dirección no es válido".to_string())?,
        ),
        None => (address, DEFAULT_PORT),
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

fn normalize_address(address: &str) -> Result<(String, String), String> {
    let (host, port) = parse_address(address)?;
    let address = if host.contains(':') {
        format!("[{host}]:{port}")
    } else if port == DEFAULT_PORT {
        host.clone()
    } else {
        format!("{host}:{port}")
    };
    Ok((host, address))
}

#[command]
pub async fn get_favorite_servers() -> Vec<FavoriteServer> {
    load_favorites().await
}

#[command]
pub async fn add_favorite_server(name: String, address: String) -> Result<FavoriteServer, String> {
    let _guard = MUTATION.lock().await;
    let (host, normalized) = normalize_address(&address)?;
    let name = name.trim();
    let name = if name.is_empty() { host.as_str() } else { name };
    let name: String = name.chars().take(40).collect();

    let mut list = load_for_mutation().await?;
    if list
        .iter()
        .any(|f| f.address.eq_ignore_ascii_case(&normalized))
    {
        return Err("Ese servidor ya está en favoritos".into());
    }
    if list.len() >= MAX_FAVORITES {
        return Err(format!("Máximo {MAX_FAVORITES} servidores favoritos"));
    }
    let entry = FavoriteServer {
        id: uuid::Uuid::new_v4().to_string(),
        name,
        address: normalized,
    };
    list.push(entry.clone());
    save_favorites(&list).await?;
    Ok(entry)
}

#[command]
pub async fn update_favorite_server(
    id: String,
    name: String,
    address: String,
) -> Result<FavoriteServer, String> {
    let _guard = MUTATION.lock().await;
    let (host, address) = normalize_address(&address)?;
    let mut list = load_for_mutation().await?;
    if list
        .iter()
        .any(|f| f.id != id && f.address.eq_ignore_ascii_case(&address))
    {
        return Err("Ese servidor ya está en favoritos".into());
    }
    let entry = list
        .iter_mut()
        .find(|f| f.id == id)
        .ok_or("No se encontró ese favorito")?;
    entry.address = address;
    entry.name = if name.trim().is_empty() {
        host
    } else {
        name.trim().chars().take(40).collect()
    };
    let saved = entry.clone();
    save_favorites(&list).await?;
    Ok(saved)
}

#[command]
pub async fn remove_favorite_server(id: String) -> Result<(), String> {
    let _guard = MUTATION.lock().await;
    let mut list = load_for_mutation().await?;
    list.retain(|f| f.id != id);
    save_favorites(&list).await
}

// ── Server List Ping ────────────────────────────────────────────────────────

#[derive(Debug, Serialize, Default)]
pub struct ServerStatus {
    pub favicon: Option<String>,
    pub online: bool,
    pub motd: Option<String>,
    pub players_online: Option<u32>,
    pub players_max: Option<u32>,
    pub version: Option<String>,
    pub latency_ms: Option<u64>,
}

fn write_varint(buf: &mut Vec<u8>, value: i32) {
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

fn framed(payload: Vec<u8>) -> Vec<u8> {
    let mut out = Vec::with_capacity(payload.len() + 5);
    write_varint(&mut out, payload.len() as i32);
    out.extend(payload);
    out
}

/// Saca los códigos de color `§x` del MOTD.
fn strip_color_codes(text: &str) -> String {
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

/// El MOTD llega como string o como componente de texto con `extra` anidado.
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

fn server_icon(status: &serde_json::Value) -> Option<String> {
    let data = status.get("favicon")?.as_str()?;
    if data.len() > 24 * 1024 {
        return None;
    }
    let png = STANDARD
        .decode(data.strip_prefix("data:image/png;base64,")?)
        .ok()?;
    // Java server icons are 64 by 64 PNGs. Restrict both the media type and dimensions.
    let header = b"\x89PNG\r\n\x1a\n\x00\x00\x00\x0dIHDR\x00\x00\x00\x40\x00\x00\x00\x40";
    png.starts_with(header).then(|| data.to_owned())
}

async fn ping_inner(host: &str, port: u16) -> Result<ServerStatus, String> {
    let mut stream = tokio::time::timeout(CONNECT_TIMEOUT, TcpStream::connect((host, port)))
        .await
        .map_err(|_| "Tiempo de conexión agotado".to_string())?
        .map_err(|e| e.to_string())?;

    // Handshake (siguiente estado = status) + pedido de status.
    let mut handshake = Vec::new();
    write_varint(&mut handshake, 0x00);
    write_varint(&mut handshake, 765);
    write_varint(&mut handshake, host.len() as i32);
    handshake.extend_from_slice(host.as_bytes());
    handshake.extend_from_slice(&port.to_be_bytes());
    write_varint(&mut handshake, 1);
    let mut request = framed(handshake);
    request.extend(framed(vec![0x00]));
    stream
        .write_all(&request)
        .await
        .map_err(|e| e.to_string())?;

    let response = tokio::time::timeout(IO_TIMEOUT, async {
        let _packet_len = read_varint(&mut stream).await?;
        let packet_id = read_varint(&mut stream).await?;
        if packet_id != 0x00 {
            return Err("Respuesta inesperada del servidor".to_string());
        }
        let json_len = read_varint(&mut stream).await?;
        if json_len < 0 || json_len as usize > MAX_RESPONSE_BYTES {
            return Err("Respuesta demasiado grande".to_string());
        }
        let mut json = vec![0u8; json_len as usize];
        stream
            .read_exact(&mut json)
            .await
            .map_err(|e| e.to_string())?;
        Ok(json)
    })
    .await
    .map_err(|_| "El servidor no respondió".to_string())??;

    let parsed: serde_json::Value = serde_json::from_slice(&response).map_err(|e| e.to_string())?;

    // Latencia: ida y vuelta de un ping aparte. Si falla no importa, el
    // resto del estado ya está.
    let mut latency_ms = None;
    let mut ping = Vec::new();
    write_varint(&mut ping, 0x01);
    ping.extend_from_slice(&0i64.to_be_bytes());
    let started = Instant::now();
    if stream.write_all(&framed(ping)).await.is_ok() {
        let pong = tokio::time::timeout(IO_TIMEOUT, async {
            if read_varint(&mut stream).await? != 9 || read_varint(&mut stream).await? != 0x01 {
                return Ok::<bool, String>(false);
            }
            let mut payload = [0u8; 8];
            stream
                .read_exact(&mut payload)
                .await
                .map_err(|e| e.to_string())?;
            Ok(payload == 0i64.to_be_bytes())
        })
        .await;
        if matches!(pong, Ok(Ok(true))) {
            latency_ms = Some(started.elapsed().as_millis() as u64);
        }
    }

    Ok(ServerStatus {
        online: true,
        favicon: server_icon(&parsed),
        motd: parsed
            .get("description")
            .map(|d| {
                strip_color_codes(&flatten_description(d))
                    .trim()
                    .to_string()
            })
            .filter(|m| !m.is_empty()),
        players_online: parsed
            .pointer("/players/online")
            .and_then(|v| v.as_u64())
            .map(|v| v as u32),
        players_max: parsed
            .pointer("/players/max")
            .and_then(|v| v.as_u64())
            .map(|v| v as u32),
        version: parsed
            .pointer("/version/name")
            .and_then(|v| v.as_str())
            .map(|v| strip_color_codes(v)),
        latency_ms,
    })
}

/// Estado actual de un servidor. Un servidor caído o que no responde NO es un
/// error: devuelve `online: false`, así la lista puede mostrarlo apagado.
#[command]
pub async fn ping_server(address: String) -> Result<ServerStatus, String> {
    let (host, port) = parse_address(&address)?;
    Ok(ping_inner(&host, port).await.unwrap_or_default())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::net::TcpListener;

    #[test]
    fn parse_address_defaults_and_validates() {
        assert_eq!(
            parse_address("play.example.com").unwrap(),
            ("play.example.com".into(), 25565)
        );
        assert_eq!(
            parse_address(" mc.test:25566 ").unwrap(),
            ("mc.test".into(), 25566)
        );
        assert!(parse_address("").is_err());
        assert!(parse_address("host with space").is_err());
        assert!(parse_address("host:notaport").is_err());
        assert!(parse_address("host:0").is_err());
        assert!(parse_address("a/b").is_err());
    }

    #[test]
    fn motd_is_flattened_and_color_codes_stripped() {
        let v: serde_json::Value =
            serde_json::from_str(r#"{"text":"§aHola ","extra":[{"text":"mundo"},"!"]}"#).unwrap();
        assert_eq!(strip_color_codes(&flatten_description(&v)), "Hola mundo!");
        let plain = serde_json::Value::String("§6Solo texto".into());
        assert_eq!(
            strip_color_codes(&flatten_description(&plain)),
            "Solo texto"
        );
    }

    #[test]
    fn varint_roundtrip_bytes() {
        let mut buf = Vec::new();
        write_varint(&mut buf, 300);
        assert_eq!(buf, vec![0xAC, 0x02]);
        let mut neg = Vec::new();
        write_varint(&mut neg, -1);
        assert_eq!(neg, vec![0xFF, 0xFF, 0xFF, 0xFF, 0x0F]);
    }

    #[tokio::test]
    async fn ping_talks_the_real_protocol() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        tokio::spawn(async move {
            let (mut s, _) = listener.accept().await.unwrap();
            // handshake + pedido de status
            for _ in 0..2 {
                let len = read_varint(&mut s).await.unwrap();
                let mut buf = vec![0u8; len as usize];
                s.read_exact(&mut buf).await.unwrap();
            }
            let json = r#"{"version":{"name":"1.20.1","protocol":763},"players":{"max":20,"online":3},"description":{"text":"§aHola ","extra":[{"text":"mundo"}]}}"#;
            let mut payload = Vec::new();
            write_varint(&mut payload, 0);
            write_varint(&mut payload, json.len() as i32);
            payload.extend_from_slice(json.as_bytes());
            s.write_all(&framed(payload)).await.unwrap();
            // ping -> pong (mismo id 0x01 + mismo payload)
            let len = read_varint(&mut s).await.unwrap();
            let mut buf = vec![0u8; len as usize];
            s.read_exact(&mut buf).await.unwrap();
            s.write_all(&framed(buf)).await.unwrap();
        });

        let status = ping_inner("127.0.0.1", port).await.unwrap();
        assert!(status.online);
        assert_eq!(status.motd.as_deref(), Some("Hola mundo"));
        assert_eq!(status.players_online, Some(3));
        assert_eq!(status.players_max, Some(20));
        assert_eq!(status.version.as_deref(), Some("1.20.1"));
        assert!(status.latency_ms.is_some());
    }

    #[tokio::test]
    async fn ping_to_closed_port_is_offline_not_an_error() {
        // Puerto efímero recién liberado: nadie escucha.
        let port = {
            let l = TcpListener::bind("127.0.0.1:0").await.unwrap();
            l.local_addr().unwrap().port()
        };
        let status = ping_server(format!("127.0.0.1:{port}")).await.unwrap();
        assert!(!status.online);
    }
}
