//! Settings workspace matching RC8 (`SettingsPanel.tsx`, `PreferenceLeaves.tsx`, `catalog.ts`).
//! Includes real `Modo avanzado` gating, catalog search jump-to-tab, 52 swatches + custom HEX,
//! and `Fondos` split into `Estáticos` (with custom upload/delete) and `Animados` (`Eldervale`).
use super::{Launcher, NoticeKind, SettingsTab};
use crate::backend::Command;
use crate::model::Theme;
use crate::theme::Palette;
use crate::visual::{self, Frame, icon};
use gpui::{
    AnyElement, Context, FontWeight, ObjectFit, SharedString, StyledImage, div, px, rgb,
    prelude::*,
};
use gpui_component::input::Input;

const SEARCH_CATALOG: &[(&str, &str, SettingsTab, bool)] = &[
    ("Idioma", "general español english language", SettingsTab::General, false),
    ("Carpeta de instancias", "datos ruta folder instances", SettingsTab::General, false),
    ("Instancias simultáneas", "concurrentes varias multi", SettingsTab::General, false),
    ("Canal de actualizaciones", "beta estable channel", SettingsTab::General, true),
    ("Descarga automática", "updates actualizaciones", SettingsTab::General, true),
    ("Instancias archivadas", "restaurar archived", SettingsTab::General, false),
    ("Estilo visual", "modern pixel tema", SettingsTab::Appearance, false),
    ("Tema", "oscuro claro oled dark light", SettingsTab::Appearance, false),
    ("Color de acento", "accent hex palette", SettingsTab::Appearance, false),
    ("Tipografía", "fuente font inter nunito pixel legible", SettingsTab::Appearance, true),
    ("Densidad y tarjetas", "compacta minimalista cards", SettingsTab::Appearance, true),
    ("Organización del inicio", "servidores actividad equipo rápido", SettingsTab::Appearance, false),
    ("Fondos estáticos", "imagen subir atardecer dusk static", SettingsTab::Scenes, false),
    ("Fondos animados", "eldervale animated escena", SettingsTab::Scenes, false),
    ("Memoria RAM", "mínima máxima gb heap xmx xms", SettingsTab::Game, false),
    ("Estado de Java", "java 8 17 21 25 jre jdk", SettingsTab::Game, false),
    ("Rutas de Java", "custom jre path", SettingsTab::Game, true),
    ("Argumentos JVM", "jvm flags gc", SettingsTab::Game, true),
    ("Variables de entorno", "env vars", SettingsTab::Game, true),
    ("Cuentas Microsoft", "login offline sesión skin", SettingsTab::Accounts, false),
    ("Consola y monitoreo", "logs tamaño fuente ajustar seguir", SettingsTab::Console, false),
    ("Addons", "extensiones plugins", SettingsTab::Addons, false),
    ("Integraciones", "modrinth mojang discord", SettingsTab::Integrations, false),
    ("Actualizaciones", "versión canal beta updater", SettingsTab::Updates, true),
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

    fn settings_toggle(
        &self,
        cx: &Context<Self>,
        p: Palette,
        id: impl Into<SharedString>,
        label: &'static str,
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
                    .rounded_full()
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
                            .rounded_full()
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

    fn settings_header(&self, p: Palette, title: &str, desc: &str) -> gpui::Div {
        if self.prefs.advanced_mode {
            Self::header(p, title, desc)
        } else {
            Self::header(p, title, "")
        }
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
            .p(px(10.))
            .border_r_1()
            .border_color(rgb(p.border_subtle))
            .child(
                p.surface(p.input, false)
                    .h(px(34.))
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
            (SettingsTab::Addons, "puzzle", true),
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
            .h(px(34.))
            .px_2()
            .flex()
            .items_center()
            .gap_2()
            .cursor_pointer()
            .text_color(rgb(if current { p.text } else { p.secondary }))
            .hover(move |s| s.bg(rgb(p.nav_hover_bg)))
            .child(icon(glyph, 14., if current { p.accent } else { p.muted }))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .text_size(px(12.))
                    .font_weight(if current {
                        FontWeight::BOLD
                    } else {
                        FontWeight::SEMIBOLD
                    })
                    .whitespace_nowrap()
                    .overflow_hidden()
                    .child(tab.label()),
            )
            .on_click(cx.listener(move |s, _, _, cx| {
                s.settings_tab = tab;
                if tab == SettingsTab::General && !s.visual_fixture {
                    s.send(Command::ListArchived, false);
                } else if tab == SettingsTab::Game && !s.visual_fixture {
                    s.send(Command::CheckJavaStatus, false);
                } else if tab == SettingsTab::Scenes && !s.visual_fixture {
                    s.send(Command::ListBackgrounds, false);
                }
                cx.notify();
            }));
            nav = nav.child(row);
        }

        // If user is searching, show catalog jump results at top of content area
        let search_results: Option<AnyElement> = if !query.is_empty() {
            let matches: Vec<_> = SEARCH_CATALOG
                .iter()
                .filter(|(label, keys, _, only_adv)| {
                    (!*only_adv || adv)
                        && (label.to_lowercase().contains(&query)
                            || keys.to_lowercase().contains(&query))
                })
                .collect();
            let mut box_el = Self::settings_group(p).child(
                div()
                    .text_size(px(12.))
                    .font_weight(FontWeight::BOLD)
                    .child(format!("Resultados para \"{query}\" ({})", matches.len())),
            );
            if matches.is_empty() {
                box_el = box_el.child(p.muted("Sin coincidencias en los ajustes visibles."));
            } else {
                for (i, (label, _, tab, _)) in matches.into_iter().enumerate() {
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
                            .child(div().font_weight(FontWeight::SEMIBOLD).child(*label))
                            .child(p.muted(target.label()))
                            .on_click(cx.listener(move |s, _, _, cx| {
                                s.settings_tab = target;
                                if target == SettingsTab::Game && !s.visual_fixture {
                                    s.send(Command::CheckJavaStatus, false);
                                }
                                cx.notify();
                            })),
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
            SettingsTab::Addons => self.settings_addons(p),
            SettingsTab::Integrations => self.settings_integrations(p),
            SettingsTab::Updates => self.settings_updates(cx, p, enabled),
        };

        let adv_switch = div()
            .id("toggle-advanced-mode")
            .w(px(38.))
            .h(px(21.))
            .rounded_full()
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
                    .rounded_full()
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
            .border_color(rgb(if p.pixel { p.frame.edge } else { p.border }))
            .rounded(px(if p.pixel { 0. } else { 6. }))
            .overflow_hidden()
            .child(
                div()
                    .h(px(54.))
                    .flex_shrink_0()
                    .flex()
                    .items_center()
                    .px(px(18.))
                    .border_b_1()
                    .border_color(rgb(p.border_subtle))
                    .child(
                        div()
                            .font_weight(FontWeight::BOLD)
                            .text_size(px(16.))
                            .child("Configuración"),
                    )
                    .child(div().flex_1())
                    .child(p.muted("0.16.0-gpui.1"))
                    .child(
                        div()
                            .ml_4()
                            .mr_2()
                            .text_size(px(12.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child("Modo avanzado"),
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
                            .id("settings-scroll")
                            .flex_1()
                            .min_w_0()
                            .min_h_0()
                            .overflow_y_scroll()
                            .px(px(18.))
                            .py(px(14.))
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
        let mut archived_card = Self::settings_group(p)
            .child(div().font_weight(FontWeight::BOLD).child("Instancias archivadas"))
            .when(self.prefs.advanced_mode, |d| {
                d.child(p.muted(
                    "Las instancias archivadas se conservan íntegras en archived/ y pueden restaurarse.",
                ))
            })
            .child(self.button(
                cx,
                "refresh-archived",
                "Buscar archivadas",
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

        let path_copy = self.path.clone();
        div()
            .flex()
            .flex_col()
            .gap_3()
            .w_full()
            .min_w_0()
            .child(self.settings_header(
                p,
                "General",
                "Preferencias del launcher, idioma, carpeta de datos y canal de pruebas.",
            ))
            .child(
                Self::settings_group(p)
                    .child(div().font_weight(FontWeight::BOLD).child("Idioma"))
                    .child(
                        div()
                            .flex()
                            .gap_2()
                            .child(self.button(
                                cx,
                                "lang-es",
                                "Español",
                                self.prefs.language != "en",
                                enabled,
                                |s, _| {
                                    let mut v = s.prefs.clone();
                                    v.language = "es".into();
                                    s.save(v);
                                },
                            ))
                            .child(self.button(
                                cx,
                                "lang-en",
                                "English",
                                self.prefs.language == "en",
                                enabled,
                                |s, _| {
                                    let mut v = s.prefs.clone();
                                    v.language = "en".into();
                                    s.save(v);
                                },
                            )),
                    ),
            )
            .child(
                Self::settings_group(p)
                    .child(div().font_weight(FontWeight::BOLD).child("Carpeta de datos e instancias"))
                    .child(
                        p.surface(p.input, false)
                            .px_3()
                            .py_2()
                            .text_size(px(12.))
                            .text_color(rgb(p.secondary))
                            .child(if self.path.is_empty() {
                                "%LOCALAPPDATA%\\TFLClient-GPUI-Preview".to_owned()
                            } else {
                                self.path.clone()
                            }),
                    )
                    .child(
                        div()
                            .flex()
                            .gap_2()
                            .child(self.button(
                                cx,
                                "copy-profile-path",
                                "Copiar ruta",
                                false,
                                !self.path.is_empty(),
                                move |s, cx| {
                                    cx.write_to_clipboard(gpui::ClipboardItem::new_string(
                                        path_copy.clone(),
                                    ));
                                    s.push_notice(
                                        NoticeKind::Info,
                                        "Ruta copiada",
                                        path_copy.clone(),
                                    );
                                },
                            ))
                            .child(self.button(
                                cx,
                                "open-profile",
                                "Abrir carpeta",
                                false,
                                enabled,
                                |s, _| s.send(Command::OpenFolder(None), false),
                            )),
                    ),
            )
            .child(
                Self::settings_group(p)
                    .child(div().font_weight(FontWeight::BOLD).child("Ejecución"))
                    .child(self.settings_toggle(
                        cx,
                        p,
                        "toggle-multi-inst",
                        "Advertencia de instancias simultáneas",
                        "Avisa antes de abrir más de una instancia al mismo tiempo.",
                        self.prefs.multi_instance_warning,
                        enabled,
                        |s| {
                            let mut v = s.prefs.clone();
                            v.multi_instance_warning = !v.multi_instance_warning;
                            s.save(v);
                        },
                    )),
            )
            .when(self.prefs.advanced_mode, |d| {
                d.child(
                    Self::settings_group(p)
                        .child(div().font_weight(FontWeight::BOLD).child("Actualizaciones (avanzado)"))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap_2()
                                .child(p.muted("Canal:"))
                                .child(self.button(
                                    cx,
                                    "chan-stable",
                                    "Estable",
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
                                    "chan-beta",
                                    "Beta",
                                    self.prefs.beta_updates,
                                    enabled,
                                    |s, _| {
                                        let mut v = s.prefs.clone();
                                        v.beta_updates = true;
                                        s.save(v);
                                    },
                                )),
                        )
                        .child(self.settings_toggle(
                            cx,
                            p,
                            "toggle-auto-updates",
                            "Descarga automática de actualizaciones",
                            "Prepara las actualizaciones en segundo plano cuando el updater firmado esté activo.",
                            self.prefs.auto_updates,
                            enabled,
                            |s| {
                                let mut v = s.prefs.clone();
                                v.auto_updates = !v.auto_updates;
                                s.save(v);
                            },
                        )),
                )
            })
            .child(archived_card)
            .into_any_element()
    }

    fn settings_scenes(&self, cx: &Context<Self>, p: Palette, enabled: bool) -> AnyElement {
        let header = self.settings_header(
            p,
            "Fondos",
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
                    "Estáticos",
                    self.bg_tab == 0,
                    true,
                    |s, _| s.bg_tab = 0,
                ))
                .child(self.button(
                    cx,
                    "bg-tab-animated",
                    "Animados",
                    self.bg_tab == 1,
                    true,
                    |s, _| s.bg_tab = 1,
                )),
        );

        let content: AnyElement = if self.bg_tab == 0 {
            let mut grid = div().flex().flex_wrap().gap_3().w_full();

            // Built-in static tile: Atardecer pixel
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

            // Custom uploaded static backgrounds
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
                                .child("Subir imagen")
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
        let mut min_mem = div().flex().gap_2().flex_wrap();
        for mb in [512u32, 1024, 2048, 4096] {
            let label = if mb < 1024 {
                format!("{mb} MB")
            } else {
                format!("{} GB", mb / 1024)
            };
            min_mem = min_mem.child(self.button(
                cx,
                format!("min-ram-{mb}"),
                label,
                self.prefs.min_memory_mb == mb,
                enabled,
                move |s, _| {
                    let mut v = s.prefs.clone();
                    v.min_memory_mb = mb;
                    if v.memory_mb < mb {
                        v.memory_mb = mb;
                    }
                    s.save(v);
                },
            ));
        }

        let mut max_mem = div().flex().gap_2().flex_wrap();
        for mb in [1024u32, 2048, 4096, 6144, 8192, 12288, 16384] {
            max_mem = max_mem.child(self.button(
                cx,
                format!("ram-{mb}"),
                format!("{} GB", mb / 1024),
                self.prefs.memory_mb == mb,
                enabled,
                move |s, _| {
                    let mut v = s.prefs.clone();
                    v.memory_mb = mb;
                    if v.min_memory_mb > mb {
                        v.min_memory_mb = mb;
                    }
                    s.save(v);
                },
            ));
        }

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
                    .child(p.muted(if ok { "Listo" } else { "Se descargará" })),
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
                "Minecraft y Java",
                "Configura la memoria RAM, runtimes de Java, argumentos JVM y variables de entorno.",
            ))
            .child(
                Self::settings_group(p)
                    .child(div().font_weight(FontWeight::BOLD).child("Memoria mínima (Xms)"))
                    .child(min_mem)
                    .child(div().pt_1().font_weight(FontWeight::BOLD).child("Memoria máxima (Xmx)"))
                    .child(max_mem),
            )
            .child(
                Self::settings_group(p)
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(div().font_weight(FontWeight::BOLD).child("Runtimes de Java"))
                            .child(self.button(
                                cx,
                                "check-java-btn",
                                "Comprobar",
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

        let mut log = div()
            .id("settings-console-scroll")
            .max_h(px(260.))
            .overflow_y_scroll()
            .bg(rgb(p.input))
            .p_3()
            .rounded(px(4.))
            .flex()
            .flex_col()
            .gap(px(2.));
        if self.logs.is_empty() {
            log = log.child(p.muted("Las líneas de ejecución aparecen al lanzar Minecraft."));
        } else {
            for line in &self.logs {
                log = log.child(
                    div()
                        .text_size(px(self.prefs.console_font_size as f32))
                        .text_color(rgb(p.secondary))
                        .child(line.clone()),
                );
            }
        }

        div()
            .flex()
            .flex_col()
            .gap_3()
            .w_full()
            .min_w_0()
            .child(self.settings_header(
                p,
                "Consola y monitoreo",
                "Preferencias de lectura del registro y salida reciente del proceso.",
            ))
            .child(
                Self::settings_group(p)
                    .child(div().font_weight(FontWeight::BOLD).child("Tamaño de fuente"))
                    .child(sizes)
                    .child(self.settings_toggle(
                        cx,
                        p,
                        "con-wrap",
                        "Ajustar líneas largas",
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
                        "Seguir salida automáticamente",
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
            .child(
                Self::settings_group(p)
                    .child(div().font_weight(FontWeight::BOLD).child("Consola reciente"))
                    .child(log),
            )
            .into_any_element()
    }

    fn settings_addons(&self, p: Palette) -> AnyElement {
        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(self.settings_header(p, "Addons", "Extensiones y componentes integrados."))
            .child(
                Self::settings_group(p)
                    .child(div().font_weight(FontWeight::BOLD).child("Estado en la vista previa GPUI"))
                    .child(p.muted("• Descarga de runtimes Java y loaders (Fabric, Quilt, Forge, NeoForge): Activo"))
                    .child(p.muted("• Creador de servidores (11 motores): Activo"))
                    .child(p.muted("• TFL Selection (biblioteca nativa): Pendiente de migración en la siguiente fase")),
            )
            .into_any_element()
    }

    fn settings_integrations(&self, p: Palette) -> AnyElement {
        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(self.settings_header(p, "Integraciones", "Servicios externos conectados."))
            .child(
                Self::settings_group(p)
                    .child(div().font_weight(FontWeight::BOLD).child("Conectados"))
                    .child(p.muted("• Modrinth API v2 (mods, resource packs, shaders y modpacks): Activo"))
                    .child(p.muted("• Mojang Skin & Cape Lookup (incluso para cuentas offline): Activo"))
                    .child(p.muted("• Server List Ping (TCP en vivo): Activo"))
                    .child(div().pt_2().font_weight(FontWeight::BOLD).child("Pendientes"))
                    .child(p.muted("• Discord Rich Presence y persistencia en el llavero del sistema operativo.")),
            )
            .into_any_element()
    }

    fn settings_updates(&self, cx: &Context<Self>, p: Palette, enabled: bool) -> AnyElement {
        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(self.settings_header(
                p,
                "Actualizaciones",
                "Canal de distribución y estado del actualizador.",
            ))
            .child(
                Self::settings_group(p)
                    .child(div().font_weight(FontWeight::BOLD).child("Versión instalada: 0.16.0-gpui.1"))
                    .child(p.muted("Esta compilación es una vista previa portátil independiente. El actualizador firmado se habilitará antes de reemplazar la rama estable."))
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
            (Theme::Dark, "Oscuro", "moon", 0x171a20, 0x252c38),
            (Theme::Light, "Claro", "sun", 0xeef1f5, 0xffffff),
            (Theme::Oled, "OLED", "monitor", 0x000000, 0x181b23),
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
                    .id(label)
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
                    s.save(v);
                }
                cx.notify();
            })));
        }

        let hex_row = div()
            .flex()
            .items_center()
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
            ("Mis servidores", self.prefs.home_servers),
            ("Actividad reciente", self.prefs.home_activity),
            ("Información del equipo", self.prefs.home_system),
            ("Acceso rápido", self.prefs.home_quick),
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
                "Apariencia",
                "Estilo, color y legibilidad. Los cambios se aplican al instante y no modifican el rendimiento del juego.",
            ))
            .child(
                Self::settings_group(p)
                    .child(div().text_size(px(14.)).font_weight(FontWeight::BOLD).child("Estilo visual"))
                    .when(self.prefs.advanced_mode, |d| {
                        d.child(p.muted("Dos identidades completas. Tus mundos y ajustes se conservan."))
                    })
                    .child(styles),
            )
            .child(
                Self::settings_group(p)
                    .child(div().text_size(px(14.)).font_weight(FontWeight::BOLD).child("Temas"))
                    .child(themes),
            )
            .child(
                Self::settings_group(p)
                    .child(div().text_size(px(14.)).font_weight(FontWeight::BOLD).child("Color de acento"))
                    .child(accents)
                    .child(hex_row),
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
                            "Fuente Pixel legible",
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
                            "Densidad compacta",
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
                            "Tarjetas minimalistas",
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
                    .child(div().text_size(px(14.)).font_weight(FontWeight::BOLD).child("Organización del inicio"))
                    .child(toggles),
            )
            .into_any_element()
    }

    fn account_settings(&self, cx: &Context<Self>, p: Palette, enabled: bool) -> AnyElement {
        let mut account = Self::settings_group(p)
            .child(
                div()
                    .font_weight(FontWeight::BOLD)
                    .child(format!("Cuenta activa · {}", self.account_name())),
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
            .child(self.settings_header(p, "Cuentas", "Gestiona tus sesiones de Minecraft."))
            .child(account)
            .child(list)
            .into_any_element()
    }
}
