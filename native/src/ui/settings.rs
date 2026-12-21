//! Settings workspace matching RC8 (`SettingsPanel.tsx`, `PreferenceLeaves.tsx`, `HomeOrganization.tsx`, `Extensions.tsx`).
//! Includes: 10-language flag Select dropdown, live real-time Home Organization preview,
//! real draggable RAM Sliders, functional `.tfl` Addons manager, and `Fondos` split into `Estáticos` / `Animados`.
use super::{Launcher, NoticeKind, SettingsTab};
use crate::backend::Command;
use crate::i18n;
use crate::model::Theme;
use crate::theme::Palette;
use crate::visual::{self, Frame, icon};
use gpui::{
    AnyElement, Context, FontWeight, ObjectFit, SharedString, StyledImage, div, px, rgb, rgba,
    prelude::*,
};
use gpui_component::input::Input;
use gpui_component::slider::Slider;

const SEARCH_CATALOG: &[(&str, &str, &str, SettingsTab, bool)] = &[
    ("Idioma", "Language", "general español english language flag idioma", SettingsTab::General, false),
    ("Carpeta de instancias", "Data folder & instances", "datos ruta folder instances", SettingsTab::General, false),
    ("Instancias simultáneas", "Concurrent instances", "concurrentes varias multi", SettingsTab::General, false),
    ("Canal de actualizaciones", "Update channel", "beta estable channel", SettingsTab::General, true),
    ("Descarga automática", "Auto-download", "updates actualizaciones", SettingsTab::General, true),
    ("Instancias archivadas", "Archived instances", "restaurar archived", SettingsTab::General, false),
    ("Estilo visual", "Visual style", "modern pixel tema", SettingsTab::Appearance, false),
    ("Tema", "Themes", "oscuro claro oled dark light", SettingsTab::Appearance, false),
    ("Color de acento", "Accent color", "accent hex palette color", SettingsTab::Appearance, false),
    ("Tipografía", "Typography", "fuente font inter nunito pixel legible", SettingsTab::Appearance, true),
    ("Densidad y tarjetas", "Density & cards", "compacta minimalista cards", SettingsTab::Appearance, true),
    ("Organización del inicio", "Home organization", "servidores actividad equipo rápido preview", SettingsTab::Appearance, false),
    ("Fondos estáticos", "Static backgrounds", "imagen subir atardecer dusk static", SettingsTab::Scenes, false),
    ("Fondos animados", "Animated backgrounds", "eldervale animated escena", SettingsTab::Scenes, false),
    ("Memoria RAM", "RAM memory", "mínima máxima gb heap xmx xms slider memoria", SettingsTab::Game, false),
    ("Estado de Java", "Java runtimes", "java 8 17 21 25 jre jdk", SettingsTab::Game, false),
    ("Rutas de Java", "Custom Java paths", "custom jre path", SettingsTab::Game, true),
    ("Argumentos JVM", "JVM arguments", "jvm flags gc", SettingsTab::Game, true),
    ("Variables de entorno", "Environment variables", "env vars", SettingsTab::Game, true),
    ("Cuentas Microsoft", "Microsoft accounts", "login offline sesión skin", SettingsTab::Accounts, false),
    ("Consola y monitoreo", "Console & monitoring", "logs tamaño fuente ajustar seguir", SettingsTab::Console, false),
    ("Addons", "Addons", "extensiones plugins tfl temas idiomas", SettingsTab::Addons, false),
    ("Integraciones", "Integrations", "mcp codex opencode claude asistentes permisos", SettingsTab::Integrations, false),
    ("Actualizaciones", "Updates", "versión canal beta updater", SettingsTab::Updates, true),
];

fn parse_hex_color(raw: &str) -> Option<u32> {
    let clean = raw.trim().trim_start_matches('#');
    if clean.len() != 6 || !clean.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    u32::from_str_radix(clean, 16).ok()
}

impl Launcher {
    fn pick_background_image(&mut self, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        let result = cx.prompt_for_paths(gpui::PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some("Subir imagen de fondo (PNG, JPG o WEBP)".into()),
        });
        cx.spawn(async move |weak, cx| {
            if let Ok(Ok(Some(paths))) = result.await
                && let Some(path) = paths.into_iter().next()
            {
                let _ = weak.update(cx, |s, cx| {
                    s.send(Command::ImportBackground(path), false);
                    cx.notify();
                });
            }
        })
        .detach();
    }

    fn pick_addon_tfl(&mut self, cx: &mut Context<Self>) {
        let result = cx.prompt_for_paths(gpui::PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some("Seleccionar addon (.tfl)".into()),
        });
        cx.spawn(async move |weak, cx| {
            if let Ok(Ok(Some(paths))) = result.await
                && let Some(path) = paths.into_iter().next()
            {
                let _ = weak.update(cx, |s, cx| {
                    s.addon_consent = false;
                    s.send(Command::InspectAddon(path), false);
                    cx.notify();
                });
            }
        })
        .detach();
    }

    fn settings_toggle(
        &self,
        cx: &Context<Self>,
        p: Palette,
        id: impl Into<SharedString>,
        label: String,
        desc: &'static str,
        on: bool,
        enabled: bool,
        action: impl Fn(&mut Self) + 'static,
    ) -> AnyElement {
        div()
            .w_full()
            .flex()
            .items_center()
            .justify_between()
            .gap_3()
            .py_1()
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .text_size(px(12.5))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(label),
                    )
                    .when(self.prefs.advanced_mode && !desc.is_empty(), |d| {
                        d.child(p.muted(desc))
                    }),
            )
            .child(
                div()
                    .id(id.into())
                    .w(px(38.))
                    .h(px(21.))
                    .flex_shrink_0()
                    .rounded(px(if p.pixel { 3. } else { 12. }))
                    .bg(rgb(if on { p.accent } else { p.input }))
                    .border_1()
                    .border_color(rgb(p.border))
                    .px(px(3.))
                    .flex()
                    .items_center()
                    .when(on, |d| d.justify_end())
                    .when(!on, |d| d.justify_start())
                    .opacity(if enabled { 1. } else { 0.55 })
                    .when(enabled, |d| d.cursor_pointer())
                    .child(
                        div()
                            .size(px(13.))
                            .rounded(px(if p.pixel { 3. } else { 12. }))
                            .bg(rgb(if on { p.accent_fg } else { p.muted })),
                    )
                    .on_click(cx.listener(move |s, _, _, cx| {
                        if enabled {
                            action(s);
                            cx.notify();
                        }
                    })),
            )
            .into_any_element()
    }

    fn settings_header(&self, p: Palette, title: String, desc: &str) -> gpui::Div {
        div().flex().flex_col().gap(px(3.)).flex_shrink_0()
            .child(div().text_size(px(16.)).line_height(px(20.))
                .font_weight(FontWeight::BOLD).child(title))
            .when(self.prefs.advanced_mode && !desc.is_empty(), |d| {
                d.child(div().text_color(rgb(p.secondary)).text_size(px(12.5))
                    .line_height(px(18.)).child(desc.to_owned()))
            })
    }

    fn preference_row(p: Palette, glyph: &'static str, title: String, hint: String,
                      control: impl IntoElement) -> gpui::Div {
        div().w_full().flex_shrink_0().min_h(px(68.))
            .bg(rgb(p.panel)).border_1()
            .border_color(rgb(if p.pixel { p.frame.edge } else { p.border }))
            .rounded(px(if p.pixel { 3. } else { 6. }))
            .px(px(17.)).py(px(13.)).flex().items_center().gap(px(14.))
            .child(icon(glyph, 18., p.muted))
            .child(div().flex_1().min_w_0().flex().flex_col().gap(px(2.))
                .child(div().font_weight(FontWeight::BOLD).text_size(px(13.5))
                    .line_height(px(18.)).child(title))
                .when(!hint.is_empty(), |d| d.child(div().max_w(px(480.))
                    .text_color(rgb(p.secondary)).text_size(px(12.5))
                    .line_height(px(18.)).child(hint))))
            .child(control)
    }

    fn navigate_settings(&mut self, tab: SettingsTab, window: &mut gpui::Window, cx: &mut Context<Self>) {
        self.settings_tab = tab;
        self.language_menu_open = false;
        self.settings_search.update(cx, |input, cx| input.set_value("", window, cx));
        if !self.visual_fixture {
            match tab {
                SettingsTab::General => self.send(Command::ListArchived, false),
                SettingsTab::Game => self.send(Command::CheckJavaStatus, false),
                SettingsTab::Scenes => self.send(Command::ListBackgrounds, false),
                SettingsTab::Addons => self.send(Command::ListAddons, false),
                _ => {}
            }
        }
        cx.notify();
    }

    fn settings_group(p: Palette) -> gpui::Div {
        div()
            .w_full()
            .min_w_0()
            .bg(rgb(p.panel))
            .border_1()
            .border_color(rgb(p.border_subtle))
            .rounded(px(if p.pixel { 0. } else { 6. }))
            .p(px(14.))
            .flex()
            .flex_col()
            .gap(px(10.))
    }

    fn tab_display(&self, tab: SettingsTab) -> String {
        match tab {
            SettingsTab::General => self.t("General", "General"),
            SettingsTab::Appearance => self.t("Apariencia", "Appearance"),
            SettingsTab::Scenes => self.t("Fondos", "Backgrounds"),
            SettingsTab::Game => self.t("Minecraft y Java", "Minecraft & Java"),
            SettingsTab::Accounts => self.t("Cuentas", "Accounts"),
            SettingsTab::Console => self.t("Consola y monitoreo", "Console & monitoring"),
            SettingsTab::Addons => self.t("Addons", "Addons"),
            SettingsTab::Integrations => self.t("Integraciones", "Integrations"),
            SettingsTab::Updates => self.t("Actualizaciones", "Updates"),
        }
    }

    pub(super) fn settings(&self, cx: &Context<Self>, p: Palette) -> AnyElement {
        let enabled = self.ready && !self.busy;
        let adv = self.prefs.advanced_mode;
        let query = self.settings_search.read(cx).value().trim().to_lowercase();

        let mut nav = div()
            .w(px(204.))
            .flex_shrink_0()
            .flex()
            .flex_col()
            .gap(px(4.))
            .px(px(12.)).py(px(10.))
            .id("settings-nav").overflow_y_scroll()
            .border_r_1()
            .border_color(rgb(p.border_subtle))
            .child(
                div().bg(rgb(p.workspace)).border_1().border_color(rgb(p.border))
                    .h(px(33.)).flex_shrink_0()
                    .w_full()
                    .flex()
                    .items_center()
                    .px_2()
                    .gap_2()
                    .child(icon("search", 14., p.muted))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .child(Input::new(&self.settings_search).appearance(false)),
                    ),
            )
            .child(div().h(px(6.)));

        let items: [(SettingsTab, &'static str, bool); 9] = [
            (SettingsTab::General, "sliders", true),
            (SettingsTab::Appearance, "palette", true),
            (SettingsTab::Scenes, "sparkles", true),
            (SettingsTab::Addons, "plus", true),
            (SettingsTab::Game, "gamepad", true),
            (SettingsTab::Accounts, "users", true),
            (SettingsTab::Console, "terminal", true),
            (SettingsTab::Integrations, "plug", true),
            (SettingsTab::Updates, "refresh", adv),
        ];

        for (tab, glyph, visible) in items {
            if !visible {
                continue;
            }
            let current = self.settings_tab == tab;
            let row = if current {
                div().bg(rgb(p.settings_active_bg)).rounded(px(4.))
            } else {
                div().rounded(px(4.))
            }
            .id(SharedString::from(tab.label()))
            .w_full()
            .h(px(38.)).flex_shrink_0()
            .px(px(10.))
            .flex()
            .items_center()
            .gap_2()
            .cursor_pointer()
            .text_color(rgb(if current { p.text } else { p.secondary }))
            .hover(move |s| s.bg(rgb(p.nav_hover_bg)))
            .child(icon(glyph, 16., if current { p.text } else { p.secondary }))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .text_size(px(12.5))
                    .font_weight(if current {
                        FontWeight::BOLD
                    } else {
                        FontWeight::SEMIBOLD
                    })
                    .whitespace_nowrap()
                    .overflow_hidden()
                    .child(self.tab_display(tab)),
            )
            .on_click(cx.listener(move |s, _, window, cx| s.navigate_settings(tab, window, cx)));
            nav = nav.child(row);
        }

        let search_results: Option<AnyElement> = if !query.is_empty() {
            let matches: Vec<_> = SEARCH_CATALOG
                .iter()
                .filter(|(es, en, keys, _, only_adv)| {
                    (!*only_adv || adv)
                        && (es.to_lowercase().contains(&query)
                            || en.to_lowercase().contains(&query)
                            || keys.to_lowercase().contains(&query))
                })
                .collect();
            let mut box_el = Self::settings_group(p).child(
                div()
                    .text_size(px(12.5))
                    .font_weight(FontWeight::BOLD)
                    .child(format!("{} ({})", query, matches.len())),
            );
            if matches.is_empty() {
                box_el = box_el.child(p.muted(self.t("Sin resultados.", "No results")));
            } else {
                for (i, (es, en, _, tab, _)) in matches.into_iter().enumerate() {
                    let target = *tab;
                    box_el = box_el.child(
                        div()
                            .id(SharedString::from(format!("sjump-{i}")))
                            .px_3()
                            .py_2()
                            .rounded(px(4.))
                            .bg(rgb(p.input))
                            .flex()
                            .items_center()
                            .justify_between()
                            .cursor_pointer()
                            .hover(move |s| s.bg(rgb(p.elevated)))
                            .child(div().font_weight(FontWeight::SEMIBOLD).child(self.t(es, en)))
                            .child(p.muted(self.tab_display(target)))
                            .on_click(cx.listener(move |s, _, window, cx| s.navigate_settings(target, window, cx))),
                    );
                }
            }
            Some(box_el.into_any_element())
        } else {
            None
        };

        let active_tab = if !adv && self.settings_tab == SettingsTab::Updates {
            SettingsTab::General
        } else {
            self.settings_tab
        };

        let body: AnyElement = match active_tab {
            SettingsTab::General => self.settings_general(cx, p, enabled),
            SettingsTab::Appearance => self.appearance(cx, p, enabled),
            SettingsTab::Scenes => self.settings_scenes(cx, p, enabled),
            SettingsTab::Game => self.settings_game(cx, p, enabled),
            SettingsTab::Accounts => self.account_settings(cx, p, enabled),
            SettingsTab::Console => self.settings_console(cx, p, enabled),
            SettingsTab::Addons => self.settings_addons(cx, p),
            SettingsTab::Integrations => self.settings_integrations(cx, p),
            SettingsTab::Updates => self.settings_updates(cx, p, enabled),
        };

        let adv_switch = div()
            .id("toggle-advanced-mode")
            .w(px(38.))
            .h(px(21.))
            .rounded(px(if p.pixel { 3. } else { 12. }))
            .bg(rgb(if adv { p.accent } else { p.input }))
            .border_1()
            .border_color(rgb(p.border))
            .px(px(3.))
            .flex()
            .items_center()
            .when(adv, |d| d.justify_end())
            .when(!adv, |d| d.justify_start())
            .cursor_pointer()
            .child(
                div()
                    .size(px(13.))
                    .rounded(px(if p.pixel { 3. } else { 12. }))
                    .bg(rgb(if adv { p.accent_fg } else { p.muted })),
            )
            .on_click(cx.listener(move |s, _, _, cx| {
                let mut v = s.prefs.clone();
                v.advanced_mode = !v.advanced_mode;
                if !v.advanced_mode && s.settings_tab == SettingsTab::Updates {
                    s.settings_tab = SettingsTab::General;
                }
                s.save(v);
                cx.notify();
            }));

        div()
            .size_full()
            .min_w_0()
            .flex()
            .flex_col()
            .bg(rgb(p.workspace))
            .border_1()
            .border_color(rgb(p.border))
            .rounded(px(6.)).px(px(16.)).pt(px(16.))
            .overflow_hidden()
            .child(
                div()
                    .h(px(62.))
                    .flex_shrink_0()
                    .flex()
                    .items_center()
                    .px(px(20.))
                    .border_b_1()
                    .border_color(rgb(p.border_subtle))
                    .child(
                        div()
                            .font_weight(FontWeight::BOLD)
                            .text_size(px(17.5))
                            .child(self.t("Configuración", "Settings")),
                    )
                    .child(div().flex_1())
                    .child(p.muted(env!("CARGO_PKG_VERSION")))
                    .child(
                        div()
                            .ml_4()
                            .mr_2()
                            .text_size(px(12.5))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(self.t("Modo avanzado", "Advanced mode")),
                    )
                    .child(adv_switch),
            )
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .min_w_0()
                    .flex()
                    .child(nav)
                    .child(
                        div()
                            .id(SharedString::from(format!("settings-scroll-{}", active_tab.label())))
                            .flex_1()
                            .min_w_0()
                            .min_h_0()
                            .overflow_y_scroll()
                            .px(px(18.))
                            .py(px(11.))
                            .flex()
                            .flex_col()
                            .gap(px(12.))
                            .when_some(search_results, |d, sr| d.child(sr))
                            .child(body),
                    ),
            )
            .into_any_element()
    }

    fn settings_general(&self, cx: &Context<Self>, p: Palette, enabled: bool) -> AnyElement {
        let cur_lang = i18n::lang_option(&self.prefs.language);
        let flag_path = |file: &str| {
            visual::asset(&format!("flags/{file}"), &format!("../static/flags/{file}"))
        };

        // Styled Select menu with real SVG flags for all 10 built-in languages + enabled addon languages.
        let addon_languages = crate::addons::enabled_languages(&self.addons_list);
        let addon = addon_languages.iter().find(|(locale, _, _)| *locale == self.prefs.language);
        let open = self.language_menu_open;
        let mut lang_menu = div().relative().w(px(214.)).h(px(35.)).flex_shrink_0();
        lang_menu = lang_menu.child(
            p.surface(p.elevated, true)
                .id("lang-select-trigger")
                .h(px(35.))
                .w(px(214.))
                .px_3()
                .flex()
                .items_center()
                .justify_between()
                .gap_2()
                .cursor_pointer()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(
                            if addon.is_some() {
                                icon("globe", 17., p.muted).into_any_element()
                            } else {
                                gpui::img(flag_path(cur_lang.flag)).w(px(22.)).h(px(16.))
                                    .object_fit(ObjectFit::Contain).into_any_element()
                            },
                        )
                        .child(
                            div()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_size(px(13.))
                                .overflow_hidden().whitespace_nowrap().child(addon.map(|(_, name, _)| name.clone()).unwrap_or_else(|| cur_lang.name.to_owned())),
                        ),
                )
                .child(icon("chevron", 13., p.muted))
                .on_click(cx.listener(move |s, _, _, cx| {
                    s.language_menu_open = enabled && !open;
                    cx.notify();
                })),
        );

        if self.language_menu_open {
            let mut dropdown = p
                .surface_outlined(p.workspace, p.border, false, if p.pixel { 0. } else { 6. })
                .id("lang-select-list")
                .w(px(214.))
                .max_h(px(366.)).occlude()
                .on_mouse_down_out(cx.listener(|s, _, _, cx| {
                    s.language_menu_open = false;
                    cx.notify();
                }))
                .overflow_y_scroll()
                .p_1()
                .flex()
                .flex_col()
                .gap(px(2.));
            let mut languages = i18n::BUILTIN_LANGS.to_vec();
            languages.sort_by_key(|lang| lang.locale != "en-US");
            for (idx, opt) in languages.iter().enumerate() {
                let selected = i18n::normalize_locale(&self.prefs.language)
                    .eq_ignore_ascii_case(opt.locale);
                let loc = opt.locale;
                dropdown = dropdown.child(
                    div()
                        .id(SharedString::from(format!("lang-opt-{idx}")))
                        .px_3()
                        .h(px(34.)).flex_shrink_0()
                        .rounded(px(4.))
                        .bg(rgb(if selected { p.elevated } else { p.workspace }))
                        .flex()
                        .items_center()
                        .gap_2()
                        .cursor_pointer()
                        .hover(move |s| s.bg(rgb(p.elevated)))
                        .child(
                            gpui::img(flag_path(opt.flag))
                                .w(px(22.))
                                .h(px(16.))
                                .object_fit(ObjectFit::Contain),
                        )
                        .child(
                            div()
                                .flex_1()
                                .font_weight(if selected {
                                    FontWeight::BOLD
                                } else {
                                    FontWeight::SEMIBOLD
                                })
                                .text_size(px(12.5))
                                .child(opt.name),
                        )
                        .when(selected, |d| d.child(icon("check", 14., p.accent)))
                        .on_click(cx.listener(move |s, _, _, cx| {
                            let mut v = s.prefs.clone();
                            v.language = loc.into();
                            s.language_menu_open = false;
                            s.save(v);
                            cx.notify();
                        })),
                );
            }
            for (idx, (loc, name, _)) in addon_languages.into_iter()
                .enumerate()
            {
                let selected = self.prefs.language == loc;
                dropdown = dropdown.child(
                    div()
                        .id(SharedString::from(format!("lang-addon-{idx}")))
                        .px_3()
                        .h(px(34.)).flex_shrink_0()
                        .rounded(px(4.))
                        .flex()
                        .items_center()
                        .gap_2()
                        .cursor_pointer()
                        .hover(move |s| s.bg(rgb(p.elevated)))
                        .child(icon("globe-2", 16., p.accent))
                        .child(div().flex_1().child(name))
                        .when(selected, |d| d.child(icon("check", 14., p.accent)))
                        .on_click(cx.listener(move |s, _, _, cx| {
                            let mut v = s.prefs.clone();
                            v.language = loc.clone();
                            s.language_menu_open = false;
                            s.save(v);
                            cx.notify();
                        })),
                );
            }
            lang_menu = lang_menu.child(div().absolute().right_0().top(px(40.)).w(px(214.))
                .child(gpui::deferred(dropdown)));
        }

        let mut archived_card = Self::settings_group(p)
            .child(
                div()
                    .font_weight(FontWeight::BOLD)
                    .child(self.t("Instancias archivadas", "Archived instances")),
            )
            .when(self.prefs.advanced_mode, |d| {
                d.child(p.muted(
                    "Las instancias archivadas se conservan íntegras en archived/ y pueden restaurarse.",
                ))
            })
            .child(self.button(
                cx,
                "refresh-archived",
                self.t("Buscar archivadas", "Check archived"),
                false,
                enabled,
                |s, _| s.send(Command::ListArchived, false),
            ));
        for arch in &self.archived {
            let folder = arch.folder.clone();
            archived_card = archived_card.child(
                p.surface(p.input, false)
                    .p_2()
                    .flex()
                    .items_center()
                    .gap_3()
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .child(div().font_weight(FontWeight::BOLD).child(arch.name.clone()))
                            .child(p.muted(format!("{} · {}", arch.mc_version, arch.loader.label()))),
                    )
                    .child(self.button(
                        cx,
                        format!("restore-{}", arch.folder),
                        "Restaurar",
                        true,
                        enabled,
                        move |s, _| {
                            s.send(Command::RestoreArchived(folder.clone()), true);
                        },
                    )),
            );
        }

        let path = if self.path.is_empty() {
            String::new()
        } else {
            std::path::Path::new(&self.path).join("instances").display().to_string()
        };
        let path_copy = path.clone();
        let toggle = |id: &'static str, on: bool, action: fn(&mut crate::model::Preferences)| {
            div().id(id).w(px(38.)).h(px(21.)).flex_shrink_0()
                .rounded(px(if p.pixel { 3. } else { 12. }))
                .bg(rgb(if on { p.accent } else { p.input }))
                .border_1().border_color(rgb(p.border)).px(px(3.))
                .flex().items_center().when(on, |d| d.justify_end())
                .when(enabled, |d| d.cursor_pointer())
                .child(div().size(px(13.)).rounded(px(if p.pixel { 3. } else { 7. }))
                    .bg(rgb(if on { p.accent_fg } else { p.muted })))
                .on_click(cx.listener(move |s, _, _, cx| {
                    if enabled {
                        let mut prefs = s.prefs.clone();
                        action(&mut prefs);
                        s.save(prefs);
                        cx.notify();
                    }
                }))
        };
        div().flex().flex_col().gap(px(10.)).w_full().min_w_0().flex_shrink_0()
            .child(self.settings_header(p, self.t("General", "General"),
                &self.t("Preferencias del launcher", "Launcher preferences")).mb(px(3.)))
            .child(Self::preference_row(p, "globe", self.t("Idioma del launcher", "Launcher language"),
                String::new(), lang_menu))
            .child(Self::preference_row(p, "folder", self.t("Carpeta de instancias", "Instances folder"),
                String::new(), div().flex().items_center().gap(px(6.)).min_w_0()
                    .child(div().bg(rgb(p.input)).border_1().border_color(rgb(p.border))
                        .px(px(7.)).h(px(31.)).flex().items_center().max_w(px(326.))
                        .font_family("Consolas").text_size(px(12.)).whitespace_nowrap()
                        .overflow_hidden().child(path))
                    .child(self.control(cx, "copy-instances-path", icon("copy", 14., p.text).into_any_element(),
                        false, !path_copy.is_empty(), move |s, cx| {
                            cx.write_to_clipboard(gpui::ClipboardItem::new_string(path_copy.clone()));
                            s.push_notice(NoticeKind::Info, "Ruta copiada", path_copy.clone());
                        }))))
            .child(Self::preference_row(p, "layers", self.t("Instancias simultáneas", "Concurrent instances"),
                self.t("Pedir confirmación al abrir otra instancia con la misma cuenta.",
                       "Ask before opening another instance with the same account."),
                toggle("toggle-multi-inst", self.prefs.multi_instance_warning,
                    |v| v.multi_instance_warning = !v.multi_instance_warning)))
            .when(self.prefs.advanced_mode, |d| d
                .child(Self::preference_row(p, "switch", self.t("Canal de actualizaciones", "Update channel"),
                    self.t("Las versiones beta incluyen novedades antes de la publicación estable y pueden tener errores. Puedes desactivarlas en cualquier momento.",
                           "Beta versions include features before the stable release and may contain bugs. You can turn them off at any time."),
                    div().flex().gap(px(6.)).flex_shrink_0()
                        .child(self.button(cx, "chan-stable", self.t("Estable", "Stable"),
                            !self.prefs.beta_updates, enabled, |s, _| {
                                let mut v = s.prefs.clone();
                                v.beta_updates = false;
                                s.save(v);
                            }))
                        .child(self.button(cx, "chan-beta", "Beta", self.prefs.beta_updates, enabled, |s, _| {
                            let mut v = s.prefs.clone();
                            v.beta_updates = true;
                            s.save(v);
                        }))))
                .child(Self::preference_row(p, "download", self.t("Descarga automática", "Auto-download"),
                    self.t("Descargar las actualizaciones disponibles en segundo plano.",
                           "Download available updates in the background."),
                    toggle("toggle-auto-updates", self.prefs.auto_updates,
                        |v| v.auto_updates = !v.auto_updates))))
            .when(!self.archived.is_empty(), |d| d.child(archived_card))
            .into_any_element()
    }

    fn home_org_preview(&self, p: Palette) -> AnyElement {
        let backdrop: gpui::ImageSource = if !self.prefs.background_id.starts_with("animated:")
            && self.prefs.background_id != "static:dusk"
            && let Some(bg) = self
                .custom_backgrounds
                .iter()
                .find(|b| format!("custom:{}", b.id) == self.prefs.background_id)
        {
            bg.path.clone().into()
        } else if self.prefs.dusk {
            visual::asset("lobby-dusk.png", "../static/scenes/lobby-dusk.png").into()
        } else {
            visual::asset("eldervale.png", "../static/scenes/eldervale.png").into()
        };

        let show_feed =
            self.prefs.home_servers || self.prefs.home_activity || self.prefs.home_system;

        let mut mini_feed = div()
            .w(px(148.))
            .flex_shrink_0()
            .h_full()
            .flex()
            .flex_col()
            .gap(px(5.));
        if self.prefs.home_servers {
            mini_feed = mini_feed.child(
                p.surface(p.workspace, false)
                    .flex_1()
                    .p(px(6.))
                    .flex()
                    .flex_col()
                    .gap(px(3.))
                    .child(
                        div()
                            .text_size(px(7.5))
                            .font_weight(FontWeight::BOLD)
                            .text_color(rgb(p.secondary))
                            .child(self.t("Mis servidores", "My servers").to_uppercase()),
                    )
                    .child(div().h(px(8.)).w(gpui::relative(0.8)).bg(rgb(p.elevated)).rounded(px(2.)))
                    .child(div().h(px(8.)).w(gpui::relative(0.6)).bg(rgb(p.elevated)).rounded(px(2.))),
            );
        }
        if self.prefs.home_activity {
            mini_feed = mini_feed.child(
                p.surface(p.workspace, false)
                    .h(px(52.))
                    .p(px(6.))
                    .flex()
                    .flex_col()
                    .gap(px(3.))
                    .child(
                        div()
                            .text_size(px(7.5))
                            .font_weight(FontWeight::BOLD)
                            .text_color(rgb(p.secondary))
                            .child(self.t("Actividad reciente", "Recent activity").to_uppercase()),
                    )
                    .child(div().h(px(10.)).w_full().bg(rgb(p.elevated)).rounded(px(2.))),
            );
        }
        if self.prefs.home_system {
            mini_feed = mini_feed.child(
                p.surface(p.workspace, false)
                    .h(px(64.))
                    .p(px(6.))
                    .flex()
                    .flex_col()
                    .gap(px(3.))
                    .child(
                        div()
                            .text_size(px(7.5))
                            .font_weight(FontWeight::BOLD)
                            .text_color(rgb(p.secondary))
                            .child(self.t("Información del equipo", "System status").to_uppercase()),
                    )
                    .child(div().h(px(5.)).w(gpui::relative(0.9)).bg(rgb(p.elevated)).rounded(px(2.)))
                    .child(div().h(px(5.)).w(gpui::relative(0.75)).bg(rgb(p.elevated)).rounded(px(2.)))
                    .child(div().h(px(5.)).w(gpui::relative(0.65)).bg(rgb(p.elevated)).rounded(px(2.))),
            );
        }

        let mini_stage = div()
            .relative()
            .flex_1()
            .h_full()
            .overflow_hidden()
            .rounded(px(if p.pixel { 0. } else { 5. }))
            .border_1()
            .border_color(rgb(p.border))
            .child(
                gpui::img(backdrop)
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full()
                    .object_fit(ObjectFit::Cover),
            )
            .child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full()
                    .bg(rgba(0x0a102022)),
            )
            .child(
                div()
                    .absolute()
                    .left_0()
                    .right_0()
                    .top(px(24.))
                    .bottom(px(if self.prefs.home_quick { 42. } else { 18. }))
                    .flex()
                    .items_end()
                    .justify_center()
                    .child(
                        gpui::img(self.character.home_image.clone())
                            .h(px(160.))
                            .w(px(125.))
                            .object_fit(ObjectFit::Contain),
                    ),
            )
            .child(
                div()
                    .relative()
                    .size_full()
                    .flex()
                    .flex_col()
                    .items_center()
                    .pt(px(8.))
                    .pb(px(8.))
                    .child(
                        div()
                            .px(px(6.))
                            .py(px(1.))
                            .bg(rgba(0x00000048))
                            .font_family("Monocraft")
                            .text_size(px(11.))
                            .text_color(rgb(0xffffff))
                            .child(self.account_name().to_owned()),
                    )
                    .child(div().flex_1())
                    .child(
                        div()
                            .w(px(155.))
                            .h(px(28.))
                            .rounded(px(if p.pixel { 0. } else { 4. }))
                            .bg(rgb(0xeef1f6))
                            .border_1()
                            .border_color(rgb(0x080b12))
                            .flex()
                            .items_center()
                            .justify_center()
                            .gap(px(5.))
                            .text_color(rgb(0x080c15))
                            .text_size(px(10.))
                            .font_weight(FontWeight::BOLD)
                            .child(icon("play", 10., 0x080c15))
                            .child(self.t("Jugar", "Play")),
                    )
                    .when(self.prefs.home_quick, |d| {
                        d.child(
                            div()
                                .mt(px(5.))
                                .h(px(18.))
                                .px(px(8.))
                                .rounded(px(if p.pixel { 0. } else { 3. }))
                                .bg(rgb(p.quick_bg))
                                .border_1()
                                .border_color(rgb(p.quick_border))
                                .flex()
                                .items_center()
                                .gap(px(6.))
                                .child(
                                    div()
                                        .font_family(if p.pixel { "Monocraft" } else { "Inter" })
                                        .text_size(px(6.5))
                                        .text_color(rgb(p.accent))
                                        .child(self.t("Acceso rápido", "Quick play").to_uppercase()),
                                )
                                .child(div().text_size(px(6.5)).text_color(rgb(0xc6cbd6)).child("mc.hypixel.net")),
                        )
                    }),
            );

        div()
            .w_full()
            .h(px(250.))
            .p(px(10.))
            .rounded(px(if p.pixel { 0. } else { 7. }))
            .bg(rgb(p.bg))
            .border_1()
            .border_color(rgb(p.border))
            .flex()
            .gap(px(8.))
            .child(
                div()
                    .w(px(34.))
                    .h_full()
                    .flex_shrink_0()
                    .rounded(px(if p.pixel { 0. } else { 4. }))
                    .bg(rgb(p.side))
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(6.))
                    .pt(px(8.))
                    .child(icon("gamepad", 11., p.accent))
                    .child(icon("boxes", 11., p.muted))
                    .child(icon("globe", 11., p.muted))
                    .child(icon("shirt", 11., p.muted))
                    .child(icon("settings", 11., p.muted)),
            )
            .child(mini_stage)
            .when(show_feed, |d| d.child(mini_feed))
            .into_any_element()
    }

    fn settings_scenes(&self, cx: &Context<Self>, p: Palette, enabled: bool) -> AnyElement {
        let header = self.settings_header(
            p,
            self.t("Fondos", "Backgrounds"),
            "Organizados en fondos estáticos (con soporte para subir tus imágenes) y escenas animadas.",
        );

        let tabs = div().flex().child(
            p.surface(p.panel, false)
                .p(px(3.))
                .flex()
                .items_center()
                .gap_1()
                .child(self.button(
                    cx,
                    "bg-tab-static",
                    self.t("Estáticos", "Static"),
                    self.bg_tab == 0,
                    true,
                    |s, _| s.bg_tab = 0,
                ))
                .child(self.button(
                    cx,
                    "bg-tab-animated",
                    self.t("Animados", "Animated"),
                    self.bg_tab == 1,
                    true,
                    |s, _| s.bg_tab = 1,
                )),
        );

        let content: AnyElement = if self.bg_tab == 0 {
            let mut grid = div().flex().flex_wrap().gap_3().w_full();

            let dusk_active = self.prefs.dusk && self.prefs.background_id == "static:dusk";
            grid = grid.child(
                p.surface_outlined(
                    p.panel,
                    if dusk_active { p.accent } else { p.border },
                    false,
                    if p.pixel { 0. } else { 6. },
                )
                .id("bg-tile-dusk")
                .w(px(210.))
                .overflow_hidden()
                .p_2()
                .flex()
                .flex_col()
                .gap_2()
                .cursor_pointer()
                .child(
                    div()
                        .w_full()
                        .h(px(118.))
                        .overflow_hidden()
                        .rounded(px(if p.pixel { 0. } else { 4. }))
                        .child(
                            gpui::img(visual::asset(
                                "lobby-dusk.png",
                                "../static/scenes/lobby-dusk.png",
                            ))
                            .size_full()
                            .object_fit(ObjectFit::Cover),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap_1()
                        .child(
                            div()
                                .text_size(px(12.5))
                                .font_weight(FontWeight::BOLD)
                                .overflow_hidden()
                                .whitespace_nowrap()
                                .child("Atardecer pixel"),
                        )
                        .when(dusk_active, |d| d.child(icon("check", 14., p.accent))),
                )
                .on_click(cx.listener(move |s, _, _, cx| {
                    if enabled {
                        let mut v = s.prefs.clone();
                        v.dusk = true;
                        v.background_id = "static:dusk".into();
                        s.save(v);
                    }
                    cx.notify();
                })),
            );

            for (idx, bg) in self.custom_backgrounds.iter().enumerate() {
                let target_id = format!("custom:{}", bg.id);
                let active = self.prefs.background_id == target_id;
                let rm_id = bg.id.clone();
                let name = bg.name.clone();
                grid = grid.child(
                    p.surface_outlined(
                        p.panel,
                        if active { p.accent } else { p.border },
                        false,
                        if p.pixel { 0. } else { 6. },
                    )
                    .id(SharedString::from(format!("bg-tile-custom-{idx}")))
                    .w(px(210.))
                    .overflow_hidden()
                    .p_2()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .cursor_pointer()
                    .child(
                        div()
                            .w_full()
                            .h(px(118.))
                            .overflow_hidden()
                            .rounded(px(if p.pixel { 0. } else { 4. }))
                            .child(
                                gpui::img(bg.path.clone())
                                    .size_full()
                                    .object_fit(ObjectFit::Cover),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap_1()
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .text_size(px(12.))
                                    .font_weight(FontWeight::BOLD)
                                    .overflow_hidden()
                                    .whitespace_nowrap()
                                    .child(name),
                            )
                            .when(active, |d| d.child(icon("check", 13., p.accent)))
                            .child(self.control(
                                cx,
                                SharedString::from(format!("bg-del-{idx}")),
                                icon("trash", 12., p.muted).into_any_element(),
                                false,
                                true,
                                move |s, _| {
                                    if s.prefs.background_id == format!("custom:{rm_id}") {
                                        let mut v = s.prefs.clone();
                                        v.background_id = "static:dusk".into();
                                        v.dusk = true;
                                        s.save(v);
                                    }
                                    s.send(Command::RemoveBackground(rm_id.clone()), false);
                                },
                            )),
                    )
                    .on_click(cx.listener(move |s, _, _, cx| {
                        if enabled {
                            let mut v = s.prefs.clone();
                            v.dusk = true;
                            v.background_id = target_id.clone();
                            s.save(v);
                        }
                        cx.notify();
                    })),
                );
            }

            div()
                .flex()
                .flex_col()
                .gap_3()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(p.muted("Imágenes fijas locales para el lobby de Inicio."))
                        .child(self.control(
                            cx,
                            "bg-upload-btn",
                            div()
                                .flex()
                                .items_center()
                                .gap_2()
                                .whitespace_nowrap()
                                .child(icon("image-plus", 14., p.accent_fg))
                                .child(self.t("Subir imagen", "Upload image"))
                                .into_any_element(),
                            true,
                            enabled,
                            |s, cx| s.pick_background_image(cx),
                        )),
                )
                .child(grid)
                .into_any_element()
        } else {
            let active = !self.prefs.dusk || self.prefs.background_id == "animated:eldervale";
            div()
                .flex()
                .flex_col()
                .gap_3()
                .child(p.muted("Escenas procedurales animadas renderizadas en segundo plano."))
                .child(
                    p.surface_outlined(
                        p.panel,
                        if active { p.accent } else { p.border },
                        false,
                        if p.pixel { 0. } else { 6. },
                    )
                    .id("bg-tile-eldervale")
                    .w(px(210.))
                    .overflow_hidden()
                    .p_2()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .cursor_pointer()
                    .child(
                        div()
                            .w_full()
                            .h(px(118.))
                            .overflow_hidden()
                            .rounded(px(if p.pixel { 0. } else { 4. }))
                            .child(
                                gpui::img(visual::asset(
                                    "eldervale.png",
                                    "../static/scenes/eldervale.png",
                                ))
                                .size_full()
                                .object_fit(ObjectFit::Cover),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap_1()
                            .child(
                                div()
                                    .text_size(px(12.5))
                                    .font_weight(FontWeight::BOLD)
                                    .child("Eldervale"),
                            )
                            .when(active, |d| d.child(icon("check", 14., p.accent))),
                    )
                    .child(p.muted("Ciclo día/noche (80 s)"))
                    .on_click(cx.listener(move |s, _, _, cx| {
                        if enabled {
                            let mut v = s.prefs.clone();
                            v.dusk = false;
                            v.background_id = "animated:eldervale".into();
                            s.save(v);
                        }
                        cx.notify();
                    })),
                )
                .into_any_element()
        };

        div()
            .flex()
            .flex_col()
            .gap_3()
            .w_full()
            .min_w_0()
            .child(header)
            .child(tabs)
            .child(content)
            .into_any_element()
    }

    fn settings_game(&self, cx: &Context<Self>, p: Palette, enabled: bool) -> AnyElement {
        let host_limit = match crate::model::detected_memory_mb() {
            Some(mb) => format!(
                "{}: {mb} MiB ({:.1} GiB)",
                self.t("Sistema", "System"),
                mb as f32 / 1024.
            ),
            None => format!(
                "{}: {} MiB",
                self.t("RAM no detectada · límite temporal", "RAM unavailable · temporary limit"),
                crate::model::host_memory_mb()
            ),
        };

        let mut java_row = div().flex().flex_wrap().gap_2();
        for major in [8u8, 17, 21, 25] {
            let ok = self
                .java_status
                .iter()
                .find(|(m, _)| *m == major)
                .is_some_and(|(_, found)| *found);
            java_row = java_row.child(
                p.surface(p.input, false)
                    .px_3()
                    .py_2()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .size(px(8.))
                            .rounded_full()
                            .bg(rgb(if ok { 0x22c55e } else { p.muted })),
                    )
                    .child(div().font_weight(FontWeight::SEMIBOLD).child(format!("Java {major}")))
                    .child(p.muted(if ok {
                        self.t("Disponible", "Available")
                    } else {
                        "Auto".into()
                    })),
            );
        }

        div()
            .flex()
            .flex_col()
            .gap_3()
            .w_full()
            .min_w_0()
            .child(self.settings_header(
                p,
                self.t("Minecraft y Java", "Minecraft & Java"),
                "Configura la memoria RAM con deslizadores, runtimes de Java, argumentos JVM y variables de entorno.",
            ))
            .child(
                Self::settings_group(p)
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(div().font_weight(FontWeight::BOLD).child(format!(
                                "{} · {} MiB",
                                self.t("Memoria mínima (Xms)", "Minimum memory (Xms)"),
                                self.prefs.min_memory_mb
                            )))
                            .child(p.muted(host_limit)),
                    )
                    .child(div().w_full().py_1().child(Slider::new(&self.min_ram_slider)))
                    .child(
                        div()
                            .pt_2()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(div().font_weight(FontWeight::BOLD).child(format!(
                                "{} · {} MiB ({:.1} GiB)",
                                self.t("Memoria máxima (Xmx)", "Maximum memory (Xmx)"),
                                self.prefs.memory_mb,
                                self.prefs.memory_mb as f32 / 1024.
                            )))
                            .child(
                                self.button(
                                    cx,
                                    "save-ram-btn",
                                    self.t("Guardar RAM", "Save"),
                                    true,
                                    enabled,
                                    |s, _| {
                                        let v = s.prefs.clone();
                                        s.save(v);
                                    },
                                ),
                            ),
                    )
                    .child(div().w_full().py_1().child(Slider::new(&self.max_ram_slider))),
            )
            .child(
                Self::settings_group(p)
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .font_weight(FontWeight::BOLD)
                                    .child(self.t("Runtimes de Java", "Java runtimes")),
                            )
                            .child(self.button(
                                cx,
                                "check-java-btn",
                                self.t("Comprobar", "Check"),
                                false,
                                !self.visual_fixture,
                                |s, _| s.send(Command::CheckJavaStatus, false),
                            )),
                    )
                    .child(java_row),
            )
            .when(self.prefs.advanced_mode, |d| {
                d.child(
                    Self::settings_group(p)
                        .child(div().font_weight(FontWeight::BOLD).child("Rutas personalizadas de Java"))
                        .child(p.muted("Déjalas vacías para usar la descarga automática administrada por TFL Core."))
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap_2()
                                .child(p.surface(p.input, false).h(px(32.)).px_2().flex().items_center().child(Input::new(&self.jre8_input).appearance(false)))
                                .child(p.surface(p.input, false).h(px(32.)).px_2().flex().items_center().child(Input::new(&self.jre17_input).appearance(false)))
                                .child(p.surface(p.input, false).h(px(32.)).px_2().flex().items_center().child(Input::new(&self.jre21_input).appearance(false)))
                                .child(p.surface(p.input, false).h(px(32.)).px_2().flex().items_center().child(Input::new(&self.jre25_input).appearance(false))),
                        )
                        .child(self.button(
                            cx,
                            "save-java-paths",
                            "Guardar rutas de Java",
                            true,
                            enabled,
                            |s, cx| {
                                let mut v = s.prefs.clone();
                                v.jre8_path = s.jre8_input.read(cx).value().trim().to_owned();
                                v.jre17_path = s.jre17_input.read(cx).value().trim().to_owned();
                                v.jre21_path = s.jre21_input.read(cx).value().trim().to_owned();
                                v.jre25_path = s.jre25_input.read(cx).value().trim().to_owned();
                                s.save(v);
                            },
                        )),
                )
                .child(
                    Self::settings_group(p)
                        .child(div().font_weight(FontWeight::BOLD).child("Argumentos JVM y variables de entorno"))
                        .child(p.muted("Separa las opciones con espacios. Usa comillas dobles para valores con espacios. Se guardan en texto plano."))
                        .child(
                            p.surface(p.input, false)
                                .h(px(34.))
                                .px_2()
                                .flex()
                                .items_center()
                                .child(Input::new(&self.jvm_args_input).appearance(false)),
                        )
                        .child(
                            p.surface(p.input, false)
                                .h(px(34.))
                                .px_2()
                                .flex()
                                .items_center()
                                .child(Input::new(&self.env_vars_input).appearance(false)),
                        )
                        .child(self.button(
                            cx,
                            "save-jvm-btn",
                            "Guardar JVM y entorno",
                            true,
                            enabled,
                            |s, cx| {
                                let mut v = s.prefs.clone();
                                v.jvm_args = s.jvm_args_input.read(cx).value().trim().to_owned();
                                v.env_vars = s.env_vars_input.read(cx).value().trim().to_owned();
                                if let Err(e) = v.java_arguments().and_then(|_| v.java_environment()) {
                                    s.history_only = true;
                                    s.activity_drawer_open = true;
                                    s.push_notice(NoticeKind::Error, "Java", e);
                                    return;
                                }
                                s.save(v);
                            },
                        )),
                )
            })
            .into_any_element()
    }

    fn settings_console(&self, cx: &Context<Self>, p: Palette, enabled: bool) -> AnyElement {
        let mut sizes = div().flex().gap_2();
        for sz in [10u8, 12, 14] {
            sizes = sizes.child(self.button(
                cx,
                format!("con-sz-{sz}"),
                format!("{sz} px"),
                self.prefs.console_font_size == sz,
                enabled,
                move |s, _| {
                    let mut v = s.prefs.clone();
                    v.console_font_size = sz;
                    s.save(v);
                },
            ));
        }

        div()
            .flex()
            .flex_col()
            .gap_3()
            .w_full()
            .min_w_0()
            .child(self.settings_header(
                p,
                self.t("Consola y monitoreo", "Console & monitoring"),
                "Configura la lectura de Registro dentro de cada instancia.",
            ))
            .when(self.selected_instance().is_some(), |d| d.child(self.button(
                cx, "open-instance-log", self.t("Ver registro de la instancia", "View instance log"),
                false, true, |s, _| {
                    s.open_manage();
                    s.open_detail_tab(super::DetailTab::Logs);
                },
            )))
            .child(
                Self::settings_group(p)
                    .child(div().font_weight(FontWeight::BOLD).child("Tamaño de fuente"))
                    .child(sizes)
                    .child(self.settings_toggle(
                        cx,
                        p,
                        "con-wrap",
                        "Ajustar líneas largas".into(),
                        "Evita desplazamiento horizontal en registros extensos.",
                        self.prefs.console_wrap,
                        enabled,
                        |s| {
                            let mut v = s.prefs.clone();
                            v.console_wrap = !v.console_wrap;
                            s.save(v);
                        },
                    ))
                    .child(self.settings_toggle(
                        cx,
                        p,
                        "con-follow",
                        "Seguir salida automáticamente".into(),
                        "Desplaza la consola al final con cada nueva línea.",
                        self.prefs.console_follow,
                        enabled,
                        |s| {
                            let mut v = s.prefs.clone();
                            v.console_follow = !v.console_follow;
                            s.save(v);
                        },
                    )),
            )
            .into_any_element()
    }

    fn settings_addons(&self, cx: &Context<Self>, p: Palette) -> AnyElement {
        let mut root = div()
            .flex()
            .flex_col()
            .gap_3()
            .w_full()
            .min_w_0()
            .child(self.settings_header(
                p,
                self.t("Addons", "Addons"),
                "Instala temas, escenas e idiomas declarativos desde archivos .tfl locales.",
            ))
            .child(
                Self::settings_group(p)
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(icon("shield", 18., p.accent))
                            .child(
                                div()
                                    .font_weight(FontWeight::BOLD)
                                    .child(self.t("Personalización local", "Local customization")),
                            ),
                    )
                    .when(self.prefs.advanced_mode, |d| {
                        d.child(p.muted(
                            "Los addons son paquetes declarativos (temas, escenas, idiomas): no ejecutan código ni acceden a red o cuentas.",
                        ))
                    })
                    .child(
                        div()
                            .flex()
                            .gap_2()
                            .child(self.control(
                                cx,
                                "addon-add-btn",
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .whitespace_nowrap()
                                    .child(icon("upload", 14., p.accent_fg))
                                    .child(self.t("Añadir addon", "Add addon"))
                                    .into_any_element(),
                                true,
                                !self.visual_fixture,
                                |s, cx| s.pick_addon_tfl(cx),
                            ))
                            .child(self.button(
                                cx,
                                "addon-refresh-btn",
                                self.t("Actualizar lista", "Refresh list"),
                                false,
                                !self.visual_fixture,
                                |s, _| s.send(Command::ListAddons, false),
                            )),
                    ),
            );

        if let Some(insp) = &self.addon_inspection {
            let p_inst = insp.path.clone();
            let d_inst = insp.digest.clone();
            let contribs = format!(
                "Temas: {} · Escenas: {} · Idiomas: {}",
                insp.manifest.themes.len(),
                insp.manifest.scenes.len(),
                insp.manifest.languages.len()
            );
            root = root.child(
                Self::settings_group(p)
                    .child(
                        div()
                            .font_weight(FontWeight::BOLD)
                            .child(format!("{} v{}", insp.manifest.name, insp.manifest.version)),
                    )
                    .child(p.muted(insp.manifest.description.clone()))
                    .child(p.muted(format!("Autor declarado: {} · {contribs}", insp.manifest.author)))
                    .when(self.prefs.advanced_mode, |d| {
                        d.child(p.muted(format!("SHA-256: {}", insp.digest)))
                    })
                    .child(
                        div()
                            .id("addon-consent-row")
                            .flex()
                            .items_center()
                            .gap_2()
                            .cursor_pointer()
                            .child(
                                div()
                                    .size(px(18.))
                                    .rounded(px(3.))
                                    .border_1()
                                    .border_color(rgb(if self.addon_consent {
                                        p.accent
                                    } else {
                                        p.border
                                    }))
                                    .bg(rgb(if self.addon_consent {
                                        p.accent
                                    } else {
                                        p.input
                                    }))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .when(self.addon_consent, |d| {
                                        d.child(icon("check", 12., p.accent_fg))
                                    }),
                            )
                            .child("Entiendo que el autor es declarado y quiero instalar este paquete.")
                            .on_click(cx.listener(|s, _, _, cx| {
                                s.addon_consent = !s.addon_consent;
                                cx.notify();
                            })),
                    )
                    .child(
                        div()
                            .flex()
                            .gap_2()
                            .child(self.button(
                                cx,
                                "addon-install-confirm",
                                self.t("Instalar", "Install"),
                                true,
                                self.addon_consent,
                                move |s, _| {
                                    s.addon_inspection = None;
                                    s.addon_consent = false;
                                    s.send(
                                        Command::InstallAddon {
                                            path: p_inst.clone(),
                                            digest: d_inst.clone(),
                                        },
                                        false,
                                    );
                                },
                            ))
                            .child(self.button(
                                cx,
                                "addon-install-cancel",
                                self.t("Cancelar", "Cancel"),
                                false,
                                true,
                                |s, _| {
                                    s.addon_inspection = None;
                                    s.addon_consent = false;
                                },
                            )),
                    ),
            );
        }

        let mut list_box = Self::settings_group(p).child(
            div()
                .font_weight(FontWeight::BOLD)
                .child(format!("Addons instalados ({})", self.addons_list.len())),
        );
        if self.addons_list.is_empty() {
            list_box = list_box.child(p.muted(
                "Aún no tienes addons .tfl instalados. Añade uno arriba para agregar temas, escenas o idiomas.",
            ));
        } else {
            for (idx, a) in self.addons_list.iter().enumerate() {
                let id_tog = a.id.clone();
                let id_rb = a.id.clone();
                let id_rm = a.id.clone();
                let next_en = !a.enabled;
                let has_prev = a.previous_version.is_some();
                list_box = list_box.child(
                    p.surface(p.input, false)
                        .p_3()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap_3()
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .flex()
                                .flex_col()
                                .child(div().font_weight(FontWeight::BOLD).child(format!(
                                    "{} v{}",
                                    a.name, a.version
                                )))
                                .child(p.muted(format!("{} · {}", a.author, a.description))),
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap_2()
                                .child(self.button(
                                    cx,
                                    SharedString::from(format!("addon-tog-{idx}")),
                                    if a.enabled {
                                        self.t("Desactivar", "Disable")
                                    } else {
                                        self.t("Activar", "Enable")
                                    },
                                    a.enabled,
                                    true,
                                    move |s, _| {
                                        s.send(
                                            Command::ToggleAddon {
                                                id: id_tog.clone(),
                                                enabled: next_en,
                                            },
                                            false,
                                        );
                                    },
                                ))
                                .when(has_prev, |d| {
                                    d.child(self.button(
                                        cx,
                                        SharedString::from(format!("addon-rb-{idx}")),
                                        self.t("Revertir", "Rollback"),
                                        false,
                                        true,
                                        move |s, _| {
                                            s.send(Command::RollbackAddon(id_rb.clone()), false);
                                        },
                                    ))
                                })
                                .child(self.button(
                                    cx,
                                    SharedString::from(format!("addon-rm-{idx}")),
                                    self.t("Eliminar", "Remove"),
                                    false,
                                    true,
                                    move |s, _| {
                                        s.send(Command::RemoveAddon(id_rm.clone()), false);
                                    },
                                )),
                        ),
                );
            }
        }
        root.child(list_box).into_any_element()
    }

    fn settings_integrations(&self, cx: &Context<Self>, p: Palette) -> AnyElement {
        // The portable build has no authenticated stdio bridge. Present the paths
        // without reading credentials, creating configuration or claiming a connection.
        static HOME: std::sync::LazyLock<Option<std::path::PathBuf>> =
            std::sync::LazyLock::new(|| directories::BaseDirs::new().map(|d| d.home_dir().to_owned()));
        let mut panel = Self::settings_group(p).gap_0().px(px(16.)).py(px(4.))
            .child(div().flex().items_center().py(px(12.)).justify_between()
                .child(div().flex().flex_col()
                    .child(self.t("Habilitar MCP local", "Enable local MCP"))
                    .child(p.muted(self.t("El puente local aún no está disponible en esta versión portátil.",
                        "The local bridge is not available in this portable build yet."))))
                .child(icon("shield", 16., p.muted)));
        for (id, client, folder, file) in [
            ("codex", "Codex (app/CLI)", ".codex", "config.toml"),
            ("opencode", "OpenCode (app/CLI)", ".config/opencode", "opencode.json"),
            ("claude", "Claude Code", "", ".claude.json"),
        ] {
            let mut path = HOME.clone().unwrap_or_else(|| std::path::PathBuf::from("~"));
            for part in folder.split('/').filter(|part| !part.is_empty()) {
                path.push(part);
            }
            path.push(file);
            let path = path.display().to_string();
            panel = panel.child(div().flex().items_center().gap_3().min_h(px(100.))
                .border_t_1().border_color(rgb(p.border)).py_3()
                .child(div().flex_1().min_w_0().flex().flex_col().gap(px(4.))
                    .child(format!("{} {client}", self.t("Conectar", "Connect")))
                    .child(p.muted(self.t("Ruta de configuración predeterminada", "Default configuration path")))
                    .child(div().mt_2().font_family("Consolas").text_size(px(12.))
                        .text_color(rgb(p.secondary)).child(path.clone())))
                .child(self.control(cx, format!("copy-mcp-{id}"), icon("copy", 15., p.text).into_any_element(),
                    false, HOME.is_some(), move |s, cx| {
                        cx.write_to_clipboard(gpui::ClipboardItem::new_string(path.clone()));
                        s.push_notice(NoticeKind::Info, "Ruta copiada", path.clone());
                    })));
        }
        div().flex().flex_col().gap(px(18.)).flex_shrink_0()
            .child(self.settings_header(p, self.t("Integraciones", "Integrations"),
                &self.t("Conecta asistentes de IA y controla sus permisos.", "Connect AI assistants and manage their permissions.")))
            .child(div().flex().items_center().gap_3()
                .child(icon("plug", 24., p.text))
                .child(div().flex_1().flex().flex_col()
                    .child(div().font_weight(FontWeight::BOLD).text_size(px(16.)).child("TFL Client MCP"))
                    .child(p.muted(self.t("Tus asistentes, conectados a tus mundos. Tú decides quién entra y qué puede hacer.",
                        "Connect assistants to your worlds and control their access."))))
                .child(p.muted(self.t("Desactivado", "Disabled"))))
            .child(panel)
            .child(Self::settings_group(p)
                .child(div().font_weight(FontWeight::BOLD).child(self.t("Permitir control mediante IA", "Allow AI control")))
                .child(p.muted(self.t("MCP local por stdio requiere el launcher abierto y aprobación por sesión.",
                    "Local MCP over stdio requires the launcher to be open and approval per session.")))
                .child(p.muted(self.t("Esta vista solo copia rutas. No modifica tus asistentes ni comparte credenciales.",
                    "This view only copies paths. It does not modify your assistants or share credentials."))))
            .into_any_element()
    }

    fn settings_updates(&self, cx: &Context<Self>, p: Palette, enabled: bool) -> AnyElement {
        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(self.settings_header(
                p,
                self.t("Actualizaciones", "Updates"),
                "Canal de distribución y estado del actualizador.",
            ))
            .child(
                Self::settings_group(p)
                    .child(div().font_weight(FontWeight::BOLD).child(format!("{} {}", self.t("Versión instalada", "Installed version"), env!("CARGO_PKG_VERSION"))))
                    .child(p.muted("Esta versión portátil guarda tus preferencias de actualización. El actualizador firmado todavía no está disponible."))
                    .child(
                        div()
                            .flex()
                            .gap_2()
                            .child(self.button(
                                cx,
                                "upd-stable",
                                "Canal Estable",
                                !self.prefs.beta_updates,
                                enabled,
                                |s, _| {
                                    let mut v = s.prefs.clone();
                                    v.beta_updates = false;
                                    s.save(v);
                                },
                            ))
                            .child(self.button(
                                cx,
                                "upd-beta",
                                "Canal Beta",
                                self.prefs.beta_updates,
                                enabled,
                                |s, _| {
                                    let mut v = s.prefs.clone();
                                    v.beta_updates = true;
                                    s.save(v);
                                },
                            )),
                    ),
            )
            .into_any_element()
    }

    fn appearance(&self, cx: &Context<Self>, p: Palette, enabled: bool) -> AnyElement {
        let mut styles = div().flex().gap_3().w_full().min_w_0();
        for (pixel, label, hint) in [
            (false, "Modern", "Superficies suaves y espacio para respirar."),
            (true, "Pixel", "Geometría precisa. Una nueva dimensión retro."),
        ] {
            let selected = self.prefs.pixel == pixel;
            let frame = if selected {
                Frame {
                    edge: p.accent,
                    ..p.frame
                }
            } else if p.pixel {
                p.panel_frame
            } else {
                Frame {
                    edge: p.border,
                    ..p.frame
                }
            };
            let preview_frame = if pixel {
                Frame {
                    edge: if p.light { 0x818a99 } else { 0x050810 },
                    high: if p.light { 0xffffff } else { 0x555b62 },
                    low: if p.light { 0xb3bdcb } else { 0x1a1e2a },
                }
            } else {
                Frame {
                    edge: p.border,
                    ..p.frame
                }
            };
            let preview = visual::surface(pixel, p.preview_canvas, preview_frame, false, 6.)
                .h(px(64.))
                .w_full()
                .min_w_0()
                .flex()
                .items_center()
                .gap(px(12.))
                .p(px(10.))
                .child(
                    visual::surface(pixel, p.preview_block, preview_frame, false, 4.)
                        .w(gpui::relative(0.24))
                        .h_full(),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .h_full()
                        .flex()
                        .flex_col()
                        .justify_center()
                        .gap(px(7.))
                        .child(
                            visual::surface(pixel, p.preview_block, preview_frame, pixel, 4.)
                                .h(px(22.))
                                .w_full(),
                        )
                        .child(
                            visual::surface(pixel, p.accent, preview_frame, false, 4.)
                                .h(px(11.))
                                .w(gpui::relative(0.45)),
                        ),
                );
            styles = styles.child(
                visual::surface(p.pixel, p.panel, frame, false, 6.)
                    .id(label)
                    .relative()
                    .flex_1()
                    .min_w_0()
                    .p(px(14.))
                    .flex()
                    .flex_col()
                    .gap(px(8.))
                    .cursor_pointer()
                    .child(preview)
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .child(
                                div()
                                    .flex_1()
                                    .text_size(px(13.))
                                    .font_weight(FontWeight::BOLD)
                                    .child(label),
                            )
                            .when(selected, |d| d.child(icon("check", 14., p.accent))),
                    )
                    .child(
                        div()
                            .text_size(px(11.5))
                            .text_color(rgb(p.muted))
                            .child(hint),
                    )
                    .on_click(cx.listener(move |s, _, _, cx| {
                        if enabled {
                            let mut v = s.prefs.clone();
                            v.pixel = pixel;
                            s.save(v);
                        }
                        cx.notify();
                    })),
            );
        }

        let mut themes = div().flex().gap_3().w_full().min_w_0();
        for (theme, label, glyph, bg, card) in [
            (Theme::Dark, self.t("Oscuro", "Dark"), "moon", 0x171a20, 0x252c38),
            (Theme::Light, self.t("Claro", "Light"), "sun", 0xeef1f5, 0xffffff),
            (Theme::Oled, "OLED".into(), "monitor", 0x000000, 0x181b23),
        ] {
            let selected = self.prefs.theme == theme;
            let frame = if selected {
                Frame {
                    edge: p.accent,
                    ..p.frame
                }
            } else if p.pixel {
                p.panel_frame
            } else {
                Frame {
                    edge: p.border,
                    ..p.frame
                }
            };
            themes = themes.child(
                visual::surface(p.pixel, p.panel, frame, false, 6.)
                    .id(SharedString::from(format!("theme-{glyph}")))
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .p(px(12.))
                    .gap(px(8.))
                    .cursor_pointer()
                    .child(
                        div()
                            .bg(rgb(bg))
                            .border_1()
                            .border_color(rgb(if theme == Theme::Light {
                                0xcfd8e6
                            } else {
                                0x262c38
                            }))
                            .h(px(48.))
                            .w_full()
                            .min_w_0()
                            .p(px(7.))
                            .flex()
                            .gap(px(10.))
                            .rounded(px(4.))
                            .child(div().w(gpui::relative(0.24)).h_full().bg(rgb(card)).rounded(px(2.)))
                            .child(div().flex_1().h_full().bg(rgb(card)).rounded(px(2.))),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(icon(glyph, 13., p.muted))
                            .child(
                                div()
                                    .flex_1()
                                    .text_size(px(12.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(label),
                            )
                            .when(selected, |d| d.child(icon("check", 13., p.accent))),
                    )
                    .on_click(cx.listener(move |s, _, _, cx| {
                        if enabled {
                            let mut v = s.prefs.clone();
                            v.theme = theme;
                            s.save(v);
                        }
                        cx.notify();
                    })),
            );
        }

        let mut accents = div().flex().flex_wrap().gap(px(7.)).w_full().min_w_0();
        for (color, name) in [
            (0x3b82f6, "TFL Blue"),
            (0xff7a2e, "Orange"),
            (0xfb923c, "Apricot"),
            (0xef4444, "Ruby"),
            (0xfb7185, "Coral"),
            (0xf43f5e, "Rose"),
            (0xec4899, "Pink"),
            (0xd946ef, "Orchid"),
            (0xab4aba, "Plum"),
            (0x8b5cf6, "Violet"),
            (0x5b5bd6, "Iris"),
            (0x6366f1, "Indigo"),
            (0x38bdf8, "Sky"),
            (0x00a2c7, "Cyan"),
            (0x14b8a6, "Teal"),
            (0x29a383, "Jade"),
            (0x10b981, "Emerald"),
            (0x46a758, "Grass"),
            (0x84cc16, "Lime"),
            (0xeab308, "Lemon"),
            (0xd4a044, "Gold"),
            (0xb77952, "Copper"),
            (0xa5dcff, "Ice"),
            (0x77aafd, "Glacier"),
            (0x264fec, "Cobalt"),
            (0x293f91, "Navy"),
            (0xa1a7ff, "Periwinkle"),
            (0xc5b3fb, "Lavender"),
            (0xb175f0, "Amethyst"),
            (0x7836a4, "Grape"),
            (0x973472, "Mulberry"),
            (0xff44bb, "Fuchsia"),
            (0xffa9d8, "Bubblegum"),
            (0xffd1df, "Petal"),
            (0xbd2548, "Cranberry"),
            (0xfa5638, "Vermilion"),
            (0xff8c77, "Salmon"),
            (0xcb735a, "Terracotta"),
            (0xffbb54, "Amber"),
            (0xffe490, "Buttercream"),
            (0xd9bd94, "Sand"),
            (0x8c9f49, "Olive"),
            (0xb8ed46, "Chartreuse"),
            (0x97b985, "Sage"),
            (0x84e8ae, "Mint"),
            (0x29755a, "Pine"),
            (0x2394a4, "Lagoon"),
            (0x60e6dd, "Aquamarine"),
            (0xe4ecf1, "Pearl"),
            (0x7e96b4, "Steel"),
            (0x94a3b8, "Silver"),
            (0x6b7280, "Graphite"),
        ] {
            let selected = self.prefs.accent == color;
            let fg = crate::theme::accent_text(color);
            let mut tile = visual::surface(
                p.pixel,
                color,
                if selected {
                    Frame {
                        edge: p.text,
                        high: 0xffffff,
                        low: 0x050810,
                    }
                } else {
                    p.frame
                },
                false,
                4.,
            )
            .id(name)
            .size(px(30.))
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer();
            if selected {
                tile = tile.child(icon("check", 14., fg));
            }
            accents = accents.child(tile.on_click(cx.listener(move |s, _, _, cx| {
                if enabled {
                    let mut v = s.prefs.clone();
                    v.accent = color;
                    v.addon_theme.clear();
                    s.save(v);
                }
                cx.notify();
            })));
        }

        let addon_theme_list = crate::addons::enabled_themes(&self.addons_list);
        let hex_row = div()
            .flex()
            .items_center()
            .flex_wrap()
            .gap_2()
            .pt_1()
            .child(
                div()
                    .size(px(26.))
                    .rounded(px(4.))
                    .bg(rgb(self.prefs.accent))
                    .border_1()
                    .border_color(rgb(p.border)),
            )
            .child(
                p.surface(p.input, false)
                    .w(px(140.))
                    .h(px(32.))
                    .px_2()
                    .flex()
                    .items_center()
                    .child(Input::new(&self.accent_hex_input).appearance(false)),
            )
            .child(self.button(
                cx,
                "apply-accent-hex",
                "Aplicar HEX",
                false,
                enabled,
                |s, cx| {
                    let raw = s.accent_hex_input.read(cx).value().to_string();
                    if let Some(hex) = parse_hex_color(&raw) {
                        let mut v = s.prefs.clone();
                        v.accent = hex;
                        s.save(v);
                    } else {
                        s.push_notice(
                            NoticeKind::Error,
                            "Color inválido",
                            "Introduce un color hexadecimal de 6 dígitos (ej. #3b82f6).",
                        );
                    }
                },
            ));

        let mut toggles = div().flex().flex_wrap().gap_2();
        for (idx, (label, on)) in [
            (self.t("Mis servidores", "My servers"), self.prefs.home_servers),
            (self.t("Actividad reciente", "Recent activity"), self.prefs.home_activity),
            (self.t("Información del equipo", "System status"), self.prefs.home_system),
            (self.t("Acceso rápido", "Quick play"), self.prefs.home_quick),
        ]
        .into_iter()
        .enumerate()
        {
            toggles = toggles.child(
                p.surface(p.input, false)
                    .flex()
                    .items_center()
                    .gap_2()
                    .px_3()
                    .py_2()
                    .child(div().text_size(px(12.)).child(label))
                    .child(self.button(
                        cx,
                        format!("home-toggle-{idx}"),
                        if on { "Visible" } else { "Oculto" },
                        on,
                        enabled,
                        move |s, _| {
                            let mut v = s.prefs.clone();
                            match idx {
                                0 => v.home_servers = !v.home_servers,
                                1 => v.home_activity = !v.home_activity,
                                2 => v.home_system = !v.home_system,
                                _ => v.home_quick = !v.home_quick,
                            }
                            s.save(v);
                        },
                    )),
            );
        }

        div()
            .w_full()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(px(12.))
            .child(self.settings_header(
                p,
                self.t("Apariencia", "Appearance"),
                "Estilo, color y legibilidad. Los cambios se aplican al instante y no modifican el rendimiento del juego.",
            ))
            .child(
                Self::settings_group(p)
                    .child(div().text_size(px(14.)).font_weight(FontWeight::BOLD).child(self.t("Estilo visual", "Visual style")))
                    .when(self.prefs.advanced_mode, |d| {
                        d.child(p.muted("Dos identidades completas. Tus mundos y ajustes se conservan."))
                    })
                    .child(styles),
            )
            .child(
                Self::settings_group(p)
                    .child(div().text_size(px(14.)).font_weight(FontWeight::BOLD).child(self.t("Temas", "Themes")))
                    .child(themes),
            )
            .child(
                Self::settings_group(p)
                    .child(div().text_size(px(14.)).font_weight(FontWeight::BOLD).child(self.t("Color de acento", "Accent color")))
                    .child(accents)
                    .child(hex_row)
                    .when(!addon_theme_list.is_empty(), |d| {
                        let mut row = div().flex().flex_wrap().gap_2().pt_1();
                        for (i, (tid, tname, tacc)) in addon_theme_list.into_iter().enumerate() {
                            let active = self.prefs.addon_theme == tid;
                            row = row.child(self.button(
                                cx,
                                SharedString::from(format!("addon-thm-{i}")),
                                tname,
                                active,
                                enabled,
                                move |s, _| {
                                    let mut v = s.prefs.clone();
                                    v.addon_theme = tid.clone();
                                    v.accent = tacc;
                                    s.save(v);
                                },
                            ));
                        }
                        d.child(row)
                    }),
            )
            .when(self.prefs.advanced_mode, |d| {
                d.child(
                    Self::settings_group(p)
                        .child(div().text_size(px(14.)).font_weight(FontWeight::BOLD).child("Tipografía y densidad (avanzado)"))
                        .child(
                            div()
                                .flex()
                                .flex_wrap()
                                .gap_2()
                                .child(self.button(
                                    cx,
                                    "font-inter",
                                    "Inter",
                                    self.prefs.font_family == "inter" || self.prefs.font_family.is_empty(),
                                    enabled,
                                    |s, _| {
                                        let mut v = s.prefs.clone();
                                        v.font_family = "inter".into();
                                        s.save(v);
                                    },
                                ))
                                .child(self.button(
                                    cx,
                                    "font-nunito",
                                    "Nunito",
                                    self.prefs.font_family == "nunito",
                                    enabled,
                                    |s, _| {
                                        let mut v = s.prefs.clone();
                                        v.font_family = "nunito".into();
                                        s.save(v);
                                    },
                                ))
                                .child(self.button(
                                    cx,
                                    "font-system",
                                    "Sistema",
                                    self.prefs.font_family == "system",
                                    enabled,
                                    |s, _| {
                                        let mut v = s.prefs.clone();
                                        v.font_family = "system".into();
                                        s.save(v);
                                    },
                                )),
                        )
                        .child(self.settings_toggle(
                            cx,
                            p,
                            "toggle-pixel-readable",
                            "Fuente Pixel legible".into(),
                            "Prioriza legibilidad en textos pequeños cuando el estilo Pixel está activo.",
                            self.prefs.pixel_readable,
                            enabled,
                            |s| {
                                let mut v = s.prefs.clone();
                                v.pixel_readable = !v.pixel_readable;
                                s.save(v);
                            },
                        ))
                        .child(self.settings_toggle(
                            cx,
                            p,
                            "toggle-compact-density",
                            "Densidad compacta".into(),
                            "Reduce espaciado interior en listas y controles.",
                            self.prefs.compact_density,
                            enabled,
                            |s| {
                                let mut v = s.prefs.clone();
                                v.compact_density = !v.compact_density;
                                s.save(v);
                            },
                        ))
                        .child(self.settings_toggle(
                            cx,
                            p,
                            "toggle-minimal-cards",
                            "Tarjetas minimalistas".into(),
                            "Simplifica bordes y decoración en tarjetas de instancias.",
                            self.prefs.minimal_cards,
                            enabled,
                            |s| {
                                let mut v = s.prefs.clone();
                                v.minimal_cards = !v.minimal_cards;
                                s.save(v);
                            },
                        )),
                )
            })
            .child(
                Self::settings_group(p)
                    .child(
                        div()
                            .text_size(px(14.))
                            .font_weight(FontWeight::BOLD)
                            .child(self.t("Organización del inicio", "Home organization")),
                    )
                    .child(self.home_org_preview(p))
                    .child(toggles),
            )
            .into_any_element()
    }

    fn account_settings(&self, cx: &Context<Self>, p: Palette, enabled: bool) -> AnyElement {
        let mut account = Self::settings_group(p)
            .child(
                div()
                    .font_weight(FontWeight::BOLD)
                    .child(format!("{} · {}", self.t("Cuentas", "Accounts"), self.account_name())),
            )
            .when(self.prefs.advanced_mode, |d| {
                d.child(p.muted(
                    "Si el nombre coincide con una cuenta premium de Mojang, su skin y capa oficiales se cargan automáticamente. Los tokens Microsoft viven solo en memoria en esta vista previa.",
                ))
            });
        if let Some((code, url)) = &self.auth_device {
            let code = code.clone();
            let url = url.clone();
            account = account
                .child(p.muted("Introduce este código en la página de Microsoft:"))
                .child(div().text_size(px(26.)).font_weight(FontWeight::BOLD).child(code.clone()))
                .child(
                    div()
                        .flex()
                        .gap_2()
                        .child(self.button(cx, "copy-code", "Copiar código", false, true, move |_, cx| {
                            cx.write_to_clipboard(gpui::ClipboardItem::new_string(code.clone()))
                        }))
                        .child(self.button(cx, "open-microsoft", "Abrir Microsoft", true, true, move |_, cx| {
                            cx.open_url(&url)
                        })),
                );
        }
        if self.auth_pending {
            account = account.child(self.button(
                cx,
                "cancel-auth",
                "Cancelar inicio de sesión",
                false,
                true,
                |s, _| s.send(Command::CancelLogin, false),
            ));
        } else if self.microsoft.is_some() {
            account = account.child(self.button(
                cx,
                "logout-ms",
                "Cerrar sesión Microsoft",
                false,
                enabled,
                |s, _| s.send(Command::LogoutMicrosoft, true),
            ));
        } else {
            account = account
                .child(self.button(
                    cx,
                    "login-ms",
                    "Iniciar sesión con Microsoft",
                    true,
                    enabled,
                    |s, _| {
                        s.auth_pending = true;
                        s.send(Command::LoginMicrosoft, true);
                    },
                ))
                .child(
                    div()
                        .pt_2()
                        .flex()
                        .flex_col()
                        .gap_2()
                        .child(div().font_weight(FontWeight::SEMIBOLD).child("Añadir o cambiar cuenta offline"))
                        .child(
                            div()
                                .flex()
                                .gap_2()
                                .child(
                                    p.surface(p.input, false)
                                        .flex_1()
                                        .h(px(34.))
                                        .px_2()
                                        .flex()
                                        .items_center()
                                        .child(
                                            div()
                                                .flex_1()
                                                .min_w_0()
                                                .child(Input::new(&self.username).appearance(false)),
                                        ),
                                )
                                .child(self.button(
                                    cx,
                                    "save-account",
                                    "Usar nombre",
                                    false,
                                    enabled,
                                    |s, cx| {
                                        let name = s.username.read(cx).value().trim().to_owned();
                                        if !name.is_empty() {
                                            s.local_skin_name = None;
                                            let mut v = s.prefs.clone();
                                            v.username = name.clone();
                                            v.ensure_account_listed(&name);
                                            s.save(v);
                                            s.send(Command::LookupAccountSkin(name), false);
                                        }
                                    },
                                )),
                        ),
                );
        }

        let mut list = Self::settings_group(p)
            .child(div().font_weight(FontWeight::BOLD).child("Cuentas locales guardadas"));
        for acc in &self.prefs.offline_accounts {
            let active = self.microsoft.is_none() && self.prefs.username == *acc;
            let pick = acc.clone();
            list = list.child(
                p.surface(p.input, false)
                    .px_3()
                    .py_2()
                    .flex()
                    .items_center()
                    .gap_3()
                    .child(icon("user", 14., if active { p.accent } else { p.muted }))
                    .child(div().flex_1().font_weight(FontWeight::SEMIBOLD).child(acc.clone()))
                    .child(self.button(
                        cx,
                        format!("acc-use-{acc}"),
                        if active { "Activa" } else { "Cambiar" },
                        active,
                        !active && enabled,
                        move |s, _| {
                            s.local_skin_name = None;
                            let mut v = s.prefs.clone();
                            v.username = pick.clone();
                            s.save(v);
                            s.send(Command::LookupAccountSkin(pick.clone()), false);
                        },
                    )),
            );
        }

        div()
            .w_full()
            .min_w_0()
            .flex()
            .flex_col()
            .gap_3()
            .child(self.settings_header(
                p,
                self.t("Cuentas", "Accounts"),
                "Gestiona tus sesiones de Minecraft.",
            ))
            .child(account)
            .child(list)
            .into_any_element()
    }
}
