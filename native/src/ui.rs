//! All launcher controls below render directly through GPUI.
use crate::{backend::{self, Command, Event}, model::{Instance, Loader, Preferences, Theme}};
use gpui::{AnyElement, Context, Entity, FontWeight, SharedString, Styled, StyledImage, Window, div, px, rgb, prelude::*};
use gpui_component::input::{Input, InputState};
use std::collections::VecDeque;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Page { Home, Library, Create, Manage, Content, Settings, Activity }
impl Page {
    fn label(self) -> &'static str {
        match self { Self::Home => "Inicio", Self::Library => "Biblioteca", Self::Create => "Crear instancia", Self::Manage => "Gestionar instancia", Self::Content => "Contenido", Self::Settings => "Ajustes", Self::Activity => "Actividad" }
    }
}
#[derive(Clone, Copy)]
struct Palette {
    bg: u32, side: u32, panel: u32, elevated: u32, border: u32, text: u32, muted: u32, accent: u32,
}
impl Palette {
    fn new(pref: &Preferences) -> Self {
        let accent = pref.accent;
        match pref.theme {
            Theme::Dark => Self { bg: 0x0a101d, side: 0x0e1625, panel: 0x141e30, elevated: 0x1c2b43, border: 0x283951,
                text: 0xf0f5ff, muted: 0x9aabc5, accent },
            Theme::Light => Self { bg: 0xeef3fa, side: 0xe2eaf5, panel: 0xffffff, elevated: 0xdfeaff, border: 0xc6d3e3,
                text: 0x142337, muted: 0x526780, accent },
            Theme::Oled => Self { bg: 0x000000, side: 0x080a0d, panel: 0x111318, elevated: 0x1c2028, border: 0x2b303a,
                text: 0xf7f8ff, muted: 0xa0a7b4, accent },
        }
    }
    fn muted(self, value: impl Into<SharedString>) -> gpui::Div {
        let value: SharedString = value.into();
        div().text_size(px(13.)).text_color(rgb(self.muted)).child(value)
    }
    fn panel(self) -> gpui::Div {
        div().flex().flex_col().gap_3().p_5().rounded_lg().border_1().border_color(rgb(self.border)).bg(rgb(self.panel))
    }
}
pub struct Launcher {
    page: Page,
    tx: async_channel::Sender<Command>,
    prefs: Preferences,
    instances: Vec<Instance>,
    selected: Option<String>,
    ready: bool,
    busy: bool,
    running: Option<String>,
    status: String,
    error: bool,
    progress: Option<(u64, u64)>,
    logs: VecDeque<String>,
    path: String,
    name: Entity<InputState>,
    version: Entity<InputState>,
    loader_version: Entity<InputState>,
    username: Entity<InputState>,
    loader: Loader,
    edit_name: Entity<InputState>,
    edit_memory: Option<u32>,
    confirm_archive: bool,
    scene: std::path::PathBuf,
    microsoft: Option<String>,
    auth_device: Option<(String, String)>,
    auth_pending: bool,
    content_kind: crate::content::Kind,
    content_items: Vec<crate::content::Item>,
    content_archive: Option<String>,
    cancel: std::sync::Arc<std::sync::atomic::AtomicBool>,
    preparing_game: bool,
    cancel_requested: bool,
}
impl Launcher {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let (tx, rx, cancel) = backend::start();
        cx.spawn(async move |weak, cx| {
            while let Ok(event) = rx.recv().await {
                if weak.update(cx, |view, cx| {
                    view.accept(event);
                    for _ in 0..31 { match rx.try_recv() { Ok(event) => view.accept(event), Err(_) => break } }
                    cx.notify();
                }).is_err() { break; }
            }
        }).detach();
        Self {
            page: Page::Home, tx, prefs: Preferences::default(), instances: Vec::new(), selected: None,
            ready: false, busy: false, running: None, status: "Abriendo el perfil experimental…".into(), error: false,
            progress: None, logs: VecDeque::new(), path: String::new(),
            name: cx.new(|cx| InputState::new(window, cx).placeholder("Ej. Survival 1.21")),
            version: cx.new(|cx| InputState::new(window, cx).placeholder("Versión exacta").default_value("1.21.1")),
            loader_version: cx.new(|cx| InputState::new(window, cx).placeholder("Automática para Fabric / Quilt")),
            username: cx.new(|cx| InputState::new(window, cx).placeholder("Nuevo nombre local")),
            loader: Loader::Vanilla,
            microsoft: None, auth_device: None, auth_pending: false,
            content_kind: Default::default(), content_items: Vec::new(), content_archive: None,
            cancel, preparing_game: false, cancel_requested: false,
            edit_name: cx.new(|cx| InputState::new(window, cx).placeholder("Dejar vacío para conservar el nombre")),
            edit_memory: None, confirm_archive: false,
            scene: std::env::current_exe().ok().and_then(|p| p.parent().map(|p| p.join("art/forest.webp")))
                .filter(|p| p.is_file()).unwrap_or_else(|| std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../static/scenes/cinematic/forest.webp")),
        }
    }
    fn accept(&mut self, event: Event) {
        match event {
            Event::Ready { instances, prefs, path } => {
                self.ready = true; self.prefs = prefs; self.path = path;
                self.set_instances(instances); self.status = "Todo listo".into();
            },
            Event::Instances(instances) => self.set_instances(instances),
            Event::Preferences(prefs) => { self.busy = false; self.prefs = prefs; self.status = "Preferencias guardadas".into(); self.error = false; },
            Event::Notice(s) => self.status = s,
            Event::AuthDevice { code, url } => { self.auth_device = Some((code, url)); self.status = "Esperando autorización en Microsoft".into(); },
            Event::Content { instance, kind, items } => {
                if self.selected.as_deref() == Some(instance.as_str()) && self.content_kind == kind { self.content_items = items; }
                self.busy = false;
                self.error = false;
                self.status = "Contenido actualizado".into();
            },
            Event::AuthAccount(name) => { self.microsoft = name; self.auth_device = None; self.auth_pending = false; },
            Event::Error(s) => { self.preparing_game = false; self.cancel_requested = false; self.auth_pending = false; self.auth_device = None; self.busy = false; self.running = None; self.progress = None; self.error = true; self.status = s; },
            Event::Busy(s) => { self.busy = true; self.status = s; self.progress = None; self.error = false; },
            Event::Progress { label, current, total } => { if !self.cancel_requested { self.status = label; } self.progress = Some((current, total)); },
            Event::Running(s) => { self.preparing_game = false; self.cancel_requested = false; self.running = Some(s.clone()); self.busy = true; self.status = format!("{s} en ejecución"); self.progress = None; },
            Event::Log(s) => { if self.logs.len() >= 120 { self.logs.pop_front(); } self.logs.push_back(s); },
            Event::Idle(s) => { self.preparing_game = false; self.cancel_requested = false; self.auth_pending = false; self.auth_device = None; self.running = None; self.busy = false; self.status = s; self.progress = None; self.error = false; },
        }
    }
    fn set_instances(&mut self, instances: Vec<Instance>) {
        self.instances = instances;
        if self.selected.as_ref().is_none_or(|name| !self.instances.iter().any(|i| &i.name == name)) {
            self.selected = self.instances.first().map(|i| i.name.clone());
        }
    }
    fn send(&mut self, command: Command, starts_busy: bool) {
        if self.tx.try_send(command).is_err() {
            self.status = "El servicio nativo no está disponible".into(); self.error = true; return;
        }
        if starts_busy { self.busy = true; self.error = false; self.status = "Preparando…".into(); }
    }
    fn save(&mut self, prefs: Preferences) { if self.ready && !self.busy { self.send(Command::SavePreferences(prefs), true); } }
    fn choose(&mut self, page: Page) { self.page = page; }
    fn launch_selected(&mut self) {
        if self.busy || !self.ready { return; }
        if let Some(name) = self.selected.clone() {
            self.logs.clear();
            self.preparing_game = true;
            self.cancel_requested = false;
            self.cancel.store(false, std::sync::atomic::Ordering::Release);
            self.send(Command::Launch(name), true);
            if !self.busy { self.preparing_game = false; }
        }
    }
    fn cancel_preparation(&mut self) {
        if self.preparing_game {
            self.cancel.store(true, std::sync::atomic::Ordering::Release);
            self.cancel_requested = true;
            self.status = "Cancelación solicitada; espera a que termine la etapa actual.".into();
        }
    }
    fn button(&self, cx: &Context<Self>, id: impl Into<SharedString>, label: impl Into<SharedString>,
        active: bool, enabled: bool, action: impl Fn(&mut Self, &mut Context<Self>) + 'static) -> AnyElement {
        let p = Palette::new(&self.prefs);
        let bg = if active && enabled { p.accent } else { p.elevated };
        let fg = if active && enabled { 0x071221 } else if enabled { p.text } else { p.muted };
        let id: SharedString = id.into();
        let label: SharedString = label.into();
        let element = div().id(id).flex().items_center().justify_center().px_4().py_2().rounded_md()
            .bg(rgb(bg)).text_color(rgb(fg)).text_size(px(13.)).font_weight(FontWeight::SEMIBOLD).child(label);
        if enabled {
            element.cursor_pointer().hover(move |s| s.bg(rgb(if active { bg } else { p.border })))
                .on_click(cx.listener(move |this, _, _, cx| { action(this, cx); cx.notify(); })).into_any_element()
        } else { element.into_any_element() }
    }
    fn nav(&self, cx: &Context<Self>, page: Page, p: Palette) -> AnyElement {
        let selected = self.page == page;
        div().id(page.label()).flex().items_center().gap_3().px_3().py_3().rounded_md()
            .bg(rgb(if selected { p.elevated } else { p.side }))
            .text_color(rgb(if selected { p.text } else { p.muted })).cursor_pointer()
            .hover(move |s| s.bg(rgb(p.panel)))
            .child(div().w(px(3.)).h(px(18.)).rounded_md().bg(rgb(if selected { p.accent } else { p.side })))
            .child(div().font_weight(if selected { FontWeight::SEMIBOLD } else { FontWeight::NORMAL }).child(page.label()))
            .on_click(cx.listener(move |this, _, _, cx| { this.choose(page); cx.notify(); })).into_any_element()
    }
    fn account_name(&self) -> &str { self.microsoft.as_deref().unwrap_or(&self.prefs.username) }
    fn selected_instance(&self) -> Option<&Instance> {
        self.selected.as_ref().and_then(|name| self.instances.iter().find(|i| &i.name == name))
    }
    fn header(p: Palette, title: &str, desc: &str) -> gpui::Div {
        div().flex().flex_col().gap_1().child(div().text_size(px(27.)).font_weight(FontWeight::BOLD).child(title.to_owned()))
            .child(p.muted(desc.to_owned()))
    }
    fn home(&self, cx: &Context<Self>, p: Palette) -> AnyElement {
        let selected = self.selected_instance();
        let instance_title = selected.map_or("Tu próxima aventura", |i| i.name.as_str());
        let sub = selected.map_or("Crea una instancia para empezar.", |i| if i.is_supported() { "Tu Minecraft, listo cuando tú quieras." } else { "Esta instancia aún no es compatible con la vista previa." });
        let launchable = selected.is_some_and(Instance::is_supported) && !self.busy && self.ready;
        let hero = div().flex().flex_col().flex_1().gap_4().p_6().min_h(px(280.)).justify_center()
            .child(div().text_color(rgb(p.accent)).text_size(px(12.)).font_weight(FontWeight::BOLD).child("TFL CLIENT"))
            .child(div().text_size(px(38.)).font_weight(FontWeight::BOLD).child(instance_title.to_owned()))
            .child(p.muted(sub.to_owned()))
            .child(div().flex().gap_2()
                .child(self.button(cx, "home-play", if self.busy { "Preparando…" } else { "Jugar" }, true, launchable, |s,_| s.launch_selected()))
                .child(self.button(cx, "home-create", "Crear instancia", false, self.ready && !self.busy, |s,_| s.choose(Page::Create))));
        div().flex().flex_col().gap_5()
            .child(Self::header(p, "Bienvenido", &format!("Hola, {}.", self.account_name())))
            .child(div().flex().rounded_lg().overflow_hidden().border_1().border_color(rgb(p.border)).bg(rgb(p.panel))
                .child(hero)
                .child(gpui::img(self.scene.clone()).w(px(300.)).h(px(280.)).object_fit(gpui::ObjectFit::Cover)))
            .child(div().flex().gap_3()
                .child(p.panel().flex_1().child(p.muted("Instancias")).child(div().text_size(px(25.)).font_weight(FontWeight::BOLD).child(self.instances.len().to_string())))
                .child(p.panel().flex_1().child(p.muted("Memoria asignada")).child(div().text_size(px(25.)).font_weight(FontWeight::BOLD).child(format!("{} MB", self.prefs.memory_mb))))
                .child(p.panel().flex_1().child(p.muted("Cuenta activa")).child(div().text_size(px(25.)).font_weight(FontWeight::BOLD).child(self.account_name().to_owned()))))
            .child(self.button(cx, "home-lib", "Abrir biblioteca", false, true, |s,_| s.choose(Page::Library))).into_any_element()
    }
    fn library(&self, cx: &Context<Self>, p: Palette) -> AnyElement {
        let mut list = div().flex().flex_col().gap_2();
        if self.instances.is_empty() { list = list.child(p.panel().child("No hay instancias").child(p.muted("Crea una copia de Minecraft en este perfil experimental."))); }
        for instance in &self.instances {
            let name = instance.name.clone();
            let id: SharedString = format!("instance-{}", instance.uuid).into();
            let selected = self.selected.as_deref() == Some(name.as_str());
            let row = div().id(id).flex().items_center().gap_3().p_3().rounded_lg().border_1()
                .border_color(rgb(if selected { p.accent } else { p.border })).bg(rgb(if selected { p.elevated } else { p.panel }))
                .cursor_pointer().hover(move |s| s.bg(rgb(p.elevated)))
                .child(div().w(px(44.)).h(px(44.)).rounded_md().bg(rgb(p.border)).flex().items_center().justify_center()
                    .text_color(rgb(p.accent)).font_weight(FontWeight::BOLD).child("MC"))
                .child(div().flex().flex_col().flex_1().gap_1()
                    .child(div().font_weight(FontWeight::SEMIBOLD).child(name.clone()))
                    .child(p.muted(format!("Minecraft {} · {}", instance.mc_version, instance.loader.label()))))
                .child(p.muted(if instance.is_supported() { "Disponible" } else { "No migrada" }))
                .on_click(cx.listener(move |s,_,_,cx| { s.selected = Some(name.clone()); cx.notify(); }));
            list = list.child(row);
        }
        let mut detail = p.panel().flex_1().min_w(px(225.)).child(div().font_weight(FontWeight::BOLD).child("Detalles"));
        if let Some(instance) = self.selected_instance() {
            let name = instance.name.clone();
            detail = detail.child(div().text_size(px(22.)).font_weight(FontWeight::BOLD).child(instance.name.clone()))
                .child(p.muted(format!("{} · {}", instance.mc_version, instance.loader.label())))
                .child(p.muted(format!("Tiempo jugado: {} min", instance.play_time_secs / 60)))
                .child(self.button(cx, "lib-play", "Jugar", true, instance.is_supported() && !self.busy && self.ready, |s,_| s.launch_selected()))
                .child(self.button(cx, "lib-manage", "Gestionar", false, !self.busy && self.ready && instance.is_supported(), |s,_| {
                    s.edit_memory = s.selected_instance().and_then(|i| i.max_memory);
                    s.confirm_archive = false;
                    s.choose(Page::Manage);
                }))
                .child(self.button(cx, "lib-content", "Contenido local", false, !self.busy && self.ready && instance.is_supported(), |s,_| {
                    s.content_kind = if s.selected_instance().is_some_and(|i| i.loader == Loader::Vanilla) { crate::content::Kind::Resources } else { crate::content::Kind::Mods };
                    s.load_content();
                    s.choose(Page::Content);
                }))
                .child(self.button(cx, "lib-open", "Abrir carpeta", false, !self.busy && self.ready, move |s,_| s.send(Command::OpenFolder(Some(name.clone())), false)));
        } else { detail = detail.child(p.muted("Selecciona una instancia")); }
        div().flex().flex_col().gap_4()
            .child(Self::header(p, "Biblioteca", "Tus instancias, mundos y configuraciones."))
            .child(div().flex().gap_2()
                .child(self.button(cx, "lib-create", "+ Crear instancia", true, self.ready && !self.busy, |s,_| s.choose(Page::Create)))
                .child(self.button(cx, "lib-refresh", "Actualizar", false, self.ready && !self.busy, |s,_| s.send(Command::Refresh, false))))
            .child(div().flex().gap_4().items_start().child(div().flex_1().child(list)).child(detail)).into_any_element()
    }
    fn create(&self, cx: &Context<Self>, p: Palette) -> AnyElement {
        let mut loaders = div().flex().gap_2().flex_wrap();
        for loader in [Loader::Vanilla, Loader::Fabric, Loader::Quilt, Loader::Forge, Loader::NeoForge] {
            loaders = loaders.child(self.button(cx, format!("loader-{}", loader.label()), loader.label(), self.loader == loader, !self.busy, move |s,_| s.loader = loader));
        }
        let mut form = p.panel().gap_4()
            .child(div().font_weight(FontWeight::SEMIBOLD).child("Nombre de la instancia"))
            .child(Input::new(&self.name))
            .child(div().font_weight(FontWeight::SEMIBOLD).child("Versión de Minecraft"))
            .child(Input::new(&self.version))
            .child(div().font_weight(FontWeight::SEMIBOLD).child("Mod loader"))
            .child(loaders);
        if self.loader != Loader::Vanilla {
            form = form.child(div().font_weight(FontWeight::SEMIBOLD).child("Versión del loader"))
                .child(Input::new(&self.loader_version))
                .child(p.muted("Fabric y Quilt permiten dejarlo vacío para resolver automáticamente. Forge y NeoForge necesitan una versión exacta compatible."));
        }
        form = form.child(div().flex().gap_2()
            .child(self.button(cx, "save-instance", "Crear instancia", true, self.ready && !self.busy, |s,cx| {
                let name = s.name.read(cx).value().to_string();
                let version = s.version.read(cx).value().to_string();
                let loader_version = s.loader_version.read(cx).value().to_string();
                s.send(Command::Create { name, version, loader: s.loader, loader_version }, true);
                s.page = Page::Library;
            }))
            .child(self.button(cx, "cancel-create", "Cancelar", false, true, |s,_| s.choose(Page::Library))));
        div().flex().flex_col().gap_5()
            .child(Self::header(p, "Crear instancia", "Elige una versión y personaliza la instalación."))
            .child(form).into_any_element()
    }
    fn load_content(&mut self) {
        self.content_items.clear();
        self.content_archive = None;
        if let Some(name) = self.selected.clone() { self.send(Command::ListContent(name, self.content_kind), true); }
    }
    fn pick_content(&mut self, cx: &mut Context<Self>) {
        if self.busy { return; }
        let Some(name) = self.selected.clone() else { return; };
        let kind = self.content_kind;
        let result = cx.prompt_for_paths(gpui::PathPromptOptions {
            files: true, directories: false, multiple: true,
            prompt: Some(format!("Añadir {}", kind.label()).into()),
        });
        // This waits for the operating system's picker without blocking the UI.
        cx.spawn(async move |weak,cx| {
            if let Ok(Ok(Some(paths))) = result.await && !paths.is_empty() {
                let _ = weak.update(cx, |s,cx| {
                    if !s.busy && s.selected.as_deref() == Some(name.as_str()) && s.content_kind == kind {
                        s.send(Command::AddContent(name.clone(), kind, paths), true); cx.notify();
                    }
                });
            }
        }).detach();
    }
    fn content(&self, cx: &Context<Self>, p: Palette) -> AnyElement {
        let Some(instance) = self.selected_instance() else { return div().child("Selecciona una instancia.").into_any_element(); };
        let mut tabs = div().flex().gap_2();
        for kind in [crate::content::Kind::Mods, crate::content::Kind::Resources, crate::content::Kind::Shaders] {
            let enabled = !self.busy && (kind != crate::content::Kind::Mods || instance.loader != Loader::Vanilla);
            tabs = tabs.child(self.button(cx, format!("content-{}", kind.label()), kind.label(), kind == self.content_kind, enabled, move |s,_| {
                s.content_kind = kind; s.load_content();
            }));
        }
        let mut list = div().flex().flex_col().gap_2();
        if self.content_items.is_empty() {
            list = list.child(p.panel().child(p.muted("No hay archivos en esta categoría.")));
        }
        for (index,item) in self.content_items.iter().enumerate() {
            let filename = item.name.clone();
            let archive = filename.clone();
            let confirmed = self.content_archive.as_deref() == Some(filename.as_str());
            let row = p.panel().p_3().child(div().font_weight(FontWeight::SEMIBOLD).child(filename.clone()))
                .child(p.muted(format!("{} · {:.1} MB", if item.enabled { "Activado" } else { "Desactivado" }, item.bytes as f64 / 1_048_576.)))
                .child(div().flex().gap_2()
                    .child(self.button(cx, format!("toggle-{index}"), if item.enabled { "Desactivar" } else { "Activar" }, false, !self.busy, move |s,_| {
                        if let Some(name) = s.selected.clone() { s.send(Command::ToggleContent(name, s.content_kind, filename.clone()), true); }
                    }))
                    .child(self.button(cx, format!("archive-content-{index}"), if confirmed { "Confirmar archivo" } else { "Archivar" }, confirmed, !self.busy, move |s,_| {
                        if s.content_archive.as_deref() == Some(archive.as_str()) {
                            if let Some(name) = s.selected.clone() { s.send(Command::ArchiveContent(name, s.content_kind, archive.clone()), true); }
                            s.content_archive = None;
                        } else { s.content_archive = Some(archive.clone()); }
                    })));
            list = list.child(row);
        }
        let name = instance.name.clone();
        div().flex().flex_col().gap_4().child(Self::header(p, "Contenido local", &instance.name))
            .child(tabs)
            .child(p.muted("Instala únicamente archivos de confianza, compatibles con tu versión y loader. No se resuelven dependencias de archivos locales."))
            .child(div().flex().gap_2()
                .child(self.button(cx, "pick-content", "Añadir archivos", true, !self.busy, |s,cx| s.pick_content(cx)))
                .child(self.button(cx, "open-content-folder", "Abrir carpeta", false, !self.busy, move |s,_| s.send(Command::OpenContentFolder(name.clone(), s.content_kind), false)))
                .child(self.button(cx, "reload-content", "Actualizar", false, !self.busy, |s,_| s.load_content())))
            .child(list)
            .child(self.button(cx, "content-back", "Volver a biblioteca", false, true, |s,_| s.choose(Page::Library))).into_any_element()
    }
    fn manage(&self, cx: &Context<Self>, p: Palette) -> AnyElement {
        let Some(instance) = self.selected_instance() else {
            return div().child("Selecciona primero una instancia.").into_any_element();
        };
        let mut ram = div().flex().gap_2().flex_wrap();
        for memory in [None, Some(1024), Some(2048), Some(4096), Some(6144), Some(8192)] {
            let label = memory.map_or("Global".into(), |v| format!("{} GB", v / 1024));
            ram = ram.child(self.button(cx, format!("instance-ram-{label}"), label, self.edit_memory == memory,
                !self.busy, move |s,_| s.edit_memory = memory));
        }
        let mut archive = p.panel().child(div().font_weight(FontWeight::BOLD).child("Archivar instancia"))
            .child(p.muted("Mueve la instancia completa a la carpeta archived. No borra mundos, mods ni archivos."));
        if self.confirm_archive {
            archive = archive.child(p.muted("¿Archivar esta instancia? Podrás recuperar sus archivos manualmente."))
                .child(self.button(cx, "archive-confirm", "Confirmar archivo", true, !self.busy, |s,_| {
                    if let Some(name) = s.selected.clone() { s.send(Command::ArchiveInstance(name), true); s.page = Page::Library; s.confirm_archive = false; }
                })).child(self.button(cx, "archive-cancel", "Cancelar", false, true, |s,_| s.confirm_archive = false));
        } else {
            archive = archive.child(self.button(cx, "archive", "Archivar", false, !self.busy, |s,_| s.confirm_archive = true));
        }
        div().flex().flex_col().gap_4().child(Self::header(p, &instance.name, "Gestionar instancia"))
            .child(p.panel().child(div().font_weight(FontWeight::BOLD).child("Cambiar nombre")).child(Input::new(&self.edit_name))
                .child(div().font_weight(FontWeight::BOLD).child("Memoria dedicada")).child(ram)
                .child(self.button(cx, "save-management", "Guardar cambios", true, !self.busy, |s,cx| {
                    if let Some(name) = s.selected.clone() {
                        let entered = s.edit_name.read(cx).value().to_string();
                        let new_name = if entered.trim().is_empty() { name.clone() } else { entered.trim().into() };
                        s.send(Command::UpdateInstance { name, new_name, memory: s.edit_memory }, true);
                        s.page = Page::Library;
                    }
                }))).child(archive)
            .child(self.button(cx, "management-back", "Volver a biblioteca", false, true, |s,_| s.page = Page::Library))
            .into_any_element()
    }
    pub fn can_close(&mut self, cx: &mut Context<Self>) -> bool {
        if !self.busy { return true; }
        if self.auth_pending { self.page = Page::Settings; self.status = "Cancela o termina la autorización de Microsoft antes de cerrar.".into(); cx.notify(); return false; }
        self.page = Page::Activity;
        self.status = "Espera a que termine la operación o detén Minecraft antes de cerrar.".into();
        cx.notify();
        false
    }
    fn settings(&self, cx: &Context<Self>, p: Palette) -> AnyElement {
        let enabled = self.ready && !self.busy;
        let mut themes = div().flex().gap_2();
        for (theme, text) in [(Theme::Dark, "Oscuro"), (Theme::Light, "Claro"), (Theme::Oled, "OLED")] {
            themes = themes.child(self.button(cx, format!("theme-{text}"), text, self.prefs.theme == theme, enabled, move |s,_| {
                let mut v = s.prefs.clone(); v.theme = theme; s.save(v);
            }));
        }
        let mut accents = div().flex().gap_2();
        for (color, name) in [(0x4589ff, "Azul"), (0x14b8a6, "Menta"), (0xa78bfa, "Violeta"), (0xf59e0b, "Ámbar"), (0xe879a5, "Rosa")] {
            accents = accents.child(self.button(cx, format!("accent-{name}"), name, self.prefs.accent == color, enabled, move |s,_| {
                let mut v = s.prefs.clone(); v.accent = color; s.save(v);
            }));
        }
        let mut memory = div().flex().gap_2().flex_wrap();
        for mb in [1024, 2048, 4096, 6144, 8192] {
            memory = memory.child(self.button(cx, format!("ram-{mb}"), format!("{} GB", mb / 1024), self.prefs.memory_mb == mb, enabled, move |s,_| {
                let mut v = s.prefs.clone(); v.memory_mb = mb; s.save(v);
            }));
        }
        let mut account = p.panel().child(div().font_weight(FontWeight::BOLD).child(format!("Cuenta activa · {}", self.account_name())))
            .child(p.muted("El inicio Microsoft se realiza exclusivamente en el navegador oficial; los tokens se conservan solo en memoria durante esta prueba."));
        if let Some((code, url)) = &self.auth_device {
            let code = code.clone();
            let url = url.clone();
            account = account.child(p.muted("Introduce este código en la página de Microsoft. No lo compartas con nadie."))
                .child(div().text_size(px(27.)).font_weight(FontWeight::BOLD).child(code.clone()))
                .child(div().flex().gap_2()
                    .child(self.button(cx, "copy-code", "Copiar código", false, true, move |_,cx| cx.write_to_clipboard(gpui::ClipboardItem::new_string(code.clone()))))
                    .child(self.button(cx, "open-microsoft", "Abrir Microsoft", true, true, move |_,cx| cx.open_url(&url))));
        }
        if self.auth_pending {
            account = account.child(self.button(cx, "cancel-auth", "Cancelar inicio de sesión", false, true, |s,_| s.send(Command::CancelLogin, false)));
        } else if self.microsoft.is_some() {
            account = account.child(self.button(cx, "logout-ms", "Cerrar sesión Microsoft", false, enabled, |s,_| s.send(Command::LogoutMicrosoft, true)));
        } else {
            account = account.child(self.button(cx, "login-ms", "Iniciar sesión con Microsoft", true, enabled, |s,_| {
                s.auth_pending = true; s.send(Command::LoginMicrosoft, true);
            }))
            .child(p.muted(format!("Cuenta local: {}", self.prefs.username)))
            .child(Input::new(&self.username))
            .child(self.button(cx, "save-account", "Guardar nombre local", false, enabled, |s,cx| {
                let mut v = s.prefs.clone(); v.username = s.username.read(cx).value().to_string(); s.save(v);
            }));
        }
        div().flex().flex_col().gap_4()
            .child(Self::header(p, "Ajustes", "Personaliza TFL Client y administra tu perfil de prueba."))
            .child(p.panel().child(div().font_weight(FontWeight::BOLD).child("Apariencia")).child(themes).child(p.muted("Color de acento")).child(accents))
            .child(p.panel().child(div().font_weight(FontWeight::BOLD).child("Minecraft")).child(p.muted("Memoria máxima global. Elige un valor acorde a tu equipo.")).child(memory))
            .child(account)
            .child(p.panel().child(div().font_weight(FontWeight::BOLD).child("Datos de la vista previa"))
                .child(p.muted(self.path.clone()))
                .child(self.button(cx, "open-profile", "Abrir carpeta de datos", false, enabled, |s,_| s.send(Command::OpenFolder(None), false))))
            .into_any_element()
    }
    fn activity(&self, cx: &Context<Self>, p: Palette) -> AnyElement {
        let mut log = div().id("native-console").flex().flex_col().gap_1().max_h(px(360.)).overflow_y_scroll();
        if self.logs.is_empty() { log = log.child(p.muted("Las líneas del proceso aparecen al lanzar una instancia.")); }
        // Bounded history; no persistent token or process command logging.
        for line in &self.logs { log = log.child(div().text_size(px(12.)).text_color(rgb(p.muted)).child(line.clone())); }
        div().flex().flex_col().gap_4().child(Self::header(p, "Actividad", "Estado de descargas y sesiones de Minecraft."))
            .child(p.panel().child(div().font_weight(FontWeight::BOLD).child(self.status.clone()))
                .child(self.button(cx, "stop-game", "Detener", false, self.running.is_some(), |s,_| { s.running = None; s.send(Command::Stop, false); })))
            .child(p.panel().child(div().font_weight(FontWeight::BOLD).child("Consola reciente")).child(log)).into_any_element()
    }
}
impl gpui::Render for Launcher {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = Palette::new(&self.prefs);
        let mut sidebar = div().flex().flex_col().w(px(205.)).flex_shrink_0().p_3().gap_1().bg(rgb(p.side))
            .border_r_1().border_color(rgb(p.border))
            .child(div().flex().items_center().gap_3().p_3()
                .child(div().w(px(36.)).h(px(36.)).bg(rgb(p.accent)).rounded_md().flex().items_center().justify_center().text_color(rgb(0x081323)).font_weight(FontWeight::BOLD).child("TFL"))
                .child(div().flex().flex_col().child(div().font_weight(FontWeight::BOLD).child("TFL Client")).child(p.muted("GPUI Preview"))));
        for page in [Page::Home, Page::Library, Page::Create, Page::Activity, Page::Settings] { sidebar = sidebar.child(self.nav(cx, page, p)); }
        sidebar = sidebar.child(div().flex_1()).child(div().p_3().flex().flex_col().gap_1()
            .child(div().font_weight(FontWeight::SEMIBOLD).child(self.account_name().to_owned())).child(p.muted(if self.microsoft.is_some() { "Microsoft · Sesión temporal" } else { "Cuenta local · Perfil aislado" })));
        let page = match self.page {
            Page::Home => self.home(cx, p), Page::Library => self.library(cx, p), Page::Create => self.create(cx, p),
            Page::Manage => self.manage(cx, p), Page::Content => self.content(cx, p), Page::Settings => self.settings(cx, p), Page::Activity => self.activity(cx, p),
        };
        let mut footer = div().flex().flex_col().gap_2().px_5().py_3().border_t_1().border_color(rgb(p.border)).bg(rgb(p.side))
            .child(div().flex().gap_2().items_center()
                .child(div().w(px(7.)).h(px(7.)).rounded_md().bg(rgb(if self.error { 0xf87171 } else if self.busy { p.accent } else { 0x34d399 })))
                .child(div().text_size(px(13.)).flex_1().child(self.status.clone()))
                .child(self.button(cx, "status-activity", "Actividad", false, true, |s,_| s.choose(Page::Activity))));
        if self.preparing_game {
            footer = footer.child(self.button(cx, "cancel-preparation", if self.cancel_requested { "Cancelando…" } else { "Cancelar preparación" }, false, !self.cancel_requested, |s,_| s.cancel_preparation()));
        }
        if let Some((current, total)) = self.progress {
            footer = footer.child(div().flex().gap_2().items_center().child(div().flex_1().h(px(5.)).rounded_md().bg(rgb(p.border))
                .child(div().h(px(5.)).rounded_md().bg(rgb(p.accent)).w(gpui::relative(if total == 0 { 0.0 } else { (current as f32 / total as f32).clamp(0., 1.) }))))
                .child(p.muted(if total > 0 { format!("{:.0}%", current as f64 / total as f64 * 100.) } else { "Preparando".into() })));
        }
        div().size_full().flex().bg(rgb(p.bg)).text_color(rgb(p.text)).text_size(px(14.))
            .child(sidebar)
            .child(div().size_full().flex_1().flex().flex_col().child(div().id("page-scroll").flex_1().overflow_y_scroll().p_6().child(page)).child(footer))
    }
}
