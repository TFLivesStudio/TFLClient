//! Comandos Tauri para instancias de servidor Minecraft — crear, lanzar,
//! consola interactiva, worlds y un file manager genérico scoped a la
//! carpeta de la instancia. Todo lo que es "descargar el jar" vive en
//! `services::server_downloads`, el ciclo de vida del proceso en
//! `services::server_process` — este archivo es la capa fina que el
//! frontend invoca.
use crate::core::HTTP;
use crate::services::instance_manager::{self, InstanceData, ServerType};
use crate::services::{playit_tunnel, server_downloads, server_process};
use aqua::path_security::safe_join;
use serde::Serialize;
use std::time::Duration;
use tauri::command;

#[command]
pub async fn get_server_versions(server_type: String) -> Result<Vec<String>, String> {
    let kind = ServerType::parse(&server_type)
        .ok_or_else(|| format!("Tipo de servidor desconocido: {server_type}"))?;
    server_downloads::list_server_versions(kind).await
}

#[derive(Debug, Serialize)]
pub struct ServerConnectionInfo {
    pub local_ip: Option<String>,
    pub public_ip: Option<String>,
    pub port: u16,
    /// true si TFL Client logró abrir el puerto solo en el router (UPnP) —
    /// si es false, `public_ip` funciona igual pero quien se conecte desde
    /// afuera de la red va a necesitar que se abra el puerto a mano.
    pub port_forwarded: bool,
    /// Dirección de un túnel playit.gg (si el usuario vinculó su cuenta) —
    /// funciona siempre, sin depender de UPnP ni del router. Cuando está
    /// presente, la UI la muestra como opción preferida sobre la IP pública.
    pub tunnel_address: Option<String>,
}

/// IP pública de esta conexión a internet — la única forma real de que
/// alguien fuera de la red local sepa a qué dirección conectarse. Se le
/// pregunta a un servicio externo porque no hay forma de "leerla" del
/// sistema operativo (a diferencia de la LAN, que sí sale de una interfaz
/// local). Timeout corto y sin reintento: si no hay internet o el servicio
/// no responde, se muestra solo la LAN en vez de trabar la UI.
async fn fetch_public_ip() -> Option<String> {
    let resp = HTTP
        .get("https://api.ipify.org")
        .timeout(Duration::from_secs(4))
        .send()
        .await
        .ok()?
        .error_for_status()
        .ok()?;
    let ip = resp.text().await.ok()?;
    let ip = ip.trim();
    (!ip.is_empty()).then(|| ip.to_string())
}

/// IP de la máquina en la red local — no hay forma portable de "preguntarle
/// al SO" directo, así que se usa el truco estándar: abrir un socket UDP
/// "conectado" a una IP externa cualquiera (8.8.8.8, no hace falta que
/// responda ni que la red tenga salida a internet) y leer qué interfaz
/// local eligió el propio SO para esa ruta — es la misma IP que usaría
/// para cualquier tráfico saliente real, sin mandar un solo byte.
fn detect_local_ip() -> Option<String> {
    use std::net::UdpSocket;
    let socket = UdpSocket::bind("0.0.0.0:0").ok()?;
    socket.connect("8.8.8.8:80").ok()?;
    socket.local_addr().ok().map(|addr| addr.ip().to_string())
}

/// Minecraft escribe server.properties recién en el primer arranque (no al
/// descargar el jar), así que hasta ese momento no existe — se devuelve el
/// default real de Mojang (25565) en vez de fallar, es lo que igual va a
/// terminar usando la primera vez que se inicie.
pub(crate) async fn read_server_port(instance_dir: &std::path::Path) -> u16 {
    let path = instance_dir.join("server.properties");
    let Ok(content) = tokio::fs::read_to_string(&path).await else {
        return 25565;
    };
    crate::services::server_ports::configured(&content)
        .ok()
        .and_then(|ports| ports.first().map(|port| port.number))
        .unwrap_or(25565)
}

#[command]
pub async fn get_server_connection_info(
    instance_name: String,
) -> Result<ServerConnectionInfo, String> {
    let instance = instance_manager::get_instance(&instance_name).await?;
    if instance.server_type.is_none() {
        return Err("Esta instancia no es un servidor".into());
    }
    let port = read_server_port(&instance.dir()).await;
    let public_ip = fetch_public_ip().await;

    let tunnel_address =
        if server_process::is_server_running(&instance_name) && playit_tunnel::is_linked().await {
            match playit_tunnel::ensure_tunnel_address(port).await {
                Ok(addr) => Some(addr),
                Err(e) => {
                    tracing::warn!("playit.gg: no se pudo obtener la dirección del túnel: {e}");
                    None
                }
            }
        } else {
            None
        };

    Ok(ServerConnectionInfo {
        local_ip: detect_local_ip(),
        public_ip,
        port,
        port_forwarded: server_process::is_port_forwarded(&instance_name),
        tunnel_address,
    })
}

#[command]
pub async fn create_server_instance(
    name: String,
    mc_version: String,
    server_type: String,
    port: Option<u16>,
    accept_eula: Option<bool>,
    max_memory: Option<u32>,
) -> Result<InstanceData, String> {
    let kind = ServerType::parse(&server_type).ok_or("Tipo de servidor desconocido")?;
    crate::services::server_tasks::create(
        name,
        mc_version,
        kind,
        port,
        accept_eula == Some(true),
        max_memory,
    )
    .await
}

#[command]
pub async fn list_server_tasks() -> Vec<crate::services::server_tasks::ServerTask> {
    crate::services::server_tasks::list().await
}
#[command]
pub async fn cancel_server_task(id: String) -> Result<(), String> {
    crate::services::server_tasks::cancel(&id).await
}
#[command]
pub async fn retry_server_task(id: String) -> Result<(), String> {
    crate::services::server_tasks::retry(&id).await
}
#[command]
pub async fn accept_server_eula(instance_name: String) -> Result<(), String> {
    let _guard = crate::services::content::mutation_lock(&instance_name).await;
    let data = instance_manager::get_instance(&instance_name).await?;
    if data.server_type.is_none() {
        return Err("Esta instancia no es un servidor".into());
    }
    if server_process::is_server_running(&instance_name) {
        return Err("Detén el servidor antes de cambiar la EULA".into());
    }
    let path = safe_join(&data.dir(), "eula.txt")?;
    tokio::fs::write(
        path,
        "# Aceptación explícita del usuario en TFL Client\neula=true\n",
    )
    .await
    .map_err(|e| e.to_string())
}

#[command]
pub async fn launch_server(instance_name: String) -> Result<(), String> {
    server_process::launch_server(instance_name).await
}

#[command]
pub async fn export_server(instance_name: String) -> Result<String, String> {
    crate::services::instance_archive::create(instance_name, true).await
}

#[command]
pub async fn stop_server(instance_name: String) -> Result<(), String> {
    server_process::stop_server(instance_name).await
}

#[command]
pub async fn send_server_command(instance_name: String, command: String) -> Result<(), String> {
    server_process::send_command(instance_name, command).await
}

#[command]
pub fn is_server_running(instance_name: String) -> bool {
    server_process::is_server_running(&instance_name)
}

// ─── Worlds ─────────────────────────────────────────────────────────────

#[derive(Debug, Serialize)]
pub struct WorldInfo {
    pub name: String,
    pub size_bytes: u64,
}

/// Compatibility route; all world paths and mutations use the same service.
#[command]
pub async fn list_server_worlds(instance_name: String) -> Result<Vec<WorldInfo>, String> {
    let worlds = crate::commands::worlds::list_instance_worlds(instance_name).await?;
    worlds.into_iter().filter(|world| !world.missing).map(|world| Ok(WorldInfo {
        name: world.name,
        size_bytes: world.size_bytes.ok_or("No se pudo medir un mundo; consulta sus detalles para ver el error de lectura.")?,
    })).collect()
}

#[command]
pub async fn delete_server_world(instance_name: String, world_name: String) -> Result<(), String> {
    crate::commands::worlds::delete_instance_world(instance_name, world_name).await
}
// ─── File manager (genérico, scoped a la carpeta de la instancia) ───────

#[derive(Debug, Serialize)]
pub struct FileEntry {
    pub name: String,
    pub is_dir: bool,
    pub size_bytes: u64,
}

#[command]
pub async fn list_instance_dir(
    instance_name: String,
    subpath: String,
) -> Result<Vec<FileEntry>, String> {
    let instance = instance_manager::get_instance(&instance_name).await?;
    let dir = safe_join(&instance.dir(), &subpath)?;
    let mut out = Vec::new();
    let mut entries = tokio::fs::read_dir(&dir).await.map_err(|e| e.to_string())?;
    while let Ok(Some(entry)) = entries.next_entry().await {
        let Ok(meta) = entry.metadata().await else {
            continue;
        };
        out.push(FileEntry {
            name: entry.file_name().to_string_lossy().to_string(),
            is_dir: meta.is_dir(),
            size_bytes: if meta.is_dir() { 0 } else { meta.len() },
        });
    }
    out.sort_by(|a, b| b.is_dir.cmp(&a.is_dir).then(a.name.cmp(&b.name)));
    Ok(out)
}

// 2 MiB — un archivo de texto de configuración nunca llega ni cerca; evita
// que alguien abra por error un mundo/jar de gigabytes y tire el launcher
// abajo intentando cargarlo entero como UTF-8 en memoria.
const MAX_TEXT_FILE_SIZE: u64 = 2 * 1024 * 1024;

#[command]
pub async fn read_instance_text_file(
    instance_name: String,
    subpath: String,
) -> Result<String, String> {
    let instance = instance_manager::get_instance(&instance_name).await?;
    let path = safe_join(&instance.dir(), &subpath)?;
    let meta = tokio::fs::metadata(&path)
        .await
        .map_err(|e| e.to_string())?;
    if meta.len() > MAX_TEXT_FILE_SIZE {
        return Err("El archivo es demasiado grande para editar aquí (más de 2 MB)".into());
    }
    tokio::fs::read_to_string(&path)
        .await
        .map_err(|_| "No se pudo leer como texto — ¿es un archivo binario?".to_string())
}

#[command]
pub async fn write_instance_text_file(
    instance_name: String,
    subpath: String,
    content: String,
) -> Result<(), String> {
    let _guard = crate::services::content::mutation_lock(&instance_name).await;
    let _port_guard = crate::services::server_ports::CREATION.lock().await;
    crate::services::worlds::ensure_stopped(&instance_name)?;
    let instance = instance_manager::get_instance(&instance_name).await?;
    if instance.server_type.is_none() {
        return Err("El administrador de archivos corresponde a servidores".into());
    }
    if content.len() > MAX_TEXT_FILE_SIZE as usize {
        return Err("El archivo supera el tamaño permitido".into());
    }
    let path = safe_join(&instance.dir(), &subpath)?;
    if path == instance.dir().join("server.properties")
        || path
            .file_name()
            .is_some_and(|name| name.eq_ignore_ascii_case("server.properties"))
    {
        crate::services::server_ports::check_reserved(&instance_name, &content).await?;
    }
    if path == instance.dir().join("instance.tfl.json")
        || instance
            .server_jar
            .as_ref()
            .is_some_and(|jar| path == instance.dir().join(jar))
    {
        return Err("Usa las acciones de la instancia para modificar ese archivo".into());
    }
    crate::services::selection::installer::ensure_personal_path(&instance.dir(), &subpath)?;
    let parent = path.parent().ok_or("Ruta de configuración inválida")?;
    let temp = parent.join(format!(".tfl-edit-{}.tmp", uuid::Uuid::new_v4()));
    let result = async {
        use tokio::io::AsyncWriteExt;
        let mut file = tokio::fs::OpenOptions::new()
            .create_new(true)
            .write(true)
            .open(&temp)
            .await?;
        file.write_all(content.as_bytes()).await?;
        file.sync_all().await?;
        drop(file);
        tokio::fs::rename(&temp, &path).await
    }
    .await;
    if result.is_err() {
        let _ = tokio::fs::remove_file(temp).await;
    }
    result.map_err(|e| e.to_string())
}

#[command]
pub async fn delete_instance_path(instance_name: String, subpath: String) -> Result<(), String> {
    let _guard = crate::services::content::mutation_lock(&instance_name).await;
    crate::services::worlds::ensure_stopped(&instance_name)?;
    let instance = instance_manager::get_instance(&instance_name).await?;
    if instance.server_type.is_none() {
        return Err("El administrador de archivos corresponde a servidores".into());
    }
    if subpath.trim_matches(['/', '\\']).is_empty()
        || subpath.eq_ignore_ascii_case("server.properties")
        || subpath.eq_ignore_ascii_case("instance.tfl.json")
        || instance
            .server_jar
            .as_deref()
            .is_some_and(|jar| subpath.eq_ignore_ascii_case(jar))
    {
        return Err("Usa las acciones de la instancia para modificar ese archivo".into());
    }
    crate::services::selection::installer::ensure_personal_path(&instance.dir(), &subpath)?;
    let path = safe_join(&instance.dir(), &subpath)?;
    let meta = tokio::fs::metadata(&path)
        .await
        .map_err(|e| e.to_string())?;
    if meta.is_dir() {
        tokio::fs::remove_dir_all(&path)
            .await
            .map_err(|e| e.to_string())
    } else {
        tokio::fs::remove_file(&path)
            .await
            .map_err(|e| e.to_string())
    }
}

#[command]
pub async fn create_instance_dir(instance_name: String, subpath: String) -> Result<(), String> {
    let _guard = crate::services::content::mutation_lock(&instance_name).await;
    crate::services::worlds::ensure_stopped(&instance_name)?;
    let instance = instance_manager::get_instance(&instance_name).await?;
    if instance.server_type.is_none() {
        return Err("El administrador de archivos corresponde a servidores".into());
    }
    crate::services::selection::installer::ensure_personal_path(&instance.dir(), &subpath)?;
    let path = safe_join(&instance.dir(), &subpath)?;
    tokio::fs::create_dir_all(&path)
        .await
        .map_err(|e| e.to_string())
}
