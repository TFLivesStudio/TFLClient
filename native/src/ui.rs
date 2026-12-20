//! All launcher controls below render directly through GPUI.
use crate::{backend::{self, Command, Event}, model::{Instance, Loader, Preferences, Theme}};
use gpui::{AnyElement, Context, Entity, FontWeight, SharedString, Styled, Window, div, px, rgb, prelude::*};
use gpui_component::input::{Input, InputState};
use std::collections::VecDeque;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Page { Home, Library, Create, Settings, Activity }
impl Page {
    fn label(self) -> &'static str {
        match self { Self::Home => "Inicio", Self::Library => "Biblioteca", Self::Create => "Crear instancia", Self::Settings => "Ajustes", Self::Activity => "Actividad" }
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
        div().text_size(px(13.)).text_color(rgb(self.muted)).child(value.into())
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
}
impl Launcher {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let (tx, rx) = backend::start();
        cx.spawn(async move |weak, cx| {
            while let Ok(event) = rx.recv().await {
                if weak.update(cx, |view, cx| { view.accept(event); cx.notify(); }).is_err() { break; }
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
        }
    }
    fn accept(&mut self, event: Event) {
        match event {
            Event::Ready { instances, prefs, path } => {
                self.ready = true; self.prefs = prefs; self.path = path;
                self.set_instances(instances); self.status = "Todo listo".into();
            },
            Event::Instances(instances) => self.set_instances(instances),
            Event::Preferences(prefs) => { self.prefs = prefs; self.status = "Preferencias guardadas".into(); self.error = false; },
            Event::Notice(s) => self.status = s,
            Event::Error(s) => { self.busy = false; self.running = None; self.progress = None; self.error = true; self.status = s; },
            Event::Busy(s) => { self.busy = true; self.status = s; self.progress = None; self.error = false; },
            Event::Progress { label, current, total } => { self.status = label; self.progress = Some((current, total)); },
            Event::Running(s) => { self.running = Some(s.clone()); self.busy = true; self.status = format!("{s} en ejecución"); self.progress = None; },
            Event::Log(s) => { if self.logs.len() >= 120 { self.logs.pop_front(); } self.logs.push_back(s); },
            Event::Idle(s) => { self.running = None; self.busy = false; self.status = s; self.progress = None; self.error = false; },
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
    fn save(&mut self, prefs: Preferences) { if self.ready && !self.busy { self.send(Command::SavePreferences(prefs), false); } }
    fn choose(&mut self, page: Page) { self.page = page; }
    fn launch_selected(&mut self) {
        if self.busy || !self.ready { return; }
        if let Some(name) = self.selected.clone() {
            self.logs.clear();
            self.send(Command::Launch(name), true);
        }
    }
    fn button(&self, cx: &Context<Self>, id: impl Into<SharedString>, label: impl Into<SharedString>,
        active: bool, enabled: bool, action: impl Fn(&mut Self, &mut Context<Self>) + 'static) -> AnyElement {
        let p = Palette::new(&self.prefs);
        let bg = if active && enabled { p.accent } else { p.elevated };
        let fg = if active && enabled { 0x071221 } else if enabled { p.text } else { p.muted };
        let element = div().id(id.into()).flex().items_center().justify_center().px_4().py_2().rounded_md()
            .bg(rgb(bg)).text_color(rgb(fg)).text_size(px(13.)).font_weight(FontWeight::SEMIBOLD).child(label.into());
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
        let hero = p.panel().gap_4().p_8().min_h(px(280.)).justify_center()
            .child(div().text_color(rgb(p.accent)).text_size(px(12.)).font_weight(FontWeight::BOLD).child("TFL CLIENT"))
            .child(div().text_size(px(38.)).font_weight(FontWeight::BOLD).child(instance_title.to_owned()))
            .child(p.muted(sub.to_owned()))
            .child(div().flex().gap_2()
                .child(self.button(cx, "home-play", if self.busy { "Preparando…" } else { "Jugar" }, true, launchable, |s,_| s.launch_selected()))
                .child(self.button(cx, "home-create", "Crear instancia", false, self.ready && !self.busy, |s,_| s.choose(Page::Create))));
        div().flex().flex_col().gap_5()
            .child(Self::header(p, "Bienvenido", &format!("Hola, {}.", self.prefs.username)))
            .child(hero)
            .child(div().flex().gap_3()
                .child(p.panel().flex_1().child(p.muted("Instancias")).child(div().text_size(px(25.)).font_weight(FontWeight::BOLD).child(self.instances.len().to_string())))
                .child(p.panel().flex_1().child(p.muted("Memoria asignada")).child(div().text_size(px(25.)).font_weight(FontWeight::BOLD).child(format!("{} MB", self.prefs.memory_mb))))
                .child(p.panel().flex_1().child(p.muted("Cuenta activa")).child(div().text_size(px(25.)).font_weight(FontWeight::BOLD).child(self.prefs.username.clone()))))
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
        div().flex().flex_col().gap_4()
            .child(Self::header(p, "Ajustes", "Personaliza TFL Client y administra tu perfil de prueba."))
            .child(p.panel().child(div().font_weight(FontWeight::BOLD).child("Apariencia")).child(themes).child(p.muted("Color de acento")).child(accents))
            .child(p.panel().child(div().font_weight(FontWeight::BOLD).child("Minecraft")).child(p.muted("Memoria máxima global. Elige un valor acorde a tu equipo.")).child(memory))
            .child(p.panel().child(div().font_weight(FontWeight::BOLD).child(format!("Cuenta local · {}", self.prefs.username)))
                .child(p.muted("Cuenta offline para pruebas. Microsoft y multiplayer premium aún no están migrados."))
                .child(Input::new(&self.username))
                .child(self.button(cx, "save-account", "Guardar nombre", false, enabled, |s,cx| {
                    let mut v = s.prefs.clone(); v.username = s.username.read(cx).value().to_string(); s.save(v);
                })))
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
            .child(div().font_weight(FontWeight::SEMIBOLD).child(self.prefs.username.clone())).child(p.muted("Cuenta local · Perfil aislado")));
        let page = match self.page {
            Page::Home => self.home(cx, p), Page::Library => self.library(cx, p), Page::Create => self.create(cx, p),
            Page::Settings => self.settings(cx, p), Page::Activity => self.activity(cx, p),
        };
        let mut footer = div().flex().flex_col().gap_2().px_5().py_3().border_t_1().border_color(rgb(p.border)).bg(rgb(p.side))
            .child(div().flex().gap_2().items_center()
                .child(div().w(px(7.)).h(px(7.)).rounded_md().bg(rgb(if self.error { 0xf87171 } else if self.busy { p.accent } else { 0x34d399 })))
                .child(div().text_size(px(13.)).flex_1().child(self.status.clone()))
                .child(self.button(cx, "status-activity", "Actividad", false, true, |s,_| s.choose(Page::Activity))));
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
