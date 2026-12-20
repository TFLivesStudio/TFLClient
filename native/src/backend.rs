//! Native application boundary: GPUI never performs network or disk I/O in render().
use crate::model::{self, Instance, Loader, Preferences, Store};
use aqua::{DownloadManager, FabricBatch, ForgeBatch, JreBatch, JreProviderChain, NeoForgeBatch, QuiltBatch, DownloadProgress};
use launchwerk::{LaunchConfig, Launchwerk, models::VersionManifest};
use async_channel::{Receiver, Sender};
use std::{path::PathBuf, sync::{Arc, atomic::{AtomicBool, Ordering}}, time::{Duration, Instant}};

pub enum Command {
    Refresh,
    Create { name: String, version: String, loader: Loader, loader_version: String },
    SavePreferences(Preferences),
    UpdateInstance { name: String, new_name: String, memory: Option<u32> },
    ArchiveInstance(String),
    ListContent(String, crate::content::Kind),
    AddContent(String, crate::content::Kind, Vec<PathBuf>),
    ToggleContent(String, crate::content::Kind, String),
    ArchiveContent(String, crate::content::Kind, String),
    OpenContentFolder(String, crate::content::Kind),
    Launch(String),
    Stop,
    LoginMicrosoft,
    CancelLogin,
    LogoutMicrosoft,
    OpenFolder(Option<String>),
}
pub enum Event {
    Ready { instances: Vec<Instance>, prefs: Preferences, path: String },
    Instances(Vec<Instance>),
    Preferences(Preferences),
    Notice(String),
    Error(String),
    Busy(String),
    Progress { label: String, current: u64, total: u64 },
    Running(String),
    Log(String),
    Idle(String),
    AuthDevice { code: String, url: String },
    AuthAccount(Option<String>),
    Content { instance: String, kind: crate::content::Kind, items: Vec<crate::content::Item> },
}
type Result<T> = std::result::Result<T, String>;
fn err(e: impl std::fmt::Display) -> String { e.to_string() }

pub fn start() -> (Sender<Command>, Receiver<Event>, Arc<AtomicBool>) {
    let (commands, rx) = async_channel::bounded(16);
    let (tx, events) = async_channel::bounded(256);
    let cancel = Arc::new(AtomicBool::new(false));
    let worker_cancel = cancel.clone();
    std::thread::spawn(move || {
        let runtime = match tokio::runtime::Builder::new_multi_thread().worker_threads(2).enable_all().build() {
            Ok(rt) => rt,
            Err(e) => { let _ = tx.send_blocking(Event::Error(err(e))); return; }
        };
        runtime.block_on(async move {
            if let Err(e) = run(&rx, &tx, &worker_cancel).await { let _ = tx.send(Event::Error(e)).await; }
        });
    });
    (commands, events, cancel)
}

async fn run(rx: &Receiver<Command>, tx: &Sender<Event>, cancel: &AtomicBool) -> Result<()> {
    let store = Store::preview()?;
    // Prevent two native previews from modifying the same profile.
    let lock = std::fs::OpenOptions::new().read(true).write(true).create(true).truncate(false)
        .open(store.root.join("preview.lock")).map_err(err)?;
    fs2::FileExt::try_lock_exclusive(&lock).map_err(|_| "Ya hay una vista previa utilizando este perfil".to_string())?;
    let mut prefs = store.prefs()?;
    let launcher = Launchwerk::new(store.shared());
    let mut session: Option<crate::auth::Session> = None;
    let _ = tx.send(Event::Ready { instances: store.list()?, prefs: prefs.clone(), path: store.root.display().to_string() }).await;
    while let Ok(cmd) = rx.recv().await {
        let result = match cmd {
            Command::Refresh => refresh(&store, tx).await,
            Command::Create { name, version, loader, loader_version } => {
                let _ = tx.send(Event::Busy("Preparando instancia".into())).await;
                let result = create(&store, name, version, loader, loader_version).await;
                match result {
                    Ok(instance) => {
                        let _ = tx.send(Event::Idle(format!("Instancia creada: {}", instance.name))).await;
                        refresh(&store, tx).await
                    },
                    Err(e) => Err(e),
                }
            },
            Command::SavePreferences(value) => {
                match store.save_prefs(&value) {
                    Ok(()) => { prefs = value; let _ = tx.send(Event::Preferences(prefs.clone())).await; Ok(()) },
                    Err(e) => Err(e),
                }
            },
            Command::UpdateInstance { name, new_name, memory } => {
                match store.update_instance(&name, new_name, memory) {
                    Ok(instance) => {
                        let _ = tx.send(Event::Idle(format!("Instancia guardada: {}", instance.name))).await;
                        refresh(&store, tx).await
                    },
                    Err(e) => Err(e),
                }
            },
            Command::ArchiveInstance(name) => {
                match store.archive_instance(&name) {
                    Ok(path) => {
                        let _ = tx.send(Event::Idle(format!("Instancia archivada en {}", path.display()))).await;
                        refresh(&store, tx).await
                    },
                    Err(e) => Err(e),
                }
            },
            Command::ListContent(name, kind) => content_list(&store, tx, name, kind).await,
            Command::AddContent(name, kind, paths) => {
                let result = crate::content::add(&store, &name, kind, paths);
                match result {
                    Ok(count) => {
                        let _ = tx.send(Event::Idle(format!("{count} archivos añadidos"))).await;
                        content_list(&store, tx, name, kind).await
                    },
                    Err(e) => Err(e),
                }
            },
            Command::ToggleContent(name, kind, content) => match crate::content::toggle(&store, &name, kind, &content) {
                Ok(()) => content_list(&store, tx, name, kind).await,
                Err(e) => Err(e),
            },
            Command::ArchiveContent(name, kind, content) => match crate::content::archive(&store, &name, kind, &content) {
                Ok(()) => content_list(&store, tx, name, kind).await,
                Err(e) => Err(e),
            },
            Command::OpenContentFolder(name, kind) => crate::content::folder(&store, &name, kind).and_then(open_folder),
            Command::OpenFolder(name) => match name {
                Some(name) => store.path(&name).and_then(|p| open_folder(p)),
                None => open_folder(store.root.clone()),
            },
            Command::LoginMicrosoft => {
                let _ = tx.send(Event::Busy("Conectando con Microsoft".into())).await;
                match crate::auth::login(rx, tx).await {
                    Ok(account) => {
                        let username = account.0.username.clone();
                        session = Some(account);
                        let _ = tx.send(Event::AuthAccount(Some(username))).await;
                        let _ = tx.send(Event::Idle("Sesión Microsoft activa (solo en memoria)".into())).await;
                        Ok(())
                    },
                    Err(e) => Err(e),
                }
            },
            Command::LogoutMicrosoft => {
                session = None;
                let _ = tx.send(Event::AuthAccount(None)).await;
                let _ = tx.send(Event::Idle("Cuenta local activa".into())).await;
                Ok(())
            },
            Command::CancelLogin => Ok(()),
            Command::Launch(name) => {
                let result = launch(&store, &launcher, &prefs, &mut session, &name, rx, tx, cancel).await;
                if result.is_ok() { let _ = refresh(&store, tx).await; }
                result
            },
            Command::Stop => Ok(()),
        };
        if let Err(e) = result { let _ = tx.send(Event::Error(e)).await; }
    }
    drop(lock);
    Ok(())
}
async fn content_list(store: &Store, tx: &Sender<Event>, instance: String, kind: crate::content::Kind) -> Result<()> {
    let items = crate::content::list(store, &instance, kind)?;
    let _ = tx.send(Event::Content { instance, kind, items }).await;
    Ok(())
}
async fn refresh(store: &Store, tx: &Sender<Event>) -> Result<()> {
    let _ = tx.send(Event::Instances(store.list()?)).await; Ok(())
}
fn open_folder(path: PathBuf) -> Result<()> {
    if !path.is_dir() { return Err("La carpeta no existe".into()); }
    #[cfg(windows)] let program = "explorer.exe";
    #[cfg(target_os = "macos")] let program = "open";
    #[cfg(all(unix, not(target_os = "macos")))] let program = "xdg-open";
    std::process::Command::new(program).arg(path).spawn().map_err(err)?;
    Ok(())
}
async fn create(store: &Store, name: String, version: String, loader: Loader, loader_version: String) -> Result<Instance> {
    let name = name.trim().to_owned();
    let version = version.trim().to_owned();
    model::validate_name(&name)?;
    model::validate_version(&version)?;
    if store.path(&name)?.exists() { return Err("Ya existe una instancia con este nombre".into()); }
    // Query the real Mojang catalog before creating any folder.
    let client = reqwest::Client::builder().timeout(Duration::from_secs(30)).build().map_err(err)?;
    let catalog: serde_json::Value = client.get(aqua::MOJANG_MANIFEST_URL).send().await.map_err(err)?
        .error_for_status().map_err(err)?.json().await.map_err(err)?;
    if !catalog["versions"].as_array().is_some_and(|v| v.iter().any(|e| e["id"].as_str() == Some(version.as_str()))) {
        return Err("Minecraft no reconoce esa versión".into());
    }
    let chosen = loader_version.trim();
    let lv = match loader {
        Loader::Vanilla => None,
        Loader::Fabric => Some(if chosen.is_empty() { FabricBatch::resolve_latest_loader(&version).await.map_err(err)? } else { chosen.to_owned() }),
        Loader::Quilt => Some(if chosen.is_empty() { QuiltBatch::resolve_latest_loader(&version).await.map_err(err)? } else { chosen.to_owned() }),
        Loader::Forge | Loader::NeoForge => {
            if chosen.is_empty() { return Err("Escribe una versión del loader compatible con Minecraft".into()); }
            Some(chosen.to_owned())
        },
        Loader::OrnitheGen2 => return Err("TFL Selection aún no está migrado".into()),
    };
    if let Some(v) = &lv { model::validate_version(v)?; }
    let id = match loader {
        Loader::Vanilla => version.clone(),
        Loader::Fabric => format!("fabric-loader-{}-{version}", lv.as_deref().unwrap_or_default()),
        Loader::Quilt => format!("quilt-loader-{}-{version}", lv.as_deref().unwrap_or_default()),
        Loader::Forge => format!("{version}-forge-{}", lv.as_deref().unwrap_or_default()),
        Loader::NeoForge => format!("{version}-neoforge-{}", lv.as_deref().unwrap_or_default()),
        Loader::OrnitheGen2 => unreachable!(),
    };
    store.create(name, version, loader, lv, id)
}
fn check_cancel(cancel: &AtomicBool) -> Result<()> { if cancel.load(Ordering::Acquire) { Err("Preparación cancelada".into()) } else { Ok(()) } }
async fn download(handle: aqua::DownloadHandle, label: &str, tx: &Sender<Event>, cancel: &AtomicBool) -> Result<()> {
    check_cancel(cancel)?;
    let (progress, mut receiver) = tokio::sync::watch::channel(DownloadProgress::empty(0));
    let target = tx.clone();
    let label = label.to_owned();
    let watcher = tokio::spawn(async move {
        let mut last = Instant::now() - Duration::from_secs(1);
        while receiver.changed().await.is_ok() {
            if last.elapsed() < Duration::from_millis(150) { continue; }
            last = Instant::now();
            let data = receiver.borrow_and_update().clone();
            let (current, total) = if data.bytes_total > 0 { (data.bytes_current, data.bytes_total) } else { (data.item_current as u64, data.item_total as u64) };
            let _ = target.try_send(Event::Progress { label: format!("{label} · {}", data.stage.as_str()), current, total });
        }
    });
    let work = handle.download_all(Some(progress));
    tokio::pin!(work);
    let mut interval = tokio::time::interval(Duration::from_millis(150));
    let result = loop {
        tokio::select! {
            result = &mut work => break result.map_err(err),
            _ = interval.tick() => if cancel.load(Ordering::Acquire) { handle.cancel(); }
        }
    };
    watcher.abort();
    check_cancel(cancel)?;
    result
}
async fn ensure_java(store: &Store, major: u8, version: &str, tx: &Sender<Event>, cancel: &AtomicBool) -> Result<PathBuf> {
    check_cancel(cancel)?;
    let arch = if major == 25 { aqua::current_arch() } else { aqua::required_arch_for_mc(version) };
    let runtimes = store.shared().join("runtimes");
    let home = runtimes.join(if arch == aqua::current_arch() { format!("jre{major}") } else { format!("jre{major}-{arch}") });
    let bin = home.join("bin").join(if cfg!(windows) { "javaw.exe" } else { "java" });
    if !bin.is_file() {
        let _ = tx.send(Event::Busy(format!("Instalando Java {major}"))).await;
        let pkg = JreProviderChain::get_latest_package(major, arch).await.map_err(err)?;
        let manager = DownloadManager::new(runtimes);
        let handle = manager.prepare_batch(Box::new(JreBatch::new(major, pkg, home))).await.map_err(err)?;
        download(handle, &format!("Java {major}"), tx, cancel).await?;
    }
    if !bin.is_file() { return Err(format!("No se encontró Java {major} después de descargarlo")); }
    Ok(bin)
}
async fn ensure_game(store: &Store, data: &Instance, java: &PathBuf, tx: &Sender<Event>, cancel: &AtomicBool) -> Result<()> {
    check_cancel(cancel)?;
    let shared = store.shared();
    let version_dir = shared.join("versions").join(&data.mc_version);
    // DownloadManager validates the complete download, not merely presence of a manifest.
    let manager = DownloadManager::new(shared.clone());
    let _ = tx.send(Event::Busy(format!("Verificando Minecraft {}", data.mc_version))).await;
    let handle = manager.prepare(&data.mc_version).await.map_err(err)?;
    download(handle, "Minecraft", tx, cancel).await?;
    if !version_dir.join(format!("{}.jar", data.mc_version)).is_file() {
        return Err("La descarga no produjo el JAR de Minecraft".into());
    }
    if data.loader == Loader::Vanilla { return Ok(()); }
    let version = data.loader_version.as_deref().ok_or("Falta la versión del loader")?;
    model::validate_version(version)?;
    let profile = shared.join("versions").join(&data.launch_version_id).join(format!("{}.json", data.launch_version_id));
    let _ = tx.send(Event::Busy(format!("Preparando {}", data.loader.label()))).await;
    match data.loader {
        Loader::Fabric => {
            let batch = FabricBatch::new(&shared, &data.mc_version, version).await.map_err(err)?;
            download(manager.prepare_batch(Box::new(batch)).await.map_err(err)?, "Fabric", tx, cancel).await?;
        },
        Loader::Quilt => {
            let batch = QuiltBatch::new(&shared, &data.mc_version, version).await.map_err(err)?;
            download(manager.prepare_batch(Box::new(batch)).await.map_err(err)?, "Quilt", tx, cancel).await?;
        },
        Loader::Forge => {
            if !profile.is_file() { ForgeBatch::install(&shared, &data.mc_version, version, Some(java.clone())).await.map_err(err)?; }
        },
        Loader::NeoForge => {
            if !profile.is_file() { NeoForgeBatch::install(&shared, &data.mc_version, version, Some(java.clone())).await.map_err(err)?; }
        },
        Loader::Vanilla => (),
        Loader::OrnitheGen2 => return Err("Selection no está disponible todavía".into()),
    }
    check_cancel(cancel)
}
async fn launch(store: &Store, launcher: &Launchwerk, prefs: &Preferences, session: &mut Option<crate::auth::Session>, name: &str, rx: &Receiver<Command>, tx: &Sender<Event>, cancel: &AtomicBool) -> Result<()> {
    check_cancel(cancel)?;
    let mut instance = store.get(name)?;
    if !instance.is_supported() { return Err("Esta instancia requiere funciones que aún no están migradas".into()); }
    model::validate_version(&instance.mc_version)?;
    model::validate_version(&instance.launch_version_id)?;
    model::validate_username(&prefs.username)?;
    let _ = tx.send(Event::Busy(format!("Preparando {name}"))).await;
    let java = ensure_java(store, aqua::infer_java_version(&instance.mc_version), &instance.mc_version, tx, cancel).await?;
    ensure_game(store, &instance, &java, tx, cancel).await?;
    check_cancel(cancel)?;
    if rx.is_closed() { return Ok(()); }
    let manifest_path = store.shared().join("versions").join(&instance.launch_version_id).join(format!("{}.json", instance.launch_version_id));
    let manifest = VersionManifest::from_file(&manifest_path).map_err(err)?;
    let max = instance.max_memory.unwrap_or(prefs.memory_mb);
    let min = instance.min_memory.unwrap_or(1024).min(max);
    if max == 0 || max > 32768 || min == 0 { return Err("Memoria de la instancia inválida".into()); }
    let builder = LaunchConfig::builder().java_path(java).ram(format!("{min}M"), format!("{max}M"));
    let config = if let Some(account) = session.as_mut() {
        let _ = tx.send(Event::Busy("Verificando sesión Microsoft".into())).await;
        crate::auth::refresh(account).await?;
        builder.username(account.0.username.clone()).auth_uuid(account.0.uuid.clone())
            .access_token(account.0.access_token.clone()).user_type("msa").cracked(false).build()
    } else {
        builder.username(prefs.username.clone()).cracked(true).build()
    };
    check_cancel(cancel)?;
    let dir = store.path(name)?;
    let handle = launcher.prepare(manifest, config, dir);
    let id = handle.id();
    let mut stdout = handle.subscribe_stdout();
    let mut stderr = handle.subscribe_stderr();
    if let Err(e) = handle.launch().await {
        launcher.remove(id);
        return Err(err(e));
    }
    let start = Instant::now();
    instance.last_played = model::now();
    instance.last_activity = instance.last_played;
    if let Err(e) = store.save_instance(&instance) { let _ = tx.try_send(Event::Notice(format!("No se guardó la actividad: {e}"))); }
    let _ = tx.send(Event::Running(name.into())).await;
    let wait = handle.wait();
    tokio::pin!(wait);
    let mut stopping = false;
    let mut stdout_open = true;
    let mut stderr_open = true;
    let code = loop {
        tokio::select! {
            code = &mut wait => break code,
            command = rx.recv(), if !stopping => match command {
                Ok(Command::Stop) | Err(_) => {
                    stopping = true;
                    let _ = tx.try_send(Event::Busy("Deteniendo Minecraft".into()));
                    if let Err(e) = handle.kill().await { let _ = tx.try_send(Event::Notice(err(e))); }
                },
                _ => { let _ = tx.try_send(Event::Notice("Cierra Minecraft antes de modificar el perfil".into())); }
            },
            result = stdout.recv(), if stdout_open => match result {
                Ok(line) => { let _ = tx.try_send(Event::Log(line.chars().take(500).collect())); },
                Err(tokio::sync::broadcast::error::RecvError::Closed) => stdout_open = false,
                Err(_) => (),
            },
            result = stderr.recv(), if stderr_open => match result {
                Ok(line) => { let _ = tx.try_send(Event::Log(line.chars().take(500).collect())); },
                Err(tokio::sync::broadcast::error::RecvError::Closed) => stderr_open = false,
                Err(_) => (),
            }
        }
    };
    launcher.remove(id);
    instance.play_time_secs = instance.play_time_secs.saturating_add(start.elapsed().as_secs());
    instance.last_activity = model::now();
    let _ = store.save_instance(&instance);
    let _ = tx.send(Event::Idle(format!("Minecraft terminó (código {})", code.map_or_else(|| "desconocido".into(), |c| c.to_string())))).await;
    Ok(())
}
