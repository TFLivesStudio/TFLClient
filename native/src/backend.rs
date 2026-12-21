//! Native application boundary: GPUI never performs network or disk I/O in render().
use crate::modrinth::browser::{self, InstallKey};
use crate::model::{self, ArchivedInstance, Instance, Loader, Preferences, Store};
use aqua::{
    DownloadManager, DownloadProgress, FabricBatch, ForgeBatch, JreBatch, JreProviderChain,
    NeoForgeBatch, OrnitheBatch, QuiltBatch,
};
use async_channel::{Receiver, Sender};
use image::RgbaImage;
use launchwerk::{LaunchConfig, Launchwerk, models::VersionManifest};
use std::{
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};

#[derive(Clone, Debug)]
pub struct CatalogVersion {
    pub id: String,
    pub is_release: bool,
    pub release_date: String,
}

#[derive(Clone, Debug)]
pub struct CustomBackground {
    pub id: String,
    pub name: String,
    pub path: PathBuf,
}

pub enum Command {
    FetchVersions,
    FetchLoaderVersions {
        mc_version: String,
        loader: Loader,
    },
    Create {
        name: String,
        version: String,
        loader: Loader,
        loader_version: String,
    },
    SavePreferences(Preferences),
    UpdateInstance {
        name: String,
        new_name: String,
        memory: Option<u32>,
        min_memory: Option<u32>,
    },
    SetInstanceGroup(String, String),
    ExportInstance(String),
    VerifyInstance(String),
    Shortcut(String),
    DuplicateInstance(String),
    ArchiveInstance(String),
    ListArchived,
    RestoreArchived(String),
    ImportMrpack(PathBuf),
    BrowseModrinthModpacks(String),
    InstallModrinthModpack {
        project_id: String,
        name: String,
    },
    ListContent(String, crate::content::Kind),
    AddContent(String, crate::content::Kind, Vec<PathBuf>),
    ToggleContent(String, crate::content::Kind, String),
    ArchiveContent(String, crate::content::Kind, String),
    OpenContentFolder(String, crate::content::Kind),
    SearchModrinth {
        instance: String,
        kind: crate::content::Kind,
        query: String,
        request: u64,
    },
    InstallModrinth(InstallKey),
    ModrinthIcons(Vec<String>),
    ListWorlds(String),
    BackupWorld(String, String),
    ListBackups(String),
    ListScreenshots(String),
    ReadLatestLog(String),
    OpenSubfolder(String, String),
    LoadLocalSkin(PathBuf),
    LookupAccountSkin(String),
    PingServers(Vec<String>),
    FetchServerVersions(crate::servers::ServerEngine),
    CreateServer {
        name: String,
        engine: crate::servers::ServerEngine,
        mc_version: String,
        memory_mb: u32,
        port: Option<u16>,
        accept_eula: bool,
    },
    LaunchServer(String),
    StopServer(String),
    SendServerCommand(String, String),
    AcceptServerEula(String),
    ReadServerProperties(String),
    SaveServerProperties(String, String),
    CheckJavaStatus,
    ListBackgrounds,
    ImportBackground(PathBuf),
    RemoveBackground(String),
    FetchSelectionCatalog(bool),
    InstallSelectionTarget {
        instance_name: String,
        target_id: String,
        channel: String,
    },
    VerifySelection(String),
    RepairSelection(String),
    CheckSelectionUpdate(String),
    ListAddons,
    InspectAddon(PathBuf),
    InstallAddon {
        path: PathBuf,
        digest: String,
    },
    ToggleAddon {
        id: String,
        enabled: bool,
    },
    RollbackAddon(String),
    RemoveAddon(String),
    Launch(String),
    Stop,
    LoginMicrosoft,
    CancelLogin,
    LogoutMicrosoft,
    CheckLauncherUpdate,
    ApplyLauncherUpdate,
    OpenFolder(Option<String>),
}

pub enum Event {
    Ready {
        instances: Vec<Instance>,
        prefs: Preferences,
        path: String,
    },
    Instances(Vec<Instance>),
    Versions(Vec<CatalogVersion>),
    LoaderVersions {
        mc_version: String,
        loader: Loader,
        versions: Vec<String>,
    },
    Archived(Vec<ArchivedInstance>),
    Preferences(Preferences),
    Notice(String),
    Error(String),
    Busy(String),
    Progress {
        label: String,
        current: u64,
        total: u64,
    },
    Running(String),
    Log(String),
    Idle(String),
    AuthDevice {
        code: String,
        url: String,
    },
    AuthAccount(Option<String>),
    Cosmetics {
        username: String,
        skin: RgbaImage,
        cape: Option<RgbaImage>,
        slim: bool,
    },
    LocalSkin {
        name: String,
        skin: RgbaImage,
    },
    Content {
        instance: String,
        kind: crate::content::Kind,
        items: Vec<crate::content::Item>,
    },
    ModrinthResults {
        instance: String,
        kind: crate::content::Kind,
        request: u64,
        result: Result<(Vec<crate::modrinth::SearchHit>, Result<browser::Installed>)>,
    },
    ModrinthInstalled {
        key: InstallKey,
        result: Result<crate::content::Item>,
    },
    ModrinthIcon {
        url: String,
        pixels: RgbaImage,
    },
    ModrinthModpacks(Vec<crate::modrinth::SearchHit>),
    Worlds {
        instance: String,
        items: Vec<crate::worlds::WorldItem>,
    },
    Backups {
        instance: String,
        items: Vec<crate::worlds::BackupItem>,
    },
    Screenshots {
        instance: String,
        items: Vec<crate::worlds::ScreenshotItem>,
    },
    InstanceLog {
        instance: String,
        lines: Vec<String>,
    },
    ServerPing(crate::servers::ServerPingStatus),
    ServerVersions {
        engine: crate::servers::ServerEngine,
        versions: Vec<String>,
    },
    ServerStatus {
        instance: String,
        running: bool,
        local_ip: Option<String>,
        port: u16,
        eula_accepted: bool,
    },
    ServerLog {
        instance: String,
        line: String,
    },
    ServerProperties {
        instance: String,
        content: String,
    },
    JavaStatus(Vec<(u8, bool)>),
    Backgrounds(Vec<CustomBackground>),
    SelectionCatalog(Vec<crate::selection::SelectionTargetView>),
    SelectionIntegrity {
        #[allow(dead_code)]
        instance: String,
        report: crate::selection::IntegrityReport,
    },
    SelectionUpdate {
        #[allow(dead_code)]
        instance: String,
        update: Option<crate::selection::SelectionUpdateInfo>,
    },
    AddonsCatalog(Vec<crate::addons::InstalledAddon>),
    AddonInspected(crate::addons::AddonInspection),
    LauncherUpdate {
        checking: bool,
        available: Option<String>,
        message: Option<String>,
    },
}

type Result<T> = std::result::Result<T, String>;
fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}

pub fn start() -> (Sender<Command>, Receiver<Event>, Arc<AtomicBool>) {
    let (commands, rx) = async_channel::bounded(32);
    let (tx, events) = async_channel::bounded(256);
    let cancel = Arc::new(AtomicBool::new(false));
    let worker_cancel = cancel.clone();
    std::thread::spawn(move || {
        let runtime = match tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()
        {
            Ok(rt) => rt,
            Err(e) => {
                let _ = tx.send_blocking(Event::Error(err(e)));
                return;
            }
        };
        runtime.block_on(async move {
            if let Err(e) = run(&rx, &tx, &worker_cancel).await {
                let _ = tx.send(Event::Error(e)).await;
            }
        });
    });
    (commands, events, cancel)
}

async fn run(rx: &Receiver<Command>, tx: &Sender<Event>, cancel: &AtomicBool) -> Result<()> {
    let store = Store::preview()?;
    // Prevent two native previews from modifying the same profile.
    let lock = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(store.root.join("preview.lock"))
        .map_err(err)?;
    fs2::FileExt::try_lock_exclusive(&lock)
        .map_err(|_| "Ya hay una vista previa utilizando este perfil".to_string())?;
    let mut prefs = store.prefs()?;
    let launcher = Launchwerk::new(store.shared());
    let mut session: Option<crate::auth::Session> = crate::auth::restore_session(&store.root);
    let mut cached_versions: Option<Vec<CatalogVersion>> = None;
    let running_servers: Arc<
        tokio::sync::Mutex<std::collections::HashMap<String, tokio::process::ChildStdin>>,
    > = Arc::new(tokio::sync::Mutex::new(std::collections::HashMap::new()));
    let _ = tx
        .send(Event::Ready {
            instances: store.list()?,
            prefs: prefs.clone(),
            path: store.root.display().to_string(),
        })
        .await;
    if let Some(ref account) = session {
        let _ = tx
            .send(Event::AuthAccount(Some(account.0.username.clone())))
            .await;
        spawn_skin_lookup(account.0.username.clone(), store.shared(), tx.clone());
    } else {
        // Automatically look up the active account's public Mojang skin (even for offline usernames).
        spawn_skin_lookup(prefs.username.clone(), store.shared(), tx.clone());
    }
    if let Ok(bgs) = list_custom_backgrounds(&store) {
        let _ = tx.try_send(Event::Backgrounds(bgs));
    }
    let _ = tx.try_send(Event::AddonsCatalog(crate::addons::list_addons(&store)));
    let catalog = browser::Catalog::default();
    let downloads = Arc::new(tokio::sync::Semaphore::new(3));
    let icons = Arc::new(tokio::sync::Semaphore::new(6));
    let mut search_task: Option<tokio::task::JoinHandle<()>> = None;
    while let Ok(cmd) = rx.recv().await {
        // Keep command-local errors (including early returns and ?) from
        // terminating the command receiver and abandoning subsequent requests.
        let result: Result<()> = async {
            if let Command::UpdateInstance { name, .. } | Command::ArchiveInstance(name) = &cmd
                && running_servers.lock().await.contains_key(name)
            {
                return Err("Detén el servidor antes de modificarlo".into());
            }
            match cmd {
            Command::FetchVersions => {
                if let Some(list) = &cached_versions {
                    let _ = tx.send(Event::Versions(list.clone())).await;
                    Ok(())
                } else {
                    match fetch_mojang_versions().await {
                        Ok(list) => {
                            cached_versions = Some(list.clone());
                            let _ = tx.send(Event::Versions(list)).await;
                            Ok(())
                        }
                        Err(e) => Err(e),
                    }
                }
            }
            Command::FetchLoaderVersions { mc_version, loader } => {
                let tx_c = tx.clone();
                tokio::spawn(async move {
                    match crate::servers::fetch_loader_versions(&mc_version, loader).await {
                        Ok(versions) => {
                            let _ = tx_c
                                .send(Event::LoaderVersions {
                                    mc_version,
                                    loader,
                                    versions,
                                })
                                .await;
                        }
                        Err(e) => {
                            let _ = tx_c.send(Event::Error(e)).await;
                        }
                    }
                });
                Ok(())
            }
            Command::Create {
                name,
                version,
                loader,
                loader_version,
            } => {
                let _ = tx.send(Event::Busy("Preparando instancia".into())).await;
                let result =
                    create(&store, name, version, loader, loader_version, &mut cached_versions)
                        .await;
                match result {
                    Ok(instance) => {
                        let _ = tx
                            .send(Event::Idle(format!("Instancia creada: {}", instance.name)))
                            .await;
                        refresh(&store, tx).await
                    }
                    Err(e) => Err(e),
                }
            }
            Command::SavePreferences(value) => match store.save_prefs(&value) {
                Ok(()) => {
                    let user_changed = value.username != prefs.username;
                    prefs = value;
                    if user_changed {
                        spawn_skin_lookup(prefs.username.clone(), store.shared(), tx.clone());
                    }
                    let _ = tx.send(Event::Preferences(prefs.clone())).await;
                    Ok(())
                }
                Err(e) => Err(e),
            },
            Command::UpdateInstance {
                name,
                new_name,
                memory,
                min_memory,
            } => match store.update_instance(&name, new_name, memory, min_memory) {
                Ok(instance) => {
                    let _ = tx
                        .send(Event::Idle(format!("Instancia guardada: {}", instance.name)))
                        .await;
                    refresh(&store, tx).await
                }
                Err(e) => Err(e),
            },
            Command::SetInstanceGroup(name, group) => {
                let mut instance = store.get(&name)?;
                let value = group.trim();
                if value.chars().count() > 64 || value.chars().any(char::is_control) {
                    return Err("Grupo inválido".into());
                }
                if value.is_empty() {
                    instance.extra.remove("group");
                } else {
                    instance.extra.insert("group".into(), serde_json::json!(value));
                }
                store.save_instance(&instance)?;
                refresh(&store, tx).await?;
                let _ = tx.send(Event::Idle("Grupo guardado".into())).await;
                Ok(())
            }
            op @ (Command::ExportInstance(_) | Command::VerifyInstance(_) | Command::Shortcut(_)) => {
                let local = store.clone();
                let message = tokio::task::spawn_blocking(move || match op {
                    Command::ExportInstance(name) => crate::operations::export(&local, &name),
                    Command::VerifyInstance(name) => crate::operations::verify(&local, &name),
                    Command::Shortcut(name) => crate::operations::shortcut(&local, &name),
                    _ => unreachable!(),
                }).await.map_err(err)??;
                let _ = tx.send(Event::Idle(message)).await;
                Ok(())
            }
            Command::DuplicateInstance(name) => match store.duplicate_instance(&name) {
                Ok(dup) => {
                    let _ = tx
                        .send(Event::Idle(format!("Instancia duplicada: {}", dup.name)))
                        .await;
                    refresh(&store, tx).await
                }
                Err(e) => Err(e),
            },
            Command::ArchiveInstance(name) => match store.archive_instance(&name) {
                Ok(path) => {
                    let _ = tx
                        .send(Event::Idle(format!(
                            "Instancia archivada en {}",
                            path.display()
                        )))
                        .await;
                    refresh(&store, tx).await
                }
                Err(e) => Err(e),
            },
            Command::ListArchived => match store.list_archived() {
                Ok(items) => {
                    let _ = tx.send(Event::Archived(items)).await;
                    Ok(())
                }
                Err(e) => Err(e),
            },
            Command::RestoreArchived(folder) => match store.restore_archived(&folder) {
                Ok(inst) => {
                    let _ = tx
                        .send(Event::Idle(format!("Instancia restaurada: {}", inst.name)))
                        .await;
                    let _ = refresh(&store, tx).await;
                    let items = store.list_archived()?;
                    let _ = tx.send(Event::Archived(items)).await;
                    Ok(())
                }
                Err(e) => Err(e),
            },
            Command::ImportMrpack(path) => {
                let _ = tx.send(Event::Busy("Importando modpack .mrpack…".into())).await;
                let tx_prog = tx.clone();
                match crate::modrinth::import_mrpack(&store, &path, move |label, cur, tot| {
                    let _ = tx_prog.try_send(Event::Progress {
                        label,
                        current: cur,
                        total: tot,
                    });
                })
                .await
                {
                    Ok(inst) => {
                        let _ = tx
                            .send(Event::Idle(format!("Modpack importado: {}", inst.name)))
                            .await;
                        refresh(&store, tx).await
                    }
                    Err(e) => Err(e),
                }
            }
            Command::ListContent(name, kind) => content_list(&store, tx, name, kind).await,
            Command::AddContent(name, kind, paths) => match crate::content::add(&store, &name, kind, paths) {
                Ok(count) => {
                    let _ = tx
                        .send(Event::Idle(format!("{count} archivos añadidos")))
                        .await;
                    content_list(&store, tx, name, kind).await
                }
                Err(e) => Err(e),
            },
            Command::ToggleContent(name, kind, content) => {
                match crate::content::toggle(&store, &name, kind, &content) {
                    Ok(()) => content_list(&store, tx, name, kind).await,
                    Err(e) => Err(e),
                }
            }
            Command::ArchiveContent(name, kind, content) => {
                match crate::content::archive(&store, &name, kind, &content) {
                    Ok(()) => content_list(&store, tx, name, kind).await,
                    Err(e) => Err(e),
                }
            }
            Command::OpenContentFolder(name, kind) => {
                crate::content::folder(&store, &name, kind).and_then(open_folder)
            }
            Command::SearchModrinth { instance, kind, query, request } => {
                if let Some(old) = search_task.take() { old.abort(); }
                let tx = tx.clone();
                let store = store.clone();
                let catalog = catalog.clone();
                search_task = Some(tokio::spawn(async move {
                    let result = async {
                        let inst = store.get(&instance)?;
                        let (hits, installed) = tokio::join!(
                            crate::modrinth::search(&query, &inst.mc_version, inst.loader, kind),
                            catalog.installed(store, instance.clone(), kind),
                        );
                        Ok((hits?, installed))
                    }.await;
                    let _ = tx.send(Event::ModrinthResults { instance, kind, request, result }).await;
                }));
                Ok(())
            }
            Command::ModrinthIcons(urls) => {
                if let Ok(http) = crate::modrinth::client() {
                    for url in urls {
                        let permits = icons.clone();
                        let tx = tx.clone();
                        let http = http.clone();
                        tokio::spawn(async move {
                            let Ok(_permit) = permits.acquire_owned().await else { return };
                            if let Some(pixels) = browser::fetch_icon(&http, &url).await {
                                let _ = tx.send(Event::ModrinthIcon { url, pixels }).await;
                            }
                        });
                    }
                }
                Ok(())
            }
            Command::InstallModrinth(key) => {
                let permits = downloads.clone();
                let store = store.clone();
                let tx = tx.clone();
                tokio::spawn(async move {
                    let result = async {
                        let _permit = permits.acquire_owned().await.map_err(err)?;
                        let name = crate::modrinth::install_project(
                            &store, &key.instance, key.kind, &key.project_id,
                        ).await?;
                        let path = crate::content::folder(&store, &key.instance, key.kind)?.join(&name);
                        let bytes = crate::content::safe_file(&path)?.len();
                        Ok(crate::content::Item { name, bytes, enabled: true })
                    }.await;
                    let _ = tx.send(Event::ModrinthInstalled { key, result }).await;
                });
                Ok(())
            }
            Command::ListWorlds(instance) => {
                let items = crate::worlds::list_worlds(&store, &instance)?;
                let _ = tx.send(Event::Worlds { instance, items }).await;
                Ok(())
            }
            Command::BackupWorld(instance, world) => {
                let _ = tx
                    .send(Event::Busy(format!("Creando copia de {world}…")))
                    .await;
                let s = store.clone();
                let inst_c = instance.clone();
                let world_c = world.clone();
                match tokio::task::spawn_blocking(move || {
                    crate::worlds::backup_world(&s, &inst_c, &world_c)
                })
                .await
                .map_err(err)?
                {
                    Ok(filename) => {
                        let _ = tx
                            .send(Event::Idle(format!("Copia creada: {filename}")))
                            .await;
                        let items = crate::worlds::list_backups(&store, &instance)?;
                        let _ = tx.send(Event::Backups { instance, items }).await;
                        Ok(())
                    }
                    Err(e) => Err(e),
                }
            }
            Command::ListBackups(instance) => {
                let items = crate::worlds::list_backups(&store, &instance)?;
                let _ = tx.send(Event::Backups { instance, items }).await;
                Ok(())
            }
            Command::ListScreenshots(instance) => {
                let s = store.clone();
                let inst_c = instance.clone();
                let items = tokio::task::spawn_blocking(move || {
                    crate::worlds::list_screenshots(&s, &inst_c)
                })
                .await
                .map_err(err)??;
                let _ = tx.send(Event::Screenshots { instance, items }).await;
                Ok(())
            }
            Command::ReadLatestLog(instance) => {
                let lines = crate::worlds::read_latest_log(&store, &instance)?;
                let _ = tx.send(Event::InstanceLog { instance, lines }).await;
                Ok(())
            }
            Command::OpenSubfolder(instance, sub) => {
                if !matches!(sub.as_str(), "saves" | "backups" | "screenshots" | "logs") {
                    Err("Subcarpeta no permitida".into())
                } else {
                    let dir = store.path(&instance)?.join(sub);
                    std::fs::create_dir_all(&dir).map_err(err)?;
                    open_folder(dir)
                }
            }
            Command::LoadLocalSkin(path) => {
                let name = path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("skin.png")
                    .to_owned();
                let bytes = std::fs::read(&path).map_err(err)?;
                match crate::character::decode_skin_png(&bytes) {
                    Ok(skin) => {
                        let _ = tx.send(Event::LocalSkin { name, skin }).await;
                        Ok(())
                    }
                    Err(e) => Err(e),
                }
            }
            Command::LookupAccountSkin(username) => {
                spawn_skin_lookup(username, store.shared(), tx.clone());
                Ok(())
            }
            Command::BrowseModrinthModpacks(query) => {
                let tx_c = tx.clone();
                tokio::spawn(async move {
                    match browse_modrinth_modpacks(&query).await {
                        Ok(hits) => {
                            let _ = tx_c.send(Event::ModrinthModpacks(hits)).await;
                        }
                        Err(e) => {
                            let _ = tx_c.send(Event::Error(e)).await;
                        }
                    }
                });
                Ok(())
            }
            Command::InstallModrinthModpack { project_id, name } => {
                let _ = tx
                    .send(Event::Busy(format!("Descargando modpack {name}…")))
                    .await;
                let tx_prog = tx.clone();
                match install_modrinth_modpack(&store, &project_id, move |label, cur, tot| {
                    let _ = tx_prog.try_send(Event::Progress {
                        label,
                        current: cur,
                        total: tot,
                    });
                })
                .await
                {
                    Ok(inst) => {
                        let _ = tx
                            .send(Event::Idle(format!("Modpack instalado: {}", inst.name)))
                            .await;
                        refresh(&store, tx).await
                    }
                    Err(e) => Err(e),
                }
            }
            Command::PingServers(addresses) => {
                let tx_c = tx.clone();
                tokio::spawn(async move {
                    let sem = Arc::new(tokio::sync::Semaphore::new(6));
                    for addr in addresses {
                        let permit = sem.clone().acquire_owned().await;
                        let tx_i = tx_c.clone();
                        tokio::spawn(async move {
                            let _p = permit;
                            let status = crate::servers::ping_server(&addr).await;
                            let _ = tx_i.send(Event::ServerPing(status)).await;
                        });
                    }
                });
                Ok(())
            }
            Command::FetchServerVersions(engine) => {
                let tx_c = tx.clone();
                tokio::spawn(async move {
                    match crate::servers::list_server_versions(engine).await {
                        Ok(versions) => {
                            let _ = tx_c
                                .send(Event::ServerVersions { engine, versions })
                                .await;
                        }
                        Err(e) => {
                            let _ = tx_c.send(Event::Error(e)).await;
                        }
                    }
                });
                Ok(())
            }
            Command::CreateServer {
                name,
                engine,
                mc_version,
                memory_mb,
                port,
                accept_eula,
            } => {
                let name = name.trim().to_owned();
                model::validate_name(&name)?;
                model::validate_version(&mc_version)?;
                let dest = store.path(&name)?;
                if dest.exists() {
                    return Err("Ya existe una instancia con ese nombre".into());
                }
                let _ = tx
                    .send(Event::Busy(format!(
                        "Preparando servidor {} {mc_version}…",
                        engine.label()
                    )))
                    .await;
                let tx_c = tx.clone();
                let s = store.clone();
                tokio::spawn(async move {
                    match crate::servers::download_server_jar(engine, &mc_version, &dest).await {
                        Ok(jar_name) => {
                            if accept_eula {
                                let _ = crate::servers::write_eula(&dest, true);
                            }
                            if let Some(p) = port {
                                let existing = crate::servers::read_server_properties(&dest);
                                let mut lines: Vec<String> = existing
                                    .lines()
                                    .filter(|l| !l.trim_start().starts_with("server-port="))
                                    .map(str::to_string)
                                    .collect();
                                lines.push(format!("server-port={p}"));
                                let _ = crate::servers::write_server_properties(
                                    &dest,
                                    &format!("{}\n", lines.join("\n")),
                                );
                            }
                            match s.create_server(
                                name.clone(),
                                mc_version,
                                engine.id(),
                                jar_name,
                                memory_mb,
                            ) {
                                Ok(_) => {
                                    let _ = tx_c
                                        .send(Event::Idle(format!("Servidor listo: {name}")))
                                        .await;
                                    let _ = refresh(&s, &tx_c).await;
                                }
                                Err(e) => {
                                    let _ = tx_c.send(Event::Error(e)).await;
                                }
                            }
                        }
                        Err(e) => {
                            let _ = std::fs::remove_dir_all(&dest);
                            let _ = tx_c.send(Event::Error(e)).await;
                        }
                    }
                });
                Ok(())
            }
            Command::LaunchServer(name) => {
                let s = store.clone();
                let rs = running_servers.clone();
                let tx_c = tx.clone();
                let prefs_snap = prefs.clone();
                let c = Arc::new(AtomicBool::new(false));
                tokio::spawn(async move {
                    if let Err(e) = launch_server(&s, &prefs_snap, rs, name.clone(), tx_c.clone(), c).await {
                        let _ = tx_c.send(Event::Error(e)).await;
                    }
                });
                Ok(())
            }
            Command::StopServer(name) => {
                let mut map = running_servers.lock().await;
                if let Some(stdin) = map.get_mut(&name) {
                    use tokio::io::AsyncWriteExt;
                    let _ = stdin.write_all(b"stop\n").await;
                    let _ = stdin.flush().await;
                    let _ = tx
                        .send(Event::Notice(format!("Deteniendo servidor {name}…")))
                        .await;
                }
                Ok(())
            }
            Command::SendServerCommand(name, cmd_line) => {
                let clean = cmd_line.trim();
                if clean.is_empty() || clean.contains('\n') || clean.contains('\r') || clean.contains('\0') {
                    return Ok(());
                }
                let mut map = running_servers.lock().await;
                if let Some(stdin) = map.get_mut(&name) {
                    use tokio::io::AsyncWriteExt;
                    let _ = stdin.write_all(format!("{clean}\n").as_bytes()).await;
                    let _ = stdin.flush().await;
                    let _ = tx
                        .send(Event::ServerLog {
                            instance: name,
                            line: format!("> {clean}"),
                        })
                        .await;
                }
                Ok(())
            }
            Command::AcceptServerEula(name) => {
                let dir = store.path(&name)?;
                crate::servers::write_eula(&dir, true)?;
                let running = running_servers.lock().await.contains_key(&name);
                let _ = tx
                    .send(Event::ServerStatus {
                        instance: name.clone(),
                        running,
                        local_ip: crate::servers::detect_local_ip(),
                        port: crate::servers::read_server_port(&dir),
                        eula_accepted: true,
                    })
                    .await;
                let _ = tx
                    .send(Event::Notice(format!("EULA aceptada para {name}")))
                    .await;
                Ok(())
            }
            Command::ReadServerProperties(name) => {
                let dir = store.path(&name)?;
                let running = running_servers.lock().await.contains_key(&name);
                let _ = tx
                    .send(Event::ServerStatus {
                        instance: name.clone(),
                        running,
                        local_ip: crate::servers::detect_local_ip(),
                        port: crate::servers::read_server_port(&dir),
                        eula_accepted: crate::servers::is_eula_accepted(&dir),
                    })
                    .await;
                let _ = tx
                    .send(Event::ServerProperties {
                        instance: name,
                        content: crate::servers::read_server_properties(&dir),
                    })
                    .await;
                Ok(())
            }
            Command::SaveServerProperties(name, content) => {
                let dir = store.path(&name)?;
                crate::servers::write_server_properties(&dir, &content)?;
                let _ = tx
                    .send(Event::Notice(format!("server.properties guardado en {name}")))
                    .await;
                Ok(())
            }
            Command::CheckJavaStatus => {
                let statuses = check_java_status(&store, &prefs);
                let _ = tx.send(Event::JavaStatus(statuses)).await;
                Ok(())
            }
            Command::ListBackgrounds => {
                let bgs = list_custom_backgrounds(&store)?;
                let _ = tx.send(Event::Backgrounds(bgs)).await;
                Ok(())
            }
            Command::ImportBackground(path) => {
                let bg = import_custom_background(&store, &path)?;
                let bgs = list_custom_backgrounds(&store)?;
                let _ = tx.send(Event::Backgrounds(bgs)).await;
                let _ = tx
                    .send(Event::Notice(format!("Fondo importado: {}", bg.name)))
                    .await;
                Ok(())
            }
            Command::RemoveBackground(id) => {
                remove_custom_background(&store, &id)?;
                let bgs = list_custom_backgrounds(&store)?;
                let _ = tx.send(Event::Backgrounds(bgs)).await;
                Ok(())
            }
            Command::FetchSelectionCatalog(force) => {
                let s = store.clone();
                let tx_c = tx.clone();
                tokio::spawn(async move {
                    match crate::selection::fetch_catalog(&s, force).await {
                        Ok(targets) => {
                            let _ = tx_c.send(Event::SelectionCatalog(targets)).await;
                        }
                        Err(e) => {
                            let _ = tx_c.send(Event::Error(e)).await;
                        }
                    }
                });
                Ok(())
            }
            Command::InstallSelectionTarget {
                instance_name,
                target_id,
                channel,
            } => {
                let s = store.clone();
                let tx_c = tx.clone();
                let _ = tx.send(Event::Busy(format!("Instalando {instance_name}…"))).await;
                tokio::spawn(async move {
                    let tx_p = tx_c.clone();
                    match crate::selection::install_target(
                        &s,
                        &instance_name,
                        &target_id,
                        &channel,
                        move |label, current, total| {
                            let _ = tx_p.try_send(Event::Progress {
                                label,
                                current,
                                total,
                            });
                        },
                    )
                    .await
                    {
                        Ok(inst) => {
                            let _ = tx_c
                                .send(Event::Idle(format!("Cliente instalado: {}", inst.name)))
                                .await;
                            let _ = refresh(&s, &tx_c).await;
                        }
                        Err(e) => {
                            let _ = tx_c.send(Event::Error(e)).await;
                        }
                    }
                });
                Ok(())
            }
            Command::VerifySelection(name) => {
                let s = store.clone();
                let tx_c = tx.clone();
                tokio::spawn(async move {
                    match s.path(&name) {
                        Ok(dir) => match crate::selection::verify_integrity(&s, &dir).await {
                            Ok(report) => {
                                let _ = tx_c
                                    .send(Event::SelectionIntegrity {
                                        instance: name,
                                        report,
                                    })
                                    .await;
                            }
                            Err(e) => {
                                let _ = tx_c.send(Event::Error(e)).await;
                            }
                        },
                        Err(e) => {
                            let _ = tx_c.send(Event::Error(e)).await;
                        }
                    }
                });
                Ok(())
            }
            Command::RepairSelection(name) => {
                let s = store.clone();
                let tx_c = tx.clone();
                let _ = tx.send(Event::Busy(format!("Reparando {name}…"))).await;
                tokio::spawn(async move {
                    match crate::selection::repair_selection(&s, &name).await {
                        Ok(()) => {
                            let _ = tx_c
                                .send(Event::Idle(format!("Instancia reparada: {name}")))
                                .await;
                            let _ = refresh(&s, &tx_c).await;
                        }
                        Err(e) => {
                            let _ = tx_c.send(Event::Error(e)).await;
                        }
                    }
                });
                Ok(())
            }
            Command::CheckSelectionUpdate(name) => {
                let s = store.clone();
                let tx_c = tx.clone();
                tokio::spawn(async move {
                    match crate::selection::check_update(&s, &name).await {
                        Ok(update) => {
                            let _ = tx_c
                                .send(Event::SelectionUpdate {
                                    instance: name,
                                    update,
                                })
                                .await;
                        }
                        Err(e) => {
                            let _ = tx_c.send(Event::Error(e)).await;
                        }
                    }
                });
                Ok(())
            }
            Command::ListAddons => {
                let _ = tx.send(Event::AddonsCatalog(crate::addons::list_addons(&store))).await;
                Ok(())
            }
            Command::InspectAddon(path) => {
                let insp = crate::addons::inspect_package(&store, &path)?;
                let _ = tx.send(Event::AddonInspected(insp)).await;
                Ok(())
            }
            Command::InstallAddon { path, digest } => {
                let list = crate::addons::install_package(&store, &path, &digest)?;
                let _ = tx.send(Event::AddonsCatalog(list)).await;
                let _ = tx.send(Event::Notice("Addon instalado correctamente".into())).await;
                Ok(())
            }
            Command::ToggleAddon { id, enabled } => {
                let list = crate::addons::set_addon_enabled(&store, &id, enabled)?;
                let _ = tx.send(Event::AddonsCatalog(list)).await;
                Ok(())
            }
            Command::RollbackAddon(id) => {
                let list = crate::addons::rollback_addon(&store, &id)?;
                let _ = tx.send(Event::AddonsCatalog(list)).await;
                let _ = tx.send(Event::Notice("Addon revertido a la versión anterior".into())).await;
                Ok(())
            }
            Command::RemoveAddon(id) => {
                let list = crate::addons::remove_addon(&store, &id)?;
                let _ = tx.send(Event::AddonsCatalog(list)).await;
                let _ = tx.send(Event::Notice("Addon eliminado".into())).await;
                Ok(())
            }
            Command::OpenFolder(name) => match name {
                Some(name) => store.path(&name).and_then(open_folder),
                None => open_folder(store.root.clone()),
            },
            Command::CheckLauncherUpdate => {
                let beta = prefs.beta_updates;
                let tx_u = tx.clone();
                let _ = tx_u
                    .send(Event::LauncherUpdate {
                        checking: true,
                        available: None,
                        message: None,
                    })
                    .await;
                tokio::spawn(async move {
                    let res = tokio::task::spawn_blocking(move || {
                        crate::updater::check_for_updates(beta)
                    })
                    .await;
                    let ev = match res {
                        Ok(Ok(Some(ver))) => Event::LauncherUpdate {
                            checking: false,
                            available: Some(ver.clone()),
                            message: Some(format!("v{ver}")),
                        },
                        Ok(Ok(None)) => Event::LauncherUpdate {
                            checking: false,
                            available: None,
                            message: Some("Ya estás en la última versión.".into()),
                        },
                        Ok(Err(msg)) => Event::LauncherUpdate {
                            checking: false,
                            available: None,
                            message: Some(msg),
                        },
                        Err(_) => Event::LauncherUpdate {
                            checking: false,
                            available: None,
                            message: Some("No se pudo comprobar actualizaciones.".into()),
                        },
                    };
                    let _ = tx_u.send(ev).await;
                });
                Ok(())
            }
            Command::ApplyLauncherUpdate => {
                let beta = prefs.beta_updates;
                let tx_u = tx.clone();
                let _ = tx_u
                    .send(Event::LauncherUpdate {
                        checking: true,
                        available: None,
                        message: Some("Descargando actualización…".into()),
                    })
                    .await;
                tokio::spawn(async move {
                    let res = tokio::task::spawn_blocking(move || {
                        crate::updater::download_and_apply(beta)
                    })
                    .await;
                    if let Ok(Err(msg)) = res {
                        let _ = tx_u
                            .send(Event::LauncherUpdate {
                                checking: false,
                                available: None,
                                message: Some(msg),
                            })
                            .await;
                    }
                });
                Ok(())
            }
            Command::LoginMicrosoft => {
                let _ = tx.send(Event::Busy("Conectando con Microsoft".into())).await;
                match crate::auth::login(&store.root, rx, tx).await {
                    Ok(account) => {
                        let username = account.0.username.clone();
                        let cosmetics = match crate::auth::fetch_mojang_cosmetics(&account).await {
                            Ok(c) => Some(c),
                            Err(_) => crate::auth::fetch_public_cosmetics_by_username(
                                &username,
                                &store.shared(),
                            )
                            .await
                            .ok(),
                        };
                        session = Some(account);
                        let _ = tx.send(Event::AuthAccount(Some(username.clone()))).await;
                        if let Some(c) = cosmetics {
                            let _ = tx
                                .send(Event::Cosmetics {
                                    username,
                                    skin: c.skin,
                                    cape: c.cape,
                                    slim: c.slim,
                                })
                                .await;
                        }
                        let _ = tx
                            .send(Event::Idle(
                                "Sesión Microsoft activa (solo en memoria)".into(),
                            ))
                            .await;
                        Ok(())
                    }
                    Err(e) => Err(e),
                }
            }
            Command::LogoutMicrosoft => {
                crate::auth::clear_session(&store.root, session.take());
                let _ = tx.send(Event::AuthAccount(None)).await;
                spawn_skin_lookup(prefs.username.clone(), store.shared(), tx.clone());
                let _ = tx.send(Event::Idle("Cuenta local activa".into())).await;
                Ok(())
            }
            Command::CancelLogin => Ok(()),
            Command::Launch(name) => {
                let result =
                    launch(&store, &launcher, &mut prefs, &mut session, &name, rx, tx, cancel)
                        .await;
                if result.is_ok() {
                    let _ = refresh(&store, tx).await;
                    let _ = tx.send(Event::Preferences(prefs.clone())).await;
                }
                result
            }
            Command::Stop => Ok(()),
        } }.await;
        if let Err(e) = result {
            let _ = tx.send(Event::Error(e)).await;
        }
    }
    drop(lock);
    Ok(())
}

fn spawn_skin_lookup(username: String, cache_dir: PathBuf, tx: Sender<Event>) {
    tokio::spawn(async move {
        if let Ok(c) = crate::auth::fetch_public_cosmetics_by_username(&username, &cache_dir).await {
            let _ = tx
                .send(Event::Cosmetics {
                    username,
                    skin: c.skin,
                    cape: c.cape,
                    slim: c.slim,
                })
                .await;
        }
    });
}

fn check_java_status(store: &Store, prefs: &Preferences) -> Vec<(u8, bool)> {
    let runtimes = store.shared().join("runtimes");
    let exe = if cfg!(windows) { "javaw.exe" } else { "java" };
    [
        (8u8, prefs.jre8_path.as_str()),
        (17u8, prefs.jre17_path.as_str()),
        (21u8, prefs.jre21_path.as_str()),
        (25u8, prefs.jre25_path.as_str()),
    ]
    .into_iter()
    .map(|(major, custom)| {
        let custom_ok = !custom.trim().is_empty() && PathBuf::from(custom.trim()).is_file();
        let managed_ok = runtimes.join(format!("jre{major}")).join("bin").join(exe).is_file();
        (major, custom_ok || managed_ok)
    })
    .collect()
}

fn list_custom_backgrounds(store: &Store) -> Result<Vec<CustomBackground>> {
    let dir = store.backgrounds_dir();
    if !dir.is_dir() {
        return Ok(Vec::new());
    }
    let mut out = Vec::new();
    for entry in std::fs::read_dir(dir).map_err(err)? {
        let entry = entry.map_err(err)?;
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        if !matches!(ext.as_str(), "png" | "jpg" | "jpeg" | "webp") {
            continue;
        }
        if let Some(fname) = path.file_name().and_then(|n| n.to_str()) {
            let name = path
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or(fname)
                .to_owned();
            out.push(CustomBackground {
                id: format!("static:{fname}"),
                name,
                path,
            });
        }
    }
    out.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(out)
}

fn import_custom_background(store: &Store, src: &PathBuf) -> Result<CustomBackground> {
    let meta = std::fs::metadata(src).map_err(err)?;
    if !meta.is_file() || meta.len() > 32 * 1024 * 1024 {
        return Err("La imagen debe ser un archivo de hasta 32 MB".into());
    }
    let ext = src
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    if !matches!(ext.as_str(), "png" | "jpg" | "jpeg" | "webp") {
        return Err("Formato no soportado (usa PNG, JPG o WebP)".into());
    }
    let stem = src
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("fondo")
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_' || *c == ' ')
        .take(40)
        .collect::<String>()
        .trim()
        .to_owned();
    let base = if stem.is_empty() { "fondo".to_owned() } else { stem };
    let safe_file = format!("{base}-{}.{ext}", &uuid::Uuid::new_v4().simple().to_string()[..6]);
    let dir = store.backgrounds_dir();
    std::fs::create_dir_all(&dir).map_err(err)?;
    let dest = dir.join(&safe_file);
    std::fs::copy(src, &dest).map_err(err)?;
    Ok(CustomBackground {
        id: format!("static:{safe_file}"),
        name: base,
        path: dest,
    })
}

fn remove_custom_background(store: &Store, id: &str) -> Result<()> {
    let Some(fname) = id.strip_prefix("static:") else {
        return Ok(());
    };
    if fname == "dusk" || fname.contains('/') || fname.contains('\\') || fname.contains("..") {
        return Err("Fondo no eliminable".into());
    }
    let path = store.backgrounds_dir().join(fname);
    if path.is_file() {
        std::fs::remove_file(path).map_err(err)?;
    }
    Ok(())
}

async fn browse_modrinth_modpacks(query: &str) -> Result<Vec<crate::modrinth::SearchHit>> {
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(15))
        .user_agent("TFLClient-GPUI/0.16.0")
        .build()
        .map_err(err)?;
    let facets = serde_json::json!([["project_type:modpack"]]).to_string();
    let url = url::Url::parse_with_params(
        "https://api.modrinth.com/v2/search",
        &[
            ("query", query.trim()),
            ("facets", facets.as_str()),
            ("limit", "15"),
        ],
    )
    .map_err(err)?;
    let json: serde_json::Value = client
        .get(url)
        .send()
        .await
        .map_err(err)?
        .error_for_status()
        .map_err(err)?
        .json()
        .await
        .map_err(err)?;
    let mut hits = Vec::new();
    if let Some(arr) = json["hits"].as_array() {
        for h in arr {
            if let (Some(project_id), Some(title)) =
                (h["project_id"].as_str(), h["title"].as_str())
            {
                hits.push(crate::modrinth::SearchHit {
                    project_id: project_id.to_owned(),
                    slug: h["slug"].as_str().unwrap_or(project_id).to_owned(),
                    title: title.to_owned(),
                    description: h["description"].as_str().unwrap_or("").to_owned(),
                    author: h["author"].as_str().unwrap_or("").to_owned(),
                    downloads: h["downloads"].as_u64().unwrap_or(0),
                    icon_url: h["icon_url"].as_str().map(str::to_string),
                });
            }
        }
    }
    Ok(hits)
}

async fn install_modrinth_modpack(
    store: &Store,
    project_id: &str,
    on_progress: impl Fn(String, u64, u64) + Send + Sync + 'static,
) -> Result<Instance> {
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(30))
        .user_agent("TFLClient-GPUI/0.16.0")
        .build()
        .map_err(err)?;
    let versions: Vec<serde_json::Value> = client
        .get(format!("https://api.modrinth.com/v2/project/{project_id}/version"))
        .send()
        .await
        .map_err(err)?
        .error_for_status()
        .map_err(err)?
        .json()
        .await
        .map_err(err)?;
    let file_url = versions
        .iter()
        .find_map(|v| {
            v["files"].as_array().and_then(|files| {
                files.iter().find_map(|f| {
                    let name = f["filename"].as_str().unwrap_or("");
                    if name.ends_with(".mrpack") {
                        f["url"].as_str().map(str::to_string)
                    } else {
                        None
                    }
                })
            })
        })
        .ok_or("Este proyecto no tiene un archivo .mrpack descargable")?;
    if !file_url.starts_with("https://cdn.modrinth.com/") {
        return Err("Host de modpack no permitido".into());
    }
    let bytes = client
        .get(&file_url)
        .send()
        .await
        .map_err(err)?
        .error_for_status()
        .map_err(err)?
        .bytes()
        .await
        .map_err(err)?;
    if bytes.len() > 64 * 1024 * 1024 {
        return Err("El archivo .mrpack supera 64 MB".into());
    }
    let tmp = store
        .shared()
        .join(format!("modpack-{}.mrpack", uuid::Uuid::new_v4().simple()));
    tokio::fs::write(&tmp, &bytes).await.map_err(err)?;
    let result = crate::modrinth::import_mrpack(store, &tmp, on_progress).await;
    let _ = tokio::fs::remove_file(&tmp).await;
    result
}

async fn launch_server(
    store: &Store,
    prefs: &Preferences,
    running_servers: Arc<
        tokio::sync::Mutex<std::collections::HashMap<String, tokio::process::ChildStdin>>,
    >,
    name: String,
    tx: Sender<Event>,
    cancel: Arc<AtomicBool>,
) -> Result<()> {
    let instance = store.get(&name)?;
    if !instance.is_server() {
        return Err("Esta instancia no es un servidor".into());
    }
    let dir = store.path(&name)?;
    if !crate::servers::is_eula_accepted(&dir) {
        return Err("Debes aceptar la EULA de Minecraft antes de iniciar el servidor".into());
    }
    let jar_name = instance
        .extra
        .get("server_jar")
        .and_then(|v| v.as_str())
        .ok_or("Falta server_jar en la instancia")?
        .to_owned();
    let jar_path = dir.join(&jar_name);
    if !jar_path.is_file() {
        return Err(format!("No se encontró {jar_name} en la carpeta del servidor"));
    }
    let major = aqua::infer_java_version(&instance.mc_version);
    let java = ensure_java_with_prefs(store, prefs, major, &instance.mc_version, &tx, &cancel).await?;
    let (min, max) = instance.launch_memory(prefs);

    let mut cmd = tokio::process::Command::new(&java);
    #[cfg(windows)]
    cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    cmd.arg(format!("-Xms{min}M"))
        .arg(format!("-Xmx{max}M"))
        .arg("-jar")
        .arg(&jar_path)
        .arg("nogui")
        .current_dir(&dir)
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped());
    let mut child = cmd.spawn().map_err(|e| format!("No se pudo lanzar el servidor: {e}"))?;
    let stdin = child.stdin.take();
    let stdout = child.stdout.take();
    let stderr = child.stderr.take();
    if let Some(si) = stdin {
        running_servers.lock().await.insert(name.clone(), si);
    }
    let port = crate::servers::read_server_port(&dir);
    let local_ip = crate::servers::detect_local_ip();
    let _ = tx
        .send(Event::ServerStatus {
            instance: name.clone(),
            running: true,
            local_ip: local_ip.clone(),
            port,
            eula_accepted: true,
        })
        .await;
    if let Some(out) = stdout {
        let tx_o = tx.clone();
        let n_o = name.clone();
        tokio::spawn(async move {
            use tokio::io::{AsyncBufReadExt, BufReader};
            let mut lines = BufReader::new(out).lines();
            while let Ok(Some(line)) = lines.next_line().await {
                let _ = tx_o
                    .send(Event::ServerLog {
                        instance: n_o.clone(),
                        line: line.chars().take(500).collect(),
                    })
                    .await;
            }
        });
    }
    if let Some(err_s) = stderr {
        let tx_e = tx.clone();
        let n_e = name.clone();
        tokio::spawn(async move {
            use tokio::io::{AsyncBufReadExt, BufReader};
            let mut lines = BufReader::new(err_s).lines();
            while let Ok(Some(line)) = lines.next_line().await {
                let _ = tx_e
                    .send(Event::ServerLog {
                        instance: n_e.clone(),
                        line: line.chars().take(500).collect(),
                    })
                    .await;
            }
        });
    }
    let _ = child.wait().await;
    running_servers.lock().await.remove(&name);
    let _ = tx
        .send(Event::ServerStatus {
            instance: name.clone(),
            running: false,
            local_ip,
            port,
            eula_accepted: crate::servers::is_eula_accepted(&dir),
        })
        .await;
    let _ = tx
        .send(Event::Notice(format!("Servidor detenido: {name}")))
        .await;
    Ok(())
}

async fn ensure_java_with_prefs(
    store: &Store,
    prefs: &Preferences,
    major: u8,
    version: &str,
    tx: &Sender<Event>,
    cancel: &AtomicBool,
) -> Result<PathBuf> {
    let custom = match major {
        8 => prefs.jre8_path.trim(),
        17 => prefs.jre17_path.trim(),
        21 => prefs.jre21_path.trim(),
        25 => prefs.jre25_path.trim(),
        _ => "",
    };
    if !custom.is_empty() {
        let p = PathBuf::from(custom);
        if p.is_file() {
            return Ok(p);
        }
    }
    ensure_java(store, major, version, tx, cancel).await
}

async fn fetch_mojang_versions() -> Result<Vec<CatalogVersion>> {
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(30))
        .build()
        .map_err(err)?;
    let catalog: serde_json::Value = client
        .get(aqua::MOJANG_MANIFEST_URL)
        .send()
        .await
        .map_err(err)?
        .error_for_status()
        .map_err(err)?
        .json()
        .await
        .map_err(err)?;
    let arr = catalog["versions"]
        .as_array()
        .ok_or("Catálogo de Mojang inválido")?;
    let mut out = Vec::with_capacity(arr.len());
    for entry in arr {
        if let Some(id) = entry["id"].as_str() {
            let is_release = entry["type"].as_str() == Some("release");
            out.push(CatalogVersion {
                id: id.to_owned(),
                is_release,
                release_date: entry["releaseTime"].as_str().unwrap_or_default().to_owned(),
            });
        }
    }
    Ok(out)
}

async fn content_list(
    store: &Store,
    tx: &Sender<Event>,
    instance: String,
    kind: crate::content::Kind,
) -> Result<()> {
    let items = crate::content::list(store, &instance, kind)?;
    let _ = tx
        .send(Event::Content {
            instance,
            kind,
            items,
        })
        .await;
    Ok(())
}

async fn refresh(store: &Store, tx: &Sender<Event>) -> Result<()> {
    let _ = tx.send(Event::Instances(store.list()?)).await;
    Ok(())
}

fn open_folder(path: PathBuf) -> Result<()> {
    if !path.is_dir() {
        return Err("La carpeta no existe".into());
    }
    #[cfg(windows)]
    let program = "explorer.exe";
    #[cfg(target_os = "macos")]
    let program = "open";
    #[cfg(all(unix, not(target_os = "macos")))]
    let program = "xdg-open";
    std::process::Command::new(program)
        .arg(path)
        .spawn()
        .map_err(err)?;
    Ok(())
}

async fn create(
    store: &Store,
    name: String,
    version: String,
    loader: Loader,
    loader_version: String,
    cache: &mut Option<Vec<CatalogVersion>>,
) -> Result<Instance> {
    let name = name.trim().to_owned();
    let version = version.trim().to_owned();
    model::validate_name(&name)?;
    model::validate_version(&version)?;
    if store.path(&name)?.exists() {
        return Err("Ya existe una instancia con este nombre".into());
    }
    if cache.is_none() {
        *cache = Some(fetch_mojang_versions().await?);
    }
    if !cache
        .as_ref()
        .is_some_and(|v| v.iter().any(|e| e.id == version))
    {
        return Err("Minecraft no reconoce esa versión".into());
    }
    let chosen = loader_version.trim();
    let lv = match loader {
        Loader::Vanilla => None,
        Loader::Fabric => Some(if chosen.is_empty() {
            FabricBatch::resolve_latest_loader(&version)
                .await
                .map_err(err)?
        } else {
            chosen.to_owned()
        }),
        Loader::Quilt => Some(if chosen.is_empty() {
            QuiltBatch::resolve_latest_loader(&version)
                .await
                .map_err(err)?
        } else {
            chosen.to_owned()
        }),
        Loader::Forge | Loader::NeoForge => {
            if chosen.is_empty() {
                return Err("Escribe una versión del loader compatible con Minecraft".into());
            }
            Some(chosen.to_owned())
        }
        Loader::OrnitheGen2 => return Err("TFL Selection aún no está migrado".into()),
    };
    if let Some(v) = &lv {
        model::validate_version(v)?;
    }
    let id = match loader {
        Loader::Vanilla => version.clone(),
        Loader::Fabric => format!(
            "fabric-loader-{}-{version}",
            lv.as_deref().unwrap_or_default()
        ),
        Loader::Quilt => format!(
            "quilt-loader-{}-{version}",
            lv.as_deref().unwrap_or_default()
        ),
        Loader::Forge => format!("{version}-forge-{}", lv.as_deref().unwrap_or_default()),
        Loader::NeoForge => format!("{version}-neoforge-{}", lv.as_deref().unwrap_or_default()),
        Loader::OrnitheGen2 => unreachable!(),
    };
    store.create(name, version, loader, lv, id)
}

fn check_cancel(cancel: &AtomicBool) -> Result<()> {
    if cancel.load(Ordering::Acquire) {
        Err("Preparación cancelada".into())
    } else {
        Ok(())
    }
}

async fn download(
    handle: aqua::DownloadHandle,
    label: &str,
    tx: &Sender<Event>,
    cancel: &AtomicBool,
) -> Result<()> {
    check_cancel(cancel)?;
    let (progress, mut receiver) = tokio::sync::watch::channel(DownloadProgress::empty(0));
    let target = tx.clone();
    let label = label.to_owned();
    let watcher = tokio::spawn(async move {
        let mut last = Instant::now() - Duration::from_secs(1);
        while receiver.changed().await.is_ok() {
            if last.elapsed() < Duration::from_millis(150) {
                continue;
            }
            last = Instant::now();
            let data = receiver.borrow_and_update().clone();
            let (current, total) = if data.bytes_total > 0 {
                (data.bytes_current, data.bytes_total)
            } else {
                (data.item_current as u64, data.item_total as u64)
            };
            let _ = target.try_send(Event::Progress {
                label: format!("{label} · {}", data.stage.as_str()),
                current,
                total,
            });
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

async fn ensure_java(
    store: &Store,
    major: u8,
    version: &str,
    tx: &Sender<Event>,
    cancel: &AtomicBool,
) -> Result<PathBuf> {
    check_cancel(cancel)?;
    let arch = if major == 25 {
        aqua::current_arch()
    } else {
        aqua::required_arch_for_mc(version)
    };
    let runtimes = store.shared().join("runtimes");
    let home = runtimes.join(if arch == aqua::current_arch() {
        format!("jre{major}")
    } else {
        format!("jre{major}-{arch}")
    });
    let bin = home
        .join("bin")
        .join(if cfg!(windows) { "javaw.exe" } else { "java" });
    if !bin.is_file() {
        let _ = tx.send(Event::Busy(format!("Instalando Java {major}"))).await;
        let pkg = JreProviderChain::get_latest_package(major, arch)
            .await
            .map_err(err)?;
        let manager = DownloadManager::new(runtimes);
        let handle = manager
            .prepare_batch(Box::new(JreBatch::new(major, pkg, home)))
            .await
            .map_err(err)?;
        download(handle, &format!("Java {major}"), tx, cancel).await?;
    }
    if !bin.is_file() {
        return Err(format!("No se encontró Java {major} después de descargarlo"));
    }
    Ok(bin)
}

async fn ensure_game(
    store: &Store,
    data: &Instance,
    java: &PathBuf,
    tx: &Sender<Event>,
    cancel: &AtomicBool,
) -> Result<()> {
    check_cancel(cancel)?;
    let shared = store.shared();
    let version_dir = shared.join("versions").join(&data.mc_version);
    let manager = DownloadManager::new(shared.clone());
    let _ = tx
        .send(Event::Busy(format!("Verificando Minecraft {}", data.mc_version)))
        .await;
    let handle = manager.prepare(&data.mc_version).await.map_err(err)?;
    download(handle, "Minecraft", tx, cancel).await?;
    if !version_dir.join(format!("{}.jar", data.mc_version)).is_file() {
        return Err("La descarga no produjo el JAR de Minecraft".into());
    }
    if data.loader == Loader::Vanilla {
        return Ok(());
    }
    let version = data
        .loader_version
        .as_deref()
        .ok_or("Falta la versión del loader")?;
    model::validate_version(version)?;
    let profile = shared
        .join("versions")
        .join(&data.launch_version_id)
        .join(format!("{}.json", data.launch_version_id));
    let _ = tx
        .send(Event::Busy(format!("Preparando {}", data.loader.label())))
        .await;
    match data.loader {
        Loader::Fabric => {
            let batch = FabricBatch::new(&shared, &data.mc_version, version)
                .await
                .map_err(err)?;
            download(
                manager.prepare_batch(Box::new(batch)).await.map_err(err)?,
                "Fabric",
                tx,
                cancel,
            )
            .await?;
        }
        Loader::Quilt => {
            let batch = QuiltBatch::new(&shared, &data.mc_version, version)
                .await
                .map_err(err)?;
            download(
                manager.prepare_batch(Box::new(batch)).await.map_err(err)?,
                "Quilt",
                tx,
                cancel,
            )
            .await?;
        }
        Loader::Forge => {
            if !profile.is_file() {
                ForgeBatch::install(&shared, &data.mc_version, version, Some(java.clone()))
                    .await
                    .map_err(err)?;
            }
        }
        Loader::NeoForge => {
            if !profile.is_file() {
                NeoForgeBatch::install(&shared, &data.mc_version, version, Some(java.clone()))
                    .await
                    .map_err(err)?;
            }
        }
        Loader::Vanilla => (),
        Loader::OrnitheGen2 => {
            let batch = OrnitheBatch::new(&shared, &data.mc_version, version)
                .await
                .map_err(err)?;
            download(
                manager.prepare_batch(Box::new(batch)).await.map_err(err)?,
                "Ornithe Gen2",
                tx,
                cancel,
            )
            .await?;
        }
    }
    check_cancel(cancel)
}

#[allow(clippy::too_many_arguments)]
async fn launch(
    store: &Store,
    launcher: &Launchwerk,
    prefs: &mut Preferences,
    session: &mut Option<crate::auth::Session>,
    name: &str,
    rx: &Receiver<Command>,
    tx: &Sender<Event>,
    cancel: &AtomicBool,
) -> Result<()> {
    check_cancel(cancel)?;
    let mut instance = store.get(name)?;
    if !instance.is_supported() {
        return Err("Esta instancia requiere funciones que aún no están migradas".into());
    }
    model::validate_version(&instance.mc_version)?;
    model::validate_version(&instance.launch_version_id)?;
    model::validate_username(&prefs.username)?;
    let dir = store.path(name)?;
    let _ = tx.send(Event::Busy(format!("Preparando {name}"))).await;
    let required_java = if instance.extra.get("selection").is_some_and(|v| v.is_object()) {
        crate::selection::prepare_for_launch(store, &dir).await?
    } else {
        aqua::infer_java_version(&instance.mc_version)
    };
    let java = ensure_java_with_prefs(
        store,
        prefs,
        required_java,
        &instance.mc_version,
        tx,
        cancel,
    )
    .await?;
    ensure_game(store, &instance, &java, tx, cancel).await?;
    check_cancel(cancel)?;
    if rx.is_closed() {
        return Ok(());
    }
    let manifest_path = store
        .shared()
        .join("versions")
        .join(&instance.launch_version_id)
        .join(format!("{}.json", instance.launch_version_id));
    let manifest = VersionManifest::from_file(&manifest_path).map_err(err)?;
    let (min, max) = instance.launch_memory(prefs);
    let mut builder = LaunchConfig::builder()
        .java_path(java)
        .ram(format!("{min}M"), format!("{max}M"));
    let extra_args = prefs.java_arguments()?;
    for (key, value) in prefs.java_environment()? {
        builder = builder.env(key, value);
    }
    if !extra_args.is_empty() {
        builder = builder.extra_jvm_args(extra_args);
    }
    let config = if let Some(account) = session.as_mut() {
        let _ = tx
            .send(Event::Busy("Verificando sesión Microsoft".into()))
            .await;
        let english = prefs.language.starts_with("en");
        crate::auth::refresh(&store.root, account, english).await?;
        builder
            .username(account.0.username.clone())
            .auth_uuid(account.0.uuid.clone())
            .access_token(account.0.access_token.clone())
            .user_type("msa")
            .cracked(false)
            .build()
    } else {
        builder.username(prefs.username.clone()).cracked(true).build()
    };
    check_cancel(cancel)?;
    let handle = launcher.prepare(manifest, config, dir);
    let id = handle.id();
    let mut stdout = handle.subscribe_stdout();
    let mut stderr = handle.subscribe_stderr();
    if let Err(e) = handle.launch().await {
        launcher.remove(id);
        return Err(err(e));
    }
    let start = Instant::now();
    let started_at = model::now();
    instance.last_played = started_at;
    instance.last_activity = started_at;
    if let Err(e) = store.save_instance(&instance) {
        let _ = tx.try_send(Event::Notice(format!("No se guardó la actividad: {e}")));
    }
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
                Ok(Command::ReadLatestLog(instance)) => {
                    match crate::worlds::read_latest_log(store, &instance) {
                        Ok(lines) => { let _ = tx.send(Event::InstanceLog { instance, lines }).await; }
                        Err(e) => { let _ = tx.send(Event::Notice(e)).await; }
                    }
                }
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
    let elapsed = start.elapsed().as_secs();
    instance.play_time_secs = instance.play_time_secs.saturating_add(elapsed);
    instance.last_activity = model::now();
    let _ = store.save_instance(&instance);
    prefs.record_session(&instance, started_at, elapsed);
    let _ = store.save_prefs(prefs);
    let _ = tx
        .send(Event::Idle(format!(
            "Minecraft terminó (código {})",
            code.map_or_else(|| "desconocido".into(), |c| c.to_string())
        )))
        .await;
    Ok(())
}
