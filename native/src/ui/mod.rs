//! Modular native GPUI shell matching RC8 (`feat/frontend-reimagined`, `1c9b1fc`).
//! All controls render directly through GPUI with zero WebView/Tauri dependencies.
mod creation;
mod detail;
mod home;
mod library;
mod overlays;
mod servers;
mod settings;
mod studio;

use crate::backend::{self, CatalogVersion, Command, CustomBackground, Event};
use crate::modrinth::browser::{self, InstallKey};
use crate::model::{ArchivedInstance, Instance, Loader, Preferences, Theme};
use crate::servers::ServerEngine;
use crate::theme::Palette;
use crate::visual::{self, icon};
use gpui::{
    AnyElement, Context, Entity, FontWeight, RenderImage, SharedString, StyledImage, Window,
    div, px, rgb, prelude::*,
};
use gpui_component::input::InputState;
use gpui_component::slider::{SliderEvent, SliderState, SliderValue};
use std::collections::{HashMap, VecDeque};
use std::sync::Arc;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Page {
    Home,
    Library,
    Servers,
    Studio,
    Manage,
    Content,
    Settings,
}

impl Page {
    fn label(self) -> &'static str {
        match self {
            Self::Home => "Jugar",
            Self::Library | Self::Manage | Self::Content => "Biblioteca",
            Self::Servers => "Servidores",
            Self::Studio => "Personaje",
            Self::Settings => "Configuración",
        }
    }
    fn label_en(self) -> &'static str {
        match self {
            Self::Home => "Play",
            Self::Library | Self::Manage | Self::Content => "Library",
            Self::Servers => "Servers",
            Self::Studio => "Character",
            Self::Settings => "Settings",
        }
    }
    fn icon(self) -> &'static str {
        match self {
            Self::Home => "gamepad",
            Self::Library | Self::Manage | Self::Content => "boxes",
            Self::Servers => "globe",
            Self::Studio => "shirt",
            Self::Settings => "settings",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum SettingsTab {
    General,
    Appearance,
    Scenes,
    Game,
    Accounts,
    Console,
    Addons,
    Integrations,
}

impl SettingsTab {
    fn label(self) -> &'static str {
        match self {
            Self::General => "General",
            Self::Appearance => "Apariencia",
            Self::Scenes => "Fondos",
            Self::Game => "Minecraft y Java",
            Self::Accounts => "Cuentas",
            Self::Console => "Consola y monitoreo",
            Self::Addons => "Addons",
            Self::Integrations => "Integraciones",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum DetailTab {
    Overview,
    Mods,
    Resources,
    Shaders,
    Servers,
    Worlds,
    Screenshots,
    Backups,
    Logs,
    Settings,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum NoticeKind {
    Info,
    Success,
    Error,
}

pub(super) struct NoticeItem {
    pub kind: NoticeKind,
    pub title: String,
    pub message: String,
}

pub(super) struct ServerPingDisplay {
    pub online: bool,
    pub latency_ms: Option<u64>,
    pub players_online: Option<u32>,
    pub players_max: Option<u32>,
    pub version: Option<String>,
    pub motd: Option<String>,
    pub favicon: Option<Arc<RenderImage>>,
}

pub struct Launcher {
    page: Page,
    detail_tab: DetailTab,
    tx: async_channel::Sender<Command>,
    prefs: Preferences,
    instances: Vec<Instance>,
    archived: Vec<ArchivedInstance>,
    catalog_versions: Vec<CatalogVersion>,
    chosen_version: String,
    selected: Option<String>,
    ready: bool,
    busy: bool,
    running: Option<String>,
    status: String,
    error: bool,
    progress: Option<(u64, u64)>,
    logs: VecDeque<String>,
    instance_log: Vec<String>,
    path: String,
    name: Entity<InputState>,
    version: Entity<InputState>,
    loader_version: Entity<InputState>,
    username: Entity<InputState>,
    server_name: Entity<InputState>,
    server_addr: Entity<InputState>,
    server_search: Entity<InputState>,
    server_cmd_input: Entity<InputState>,
    server_props_input: Entity<InputState>,
    server_props_pending: Option<String>,
    server_cmd_clear: bool,
    create_server_port: Entity<InputState>,
    modpack_query: Entity<InputState>,
    modrinth_query: Entity<InputState>,
    palette_query: Entity<InputState>,
    accent_hex_input: Entity<InputState>,
    jvm_args_input: Entity<InputState>,
    env_vars_input: Entity<InputState>,
    jre8_input: Entity<InputState>,
    jre17_input: Entity<InputState>,
    jre21_input: Entity<InputState>,
    jre25_input: Entity<InputState>,
    prefs_inputs_pending: bool,
    loader: Loader,
    edit_name: Entity<InputState>,
    instance_min: Entity<InputState>,
    instance_max: Entity<InputState>,
    instance_group: Entity<InputState>,
    instance_search: Entity<InputState>,
    instance_scroll: gpui::ScrollHandle,
    instance_section: usize,
    instance_pending: bool,
    create_clear_fields: bool,
    create_clear_loader: bool,
    create_default_name: Option<String>,
    confirm_archive: bool,
    search: Entity<InputState>,
    settings_search: Entity<InputState>,
    sort_by: u8,
    picker: bool,
    account_menu_open: bool,
    command_palette_open: bool,
    activity_drawer_open: bool,
    log_owner: Option<String>,
    log_scroll: gpui::ScrollHandle,
    history_only: bool,
    notifications: VecDeque<NoticeItem>,
    unread_notices: usize,
    settings_tab: SettingsTab,
    language_menu_open: bool,
    min_ram_slider: Entity<SliderState>,
    max_ram_slider: Entity<SliderState>,
    server_ram_slider: Entity<SliderState>,
    ram_sliders_pending: bool,
    bg_tab: u8,
    custom_backgrounds: Vec<CustomBackground>,
    java_status: Vec<(u8, bool)>,
    servers_tab: u8,
    servers_pinged: bool,
    server_pings: HashMap<String, ServerPingDisplay>,
    server_filter_lang: &'static str,
    server_sort: u8,
    server_page: usize,
    server_logs: HashMap<String, VecDeque<String>>,
    server_status: HashMap<String, (bool, Option<String>, u16, bool)>,
    create_modal: u8,
    create_step: u8,
    create_grid: bool,
    create_experimental: bool,
    create_loader_versions: Vec<String>,
    selected_loader_version: String,
    create_server_engine: ServerEngine,
    create_server_versions: Vec<String>,
    create_server_version: String,
    create_server_mem: u32,
    create_server_eula: bool,
    selection_targets: Vec<crate::selection::SelectionTargetView>,
    selection_target_id: String,
    selection_channel: String,
    selection_loading: bool,
    selection_integrity: Option<crate::selection::IntegrityReport>,
    selection_update: Option<crate::selection::SelectionUpdateInfo>,
    addons_list: Vec<crate::addons::InstalledAddon>,
    addon_inspection: Option<crate::addons::AddonInspection>,
    addon_consent: bool,
    update_checking: bool,
    update_available: Option<String>,
    update_status: Option<String>,
    modpack_hits: Vec<crate::modrinth::SearchHit>,
    visual_fixture: bool,
    component_theme: Option<bool>,
    character: crate::character::Character,
    pending_slim: Option<bool>,
    pending_clear_skin: bool,
    local_skin_name: Option<String>,
    studio_tab: u8,
    eldervale: crate::scene::Scene,
    hardware: Option<crate::hardware::SystemStatus>,
    dusk_image: Option<Arc<RenderImage>>,
    hardware_loaded: bool,
    microsoft: Option<String>,
    auth_device: Option<(String, String)>,
    auth_pending: bool,
    content_kind: crate::content::Kind,
    content_items: Vec<crate::content::Item>,
    content_archive: Option<String>,
    content_browse_online: bool,
    modrinth_hits: Vec<crate::modrinth::SearchHit>,
    modrinth_loading: bool,
    modrinth_request: u64,
    modrinth_clear_query: bool,
    modrinth_installs: HashMap<InstallKey, String>,
    modrinth_installed: HashMap<InstallKey, String>,
    modrinth_icons: HashMap<String, Arc<RenderImage>>,
    worlds: Vec<crate::worlds::WorldItem>,
    backups: Vec<crate::worlds::BackupItem>,
    screenshots: Vec<crate::worlds::ScreenshotItem>,
    cancel: Arc<std::sync::atomic::AtomicBool>,
    preparing_game: bool,
    cancel_requested: bool,
    pending_drop_images: Vec<Arc<RenderImage>>,
    focus_handle: gpui::FocusHandle,
}

impl Launcher {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let (tx, rx, cancel) = backend::start();
        cx.spawn(async move |weak, cx| {
            while let Ok(event) = rx.recv().await {
                if weak
                    .update(cx, |view, cx| {
                        view.accept(event);
                        for _ in 0..31 {
                            match rx.try_recv() {
                                Ok(event) => view.accept(event),
                                Err(_) => break,
                            }
                        }
                        cx.notify();
                    })
                    .is_err()
                {
                    break;
                }
            }
        })
        .detach();

        // Background Eldervale scene worker (bounded: at most 1 frame in flight).
        let executor = cx.background_executor().clone();
        cx.spawn(async move |weak, cx| loop {
            let Ok((visible, work)) = weak.update(cx, |s, _| {
                let is_eldervale = !s.prefs.dusk && s.prefs.background_id == "animated:eldervale";
                let visible = s.page == Page::Home && is_eldervale && !s.visual_fixture;
                (visible, if visible { s.eldervale.begin() } else { None })
            }) else {
                break;
            };
            if let Some((mut world, t)) = work {
                let (world, pixels) = executor
                    .spawn(async move {
                        let pixels = world.render_pixels(t);
                        (world, pixels)
                    })
                    .await;
                if weak
                    .update(cx, |s, cx| {
                        let is_eldervale =
                            !s.prefs.dusk && s.prefs.background_id == "animated:eldervale";
                        let visible = s.page == Page::Home && is_eldervale && !s.visual_fixture;
                        s.eldervale.finish(world, pixels, visible);
                        if visible {
                            cx.notify();
                        }
                    })
                    .is_err()
                {
                    break;
                }
            }
            executor
                .timer(std::time::Duration::from_millis(if visible { 42 } else { 250 }))
                .await;
        })
        .detach();

        // Background decoupled 3D character worker:
        // - Home stays fixed front-3/4 (never affected by Studio rotation).
        // - Studio runs fast 1x frames (~60 FPS) while dragging, crisp 2x on idle/release.
        let executor = cx.background_executor().clone();
        cx.spawn(async move |weak, cx| loop {
            let frame_started = std::time::Instant::now();
            let Ok((visible, fast, job)) = weak.update(cx, |s, _| {
                let is_studio = s.page == Page::Studio;
                let visible = matches!(s.page, Page::Home | Page::Studio) && !s.visual_fixture;
                let fast = !is_studio || s.character.studio_dragging || s.character.studio_dirty;
                (
                    visible,
                    fast,
                    if visible {
                        s.character.begin_frame(is_studio)
                    } else {
                        None
                    },
                )
            }) else {
                break;
            };
            if let Some(mut job) = job {
                let job_is_studio = job.is_studio;
                let (scratch, pixels) = executor
                    .spawn(async move {
                        let pixels = crate::character::render_model_pixels(
                            &mut job.scratch,
                            &job.skin,
                            job.cape.as_deref(),
                            job.slim,
                            job.yaw,
                            &job.pose,
                        );
                        (job.scratch, pixels)
                    })
                    .await;
                if weak
                    .update(cx, |s, cx| {
                        let visible = s.page == (if job_is_studio { Page::Studio } else { Page::Home })
                            && !s.visual_fixture;
                        s.character.finish_frame(job_is_studio, scratch, pixels, visible);
                        if visible {
                            cx.notify();
                        }
                    })
                    .is_err()
                {
                    break;
                }
            }
            let budget = std::time::Duration::from_millis(if !visible {
                250
            } else if fast {
                17
            } else {
                33
            });
            executor
                .timer(budget.saturating_sub(frame_started.elapsed()).max(std::time::Duration::from_millis(1)))
                .await;
        })
        .detach();

        // Background hardware inventory lookup (only while Home widget is visible).
        let executor = cx.background_executor().clone();
        cx.spawn(async move |weak, cx| loop {
            let Ok(request) = weak.update(cx, |s, _| {
                if s.ready && s.page == Page::Home && s.prefs.home_system && !s.visual_fixture {
                    Some((
                        std::path::PathBuf::from(&s.path).join("instances"),
                        s.prefs.memory_mb,
                    ))
                } else {
                    None
                }
            }) else {
                break;
            };
            let visible = request.is_some();
            if let Some((path, mem)) = request {
                let value = executor
                    .spawn(async move { crate::hardware::get_system_status(&path, mem).ok() })
                    .await;
                if weak
                    .update(cx, |s, cx| {
                        s.hardware = value;
                        s.hardware_loaded = true;
                        cx.notify();
                    })
                    .is_err()
                {
                    break;
                }
            }
            executor
                .timer(std::time::Duration::from_secs(if visible { 30 } else { 1 }))
                .await;
        })
        .detach();

        let search = cx.new(|cx| InputState::new(window, cx).placeholder("Buscar instancias…"));
        cx.observe(&search, |_, _, cx| cx.notify()).detach();
        let settings_search = cx.new(|cx| InputState::new(window, cx).placeholder("Buscar…"));
        cx.observe(&settings_search, |_, _, cx| cx.notify()).detach();
        let palette_query =
            cx.new(|cx| InputState::new(window, cx).placeholder("Buscar instancia o acción…"));
        cx.observe(&palette_query, |_, _, cx| cx.notify()).detach();
        let modrinth_query =
            cx.new(|cx| InputState::new(window, cx).placeholder("Buscar en Modrinth…"));
        cx.observe(&modrinth_query, |_, _, cx| cx.notify()).detach();
        let server_search =
            cx.new(|cx| InputState::new(window, cx).placeholder("Buscar servidor o IP…"));
        cx.observe(&server_search, |_, _, cx| cx.notify()).detach();
        let instance_search = cx.new(|cx| InputState::new(window, cx).placeholder("Buscar ajustes..."));
        cx.observe(&instance_search, |_, _, cx| cx.notify()).detach();
        let version =
            cx.new(|cx| InputState::new(window, cx).placeholder("Buscar versión..."));
        cx.observe(&version, |_, _, cx| cx.notify()).detach();

        let default_prefs = Preferences::default();
        let min_ram_slider = cx.new(|_| {
            SliderState::new()
                .max(crate::model::host_memory_mb() as f32)
                .min(512.)
                .step(1.)
                .default_value(default_prefs.min_memory_mb as f32)
        });
        cx.subscribe(&min_ram_slider, |s, _, ev: &SliderEvent, cx| {
            if let SliderEvent::Change(SliderValue::Single(v)) = ev {
                let mb = (*v).round().clamp(512., crate::model::host_memory_mb() as f32) as u32;
                s.prefs.min_memory_mb = mb.min(s.prefs.memory_mb);
                s.ram_sliders_pending |= mb != s.prefs.min_memory_mb;
                cx.notify();
            }
        })
        .detach();
        let max_ram_slider = cx.new(|_| {
            SliderState::new()
                .max(crate::model::host_memory_mb() as f32)
                .min(512.)
                .step(1.)
                .default_value(default_prefs.memory_mb as f32)
        });
        cx.subscribe(&max_ram_slider, |s, _, ev: &SliderEvent, cx| {
            if let SliderEvent::Change(SliderValue::Single(v)) = ev {
                let mb = (*v).round().clamp(512., crate::model::host_memory_mb() as f32) as u32;
                s.prefs.memory_mb = mb.max(s.prefs.min_memory_mb);
                s.ram_sliders_pending |= mb != s.prefs.memory_mb;
                cx.notify();
            }
        })
        .detach();
        let server_ram_slider = cx.new(|_| {
            SliderState::new()
                .max(crate::model::host_memory_mb() as f32)
                .min(1024.)
                .step(1.)
                .default_value(4096u32.min(crate::model::host_memory_mb()) as f32)
        });
        cx.subscribe(&server_ram_slider, |s, _, ev: &SliderEvent, cx| {
            if let SliderEvent::Change(SliderValue::Single(v)) = ev {
                s.create_server_mem = (*v).round().clamp(1024., crate::model::host_memory_mb() as f32) as u32;
                cx.notify();
            }
        })
        .detach();

        let mut view = Self {
            page: Page::Home,
            detail_tab: DetailTab::Overview,
            tx,
            prefs: default_prefs,
            instances: Vec::new(),
            archived: Vec::new(),
            catalog_versions: Vec::new(),
            chosen_version: String::new(),
            selected: None,
            ready: false,
            busy: false,
            running: None,
            status: "Abriendo el perfil experimental…".into(),
            error: false,
            progress: None,
            logs: VecDeque::new(),
            instance_log: Vec::new(),
            path: String::new(),
            name: cx.new(|cx| InputState::new(window, cx).placeholder("Ej. Survival 1.21")),
            version,
            loader_version: cx
                .new(|cx| InputState::new(window, cx).placeholder("Automática para Fabric / Quilt")),
            username: cx
                .new(|cx| InputState::new(window, cx).placeholder("Nuevo nombre local (3–16)")),
            server_name: cx.new(|cx| InputState::new(window, cx).placeholder("Nombre del servidor")),
            server_addr: cx.new(|cx| InputState::new(window, cx).placeholder("mc.ejemplo.net")),
            server_search,
            server_cmd_input: cx
                .new(|cx| InputState::new(window, cx).placeholder("Comando de consola (ej. list, say hola)")),
            server_props_input: cx.new(|cx| {
                InputState::new(window, cx).placeholder("server-port=25565\nmotd=Mi servidor")
            }),
            server_props_pending: None,
            server_cmd_clear: false,
            create_server_port: cx
                .new(|cx| InputState::new(window, cx).placeholder("25565 (opcional)")),
            modpack_query: cx
                .new(|cx| InputState::new(window, cx).placeholder("Buscar modpack en Modrinth…")),
            modrinth_query,
            palette_query,
            accent_hex_input: cx.new(|cx| InputState::new(window, cx).placeholder("#3b82f6")),
            jvm_args_input: cx.new(|cx| {
                InputState::new(window, cx).placeholder("Argumentos JVM (ej. -XX:+UseG1GC)")
            }),
            env_vars_input: cx.new(|cx| {
                InputState::new(window, cx).placeholder("Variables de entorno (KEY=VALUE)")
            }),
            jre8_input: cx.new(|cx| InputState::new(window, cx).placeholder("Ruta Java 8 (opcional)")),
            jre17_input: cx
                .new(|cx| InputState::new(window, cx).placeholder("Ruta Java 17 (opcional)")),
            jre21_input: cx
                .new(|cx| InputState::new(window, cx).placeholder("Ruta Java 21 (opcional)")),
            jre25_input: cx
                .new(|cx| InputState::new(window, cx).placeholder("Ruta Java 25 (opcional)")),
            prefs_inputs_pending: false,
            loader: Loader::Vanilla,
            microsoft: None,
            auth_device: None,
            auth_pending: false,
            content_kind: Default::default(),
            content_items: Vec::new(),
            content_archive: None,
            content_browse_online: false,
            modrinth_hits: Vec::new(),
            modrinth_loading: false,
            modrinth_request: 0,
            modrinth_clear_query: false,
            modrinth_installs: HashMap::new(),
            modrinth_installed: HashMap::new(),
            modrinth_icons: HashMap::new(),
            worlds: Vec::new(),
            backups: Vec::new(),
            screenshots: Vec::new(),
            cancel,
            preparing_game: false,
            cancel_requested: false,
            edit_name: cx.new(|cx| {
                InputState::new(window, cx).placeholder("Dejar vacío para conservar el nombre")
            }),
            instance_min: cx.new(|cx| InputState::new(window, cx).placeholder("Global")),
            instance_max: cx.new(|cx| InputState::new(window, cx).placeholder("Global")),
            instance_group: cx.new(|cx| InputState::new(window, cx).placeholder("Sin grupo")),
            instance_search,
            instance_scroll: gpui::ScrollHandle::new(),
            instance_section: 0,
            instance_pending: false,
            create_clear_fields: false,
            create_clear_loader: false,
            create_default_name: None,
            confirm_archive: false,
            search,
            settings_search,
            sort_by: 0,
            picker: false,
            account_menu_open: false,
            command_palette_open: false,
            activity_drawer_open: false,
            log_owner: None,
            log_scroll: gpui::ScrollHandle::new(),
            history_only: false,
            notifications: VecDeque::new(),
            unread_notices: 0,
            settings_tab: SettingsTab::General,
            language_menu_open: false,
            min_ram_slider,
            max_ram_slider,
            server_ram_slider,
            ram_sliders_pending: false,
            bg_tab: 0,
            custom_backgrounds: Vec::new(),
            java_status: Vec::new(),
            servers_tab: 0,
            servers_pinged: false,
            server_pings: HashMap::new(),
            server_filter_lang: "all",
            server_sort: 0,
            server_page: 0,
            server_logs: HashMap::new(),
            server_status: HashMap::new(),
            create_modal: 0,
            create_step: 0,
            create_grid: true,
            create_experimental: false,
            create_loader_versions: Vec::new(),
            selected_loader_version: String::new(),
            create_server_engine: ServerEngine::Paper,
            create_server_versions: Vec::new(),
            create_server_version: String::new(),
            create_server_mem: 4096u32.min(crate::model::host_memory_mb()),
            create_server_eula: false,
            selection_targets: Vec::new(),
            selection_target_id: String::new(),
            selection_channel: "stable".into(),
            selection_loading: false,
            selection_integrity: None,
            selection_update: None,
            addons_list: Vec::new(),
            addon_inspection: None,
            addon_consent: false,
            update_checking: false,
            update_available: None,
            update_status: None,
            modpack_hits: Vec::new(),
            visual_fixture: false,
            component_theme: None,
            character: crate::character::Character::new(),
            pending_slim: None,
            pending_clear_skin: false,
            local_skin_name: None,
            studio_tab: 0,
            eldervale: crate::scene::Scene::new(),
            hardware: None,
            hardware_loaded: false,
            dusk_image: None,
            pending_drop_images: Vec::new(),
            focus_handle: cx.focus_handle(),
        };
        if let Ok(mode) = std::env::var("TFL_GPUI_VISUAL_FIXTURE") {
            view.setup_fixture(&mode);
        }
        view
    }

    pub(super) fn push_notice(
        &mut self,
        kind: NoticeKind,
        title: impl Into<String>,
        message: impl Into<String>,
    ) {
        if self.notifications.len() >= 40 {
            self.notifications.pop_back();
        }
        self.notifications.push_front(NoticeItem {
            kind,
            title: title.into(),
            message: message.into(),
        });
        if !self.activity_drawer_open || !self.history_only {
            self.unread_notices = self.unread_notices.saturating_add(1);
        }
    }

    fn setup_fixture(&mut self, mode: &str) {
        self.visual_fixture = true;
        self.ready = true;
        self.prefs.username = "Alex".into();
        self.prefs.offline_accounts = vec!["Alex".into()];
        self.prefs.dusk = !mode.contains("animated");
        self.prefs.background_id = if mode.contains("animated") {
            "animated:eldervale".into()
        } else {
            "static:dusk".into()
        };
        self.prefs.theme = if mode.contains("oled") {
            Theme::Oled
        } else if mode.contains("light") {
            Theme::Light
        } else {
            Theme::Dark
        };
        self.prefs.pixel = !mode.contains("modern");
        self.prefs.accent = 0x3b82f6;
        self.java_status = vec![(8, true), (17, true), (21, true), (25, false)];

        for (addr, ms, online, max, ver, motd) in [
            ("mc.hypixel.net", 42, 34210, 200000, "1.8-1.21", "Hypixel Network [1.8-1.21]"),
            ("play.wynncraft.com", 68, 1840, 5000, "1.20.4", "Wynncraft · The Minecraft MMORPG"),
            ("mc.universocraft.com", 55, 8920, 25000, "1.8-1.21", "UniversoCraft · Comunidad ES"),
            ("play.mccisland.net", 91, 2150, 10000, "1.21.4", "MCC Island · Open Beta"),
            ("play.cubecraft.net", 112, 4310, 15000, "1.20.6", "CubeCraft Games"),
            ("play.infection.fun", 74, 420, 2000, "1.21.1", "Infection · Survival ES"),
        ] {
            self.server_pings.insert(
                addr.to_owned(),
                ServerPingDisplay {
                    online: true,
                    latency_ms: Some(ms),
                    players_online: Some(online),
                    players_max: Some(max),
                    version: Some(ver.into()),
                    motd: Some(motd.into()),
                    favicon: None,
                },
            );
        }

        for (name, uuid, loader, version) in [
            ("Horizontes", "horizons", Loader::Fabric, "1.21.1"),
            ("Create · New beginnings", "create", Loader::Forge, "1.21.1"),
            ("Vanilla stories", "vanilla", Loader::Vanilla, "1.21.1"),
            ("TFL Client 1.8.9", "tfl-selection", Loader::OrnitheGen2, "1.8.9"),
        ] {
            self.instances.push(Instance {
                name: name.into(),
                uuid: uuid.into(),
                loader,
                mc_version: version.into(),
                loader_version: None,
                launch_version_id: version.into(),
                last_played: 1729000000,
                last_activity: 1729000000,
                play_time_secs: if uuid == "horizons" { 3600 } else { 12600 },
                min_memory: None,
                max_memory: None,
                extra: Default::default(),
            });
        }
        self.selected = Some("Horizontes".into());
        self.path = r"C:\Users\Alex\AppData\Local\TFLClient-GPUI".into();
        if mode.starts_with("wizard-") || mode.starts_with("instance-") || mode.starts_with("options-") {
            self.prefs.accent = 0xb77b56;
        }
        if mode.starts_with("wizard-") {
            self.page = Page::Library;
            self.create_modal = 2;
            self.create_grid = mode.contains("grid");
            self.chosen_version = "26.4.1".into();
            self.catalog_versions = ["26.4.1","26.4","26.3","26.2","26.1.2","26.1.1","26.1","1.21.11","1.21.10","1.21.9","1.21.8","1.21.7","1.20.6","1.19.4","1.18.2","1.17.1"]
                .into_iter().map(|id| CatalogVersion {
                    id:id.into(), is_release:true,
                    release_date: match id {
                        "26.4.1" | "26.4" => "2026-12",
                        "26.3" => "2026-09",
                        "26.2" => "2026-06",
                        "26.1.2" | "26.1.1" => "2026-04",
                        "26.1" => "2026-03",
                        "1.21.11" => "2025-12",
                        _ => "",
                    }.to_owned(),
                }).collect();
        } else if mode.starts_with("instance-") {
            self.page = Page::Manage;
            self.detail_tab = DetailTab::Settings;
            self.instance_pending = true;
        } else if mode.starts_with("options-") {
            self.page = Page::Settings;
            self.settings_tab = match mode.split('-').nth(1) {
                Some("accounts") => SettingsTab::Accounts,
                Some("addons") => SettingsTab::Addons,
                Some("console") => SettingsTab::Console,
                Some("integrations") => SettingsTab::Integrations,
                _ => SettingsTab::General,
            };
        } else if mode.contains("library") {
            self.page = Page::Library;
        } else if mode.contains("servers") {
            self.page = Page::Servers;
            self.servers_tab = 0;
        } else if mode.contains("settings-scenes") {
            self.page = Page::Settings;
            self.settings_tab = SettingsTab::Scenes;
            self.bg_tab = 0;
        } else if mode.contains("settings-general") {
            self.page = Page::Settings;
            self.settings_tab = SettingsTab::General;
            self.language_menu_open = true;
        } else if mode.contains("settings-game") {
            self.page = Page::Settings;
            self.settings_tab = SettingsTab::Game;
            self.ram_sliders_pending = true;
        } else if mode.contains("settings") {
            self.page = Page::Settings;
            self.settings_tab = SettingsTab::Appearance;
        } else if mode.contains("detail") {
            self.page = Page::Manage;
            self.detail_tab = DetailTab::Overview;
            self.selected = Some("Create · New beginnings".into());
        } else if mode.contains("studio") {
            self.page = Page::Studio;
        }
    }

    fn accept(&mut self, event: Event) {
        if self.visual_fixture {
            return;
        }
        match event {
            Event::Ready {
                instances,
                prefs,
                path,
            } => {
                self.ready = true;
                self.pending_slim = Some(prefs.slim_model);
                self.prefs = prefs;
                self.prefs_inputs_pending = true;
                self.ram_sliders_pending = true;
                self.path = path;
                self.set_instances(instances);
                self.status = "Todo listo".into();
                let mut args = std::env::args_os().skip(1);
                if args.next().as_deref() == Some(std::ffi::OsStr::new("--instance"))
                    && let Some(name) = args.next().and_then(|n| n.into_string().ok())
                {
                    if self.instances.iter().any(|i| i.name == name && i.is_supported()) {
                        self.selected = Some(name);
                        self.launch_selected();
                    } else {
                        self.push_notice(NoticeKind::Error, "Acceso directo",
                            format!("No se encontró la instancia {name}."));
                    }
                }
                // Ping quick-access / favorite servers so Home displays real favicons.
                let mut addrs: Vec<String> = self
                    .prefs
                    .favorite_servers
                    .iter()
                    .take(4)
                    .map(|s| s.address.clone())
                    .collect();
                if addrs.is_empty() {
                    addrs = vec![
                        "mc.hypixel.net".into(),
                        "play.wynncraft.com".into(),
                        "mc.universocraft.com".into(),
                        "mc.hycraft.us".into(),
                    ];
                }
                let _ = self.tx.try_send(Command::PingServers(addrs));
            }
            Event::Instances(instances) => self.set_instances(instances),
            Event::Versions(versions) => {
                if !versions.iter().any(|v| v.id == self.chosen_version) {
                    self.chosen_version = versions.iter().find(|v| v.is_release)
                        .map(|v| v.id.clone()).unwrap_or_default();
                }
                self.catalog_versions = versions;
            }
            Event::LoaderVersions {
                mc_version,
                loader,
                versions,
            } => {
                if self.chosen_version == mc_version && self.loader == loader {
                    self.selected_loader_version = versions.first().cloned().unwrap_or_default();
                    self.create_loader_versions = versions;
                }
            }
            Event::Archived(items) => self.archived = items,
            Event::Preferences(prefs) => {
                self.busy = false;
                self.prefs = prefs;
                self.prefs_inputs_pending = true;
                self.ram_sliders_pending = true;
                self.status = "Preferencias guardadas".into();
                self.error = false;
            }
            Event::Notice(s) => {
                self.status = s.clone();
                self.push_notice(NoticeKind::Info, "Aviso", s);
            }
            Event::AuthDevice { code, url } => {
                self.auth_device = Some((code, url));
                self.status = "Esperando autorización en Microsoft".into();
            }
            Event::Content {
                instance,
                kind,
                items,
            } => {
                if self.selected.as_deref() == Some(instance.as_str()) && self.content_kind == kind {
                    self.modrinth_installed.retain(|key, filename| {
                        key.kind != kind || key.instance != instance || items.iter().any(|item| {
                            item.name.trim_end_matches(".disabled") == filename.trim_end_matches(".disabled")
                        })
                    });
                    self.content_items = items;
                }
                self.busy = false;
                self.error = false;
                self.status = "Contenido actualizado".into();
            }
            Event::ModrinthResults { instance, kind, request, result } => {
                if !self.content_browse_online || self.modrinth_request != request
                    || self.selected.as_ref() != Some(&instance) || self.content_kind != kind
                {
                    return;
                }
                self.modrinth_loading = false;
                match result {
                    Ok((hits, installed)) => {
                        match installed {
                            Ok(files) => {
                                for (project_id, file) in files {
                                    let key = InstallKey { instance: instance.clone(), kind, project_id };
                                    self.modrinth_installed.insert(key, file);
                                }
                            }
                            Err(e) => self.push_notice(NoticeKind::Error, "Modrinth",
                                format!("No se pudieron identificar todos los archivos instalados. {e}")),
                        }
                        self.request_icons(browser::icon_urls(&hits));
                        self.modrinth_hits = hits;
                    }
                    Err(e) => self.push_notice(NoticeKind::Error, "Modrinth", e),
                }
            }
            Event::ModrinthInstalled { key, result } => {
                let title = self.modrinth_installs.remove(&key).unwrap_or_else(|| key.project_id.clone());
                match result {
                    Ok(item) => {
                        self.push_notice(NoticeKind::Success, "Modrinth",
                            format!("{title} instalado en {} · {}", key.instance, key.kind.label()));
                        if self.selected.as_ref() == Some(&key.instance) && self.content_kind == key.kind {
                            self.content_items.retain(|old| old.name != item.name);
                            self.content_items.push(item.clone());
                            self.content_items.sort_by_key(|it| it.name.to_ascii_lowercase());
                        }
                        self.modrinth_installed.insert(key, item.name);
                    }
                    Err(e) => self.push_notice(NoticeKind::Error, title, format!("{} · {e}", key.instance)),
                }
            }
            Event::ModrinthIcon { url, pixels } => {
                let visible = |url: &String| self.modrinth_hits.iter().chain(&self.modpack_hits)
                    .any(|h| h.icon_url.as_ref() == Some(url));
                if self.modrinth_icons.contains_key(&url) || !visible(&url) { return; }
                if self.modrinth_icons.len() >= 80
                    && let Some(old) = self.modrinth_icons.keys().find(|u| !visible(u)).cloned()
                    && let Some(texture) = self.modrinth_icons.remove(&old)
                {
                    self.pending_drop_images.push(texture);
                }
                self.modrinth_icons.insert(url,
                    Arc::new(RenderImage::new(smallvec::smallvec![image::Frame::new(pixels)])));
            }
            Event::ModrinthModpacks(hits) => {
                self.request_icons(browser::icon_urls(&hits));
                self.modpack_hits = hits;
            }
            Event::Worlds { instance, items } => {
                if self.selected.as_deref() == Some(instance.as_str()) {
                    self.worlds = items;
                }
            }
            Event::Backups { instance, items } => {
                if self.selected.as_deref() == Some(instance.as_str()) {
                    self.backups = items;
                }
            }
            Event::Screenshots { instance, items } => {
                if self.selected.as_deref() == Some(instance.as_str()) {
                    self.screenshots = items;
                }
            }
            Event::InstanceLog { instance, lines } => {
                if self.selected.as_deref() == Some(instance.as_str()) {
                    self.instance_log = lines;
                    if self.prefs.console_follow { self.log_scroll.scroll_to_bottom(); }
                }
            }
            Event::ServerPing(status) => {
                let key = status.address.to_ascii_lowercase();
                let favicon = status.favicon_bgra.map(|img| {
                    Arc::new(RenderImage::new(smallvec::smallvec![image::Frame::new(img)]))
                });
                if let Some(old) = self.server_pings.insert(
                    key,
                    ServerPingDisplay {
                        online: status.online,
                        latency_ms: status.latency_ms,
                        players_online: status.players_online,
                        players_max: status.players_max,
                        version: status.version,
                        motd: status.motd,
                        favicon,
                    },
                ) && let Some(old_tex) = old.favicon
                {
                    self.pending_drop_images.push(old_tex);
                }
            }
            Event::ServerVersions { engine, versions } => {
                if self.create_server_engine == engine {
                    self.create_server_version = versions.first().cloned().unwrap_or_default();
                    self.create_server_versions = versions;
                }
            }
            Event::ServerStatus {
                instance,
                running,
                local_ip,
                port,
                eula_accepted,
            } => {
                self.server_status
                    .insert(instance, (running, local_ip, port, eula_accepted));
            }
            Event::ServerLog { instance, line } => {
                let entry = self.server_logs.entry(instance).or_default();
                if entry.len() >= 250 {
                    entry.pop_front();
                }
                entry.push_back(line);
            }
            Event::ServerProperties { instance, content } => {
                if self.selected.as_deref() == Some(instance.as_str()) {
                    self.server_props_pending = Some(content);
                }
            }
            Event::JavaStatus(statuses) => {
                self.java_status = statuses;
            }
            Event::Backgrounds(bgs) => {
                self.custom_backgrounds = bgs;
            }
            Event::SelectionCatalog(targets) => {
                self.selection_loading = false;
                if self.selection_target_id.is_empty()
                    || !targets.iter().any(|t| t.target_id == self.selection_target_id)
                {
                    if let Some(first) = targets.first() {
                        self.selection_target_id = first.target_id.clone();
                        if let Some(ch) = first.channels.first() {
                            self.selection_channel = ch.channel.clone();
                        }
                    }
                } else if let Some(target) =
                    targets.iter().find(|t| t.target_id == self.selection_target_id)
                    && !target.channels.iter().any(|c| c.channel == self.selection_channel)
                    && let Some(ch) = target.channels.first()
                {
                    self.selection_channel = ch.channel.clone();
                }
                self.selection_targets = targets;
            }
            Event::SelectionIntegrity { report, .. } => {
                self.busy = false;
                let ok = report.is_valid;
                let issues =
                    report.missing.len() + report.corrupted.len() + report.foreign_mods.len();
                let msg = if ok {
                    self.t("Integridad verificada correctamente.", "Integrity verified.")
                } else {
                    format!(
                        "{} ({issues})",
                        self.t("Archivos dañados o faltantes", "Corrupted or missing files")
                    )
                };
                self.push_notice(
                    if ok {
                        NoticeKind::Success
                    } else {
                        NoticeKind::Error
                    },
                    "TFL Selection",
                    msg,
                );
                self.selection_integrity = Some(report);
            }
            Event::SelectionUpdate { update, .. } => {
                self.busy = false;
                if let Some(ref upd) = update {
                    self.push_notice(
                        NoticeKind::Info,
                        "TFL Selection",
                        format!(
                            "{} {}",
                            self.t("Actualización disponible:", "Update available:"),
                            upd.latest_release
                        ),
                    );
                } else {
                    self.push_notice(
                        NoticeKind::Success,
                        "TFL Selection",
                        self.t("Ya tienes la última versión.", "Already up to date."),
                    );
                }
                self.selection_update = update;
            }
            Event::AddonsCatalog(items) => {
                self.addons_list = items;
                self.busy = false;
            }
            Event::AddonInspected(insp) => {
                self.addon_inspection = Some(insp);
                self.addon_consent = false;
                self.busy = false;
            }
            Event::LauncherUpdate {
                checking,
                available,
                message,
            } => {
                self.update_checking = checking;
                self.update_available = available;
                self.update_status = message;
            }
            Event::Cosmetics {
                username,
                skin,
                cape,
                slim,
            } => {
                if username.eq_ignore_ascii_case(self.account_name())
                    && let Some(old) = self.character.set_remote_profile(skin, cape, slim)
                {
                    self.pending_drop_images.extend(old);
                }
            }
            Event::LocalSkin { name, skin } => {
                self.local_skin_name = Some(name.clone());
                if let Some(old) = self.character.set_custom_skin(skin) {
                    self.pending_drop_images.extend(old);
                }
                self.status = format!("Skin cargada en vista previa: {name}");
                self.push_notice(
                    NoticeKind::Success,
                    "Skin aplicada",
                    format!("Vista previa actualizada con {name}."),
                );
            }
            Event::AuthAccount(name) => {
                self.microsoft = name;
                self.auth_device = None;
                self.auth_pending = false;
            }
            Event::Error(s) => {
                self.selection_loading = false;
                self.preparing_game = false;
                self.cancel_requested = false;
                self.auth_pending = false;
                self.auth_device = None;
                self.busy = false;
                self.running = None;
                self.progress = None;
                self.error = true;
                self.status = s.clone();
                self.push_notice(NoticeKind::Error, "Error", s);
            }
            Event::Busy(s) => {
                self.busy = true;
                self.status = s;
                self.progress = None;
                self.error = false;
            }
            Event::Progress {
                label,
                current,
                total,
            } => {
                if !self.cancel_requested {
                    self.status = label;
                }
                self.progress = Some((current, total));
            }
            Event::Running(s) => {
                self.preparing_game = false;
                self.cancel_requested = false;
                self.running = Some(s.clone());
                self.busy = true;
                self.status = format!("{s} en ejecución");
                self.progress = None;
                self.push_notice(NoticeKind::Success, "Instancia iniciada", format!("{s} está en ejecución."));
            }
            Event::Log(s) => {
                if self.logs.len() >= 500 {
                    self.logs.pop_front();
                }
                self.logs.push_back(s);
                if self.prefs.console_follow && self.log_owner == self.selected {
                    self.log_scroll.scroll_to_bottom();
                }
            }
            Event::Idle(s) => {
                self.preparing_game = false;
                self.cancel_requested = false;
                self.auth_pending = false;
                self.auth_device = None;
                self.running = None;
                self.busy = false;
                self.status = s.clone();
                self.progress = None;
                self.error = false;
                if !s.is_empty() && s != "Todo listo" {
                    self.push_notice(NoticeKind::Success, "Completado", s);
                }
            }
        }
    }

    pub(super) fn t(&self, es: &str, en: &str) -> String {
        let lang = &self.prefs.language;
        for addon in self.addons_list.iter().filter(|a| a.enabled) {
            for l in &addon.manifest.languages {
                if l.locale.eq_ignore_ascii_case(lang)
                    && let Some(val) = l.messages.get(en).and_then(|v| v.as_str())
                {
                    return val.to_owned();
                }
            }
        }
        crate::i18n::tr(lang, es, en).to_owned()
    }

    fn set_instances(&mut self, instances: Vec<Instance>) {
        if let Some(old) = self.selected_instance()
            && let Some(current) = instances.iter().find(|i| i.uuid == old.uuid)
            && current.name != old.name
        {
            if self.log_owner.as_ref() == Some(&old.name) { self.log_owner = Some(current.name.clone()); }
            self.selected = Some(current.name.clone());
            self.instance_pending = true;
        }
        self.instances = instances;
        if self
            .selected
            .as_ref()
            .is_none_or(|name| !self.instances.iter().any(|i| &i.name == name))
        {
            self.selected = self.instances.first().map(|i| i.name.clone());
        }
    }

    fn request_icons(&mut self, urls: std::collections::HashSet<String>) {
        let missing: Vec<_> = urls.into_iter()
            .filter(|url| !self.modrinth_icons.contains_key(url)).collect();
        if !missing.is_empty() {
            let _ = self.tx.try_send(Command::ModrinthIcons(missing));
        }
    }

    fn project_icon(&self, hit: &crate::modrinth::SearchHit, p: Palette) -> AnyElement {
        if let Some(tex) = hit.icon_url.as_ref().and_then(|url| self.modrinth_icons.get(url)) {
            gpui::img(tex.clone()).size(px(40.)).flex_shrink_0()
                .object_fit(gpui::ObjectFit::Contain).into_any_element()
        } else {
            div().size(px(40.)).flex_shrink_0().flex().items_center().justify_center()
                .child(icon("puzzle", 24., p.accent)).into_any_element()
        }
    }

    pub(super) fn send(&mut self, command: Command, starts_busy: bool) {
        if self.visual_fixture {
            return;
        }
        let changing = match &command {
            Command::UpdateInstance { name, .. } | Command::ArchiveInstance(name)
            | Command::DuplicateInstance(name) | Command::Launch(name)
            | Command::ExportInstance(name) | Command::VerifyInstance(name)
            | Command::SetInstanceGroup(name, _) | Command::RepairSelection(name) => Some(name),
            Command::InstallSelectionTarget { instance_name, .. } => Some(instance_name),
            _ => None,
        };
        if let Some(name) = changing
            && self.modrinth_installs.keys().any(|key| key.instance.eq_ignore_ascii_case(name))
        {
            self.history_only = false;
            self.activity_drawer_open = true;
            self.push_notice(NoticeKind::Info, "Modrinth",
                format!("Espera a que terminen las descargas de {name} antes de continuar."));
            return;
        }
        if self.tx.try_send(command).is_err() {
            self.status = "El servicio nativo no está disponible".into();
            self.push_notice(NoticeKind::Error, "Error", self.status.clone());
            self.error = true;
            return;
        }
        if starts_busy {
            self.busy = true;
            self.error = false;
            self.status = "Preparando…".into();
        }
    }

    pub(super) fn save(&mut self, prefs: Preferences) {
        if self.visual_fixture {
            self.prefs = prefs;
            return;
        }
        if self.ready && !self.busy {
            self.send(Command::SavePreferences(prefs), true);
        }
    }

    pub(super) fn choose(&mut self, page: Page) {
        self.page = page;
        self.picker = false;
        self.account_menu_open = false;
        self.language_menu_open = false;
        if page == Page::Servers && !self.servers_pinged && !self.visual_fixture {
            self.servers_pinged = true;
            self.ping_all_directory();
        }
        if page == Page::Settings && self.settings_tab == SettingsTab::General && !self.busy {
            self.send(Command::ListArchived, false);
        }
        if page == Page::Settings && self.settings_tab == SettingsTab::Game && !self.visual_fixture {
            self.send(Command::CheckJavaStatus, false);
        }
    }

    pub(super) fn launch_selected(&mut self) {
        if self.busy || !self.ready {
            return;
        }
        if let Some(name) = self.selected.clone() {
            self.log_owner = Some(name.clone());
            self.logs.clear();
            self.instance_log.clear();
            self.preparing_game = true;
            self.cancel_requested = false;
            self.cancel.store(false, std::sync::atomic::Ordering::Release);
            self.send(Command::Launch(name), true);
            if !self.busy {
                self.preparing_game = false;
            }
        }
    }

    fn cancel_preparation(&mut self) {
        if self.preparing_game {
            self.cancel.store(true, std::sync::atomic::Ordering::Release);
            self.cancel_requested = true;
            self.status = "Cancelación solicitada; espera a que termine la etapa actual.".into();
        }
    }

    pub(super) fn button(
        &self,
        cx: &Context<Self>,
        id: impl Into<SharedString>,
        label: impl Into<SharedString>,
        active: bool,
        enabled: bool,
        action: impl Fn(&mut Self, &mut Context<Self>) + 'static,
    ) -> AnyElement {
        let label: SharedString = label.into();
        self.control(
            cx,
            id,
            div().whitespace_nowrap().child(label).into_any_element(),
            active,
            enabled,
            action,
        )
    }

    pub(super) fn control(
        &self,
        cx: &Context<Self>,
        id: impl Into<SharedString>,
        content: AnyElement,
        primary: bool,
        enabled: bool,
        action: impl Fn(&mut Self, &mut Context<Self>) + 'static,
    ) -> AnyElement {
        let p = Palette::new(&self.prefs);
        let bg = if primary && enabled {
            p.accent
        } else {
            p.elevated
        };
        let fg = if primary && enabled {
            p.accent_fg
        } else if enabled {
            p.text
        } else {
            p.muted
        };
        let id: SharedString = id.into();
        let surf = if primary && enabled {
            p.surface_accent(bg, true)
        } else {
            p.surface(bg, true)
        };
        let element = surf
            .id(id)
            .flex()
            .items_center()
            .justify_center()
            .gap_2()
            .px_3()
            .h(px(34.))
            .flex_shrink_0()
            .text_color(rgb(fg))
            .text_size(px(12.5))
            .font_weight(FontWeight::SEMIBOLD)
            .child(content);
        if enabled {
            element
                .cursor_pointer()
                .hover(move |s| {
                    if p.pixel {
                        s.opacity(0.88)
                    } else {
                        s.bg(rgb(if primary { p.accent_hover } else { p.border_subtle }))
                    }
                })
                .on_click(cx.listener(move |this, _, _, cx| {
                    action(this, cx);
                    cx.notify();
                }))
                .into_any_element()
        } else {
            element.opacity(0.55).into_any_element()
        }
    }

    fn nav(&self, cx: &Context<Self>, page: Page, p: Palette, compact: bool) -> AnyElement {
        let selected = self.page == page
            || (page == Page::Library && matches!(self.page, Page::Manage | Page::Content));
        let color = if selected { p.text } else { p.nav_idle_text };
        let base = if selected {
            p.surface_outlined(p.nav_active_bg, p.nav_active_border, false, 5.)
        } else {
            div().relative().rounded(px(5.))
        };
        base.id(page.label())
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(if compact { px(5.) } else { px(7.) })
            .w_full()
            .h(px(if compact { 52. } else { 62. }))
            .px_0()
            .text_color(rgb(color))
            .cursor_pointer()
            .hover(move |s| s.bg(rgb(p.nav_hover_bg)).text_color(rgb(p.text)))
            .child(icon(page.icon(), 18., color))
            .child(
                div()
                    .text_size(px(9.5))
                    .font_weight(FontWeight::SEMIBOLD)
                    .whitespace_nowrap()
                    .child(self.t(page.label(), page.label_en())),
            )
            .on_click(cx.listener(move |this, _, _, cx| {
                this.choose(page);
                cx.notify();
            }))
            .into_any_element()
    }

    pub(super) fn account_name(&self) -> &str {
        self.microsoft.as_deref().unwrap_or(&self.prefs.username)
    }

    pub(super) fn selected_instance(&self) -> Option<&Instance> {
        self.selected
            .as_ref()
            .and_then(|name| self.instances.iter().find(|i| &i.name == name))
    }

    pub(super) fn open_manage(&mut self) {
        self.instance_pending = true;
        self.instance_section = 0;
        self.instance_scroll = gpui::ScrollHandle::new();
        self.log_scroll = gpui::ScrollHandle::new();
        self.instance_log.clear();
        self.worlds.clear();
        self.backups.clear();
        self.screenshots.clear();
        self.selection_integrity = None;
        self.selection_update = None;
        self.confirm_archive = false;
        self.detail_tab = DetailTab::Overview;
        self.reset_explorer();
        self.choose(Page::Manage);
    }

    pub(super) fn instance_mark(&self, i: &Instance, p: Palette, side: f32) -> AnyElement {
        if i.loader == Loader::OrnitheGen2 || i.extra.get("selection").is_some_and(|v| !v.is_null())
        {
            return icon("logo", side, if p.light { 0x0e111c } else { p.text }).into_any_element();
        }
        let engine = i
            .extra
            .get("server_type")
            .and_then(|v| v.as_str())
            .unwrap_or(i.loader.label())
            .to_ascii_lowercase();
        if [
            "vanilla", "fabric", "forge", "neoforge", "quilt", "paper", "purpur", "folia",
            "divinemc", "leaf", "mohist", "arclight",
        ]
        .contains(&engine.as_str())
        {
            let asset = visual::asset(
                &format!("engine-icons/{engine}.png"),
                &format!("../static/engine-icons/{engine}.png"),
            );
            if asset.is_file() {
                return gpui::img(asset)
                    .size(px(side))
                    .object_fit(gpui::ObjectFit::Contain)
                    .into_any_element();
            }
        }
        icon("boxes", side, p.accent).into_any_element()
    }

    pub fn can_close(&mut self, cx: &mut Context<Self>) -> bool {
        if !self.busy && self.modrinth_installs.is_empty() {
            return true;
        }
        if self.auth_pending {
            self.page = Page::Settings;
            self.status = "Cancela o termina la autorización de Microsoft antes de cerrar.".into();
            self.push_notice(NoticeKind::Info, "Microsoft", self.status.clone());
            self.settings_tab = SettingsTab::Accounts;
            cx.notify();
            return false;
        }
        self.history_only = false;
        self.activity_drawer_open = true;
        self.unread_notices = 0;
        self.push_notice(NoticeKind::Info, "TFL Client", "Espera a que termine la operación o detén Minecraft antes de cerrar.");
        cx.notify();
        false
    }
}

impl gpui::Render for Launcher {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = Palette::new(&self.prefs);
        if self.page == Page::Home
            && (self.prefs.dusk || self.prefs.background_id == "static:dusk")
            && self.dusk_image.is_none()
        {
            self.dusk_image = Some(crate::scene::dusk_texture());
        }
        let light = self.prefs.theme == Theme::Light;
        if self.component_theme != Some(light) {
            self.component_theme = Some(light);
            gpui_component::Theme::change(
                if light {
                    gpui_component::ThemeMode::Light
                } else {
                    gpui_component::ThemeMode::Dark
                },
                Some(window),
                cx,
            );
        }
        if let Some(content) = self.server_props_pending.take() {
            self.server_props_input
                .update(cx, |inp, cx| inp.set_value(content, window, cx));
        }
        if std::mem::take(&mut self.instance_pending) && let Some(i) = self.selected_instance().cloned() {
            let group = i.extra.get("group").and_then(|v| v.as_str()).unwrap_or_default().to_owned();
            for (input, value) in [
                (&self.edit_name, i.name),
                (&self.instance_min, i.min_memory.map(|m| m.to_string()).unwrap_or_default()),
                (&self.instance_max, i.max_memory.map(|m| m.to_string()).unwrap_or_default()),
                (&self.instance_group, group),
                (&self.instance_search, String::new()),
            ] {
                input.update(cx, |inp, cx| inp.set_value(value, window, cx));
            }
        }
        if std::mem::take(&mut self.create_clear_fields) {
            self.version.update(cx, |inp,cx| inp.set_value("",window,cx));
            self.name.update(cx, |inp,cx| inp.set_value("",window,cx));
        }
        if std::mem::take(&mut self.create_clear_loader) {
            self.loader_version.update(cx, |inp,cx| inp.set_value("",window,cx));
        }
        if let Some(name) = self.create_default_name.take() {
            self.name.update(cx, |inp,cx| inp.set_value(name,window,cx));
        }
        if self.modrinth_clear_query {
            self.modrinth_clear_query = false;
            self.modrinth_query.update(cx, |inp, cx| inp.set_value("", window, cx));
        }
        if self.server_cmd_clear {
            self.server_cmd_clear = false;
            self.server_cmd_input
                .update(cx, |inp, cx| inp.set_value("", window, cx));
        }
        if self.prefs_inputs_pending {
            self.prefs_inputs_pending = false;
            let hex = format!("#{:06x}", self.prefs.accent & 0xffffff);
            let jvm = self.prefs.jvm_args.clone();
            let env = self.prefs.env_vars.clone();
            let j8 = self.prefs.jre8_path.clone();
            let j17 = self.prefs.jre17_path.clone();
            let j21 = self.prefs.jre21_path.clone();
            let j25 = self.prefs.jre25_path.clone();
            self.accent_hex_input
                .update(cx, |inp, cx| inp.set_value(hex, window, cx));
            self.jvm_args_input
                .update(cx, |inp, cx| inp.set_value(jvm, window, cx));
            self.env_vars_input
                .update(cx, |inp, cx| inp.set_value(env, window, cx));
            self.jre8_input
                .update(cx, |inp, cx| inp.set_value(j8, window, cx));
            self.jre17_input
                .update(cx, |inp, cx| inp.set_value(j17, window, cx));
            self.jre21_input
                .update(cx, |inp, cx| inp.set_value(j21, window, cx));
            self.jre25_input
                .update(cx, |inp, cx| inp.set_value(j25, window, cx));
        }
        if self.ram_sliders_pending {
            self.ram_sliders_pending = false;
            let min_mb = self.prefs.min_memory_mb.clamp(512, crate::model::host_memory_mb()) as f32;
            let max_mb = self.prefs.memory_mb.clamp(512, crate::model::host_memory_mb()) as f32;
            let srv_mb = self.create_server_mem.clamp(1024, crate::model::host_memory_mb()) as f32;
            self.min_ram_slider
                .update(cx, |s, cx| s.set_value(min_mb, window, cx));
            self.max_ram_slider
                .update(cx, |s, cx| s.set_value(max_mb, window, cx));
            self.server_ram_slider
                .update(cx, |s, cx| s.set_value(srv_mb, window, cx));
        }

        let username = self.account_name().to_owned();
        if let Some(old) = self.character.set_username(&username) {
            for texture in old {
                let _ = window.drop_image(texture);
            }
        }
        if let Some(slim) = self.pending_slim.take()
            && let Some(old) = self.character.set_slim(slim)
        {
            for texture in old {
                let _ = window.drop_image(texture);
            }
        }
        if self.pending_clear_skin {
            self.pending_clear_skin = false;
            if let Some(old) = self.character.clear_custom_skin() {
                for texture in old {
                    let _ = window.drop_image(texture);
                }
            }
        }
        for old in self.character.take_old() {
            let _ = window.drop_image(old);
        }
        if let Some(old) = self.eldervale.take_old() {
            let _ = window.drop_image(old);
        }
        for texture in self.pending_drop_images.drain(..) {
            let _ = window.drop_image(texture);
        }

        let size = window.viewport_size();
        let width = f32::from(size.width);
        let height = f32::from(size.height);
        let compact = height <= 680. || self.prefs.compact_density;
        let titlebar_h = if height <= 635. { 44. } else { 58. };

        // Left rail: 86px wide, 5px horizontal padding -> 76px inner button width so "Configuración" fits on ONE line!
        let mut rail = div()
            .w(px(86.))
            .h_full()
            .flex_shrink_0()
            .flex()
            .flex_col()
            .gap(px(if compact { 5. } else { 10. }))
            .px(px(5.))
            .pt(px(4.))
            .pb(px(12.))
            .bg(rgb(p.side));
        for page in [
            Page::Home,
            Page::Library,
            Page::Servers,
            Page::Studio,
            Page::Settings,
        ] {
            rail = rail.child(self.nav(cx, page, p, compact));
        }
        rail = rail.child(div().flex_1()).child(
            div()
                .h(px(36.))
                .flex()
                .items_center()
                .justify_center()
                .child(icon("logo", 26., p.accent)),
        );

        let mut titlebar = div()
            .h(px(titlebar_h))
            .flex_shrink_0()
            .flex()
            .items_center()
            .gap(px(8.))
            .px(px(14.))
            .bg(rgb(p.bg))
            .child(
                div()
                    .id("titlebar-brand-drag")
                    .h_full()
                    .flex()
                    .items_center()
                    .gap_1()
                    .text_size(px(20.))
                    .child(div().font_weight(FontWeight::BOLD).child("TFL"))
                    .child("Client")
                    .on_mouse_down(gpui::MouseButton::Left, crate::window_controls::drag),
            );
        if matches!(self.page, Page::Manage | Page::Content) {
            titlebar = titlebar
                .child(self.control(
                    cx,
                    "back-library",
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .whitespace_nowrap()
                        .child(icon("back", 14., p.text))
                        .child(self.t("Biblioteca", "Library"))
                        .into_any_element(),
                    false,
                    true,
                    |s, _| s.choose(Page::Library),
                ))
                .child(icon("right", 13., p.muted))
                .child(
                    div()
                        .text_size(px(12.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .whitespace_nowrap()
                        .child(self.selected.clone().unwrap_or_default()),
                );
        }

        let account_pill = p
            .surface(p.elevated, true)
            .id("account-menu")
            .h(px(34.))
            .pl(px(38.))
            .pr(px(10.))
            .flex()
            .items_center()
            .gap_2()
            .flex_shrink_0()
            .cursor_pointer()
            .hover(move |s| s.opacity(0.9))
            .child(
                gpui::img(self.character.portrait.clone())
                    .absolute()
                    .bottom_0()
                    .left(px(5.))
                    .w(px(29.))
                    .h(px(42.))
                    .object_fit(gpui::ObjectFit::Contain),
            )
            .child(
                div()
                    .text_size(px(12.5))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(p.text))
                    .whitespace_nowrap()
                    .child(self.account_name().to_owned()),
            )
            .child(icon("chevron", 12., p.muted))
            .on_click(cx.listener(|s, _, _, cx| {
                s.account_menu_open = !s.account_menu_open;
                s.command_palette_open = false;
                cx.notify();
            }));

        let active_tasks = usize::from(self.busy || self.running.is_some())
            + self.modrinth_installs.len()
            + self.server_status.values().filter(|st| st.0).count();
        let notice_badge = (self.unread_notices > 0).then_some(self.unread_notices.min(99));
        let notices_content = div()
            .relative()
            .flex()
            .items_center()
            .gap_1()
            .child(icon(
                "bell", 15., p.text,
            ))
            .when_some(notice_badge, |d, count| {
                d.child(
                    div()
                        .px(px(4.))
                        .py(px(1.))
                        .rounded(px(99.))
                        .bg(rgb(p.accent))
                        .text_size(px(9.5))
                        .font_weight(FontWeight::BOLD)
                        .text_color(rgb(p.accent_fg))
                        .child(count.to_string()),
                )
            })
            .into_any_element();

        titlebar = titlebar
            .child(
                div()
                    .id("titlebar-spacer-drag")
                    .flex_1()
                    .h_full()
                    .on_mouse_down(gpui::MouseButton::Left, crate::window_controls::drag),
            )
            .child(self.control(
                cx,
                "command-search",
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .whitespace_nowrap()
                    .child(icon("search", 14., p.text))
                    .child("Ctrl K")
                    .into_any_element(),
                false,
                true,
                |s, _| {
                    s.command_palette_open = !s.command_palette_open;
                    s.account_menu_open = false;
                },
            ))
            .child(self.control(
                cx,
                "notices",
                notices_content,
                self.activity_drawer_open,
                true,
                |s, _| {
                    s.activity_drawer_open = !s.activity_drawer_open || !s.history_only;
                    s.history_only = true;
                    s.account_menu_open = false;
                    s.command_palette_open = false;
                    s.unread_notices = 0;
                },
            ))
            .child(self.control(
                cx, "activities",
                div().flex().items_center().gap_1()
                    .child(icon("list-checks", 16., if active_tasks > 0 { p.accent } else { p.text }))
                    .when(active_tasks > 0, |d| d.child(active_tasks.to_string()))
                    .into_any_element(),
                false, true, |s, _| {
                    s.activity_drawer_open = !s.activity_drawer_open || s.history_only;
                    s.history_only = false;
                    s.account_menu_open = false;
                    s.command_palette_open = false;
                },
            ))
            .child(account_pill);

        let is_max = window.is_maximized();
        for (id, glyph) in [
            ("minimize", "minus"),
            ("maximize", if is_max { "copy" } else { "square" }),
            ("close", "x"),
        ] {
            let key = p
                .surface(p.elevated, true)
                .id(id)
                .w(px(32.))
                .h(px(if p.pixel { 29. } else { 32. }))
                .flex()
                .items_center()
                .justify_center()
                .flex_shrink_0()
                .cursor_pointer()
                .hover(move |s| {
                    if id == "close" {
                        s.bg(rgb(0xa52540))
                    } else {
                        s.opacity(0.80)
                    }
                })
                .child(icon(glyph, 14., p.text))
                .on_click(cx.listener(move |s, _, w, cx| match id {
                    "minimize" => w.minimize_window(),
                    "maximize" => crate::window_controls::toggle_maximize(w),
                    _ => {
                        if s.can_close(cx) {
                            w.remove_window();
                        }
                    }
                }));
            titlebar = titlebar.child(key);
        }

        let page = match self.page {
            Page::Home => self.home(cx, p, width, height),
            Page::Library => self.library(cx, p, width, false),
            Page::Servers => self.library(cx, p, width, true),
            Page::Studio => self.studio(cx, p, height, width),
            Page::Manage | Page::Content => self.detail(cx, p, width),
            Page::Settings => self.settings(cx, p),
        };

        let content = div()
            .relative()
            .flex_1()
            .min_w_0()
            .min_h_0()
            .mr(px(12.))
            .mb(px(12.))
            .mt(px(2.))
            .flex()
            .flex_col()
            .overflow_hidden()
            .child(div().flex_1().min_h_0().min_w_0().flex().flex_col().child(page));

        let font_family = match self.prefs.font_family.as_str() {
            _ if self.prefs.pixel && !self.prefs.pixel_readable => "Monocraft",
            "nunito" => "Nunito",
            "system" => ".SystemUIFont",
            _ => "Inter",
        };

        let mut root = div()
            .id("launcher-root")
            .track_focus(&self.focus_handle)
            .relative()
            .size_full()
            .flex()
            .flex_col()
            .bg(rgb(p.bg))
            .text_color(rgb(p.text))
            .font_family(font_family)
            .text_size(px(13.))
            .on_key_down(cx.listener(|s, ev: &gpui::KeyDownEvent, _, cx| {
                let key = ev.keystroke.key.as_str();
                if key == "k" && ev.keystroke.modifiers.control {
                    s.command_palette_open = !s.command_palette_open;
                    s.account_menu_open = false;
                    cx.notify();
                } else if key == "escape" {
                    let mut changed = false;
                    if s.create_modal != 0 {
                        s.create_modal = 0;
                        changed = true;
                    }
                    if s.activity_drawer_open {
                        s.activity_drawer_open = false;
                        changed = true;
                    }
                    if s.command_palette_open {
                        s.command_palette_open = false;
                        changed = true;
                    }
                    if s.account_menu_open {
                        s.account_menu_open = false;
                        changed = true;
                    }
                    if s.language_menu_open {
                        s.language_menu_open = false;
                        changed = true;
                    }
                    if s.picker {
                        s.picker = false;
                        changed = true;
                    }
                    if changed {
                        cx.notify();
                    }
                }
            }))
            .child(titlebar)
            .child(div().flex_1().min_h_0().flex().child(rail).child(content));

        if self.activity_drawer_open {
            root = root.child(self.activity_drawer_overlay(cx, p, titlebar_h));
        }
        if self.create_modal != 0 {
            root = root.child(self.creation_overlay(cx, p, width, height));
        }
        if self.command_palette_open {
            root = root.child(self.command_palette_overlay(cx, p));
        }
        if self.account_menu_open {
            root = root.child(self.account_menu_overlay(cx, p));
        }
        root
    }
}
