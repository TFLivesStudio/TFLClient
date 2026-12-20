//! All launcher controls below render directly through GPUI.
use crate::{backend::{self, Command, Event}, model::{Instance, Loader, Preferences, Theme}};
use gpui::{AnyElement, Context, Entity, FontWeight, SharedString, Styled, StyledImage, Window, div, px, rgb, prelude::*};
use gpui_component::input::{Input, InputState};
use std::collections::VecDeque;
use crate::visual::{self, icon, Frame};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Page { Home, Library, Servers, Studio, Create, Manage, Content, Settings, Activity }
impl Page {
    fn label(self) -> &'static str {
        match self { Self::Home => "Jugar", Self::Library => "Biblioteca", Self::Servers => "Servidores", Self::Studio => "Personaje", Self::Create => "Crear instancia", Self::Manage => "Gestionar instancia", Self::Content => "Contenido", Self::Settings => "Configuración", Self::Activity => "Actividad" }
    }
    fn icon(self) -> &'static str {
        match self { Self::Home => "gamepad", Self::Library | Self::Manage | Self::Content => "boxes", Self::Servers => "globe", Self::Studio => "shirt", Self::Settings => "settings", Self::Activity => "activity", Self::Create => "plus" }
    }
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum SettingsTab { General, Appearance, Scenes, Game, Accounts, Console, Addons, Integrations, Updates }
impl SettingsTab {
    fn label(self) -> &'static str {
        match self { Self::General => "General", Self::Appearance => "Apariencia", Self::Scenes => "Fondos", Self::Game => "Minecraft y Java", Self::Accounts => "Cuentas", Self::Console => "Consola y monitoreo", Self::Addons => "Addons", Self::Integrations => "Integraciones", Self::Updates => "Actualizaciones" }
    }
}
#[derive(Clone, Copy)]
struct Palette {
    bg: u32, side: u32, workspace: u32, panel: u32, elevated: u32, input: u32, border: u32,
    text: u32, muted: u32, accent: u32, pixel: bool, frame: Frame, library: u32, library_card: u32,
}
impl Palette {
    fn new(pref: &Preferences) -> Self {
        let accent = pref.accent;
        let pixel = pref.pixel;
        match pref.theme {
            Theme::Dark => Self { bg: 0x101723, side: 0x0e111c, workspace: 0x171c28, panel: 0x202634, elevated: if pixel {0x292d3c} else {0x292f3d}, input: 0x0a0d15, border: 0x32394a, text: 0xf1f4fa, muted: 0x98a4b8, accent, pixel, frame: Frame {edge:0x050810,high:0x555b62,low:0x1a1e2a}, library: 0x171b24, library_card:0x202530 },
            Theme::Light => Self { bg: 0xe9eef6, side: 0xedf2f9, workspace: 0xedf2f9, panel: 0xfcfdff, elevated: if pixel {0xe4e8ef} else {0xe2ebf8}, input: 0xf8faff, border: 0xb7c5d9, text: 0x18253b, muted: 0x536985, accent, pixel, frame: Frame {edge:0x818a99,high:0xffffff,low:0xb3bdcb}, library:0xedf2f9,library_card:0xfcfdff },
            Theme::Oled => Self { bg: 0x000000, side: 0x000000, workspace: 0x08090d, panel: 0x0e1015, elevated: if pixel {0x181b23} else {0x151922}, input:0x07080b,border:0x282d38,text:0xf1f4fa,muted:0x98a4b8,accent,pixel,frame:Frame {edge:0x282c35, high:0x424750,low:0x090b10},library:0x08090d,library_card:0x0e1015 },
        }
    }
    fn muted(self, value: impl Into<SharedString>) -> gpui::Div {
        let value: SharedString = value.into();
        div().text_size(px(12.)).text_color(rgb(self.muted)).child(value)
    }
    fn surface(self, bg: u32, bevel: bool) -> gpui::Div {
        visual::surface(self.pixel, bg, if self.pixel {self.frame} else {Frame {edge:self.border,..self.frame}}, bevel, if bevel {4.} else {7.})
    }
    fn panel(self) -> gpui::Div {
        self.surface(self.panel, false).flex().flex_col().gap_3().p_4()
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
    search: Entity<InputState>,
    settings_search: Entity<InputState>,
    sort_by: u8,
    picker: bool,
    settings_tab: SettingsTab,
    detail_management: bool,
    visual_fixture: bool,
    component_theme: Option<bool>,
    character: crate::character::Character,
    studio_tab: u8,
    eldervale: crate::scene::Scene,
    hardware: Option<crate::hardware::SystemStatus>,
    dusk_image: Option<std::sync::Arc<gpui::RenderImage>>,
    hardware_loaded: bool,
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
        // One bounded worker drives the scene without blocking the GPUI thread.
        // It never accumulates frames and slows down when the stage is absent.
        let executor = cx.background_executor().clone();
        cx.spawn(async move |weak,cx| {
            loop {
                let Ok((visible,work))=weak.update(cx, |s,_| {
                    let visible=s.page==Page::Home && !s.prefs.dusk && !s.visual_fixture;
                    (visible,if visible{s.eldervale.begin()}else{None})
                }) else {break;};
                if let Some((mut world,t))=work {
                    let (world,pixels)=executor.spawn(async move{
                        let pixels=world.render_pixels(t);(world,pixels)
                    }).await;
                    if weak.update(cx, |s,cx| {
                        let visible=s.page==Page::Home && !s.prefs.dusk && !s.visual_fixture;
                        s.eldervale.finish(world,pixels,visible);
                        if visible {cx.notify();}
                    }).is_err(){break;}
                }
                executor.timer(std::time::Duration::from_millis(if visible{42}else{250})).await;
            }
        }).detach();
        // RC8's hardware provider is reused without Tauri/IPC. Inventory is
        // collected only while the Home widget is visible, never in render().
        let executor = cx.background_executor().clone();
        cx.spawn(async move |weak,cx| {
            loop {
                let Ok(request)=weak.update(cx,|s,_| {
                    if s.ready && s.page==Page::Home && s.prefs.home_system && !s.visual_fixture {
                        Some((std::path::PathBuf::from(&s.path).join("instances"),s.prefs.memory_mb))
                    } else {None}
                })else{break;};
                let visible=request.is_some();
                if let Some((path,mem))=request {
                    let value=executor.spawn(async move{crate::hardware::get_system_status(&path,mem).ok()}).await;
                    if weak.update(cx,|s,cx|{s.hardware=value;s.hardware_loaded=true;cx.notify();}).is_err(){break;}
                }
                executor.timer(std::time::Duration::from_secs(if visible{30}else{1})).await;
            }
        }).detach();
        let search = cx.new(|cx| InputState::new(window, cx).placeholder("Buscar instancias…"));
        cx.observe(&search, |_, _, cx| cx.notify()).detach();
        let settings_search=cx.new(|cx|InputState::new(window,cx).placeholder("Buscar…"));
        cx.observe(&settings_search,|_,_,cx|cx.notify()).detach();
        let mut view = Self {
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
            search, settings_search, sort_by: 0, picker: false, settings_tab: SettingsTab::General, detail_management: false, visual_fixture: false, component_theme: None, character: crate::character::Character::new(), studio_tab: 0, eldervale: crate::scene::Scene::new(), hardware:None, hardware_loaded:false, dusk_image:None,
        };
        if let Ok(mode) = std::env::var("TFL_GPUI_VISUAL_FIXTURE") { view.setup_fixture(&mode); }
        view
    }
    fn setup_fixture(&mut self, mode:&str) {
        self.visual_fixture=true; self.ready=true; self.prefs.username="Alex".into(); self.prefs.dusk=!mode.contains("animated");
        self.prefs.theme=if mode.contains("oled") {Theme::Oled} else if mode.contains("light") {Theme::Light} else {Theme::Dark};
        self.prefs.pixel=!mode.contains("modern");
        self.prefs.accent=0x3b82f6;
        for (name,uuid,loader,version) in [("Horizontes","horizons",Loader::Fabric,"1.21.1"),("Create · New beginnings","create",Loader::Forge,"1.21.1"),("Vanilla stories","vanilla",Loader::Vanilla,"1.21.1"),("TFL Client 1.8.9","tfl-selection",Loader::OrnitheGen2,"1.8.9")] {
            self.instances.push(Instance {name:name.into(),uuid:uuid.into(),loader,mc_version:version.into(),loader_version:None,launch_version_id:version.into(),last_played:1729000000,last_activity:1729000000,play_time_secs:if uuid=="horizons"{3600}else{12600},min_memory:None,max_memory:None,extra:Default::default()});
        }
        self.selected=Some("Horizontes".into());
        if mode.contains("library") {self.page=Page::Library;} else if mode.contains("settings") {self.page=Page::Settings;self.settings_tab=SettingsTab::Appearance;} else if mode.contains("detail") {self.page=Page::Manage;self.selected=Some("Create · New beginnings".into());} else if mode.contains("studio") {self.page=Page::Studio;}
    }
    fn accept(&mut self, event: Event) {
        if self.visual_fixture {return;}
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
        if self.visual_fixture {return;}
        if self.tx.try_send(command).is_err() {
            self.status = "El servicio nativo no está disponible".into(); self.error = true; return;
        }
        if starts_busy { self.busy = true; self.error = false; self.status = "Preparando…".into(); }
    }
    fn save(&mut self, prefs: Preferences) { if self.visual_fixture {self.prefs=prefs;return;} if self.ready && !self.busy { self.send(Command::SavePreferences(prefs), true); } }
    fn choose(&mut self, page: Page) { self.page = page; self.picker = false; }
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
        let label: SharedString = label.into();
        self.control(cx, id, div().child(label).into_any_element(), active, enabled, action)
    }
    fn control(&self, cx: &Context<Self>, id: impl Into<SharedString>, content: AnyElement,
        primary: bool, enabled: bool, action: impl Fn(&mut Self, &mut Context<Self>) + 'static) -> AnyElement {
        let p = Palette::new(&self.prefs);
        let bg = if primary && enabled { p.accent } else { p.elevated };
        let fg = if primary && enabled { 0x071b35 } else if enabled { p.text } else { p.muted };
        let id: SharedString = id.into();
        let element = p.surface(bg, true).id(id).flex().items_center().justify_center().gap_2().px_3().h(px(34.))
            .text_color(rgb(fg)).text_size(px(13.)).font_weight(FontWeight::SEMIBOLD).child(content);
        if enabled {
            element.cursor_pointer().hover(move |s| if p.pixel {s.opacity(0.88)} else {s.bg(rgb(if primary {bg} else {p.border}))})
                .on_click(cx.listener(move |this, _, _, cx| { action(this, cx); cx.notify(); })).into_any_element()
        } else { element.opacity(0.60).into_any_element() }
    }
    fn nav(&self, cx: &Context<Self>, page: Page, p: Palette, compact: bool) -> AnyElement {
        let selected = self.page == page || (page == Page::Library && matches!(self.page, Page::Create | Page::Manage | Page::Content));
        let color = if selected { p.text } else { p.muted };
        let base = if selected { p.surface(if self.prefs.theme == Theme::Dark {0x20252e} else {p.panel}, false) } else { div().relative() };
        base.id(page.label()).flex().flex_col().items_center().justify_center().gap(if compact {px(5.)} else {px(8.)})
            .w_full().h(px(if compact {51.} else {62.})).rounded_sm().text_color(rgb(color)).cursor_pointer()
            .hover(move |s| s.bg(rgb(p.workspace)).text_color(rgb(p.text)))
            .child(icon(page.icon(),18.,color))
            .child(div().text_size(px(10.)).font_weight(FontWeight::SEMIBOLD).child(page.label()))
            .on_click(cx.listener(move |this, _, _, cx| { this.choose(page); cx.notify(); })).into_any_element()
    }
    fn account_name(&self) -> &str { self.microsoft.as_deref().unwrap_or(&self.prefs.username) }
    fn selected_instance(&self) -> Option<&Instance> {
        self.selected.as_ref().and_then(|name| self.instances.iter().find(|i| &i.name == name))
    }
    fn header(p: Palette, title: &str, desc: &str) -> gpui::Div {
        div().flex().flex_col().gap_1().child(div().text_size(px(22.)).font_weight(FontWeight::SEMIBOLD).child(title.to_owned()))
            .child(p.muted(desc.to_owned()))
    }
    fn open_manage(&mut self) {
        self.edit_memory = self.selected_instance().and_then(|i| i.max_memory);
        self.confirm_archive = false;
        self.detail_management = false;
        self.choose(Page::Manage);
    }
    fn feed_panel(p: Palette, name: &str, glyph: &'static str) -> gpui::Div {
        p.surface(p.workspace, false).flex().flex_col().overflow_hidden()
            .child(div().flex().items_center().gap_2().h(px(41.)).px_3().border_b_1().border_color(rgb(p.border))
                .child(icon(glyph,15.,p.muted)).child(div().font_family("Nunito ExtraLight").text_size(px(12.)).font_weight(FontWeight::SEMIBOLD).child(name.to_owned())))
    }
    fn home(&self, cx: &Context<Self>, p: Palette, width: f32, height: f32) -> AnyElement {
        let selected = self.selected_instance().filter(|i| i.extra.get("server_type").is_none_or(|v| v.is_null()));
        let show_feed = self.prefs.home_servers || self.prefs.home_activity || self.prefs.home_system;
        let feed_w = if width <= 930. {210.} else {(width*0.24).clamp(216.,346.)};
        let hero_w = width - 86. - 14. - if show_feed {feed_w+14.} else {0.};
        let backdrop: gpui::ImageSource = if self.prefs.dusk { self.dusk_image.as_ref().expect("dusk prepared before Home render").clone().into() } else { self.eldervale.image.clone().into() };
        let character_h = ((height - 56. - if self.prefs.home_quick {215.} else {165.}) * 0.88).clamp(140.,550.);
        let mut play = div().relative().w(px((hero_w*0.89).clamp(200.,386.))).flex().flex_col().items_end().gap_0();
        if let Some(i) = selected {
            let can_play = i.is_supported() && !self.busy && self.ready;
            let bg = 0xe7e9ee;
            let launch_frame = Frame {edge:0x080b12,high:0xffffff,low:0xa2a8b5};
            let version = i.mc_version.clone();
            let copy = if self.busy { "Preparando…".into() } else { format!("Jugar {}", version) };
            let detail = visual::surface(p.pixel, 0x292d3c, Frame {edge:0x080b12,high:0x555b62,low:0x1a1e2a}, false,4.)
                .id("deck-game-details").flex().items_center().gap_1().h(px(27.)).px_2().text_color(rgb(0xeef1f6)).cursor_pointer()
                .child(icon("boxes",15.,0xeef1f6)).child(div().text_size(px(13.)).child(i.name.clone()))
                .on_click(cx.listener(|s,_,_,cx| {s.open_manage();cx.notify();}));
            let key = visual::surface(p.pixel,bg,launch_frame,true,4.).id("home-play").flex_1().h_full().flex().items_center().gap_4().px_5()
                .text_color(rgb(0x080c15)).opacity(if can_play {1.} else {0.7})
                .child(icon("play",27.,0x080c15))
                .child(div().flex().flex_col().gap_1().child(div().text_size(px(23.)).font_weight(FontWeight::BOLD).child(copy))
                    .child(div().text_size(px(15.)).child(format!("{} {}", i.loader.label(), version))));
            let key = if can_play {key.cursor_pointer().hover(|s|s.opacity(0.86)).on_click(cx.listener(|s,_,_,cx| {s.launch_selected();cx.notify();})).into_any_element()} else {key.into_any_element()};
            play = play.child(detail).child(div().flex().w_full().h(px((height*0.10).clamp(58.,78.))).child(key)
                .child(visual::surface(p.pixel,0xd9dce1,launch_frame,true,4.).id("home-picker").w(px(76.)).h_full().flex().items_center().justify_center().gap_1().cursor_pointer()
                    .child(icon("switch",19.,0x0c1019))
                    .on_click(cx.listener(|s,_,_,cx| {s.picker=!s.picker;cx.notify();}))));
        } else {
            play = play.child(visual::surface(p.pixel,0xe7e9ee,Frame {edge:0x080b12,high:0xffffff,low:0xa2a8b5},true,4.)
                .id("home-first").w_full().h(px(68.)).flex().items_center().justify_center().gap_3().text_color(rgb(0x080c15)).cursor_pointer()
                .child(icon("plus",22.,0x080c15)).child(div().font_weight(FontWeight::BOLD).text_size(px(20.)).child("Abrir Biblioteca"))
                .on_click(cx.listener(|s,_,_,cx| {s.choose(Page::Library);cx.notify();})));
        }
        let mut stage = div().relative().flex_1().h_full().overflow_hidden().border_1().border_color(rgb(if p.pixel {p.frame.edge} else {0x415576}))
            .rounded(px(if p.pixel {0.} else {8.})).bg(rgb(0x1b2e4b))
            .child(gpui::img(backdrop).absolute().top_0().left_0().size_full().object_fit(gpui::ObjectFit::Cover))
            .child(div().absolute().top_0().left_0().size_full().bg(gpui::rgba(0x101b3628)))
            .child(div().relative().size_full().flex().flex_col().items_center().justify_center().gap_0().pt(px((height*if p.pixel {0.12}else{0.06}).clamp(24.,100.)))
                .child(div().px_1().text_color(rgb(0xffffff)).font_family("Monocraft").font_weight(FontWeight::BOLD).text_size(px((width*0.0345).clamp(25.,54.)))
                    .bg(if p.pixel {gpui::rgba(0x102a40bf)} else {gpui::rgba(0x00000000)}).child(self.account_name().to_owned()))
                .child(div().flex_1().min_h(px(140.)).w_full().flex().items_center().justify_center()
                     .child(gpui::img(self.character.image.clone()).h(px(character_h)).w(px(character_h*0.8)).object_fit(gpui::ObjectFit::Contain)))
                .child(play)
                .child(if self.prefs.home_quick {
                    // Keep the RC8 curated addresses; server launch is still unavailable.
                    let mut quick = visual::surface(p.pixel,0x080c15,Frame {edge:0x050810,high:0x526484,low:0x080c15},false,4.).flex().items_center().justify_center().gap_2().h(px(44.)).px_3().w(px((hero_w*0.90).max(240.))).max_w(px(hero_w-20.));
                    quick = quick.child(div().text_size(px(11.)).text_color(rgb(p.accent)).child("Acceso rápido"));
                    let addresses=if self.visual_fixture {["play.example.test","mc.hypixel.net","jogar.mush.com.br","mc.universocraft.com"]}else{["mc.hypixel.net","jogar.mush.com.br","mc.universocraft.com","mc.hycraft.us"]};
                    for (idx, address) in addresses.iter().enumerate() {
                        if hero_w < 650. && idx > 1 {break;}
                        let address = address.to_string();
                        quick = quick.child(div().id(SharedString::from(format!("quick-{idx}"))).flex().items_center().gap_1().cursor_pointer()
                            .child(icon("globe",15.,0x9da7ba)).child(div().text_size(px(11.)).text_color(rgb(0xb6bbc7)).child(address))
                            .on_click(cx.listener(|s,_,_,cx| {s.choose(Page::Servers);cx.notify();})));
                    }
                    div().pt(px(26.)).pb(px(20.)).child(quick)
                } else {div().h(px(25.))}));
        if self.picker && selected.is_some() {
            let mut choices = p.panel().id("home-picker-menu").absolute().bottom(px(if self.prefs.home_quick {151.} else {111.})).right_3().w(px(280.))
                .max_h(px(240.)).overflow_y_scroll().child(div().font_weight(FontWeight::SEMIBOLD).child("Elegir instancia"));
            for instance in self.instances.iter().filter(|i|i.extra.get("server_type").is_none_or(|v|v.is_null())) {
                let name = instance.name.clone();
                choices=choices.child(self.button(cx,format!("picker-{}",instance.uuid),name.clone(),self.selected.as_deref()==Some(name.as_str()),true,move |s,_|{s.selected=Some(name.clone());s.picker=false;}));
            }
            stage=stage.child(choices);
        }
        let mut home = div().size_full().flex().gap(px(14.)).child(stage);
        if show_feed {
            let mut feed = div().id("home-feed").w(px(feed_w)).flex_shrink_0().h_full().flex().flex_col().gap_3().overflow_y_scroll();
            if self.prefs.home_servers {
                let contents=if self.visual_fixture {
                    div().p_3().flex().items_center().child(div().flex_1().flex().flex_col().child(div().font_weight(FontWeight::BOLD).child("Nuestra comunidad")).child(p.muted("play.example.test"))).child(icon("right",15.,p.text)).into_any_element()
                } else {
                    div().flex_1().flex().items_center().justify_center().child(self.button(cx,"feed-server","Añadir un servidor",false,true,|s,_|s.choose(Page::Servers))).into_any_element()
                };
                feed=feed.child(Self::feed_panel(p,"Mis servidores","globe").flex_1().min_h(px(110.)).child(contents));
            }
            if self.prefs.home_activity {
                let mut activity=Self::feed_panel(p,"Actividad reciente","history");
                if let Some(i)=self.instances.iter().find(|i|i.last_played>0) {
                    activity=activity.child(div().p_3().flex().items_center().gap_2().child(icon("boxes",30.,p.accent))
                        .child(div().flex_1().flex().flex_col().child(div().font_family("Nunito ExtraLight").font_weight(FontWeight::BOLD).child(i.name.clone())).child(p.muted(format!("{} · {} min",i.mc_version,i.play_time_secs/60)))));
                } else {activity=activity.child(div().p_4().child(p.muted("Aquí aparecerán tus sesiones.")));}
                feed=feed.child(activity);
            }
            if self.prefs.home_system {
                let mut specs=div().p_3().flex().flex_col().gap_2();
                let data=if self.visual_fixture {
                    vec![("cpu","CPU","Synthetic test CPU".to_owned()),("square","GPU","Synthetic test GPU".to_owned()),("boxes","Memoria","8.0 GiB / 16 GiB".to_owned()),("folder","Disco","120 GiB / 500 GiB".to_owned())]
                } else {
                    let gib=|v:f32|if v<10.{format!("{v:.1} GiB")}else{format!("{v:.0} GiB")};
                    let unknown=||"No disponible".to_owned();
                    if let Some(status)=&self.hardware{
                        let gpu=status.gpu_adapters.iter().take(2).map(|g|g.name.as_str()).collect::<Vec<_>>().join(" / ");
                        let memory=if status.ram_total_mb>0{format!("{} / {}",gib(status.ram_available_mb as f32/1024.),gib(status.ram_total_mb as f32/1024.))}else{unknown()};
                        let disk=match(status.disk_free_gb,status.disk_total_gb){(Some(a),Some(b))=>format!("{} / {}",gib(a),gib(b)),_=>unknown()};
                        vec![("cpu","CPU",status.cpu_model.clone().unwrap_or_else(unknown)),("square","GPU",if gpu.is_empty(){unknown()}else{gpu}),("boxes","Memoria",memory),("folder","Disco",disk)]
                    }else{
                        let value=if self.hardware_loaded{"No disponible"}else{"Cargando…"};
                        vec![("cpu","CPU",value.into()),("square","GPU",value.into()),("boxes","Memoria",value.into()),("folder","Disco",value.into())]
                    }
                };
                for (glyph,label,value) in data {
                    specs=specs.child(div().flex().items_center().gap_2().child(icon(glyph,17.,p.muted)).child(div().flex().flex_col().child(p.muted(label)).child(div().text_size(px(11.)).child(value))));
                }
                feed=feed.child(Self::feed_panel(p,"Información del equipo","cpu").child(specs));
            }
            feed=feed.child(self.button(cx,"home-config","Personalizar inicio",false,true,|s,_|{s.settings_tab=SettingsTab::Appearance;s.choose(Page::Settings);}));
            home=home.child(feed);
        }
        home.into_any_element()
    }
    fn instance_mark(&self,i:&Instance,p:Palette,side:f32)->AnyElement {
        if i.loader==Loader::OrnitheGen2 || i.extra.get("selection").is_some_and(|v|!v.is_null()) {return icon("logo",side,if self.prefs.theme==Theme::Light{0x0e111c}else{p.text}).into_any_element();}
        let engine=i.extra.get("server_type").and_then(|v|v.as_str()).unwrap_or(i.loader.label()).to_ascii_lowercase();
        // IDs are validated rather than used as user-controlled file paths.
        if ["vanilla","fabric","forge","neoforge","quilt","paper","purpur","folia","divinemc","leaf","mohist","arclight"].contains(&engine.as_str()) {
            let asset=visual::asset(&format!("engine-icons/{engine}.png"),&format!("../static/engine-icons/{engine}.png"));
            if asset.is_file(){return gpui::img(asset).size(px(side)).object_fit(gpui::ObjectFit::Contain).into_any_element();}
        }
        icon("boxes",side,p.accent).into_any_element()
    }
    fn library(&self, cx: &Context<Self>, p: Palette, width: f32, servers: bool) -> AnyElement {
        let query=self.search.read(cx).value().to_string().to_lowercase();
        let mut instances: Vec<_> = self.instances.iter().filter(|i|i.extra.get("server_type").is_some_and(|v|!v.is_null())==servers)
            .filter(|i|format!("{} {} {}",i.name,i.mc_version,i.loader.label()).to_lowercase().contains(&query)).collect();
        match self.sort_by {1=>instances.sort_by_key(|i|i.last_played),2=>instances.sort_by(|a,b|a.name.to_lowercase().cmp(&b.name.to_lowercase())),3=>instances.sort_by(|a,b|b.name.to_lowercase().cmp(&a.name.to_lowercase())),_=>instances.sort_by_key(|i|(std::cmp::Reverse(i.last_played),i.uuid.clone()))}
        let available=(width-86.-14.-40.).max(300.);
        let columns=((available+16.)/316.).floor().max(1.);
        let card_w=(available-(columns-1.)*16.)/columns;
        let mut list=div().flex().flex_wrap().gap(px(16.));
        for i in instances {
            let name=i.name.clone(); let launch_name=name.clone();
            let enabled=i.is_supported()&&!self.busy&&self.ready;
            let row=p.surface(p.library_card,true).w(px(card_w-1.)).h(px(60.)).flex().items_center()
                .child(div().id(SharedString::from(format!("instance-{}",i.uuid))).flex_1().h_full().min_w_0().flex().items_center().gap(px(14.)).px(px(15.)).cursor_pointer()
                    .hover(move|s|s.opacity(0.84)).child(self.instance_mark(i,p,40.))
                    .child(div().flex_1().min_w_0().overflow_hidden().flex().flex_col().gap_1()
                        .child(div().font_family("Nunito ExtraLight").font_weight(FontWeight::BOLD).text_size(px(15.)).child(name.clone()))
                        .child(p.muted(format!("{} - {}",i.mc_version,i.loader.label()))))
                    .on_click(cx.listener(move|s,_,_,cx|{s.selected=Some(name.clone());s.open_manage();cx.notify();})))
                .child(div().id(SharedString::from(format!("play-{}",i.uuid))).w(px(70.)).h_full().border_l_1().border_color(rgb(if p.pixel {p.frame.edge}else{p.border}))
                    .flex().items_center().justify_center().cursor_pointer().opacity(if enabled {1.} else {0.45}).hover(move|s|s.bg(rgb(p.elevated)))
                    .child(icon(if servers {"right"} else {"play"},17.,p.muted)).on_click(cx.listener(move|s,_,_,cx|{if enabled {s.selected=Some(launch_name.clone());s.launch_selected();}cx.notify();})));
            list=list.child(row);
        }
        let has_rows=self.instances.iter().any(|i|i.extra.get("server_type").is_some_and(|v|!v.is_null())==servers);
        let sort=["Última partida (descendente)","Última partida (ascendente)","Nombre (A–Z)","Nombre (Z–A)"][self.sort_by as usize];
        let toolbar=div().flex().items_center().gap_3().w_full()
            .child(p.surface(p.input,true).flex_1().min_w(px(125.)).h(px(34.)).px_2().flex().items_center().gap_1()
                .child(icon("search",16.,p.text)).child(div().flex_1().child(Input::new(&self.search).appearance(false))))
            .child(self.control(cx,"library-sort",div().flex().items_center().gap_2().child(icon("sort",15.,p.text)).child(div().text_size(px(11.)).child(sort)).child(icon("chevron",12.,p.text)).into_any_element(),false,true,|s,_|s.sort_by=(s.sort_by+1)%4))
            .child(self.control(cx,"library-import",div().flex().items_center().gap_2().child(icon(if servers {"globe"}else{"download"},15.,p.text)).child(if servers {"Conectarse"}else{"Importar"}).into_any_element(),false,false,|_,_|{}))
            .child(self.control(cx,"library-create",div().flex().items_center().gap_2().child(icon("plus",16.,0x071b35)).child(if servers {"Crear servidor"}else{"Crear instancia"}).into_any_element(),true,!servers&&self.ready&&!self.busy,|s,_|s.choose(Page::Create)));
        div().size_full().bg(rgb(p.library)).flex().flex_col().gap(px(16.)).p(px(20.)).child(toolbar)
            .child(div().id("library-scroll").flex_1().overflow_y_scroll().child(if !has_rows {div().flex().flex_col().items_center().justify_center().min_h(px(180.)).gap_2()
                .child(icon(if servers {"globe"}else{"boxes"},32.,p.muted)).child(p.muted(if servers {"No hay servidores guardados."}else{"No hay instancias. Crea tu primera instancia."}))} else {list}))
            .child(div().text_size(px(11.)).text_color(rgb(p.muted)).text_align(gpui::TextAlign::Center).child(if servers {"La gestión de servidores aún no está migrada."}else{"Haz clic en una instancia para abrirla."})).into_any_element()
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
    fn management_panel(&self, cx: &Context<Self>, p: Palette) -> AnyElement {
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
            .child(self.button(cx, "management-folder", "Abrir carpeta", false, true, |s,_|s.send(Command::OpenFolder(s.selected.clone()),false)))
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
        let query=self.settings_search.read(cx).value().to_string().to_lowercase();
        let mut nav=div().w(px(204.)).flex_shrink_0().flex().flex_col().gap(px(6.)).p(px(11.)).border_r_1().border_color(rgb(p.border))
            .child(p.surface(p.workspace,false).h(px(34.)).w_full().flex().items_center().px_2().gap_1()
                .child(icon("search",14.,p.muted)).child(div().flex_1().min_w_0().child(Input::new(&self.settings_search).appearance(false))))
            .child(div().h(px(9.)));
        for (tab,glyph) in [(SettingsTab::General,"settings"),(SettingsTab::Appearance,"shirt"),(SettingsTab::Scenes,"globe"),(SettingsTab::Addons,"plus"),(SettingsTab::Game,"gamepad"),(SettingsTab::Accounts,"user"),(SettingsTab::Console,"activity"),(SettingsTab::Integrations,"boxes"),(SettingsTab::Updates,"download")] {
            if !query.is_empty()&&!tab.label().to_lowercase().contains(&query){continue;}
            let current=self.settings_tab==tab;
            let available=!matches!(tab,SettingsTab::Addons|SettingsTab::Integrations|SettingsTab::Updates);
            let base=if current {div().bg(rgb(p.library_card)).rounded(px(4.))}else{div()};
            nav=nav.child(base.id(tab.label()).w_full().h(px(36.)).px_2().flex().items_center().gap_2().cursor_pointer()
                .text_color(rgb(if current {p.text}else{p.muted})).opacity(if available {1.}else{0.5}).child(icon(glyph,15.,if current {p.accent}else{p.muted}))
                .child(div().text_size(px(12.)).font_weight(FontWeight::SEMIBOLD).child(tab.label()))
                .on_click(cx.listener(move|s,_,_,cx|{s.settings_tab=tab;cx.notify();})));
        }
        let body=match self.settings_tab {
            SettingsTab::Appearance=>self.appearance(cx,p,enabled),
            SettingsTab::Accounts=>self.account_settings(cx,p,enabled),
            SettingsTab::Scenes=>{
                let mut choices=div().flex().gap_3();
                for (dusk,label,file,fallback) in [(false,"Eldervale","eldervale.png","../static/scenes/eldervale.png"),(true,"Pixel dusk","lobby-dusk.png","../static/scenes/lobby-dusk.png")] {
                    choices=choices.child(p.surface(p.panel,false).id(label).flex_1().flex().flex_col().gap_2().p_2().cursor_pointer()
                        .child(gpui::img(visual::asset(file,fallback)).w_full().h(px(145.)).object_fit(gpui::ObjectFit::Cover))
                        .child(div().flex().items_center().child(div().flex_1().child(label)).child(if self.prefs.dusk==dusk {"✓"}else{""}))
                        .on_click(cx.listener(move|s,_,_,cx|{let mut v=s.prefs.clone();v.dusk=dusk;s.save(v);cx.notify();})));
                }
                div().flex().flex_col().gap_3().child(Self::header(p,"Fondos y escenas","Elige el fondo del lobby.")).child(choices).child(p.muted("Eldervale conserva el ciclo original de día y noche de 80 segundos.")).into_any_element()
            },
            SettingsTab::Game=>{
                let mut memory=div().flex().gap_2().flex_wrap();
                for mb in [1024,2048,4096,6144,8192] {memory=memory.child(self.button(cx,format!("ram-{mb}"),format!("{} GB",mb/1024),self.prefs.memory_mb==mb,enabled,move|s,_|{let mut v=s.prefs.clone();v.memory_mb=mb;s.save(v);}));}
                div().flex().flex_col().gap_3().child(Self::header(p,"Minecraft y Java","Ajusta la configuración global de lanzamiento."))
                    .child(p.panel().child("Memoria máxima").child(memory)).into_any_element()
            },
            SettingsTab::Console=>self.activity(cx,p),
            SettingsTab::General=>div().flex().flex_col().gap_3().child(Self::header(p,"General","Configuración del launcher"))
                .child(p.panel().child("Ubicación de datos").child(p.muted(self.path.clone())).child(self.button(cx,"open-profile","Abrir carpeta de datos",false,enabled,|s,_|s.send(Command::OpenFolder(None),false)))).into_any_element(),
            _=>div().flex().flex_col().gap_3().child(Self::header(p,self.settings_tab.label(),"")).child(p.muted("Esta integración todavía no está disponible en GPUI.")).into_any_element()
        };
        div().size_full().flex().flex_col().bg(rgb(p.workspace))
            .p_4().rounded(px(6.))
            .child(div().h(px(61.)).flex_shrink_0().flex().items_center().px_5().border_b_1().border_color(rgb(p.border))
                .child(div().font_weight(FontWeight::BOLD).text_size(px(17.)).child("Configuración")).child(div().flex_1())
                .child(p.muted("0.16.0 (rc 8)")).child(div().ml_4().font_weight(FontWeight::SEMIBOLD).child("Modo avanzado"))
                .child(visual::surface(p.pixel,p.accent,p.frame,true,4.).ml_2().w(px(38.)).h(px(21.)).flex().items_center().justify_end().px_1().child(div().size(px(12.)).rounded_full().bg(rgb(0x0a0c15)))))
            .child(div().flex_1().min_h_0().flex().child(nav).child(div().id("settings-scroll").flex_1().overflow_y_scroll().px(px(18.)).pt(px(10.)).pb_4().child(body))).into_any_element()
    }
    fn appearance(&self,cx:&Context<Self>,p:Palette,enabled:bool)->AnyElement {
        let mut styles=div().flex().gap_3();
        for (pixel,label,hint) in [(false,"Modern","Superficies suaves y espacio para respirar."),(true,"Pixel","Geometría precisa. Una nueva dimensión retro.")] {
            let selected=self.prefs.pixel==pixel;
            let frame=if selected {Frame{edge:p.accent,..p.frame}}else{p.frame};
            let preview=visual::surface(pixel,0x171b24,Frame{edge:0x050810,high:0x555b62,low:0x1a1e2a},false,5.).h(px(68.)).w_full().flex().items_center().gap(px(48.)).p_3()
                .child(visual::surface(pixel,0x252c38,p.frame,false,4.).w(px(78.)).h_full())
                .child(div().flex_1().flex().flex_col().gap_2().child(visual::surface(pixel,0x353c4a,p.frame,true,4.).h(px(25.)).w_full())
                    .child(visual::surface(pixel,p.accent,p.frame,true,4.).h(px(11.)).w(px(118.))));
            styles=styles.child(visual::surface(p.pixel,p.panel,frame,false,6.).id(label).flex_1().p_4().h(px(159.)).flex().flex_col().gap_3().cursor_pointer()
                .child(preview).child(div().flex().items_center().child(div().flex_1().font_weight(FontWeight::BOLD).child(label)).child(if selected {"✓"}else{""}))
                .child(p.muted(hint)).on_click(cx.listener(move|s,_,_,cx|{if enabled{let mut v=s.prefs.clone();v.pixel=pixel;s.save(v);}cx.notify();})));
        }
        let mut themes=div().flex().gap_3();
        for (theme,label,bg,card) in [(Theme::Dark,"Oscuro",0x171c28,0x202634),(Theme::Light,"Claro",0xe9eef6,0xfcfdff),(Theme::Oled,"OLED",0x000000,0x0e1015)] {
            let selected=self.prefs.theme==theme;
            let frame=if selected {Frame{edge:p.accent,..p.frame}}else{p.frame};
            themes=themes.child(visual::surface(p.pixel,p.panel,frame,false,5.).id(label).flex_1().h(px(115.)).flex().flex_col().p_4().gap_2().cursor_pointer()
                .child(div().bg(rgb(bg)).h(px(53.)).p_2().flex().gap(px(26.)).rounded_sm().child(div().w(px(49.)).h_full().bg(rgb(card))).child(div().flex_1().h_full().bg(rgb(card))))
                .child(div().flex().items_center().gap_2().child(icon("square",14.,p.muted)).child(div().flex_1().child(label)).child(if selected {"✓"}else{""}))
                .on_click(cx.listener(move|s,_,_,cx|{if enabled{let mut v=s.prefs.clone();v.theme=theme;s.save(v);}cx.notify();})));
        }
        let mut accents=div().flex().flex_wrap().gap(px(8.)).max_w(px(840.));
        for (color,name) in [
            (0x3b82f6,"TFL Blue"),(0xff7a2e,"Orange"),(0xfb923c,"Apricot"),(0xef4444,"Ruby"),(0xfb7185,"Coral"),(0xf43f5e,"Rose"),(0xec4899,"Pink"),(0xd946ef,"Orchid"),(0xab4aba,"Plum"),(0x8b5cf6,"Violet"),(0x5b5bd6,"Iris"),(0x6366f1,"Indigo"),(0x38bdf8,"Sky"),(0x00a2c7,"Cyan"),(0x14b8a6,"Teal"),(0x29a383,"Jade"),(0x10b981,"Emerald"),(0x46a758,"Grass"),(0x84cc16,"Lime"),(0xeab308,"Lemon"),(0xd4a044,"Gold"),(0xb77952,"Copper"),(0xa5dcff,"Ice"),(0x77aafd,"Glacier"),(0x264fec,"Cobalt"),(0x293f91,"Navy"),(0xa1a7ff,"Periwinkle"),(0xc5b3fb,"Lavender"),(0xb175f0,"Amethyst"),(0x7836a4,"Grape"),(0x973472,"Mulberry"),(0xff44bb,"Fuchsia"),(0xffa9d8,"Bubblegum"),(0xffd1df,"Petal"),(0xbd2548,"Cranberry"),(0xfa5638,"Vermilion"),(0xff8c77,"Salmon"),(0xcb735a,"Terracotta"),(0xffbb54,"Amber"),(0xffe490,"Buttercream"),(0xd9bd94,"Sand"),(0x8c9f49,"Olive"),(0xb8ed46,"Chartreuse"),(0x97b985,"Sage"),(0x84e8ae,"Mint"),(0x29755a,"Pine"),(0x2394a4,"Lagoon"),(0x60e6dd,"Aquamarine"),(0xe4ecf1,"Pearl"),(0x7e96b4,"Steel"),(0x94a3b8,"Silver"),(0x6b7280,"Graphite")
        ] {
            let selected=self.prefs.accent==color;
            let mut tile=visual::surface(p.pixel,color,p.frame,true,5.).id(name).size(px(34.)).flex().items_center().justify_center().text_color(rgb(0x071b35)).cursor_pointer();
            if selected {tile=tile.child("✓");}
            accents=accents.child(tile.on_click(cx.listener(move|s,_,_,cx|{if enabled{let mut v=s.prefs.clone();v.accent=color;s.save(v);}cx.notify();})));
        }
        let mut toggles=div().flex().flex_wrap().gap_2();
        for (idx,(label,on)) in [("Mis servidores",self.prefs.home_servers),("Actividad reciente",self.prefs.home_activity),("Información del equipo",self.prefs.home_system),("Acceso rápido",self.prefs.home_quick)].into_iter().enumerate() {
            toggles=toggles.child(p.surface(p.workspace,false).flex().items_center().gap_2().p_2().child(div().text_size(px(12.)).child(label))
                .child(self.button(cx,format!("home-toggle-{idx}"),if on {"Sí"}else{"No"},on,enabled,move|s,_|{let mut v=s.prefs.clone();match idx{0=>v.home_servers=!v.home_servers,1=>v.home_activity=!v.home_activity,2=>v.home_system=!v.home_system,_=>v.home_quick=!v.home_quick};s.save(v);})));
        }
        let group=||div().bg(rgb(p.panel)).border_1().border_color(rgb(p.border)).rounded(px(4.)).p(px(17.)).flex().flex_col().gap(px(9.));
        div().flex().flex_col().gap(px(12.))
            .child(div().flex().flex_col().gap_1().max_w(px(560.)).child(div().text_size(px(16.)).font_weight(FontWeight::BOLD).child("Apariencia"))
                .child(p.muted("Estilo, color y legibilidad. Los cambios se aplican al instante y no modifican el rendimiento del juego.")))
            .child(group().child(div().text_size(px(15.)).font_weight(FontWeight::BOLD).child("Estilo visual")).child(p.muted("Dos identidades completas. Tus mundos y ajustes se conservan.")).child(styles))
            .child(group().child(div().text_size(px(15.)).font_weight(FontWeight::BOLD).child("Temas")).child(themes))
            .child(group().child(div().text_size(px(15.)).font_weight(FontWeight::BOLD).child("Color de acento")).child(accents))
            .child(group().child(div().text_size(px(15.)).font_weight(FontWeight::BOLD).child("Organización del inicio")).child(toggles))
            .into_any_element()
    }
    fn account_settings(&self, cx:&Context<Self>,p:Palette,enabled:bool)->AnyElement {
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
        div().flex().flex_col().gap_3().child(Self::header(p,"Cuentas","Gestiona tus sesiones de Minecraft.")).child(account).into_any_element()
    }
    fn studio(&self,cx:&Context<Self>,p:Palette,height:f32,width:f32)->AnyElement {
        let left=(width*0.34).clamp(255.,420.);
        let tabs=div().flex().items_center().gap_1()
            .child(self.button(cx,"studio-skins","Skins",self.studio_tab==0,true,|s,_|s.studio_tab=0))
            .child(self.button(cx,"studio-capes","Capas",self.studio_tab==1,true,|s,_|s.studio_tab=1))
            .child(self.button(cx,"studio-accounts","Cuentas",self.studio_tab==2,true,|s,_|s.studio_tab=2));
        let model=div().id("studio-model").relative().w_full().h(px((height*0.44).clamp(245.,362.))).flex().items_center().justify_center().cursor_pointer().border_b_1().border_color(rgb(p.border))
            .child(div().absolute().top_3().left_3().text_size(px(12.)).font_weight(FontWeight::SEMIBOLD).child("MI APARIENCIA"))
            .child(gpui::img(self.character.image.clone()).h(px((height*0.38).clamp(210.,305.))).w(px((height*0.38).clamp(210.,305.)*0.8)).object_fit(gpui::ObjectFit::Contain))
            .on_mouse_down(gpui::MouseButton::Left,cx.listener(|s,e: &gpui::MouseDownEvent,_,_|s.character.start_drag(f32::from(e.position.x))))
            .on_mouse_move(cx.listener(|s,e: &gpui::MouseMoveEvent,w,cx| {if e.pressed_button==Some(gpui::MouseButton::Left) {if let Some(old)=s.character.drag(f32::from(e.position.x)){let _=w.drop_image(old);cx.notify();}} else{s.character.end_drag();}}))
            .on_mouse_up(gpui::MouseButton::Left,cx.listener(|s,_: &gpui::MouseUpEvent,_,_|s.character.end_drag()));
        let wardrobe=match self.studio_tab {
            2=>div().flex().flex_col().gap_3().child(div().h(px(40.)).flex().items_center().font_weight(FontWeight::SEMIBOLD).child("Mis cuentas"))
                .child(p.surface(p.panel,false).p_3().flex().items_center().gap_3().child(gpui::img(self.character.head.clone()).size(px(32.))).child(self.account_name().to_owned()))
                .child(self.button(cx,"studio-sessions","Gestionar sesiones",false,true,|s,_|{s.settings_tab=SettingsTab::Accounts;s.choose(Page::Settings);})),
            1=>div().flex().flex_col().gap_3().child(div().h(px(40.)).flex().items_center().font_weight(FontWeight::SEMIBOLD).child("Mis capas")).child(p.muted("Las capas de Minecraft aún no están migradas.")),
            _=>div().flex().flex_col().gap_3().child(div().h(px(40.)).flex().items_center().text_size(px(14.)).font_weight(FontWeight::BOLD).child("Mis skins"))
                .child(div().flex().gap_3()
                    .child(p.surface(p.workspace,false).w(px(136.)).h(px(176.)).flex().flex_col().items_center().justify_center().gap_2().opacity(0.6).child(icon("plus",32.,p.muted)).child(p.muted("Probar un PNG")))
                    .child(p.surface(p.panel,false).w(px(136.)).h(px(176.)).flex().flex_col().items_center().justify_center().gap_1().child(gpui::img(self.character.image.clone()).h(px(140.)).w(px(112.)).object_fit(gpui::ObjectFit::Contain)).child(self.account_name().to_owned())))
        };
        div().size_full().flex().flex_col().gap_3().p(px(20.)).bg(rgb(p.workspace)).border_1().border_color(rgb(p.border)).rounded(px(6.))
            .child(div().flex_1().min_h_0().flex().gap(px(24.))
                .child(div().w(px(left)).min_h_0().h_full().flex_shrink_0().flex().flex_col().gap_3().child(div().h(px(40.)).flex().items_center().child(tabs))
                    .child(p.surface(p.workspace,false).flex_1().min_h_0().flex().flex_col().child(model)
                    .child(div().p_3().flex().gap_1().child(self.button(cx,"studio-slim","Slim",false,false,|_,_|{})).child(self.button(cx,"studio-wide","Ancho",true,true,|_,_|{})))
                    .child(div().flex_1()).child(div().p_3().child(div().id("reset-portrait").cursor_pointer().h(px(32.)).flex().items_center().justify_center().bg(rgb(p.panel)).child("Restaurar vista")
                        .on_click(cx.listener(|s,_,w,cx|{let old=s.character.reset();let _=w.drop_image(old);cx.notify();}))))))
                .child(div().flex_1().child(wardrobe))).into_any_element()
    }
    fn detail(&self,cx:&Context<Self>,p:Palette)->AnyElement {
        let Some(i)=self.selected_instance() else {return div().child("Selecciona una instancia.").into_any_element();};
        let header=p.surface(p.library,false).h(px(96.)).flex_shrink_0().p(px(15.)).flex().items_center().gap_4()
            .child(self.instance_mark(i,p,62.)).child(div().flex_1().flex().flex_col().gap_2().child(div().text_size(px(24.)).font_weight(FontWeight::BOLD).child(i.name.clone()))
                .child(div().flex().gap_2().child(p.surface(p.library_card,false).px_2().py_1().child(i.mc_version.clone())).child(p.surface(p.library_card,false).px_2().py_1().child(i.loader.label()))))
            .child(self.control(cx,"detail-export",div().flex().items_center().gap_2().child(icon("download",16.,p.text)).child("Exportar").into_any_element(),false,false,|_,_|{}))
            .child(self.button(cx,"detail-play","▶  Jugar",true,i.is_supported()&&!self.busy&&self.ready,|s,_|s.launch_selected()));
        let mut tabs=p.surface(p.input,false).p_2().flex().flex_wrap().gap_1()
            .child(self.button(cx,"detail-overview","Resumen",self.page==Page::Manage&&!self.detail_management,true,|s,_|{s.page=Page::Manage;s.detail_management=false;}));
        for (kind,label) in [(crate::content::Kind::Mods,"Mods"),(crate::content::Kind::Resources,"Resource Packs"),(crate::content::Kind::Shaders,"Shaders")] {
            tabs=tabs.child(self.button(cx,format!("detail-tab-{label}"),label,self.page==Page::Content&&self.content_kind==kind,i.is_supported()&&!self.busy&&(kind!=crate::content::Kind::Mods||i.loader!=Loader::Vanilla),move|s,_|{s.content_kind=kind;s.page=Page::Content;s.load_content();}));
        }
        for (glyph,label) in [("globe","Servidores"),("globe","Mundos"),("square","Capturas"),("copy","Copias"),("activity","Registro")]{
            tabs=tabs.child(self.control(cx,format!("detail-placeholder-{label}"),div().flex().items_center().gap_1().child(icon(glyph,15.,p.muted)).child(label).into_any_element(),false,false,|_,_|{}));
        }
        tabs=tabs.child(self.button(cx,"detail-management","Configuración",self.page==Page::Manage&&self.detail_management,i.is_supported()&&!self.busy,|s,_|{s.page=Page::Manage;s.detail_management=true;}));
        let body=if self.page==Page::Content {self.content(cx,p)} else if self.detail_management {self.management_panel(cx,p)} else {
            let stat=|label:&str,value:String| {
                p.surface(p.input,true).flex_1().h(px(68.)).p(px(9.)).flex().flex_col().justify_between()
                    .child(div().text_size(px(10.)).text_color(rgb(p.muted)).child(label.to_owned()))
                    .child(div().text_size(px(13.)).font_weight(FontWeight::BOLD).child(value))
            };
            let card=||p.surface(p.library_card,true).p(px(14.)).flex().flex_col().gap(px(10.));
            let m=i.play_time_secs/60;
            let time=if m>=60 {format!("{} h {} min jugadas",m/60,m%60)}else{format!("{m} min jugados")};
            let last=if i.last_played<=0{"Sin partidas".to_owned()}else{
                let now=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_secs() as i64;
                let days=now.saturating_sub(i.last_played).max(0)/86400;
                if days==0{"Última partida: Hoy".into()}else{format!("Última partida: Hace {days} días")}
            };
            let mut graph=div().flex().flex_col().gap(px(3.));
            let mut hours=div().flex().items_center().gap(px(3.)).child(div().w(px(44.)));
            for hour in 0..24 {hours=hours.child(div().flex_1().text_size(px(10.)).text_color(rgb(p.muted)).child(if hour%2==0{format!("{hour:02}")}else{String::new()}));}
            graph=graph.child(hours);
            for day in ["lun","mar","mié","jue","vie","sáb","dom"]{
                let mut row=div().flex().items_center().gap(px(3.)).child(div().w(px(44.)).text_size(px(10.)).child(day));
                for _ in 0..24 {row=row.child(div().flex_1().h(px(17.)).bg(rgb(if self.prefs.theme==Theme::Light{0xdce2ec}else{0x3a3e48})).rounded(px(2.)));}
                graph=graph.child(row);
            }
            div().flex().flex_col().gap(px(16.))
                .child(div().flex().gap(px(16.))
                    .child(card().w(gpui::relative(0.48)).h(px(174.))
                        .child(div().font_weight(FontWeight::BOLD).text_size(px(22.)).child(i.name.clone()))
                        .child(div().flex().justify_end().gap_2().child(p.surface(p.input,false).px_2().py_1().child(last))
                            .child(p.surface(p.input,false).px_2().py_1().child(if self.running.as_deref()==Some(i.name.as_str()){"En ejecución"}else{"Detenido"})))
                        .child(div().flex().gap_2().child(stat("VERSIÓN DE MINECRAFT",i.mc_version.clone())).child(stat("CARGADOR",i.loader.label().into())).child(stat("MEMORIA",i.max_memory.map_or("Global".into(),|v|format!("{v} MB"))))))
                    .child(card().w(gpui::relative(0.27)).h(px(174.))
                        .child(div().flex().items_center().gap_2().child(icon("history",15.,p.muted)).child(p.muted("TIEMPO DE JUEGO")))
                        .child(div().text_size(px(24.)).font_weight(FontWeight::BOLD).child(time))
                        .child(div().flex().gap_2().child(stat("PROMEDIO","—".into())).child(stat("MÁS LARGA","—".into()))))
                    .child(card().flex_1().h(px(174.)).child(div().flex().items_center().gap_2().child(icon("history",15.,p.muted)).child(p.muted("SESIONES RECIENTES"))).child(p.muted("Sin sesiones registradas."))))
                .child(div().flex().gap(px(16.))
                    .child(card().w(gpui::relative(0.48)).h(px(219.)).child(p.muted("MAPA DE ACTIVIDAD")).child(graph))
                    .child(card().flex_1().h(px(219.)).child(p.muted("ACTIVIDAD REGISTRADA"))
                        .child(div().flex().gap_2().child(stat("SESIONES","0".into())).child(stat("TIEMPO REGISTRADO","0m".into())))
                        .child(p.muted("El historial actual no registra servidores visitados."))))
                .into_any_element()
        };
        div().size_full().flex().flex_col().bg(rgb(p.library)).border_1().border_color(rgb(p.border)).rounded(px(6.)).p(px(20.)).child(header).child(tabs)
            .child(div().id("detail-scroll").flex_1().overflow_y_scroll().pt_4().child(body)).into_any_element()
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
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p=Palette::new(&self.prefs);
        if self.page==Page::Home&&self.prefs.dusk&&self.dusk_image.is_none(){self.dusk_image=Some(crate::scene::dusk_texture());}
        let light=self.prefs.theme==Theme::Light;
        if self.component_theme!=Some(light) {
            self.component_theme=Some(light);
            gpui_component::Theme::change(if light {gpui_component::ThemeMode::Light}else{gpui_component::ThemeMode::Dark},Some(window),cx);
        }
        let username=self.account_name().to_owned();
        if let Some(old)=self.character.set_username(&username) {for texture in old {let _=window.drop_image(texture);}}
        if let Some(old)=self.eldervale.take_old(){let _=window.drop_image(old);}
        let size=window.viewport_size();
        let width=f32::from(size.width); let height=f32::from(size.height);
        let compact=height<=680.;
        let mut rail=div().w(px(86.)).h_full().flex_shrink_0().flex().flex_col().gap(px(if compact {5.}else{12.})).px(px(9.)).pt(px(5.)).pb(px(12.)).bg(rgb(p.side));
        for page in [Page::Home,Page::Library,Page::Servers,Page::Studio,Page::Settings] {rail=rail.child(self.nav(cx,page,p,compact));}
        rail=rail.child(div().flex_1()).child(div().h(px(40.)).flex().items_center().justify_center().child(icon("logo",28.,p.accent)));
        let mut titlebar=div().h(px(if height<=635.{44.}else{56.})).flex_shrink_0().flex().items_center().gap(px(9.)).px(px(14.)).bg(rgb(p.bg))
            .child(div().flex().items_center().gap_1().window_control_area(gpui::WindowControlArea::Drag).text_size(px(21.))
                .child(div().font_weight(FontWeight::BOLD).child("TFL")).child("Client"));
        if matches!(self.page,Page::Manage|Page::Content) {
            titlebar=titlebar.child(self.control(cx,"back-library",div().flex().items_center().gap_2().child(icon("back",15.,p.text)).child("Biblioteca").into_any_element(),false,true,|s,_|s.choose(Page::Library)))
                .child(icon("right",13.,p.muted)).child(div().text_size(px(12.)).font_weight(FontWeight::SEMIBOLD).child(self.selected.clone().unwrap_or_default()));
        }
        titlebar=titlebar.child(div().flex_1().h_full().window_control_area(gpui::WindowControlArea::Drag))
            .child(self.control(cx,"command-search",div().flex().items_center().gap_2().child(icon("search",15.,p.text)).child("Ctrl K").into_any_element(),false,true,|s,_|s.choose(Page::Library)))
            .child(self.control(cx,"notices",icon("bell",16.,p.text).into_any_element(),false,true,|s,_|s.choose(Page::Activity)))
            .child(self.control(cx,"tasks",icon("activity",17.,p.text).into_any_element(),false,true,|s,_|s.choose(Page::Activity)))
            .child(self.control(cx,"account-menu",div().flex().items_center().gap_2().child(gpui::img(self.character.image.clone()).h(px(42.)).w(px(26.)).object_fit(gpui::ObjectFit::Contain)).child(self.account_name().to_owned()).child(icon("chevron",12.,p.text)).into_any_element(),false,true,|s,_|{s.settings_tab=SettingsTab::Accounts;s.choose(Page::Settings);}));
        for (id,glyph) in [("minimize","minus"),("maximize",if window.is_maximized(){"copy"}else{"square"}),("close","x")] {
            let key=p.surface(p.elevated,true).id(id).w(px(32.)).h(px(if p.pixel{29.}else{32.})).flex().items_center().justify_center().cursor_pointer().hover(move|s|if id=="close"{s.bg(rgb(0xa52540))}else{s.opacity(0.80)}).child(icon(glyph,14.,p.text))
                .on_click(cx.listener(move|s,_,w,cx|match id {"minimize"=>w.minimize_window(),"maximize"=>w.zoom_window(),_=>{if s.can_close(cx){w.remove_window();}}}));
            titlebar=titlebar.child(key);
        }
        let page=match self.page {
            Page::Home=>self.home(cx,p,width,height),Page::Library|Page::Create=>self.library(cx,p,width,false),
            Page::Servers=>self.library(cx,p,width,true), Page::Studio=>self.studio(cx,p,height,width),
            Page::Manage|Page::Content=>self.detail(cx,p),Page::Settings=>self.settings(cx,p),
            Page::Activity=>div().p_4().child(self.activity(cx,p)).into_any_element(),
        };
        let mut content=div().relative().flex_1().min_w_0().min_h_0().mr(px(14.)).mb(px(14.)).mt(px(2.)).flex().flex_col().overflow_hidden().child(div().flex_1().min_h_0().child(page));
        if self.busy||self.error {
            let mut status=div().bg(rgb(p.workspace)).border_t_1().border_color(rgb(p.border)).px_3().py_2().flex().flex_col().gap_1()
                .child(div().flex().items_center().gap_2().child(div().size(px(7.)).rounded_full().bg(rgb(if self.error{0xf87171}else{p.accent})))
                    .child(div().flex_1().text_size(px(12.)).child(self.status.clone())).child(self.button(cx,"status-activity","Actividad",false,true,|s,_|s.choose(Page::Activity))));
            if self.preparing_game {status=status.child(self.button(cx,"cancel-preparation",if self.cancel_requested{"Cancelando…"}else{"Cancelar preparación"},false,!self.cancel_requested,|s,_|s.cancel_preparation()));}
            if let Some((current,total))=self.progress {status=status.child(div().h(px(4.)).w_full().bg(rgb(p.border)).child(div().h(px(4.)).bg(rgb(p.accent)).w(gpui::relative(if total==0{0.}else{(current as f32/total as f32).clamp(0.,1.)}))));}
            content=content.child(status);
        }
        let mut root=div().relative().size_full().flex().flex_col().bg(rgb(p.bg)).text_color(rgb(p.text)).font_family("Inter").text_size(px(13.))
            .child(titlebar).child(div().flex_1().min_h_0().flex().child(rail).child(content));
        if self.page==Page::Create {
            root=root.child(div().absolute().top_0().left_0().size_full().bg(gpui::rgba(0x050914aa)).flex().items_center().justify_center()
                .child(p.surface(p.workspace,false).w(px(540.)).max_h(px(height-65.)).p_4().id("create-dialog").overflow_y_scroll()
                    .child(div().flex().items_center().child(div().flex_1()).child(self.button(cx,"close-create","×",false,true,|s,_|s.choose(Page::Library))))
                    .child(self.create(cx,p))));
        }
        root
    }
}
