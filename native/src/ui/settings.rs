//! Settings workspace matching RC8 (`SettingsPanel.tsx`, `PreferenceLeaves.tsx`, `settings-panel.css`).
//! Strict `.min_w_0()` on scroll & flex children eliminates horizontal clipping at 1008x711 and 1280x820.
use super::{Launcher, SettingsTab};
use crate::backend::Command;
use crate::model::Theme;
use crate::theme::Palette;
use crate::visual::{self, Frame, icon};
use gpui::{AnyElement, Context, FontWeight, SharedString, StyledImage, div, px, rgb, prelude::*};
use gpui_component::input::Input;

impl Launcher {
    pub(super) fn settings(&self, cx: &Context<Self>, p: Palette) -> AnyElement {
        let enabled = self.ready && !self.busy;
        let query = self.settings_search.read(cx).value().to_string().to_lowercase();

        let mut nav = div()
            .w(px(196.))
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

        let items = [
            (SettingsTab::General, "sliders", true),
            (SettingsTab::Appearance, "palette", true),
            (SettingsTab::Scenes, "sparkles", true),
            (SettingsTab::Addons, "plus", false),
            (SettingsTab::Game, "gamepad", true),
            (SettingsTab::Accounts, "users", true),
            (SettingsTab::Console, "terminal", true),
            (SettingsTab::Integrations, "sparkles", false),
            (SettingsTab::Updates, "refresh", false),
        ];

        for (tab, glyph, available) in items {
            if !query.is_empty() && !tab.label().to_lowercase().contains(&query) {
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
            .opacity(if available { 1. } else { 0.55 })
            .hover(move |s| s.bg(rgb(p.nav_hover_bg)))
            .child(icon(
                glyph,
                14.,
                if current { p.accent } else { p.muted },
            ))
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
                }
                cx.notify();
            }));
            nav = nav.child(row);
        }

        let body: AnyElement = match self.settings_tab {
            SettingsTab::Appearance => self.appearance(cx, p, enabled),
            SettingsTab::Accounts => self.account_settings(cx, p, enabled),
            SettingsTab::Scenes => {
                let mut choices = div().flex().gap_3().w_full().min_w_0();
                for (dusk, label, file, fallback) in [
                    (false, "Eldervale", "eldervale.png", "../static/scenes/eldervale.png"),
                    (true, "Pixel dusk", "lobby-dusk.png", "../static/scenes/lobby-dusk.png"),
                ] {
                    let active = self.prefs.dusk == dusk;
                    let card = if active {
                        p.surface_accent(p.panel, false)
                    } else {
                        p.surface(p.panel, false)
                    };
                    choices = choices.child(
                        card.id(label)
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .gap_2()
                            .p_2()
                            .cursor_pointer()
                            .child(
                                gpui::img(visual::asset(file, fallback))
                                    .w_full()
                                    .h(px(140.))
                                    .object_fit(gpui::ObjectFit::Cover),
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .child(div().flex_1().font_weight(FontWeight::BOLD).child(label))
                                    .when(active, |d| d.child(icon("check", 15., p.accent))),
                            )
                            .on_click(cx.listener(move |s, _, _, cx| {
                                let mut v = s.prefs.clone();
                                v.dusk = dusk;
                                s.save(v);
                                cx.notify();
                            })),
                    );
                }
                div()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .w_full()
                    .min_w_0()
                    .child(Self::header(p, "Fondos y escenas", "Elige el fondo del lobby."))
                    .child(choices)
                    .child(p.muted(
                        "Eldervale conserva el ciclo original de día y noche de 80 segundos.",
                    ))
                    .into_any_element()
            }
            SettingsTab::Game => {
                let mut memory = div().flex().gap_2().flex_wrap();
                for mb in [1024, 2048, 4096, 6144, 8192] {
                    memory = memory.child(self.button(
                        cx,
                        format!("ram-{mb}"),
                        format!("{} GB", mb / 1024),
                        self.prefs.memory_mb == mb,
                        enabled,
                        move |s, _| {
                            let mut v = s.prefs.clone();
                            v.memory_mb = mb;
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
                    .child(Self::header(
                        p,
                        "Minecraft y Java",
                        "Ajusta la configuración global de lanzamiento.",
                    ))
                    .child(
                        p.panel()
                            .child(div().font_weight(FontWeight::BOLD).child("Memoria máxima"))
                            .child(memory),
                    )
                    .into_any_element()
            }
            SettingsTab::Console => self.activity(cx, p),
            SettingsTab::General => {
                let mut archived_card = p
                    .panel()
                    .child(div().font_weight(FontWeight::BOLD).child("Instancias archivadas"))
                    .child(p.muted(
                        "Las instancias archivadas se conservan íntegras en archived/ y pueden restaurarse.",
                    ))
                    .child(self.button(
                        cx,
                        "refresh-archived",
                        "Buscar archivadas",
                        false,
                        enabled,
                        |s, _| s.send(Command::ListArchived, false),
                    ));
                if !self.archived.is_empty() {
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
                                        .child(p.muted(format!(
                                            "{} · {}",
                                            arch.mc_version,
                                            arch.loader.label()
                                        ))),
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
                }
                div()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .w_full()
                    .min_w_0()
                    .child(Self::header(p, "General", "Configuración del launcher"))
                    .child(
                        p.panel()
                            .child(div().font_weight(FontWeight::BOLD).child("Ubicación de datos"))
                            .child(p.muted(self.path.clone()))
                            .child(div().child(self.button(
                                cx,
                                "open-profile",
                                "Abrir carpeta de datos",
                                false,
                                enabled,
                                |s, _| s.send(Command::OpenFolder(None), false),
                            ))),
                    )
                    .child(archived_card)
                    .into_any_element()
            }
            _ => div()
                .flex()
                .flex_col()
                .gap_3()
                .w_full()
                .min_w_0()
                .child(Self::header(p, self.settings_tab.label(), ""))
                .child(p.muted("Esta integración todavía no está disponible en GPUI."))
                .into_any_element(),
        };

        let advanced_on = self.prefs.advanced_mode;
        let adv_switch = div()
            .id("toggle-advanced-mode")
            .w(px(38.))
            .h(px(21.))
            .rounded_full()
            .bg(rgb(if advanced_on { p.accent } else { p.input }))
            .border_1()
            .border_color(rgb(p.border))
            .px(px(3.))
            .flex()
            .items_center()
            .when(advanced_on, |d| d.justify_end())
            .when(!advanced_on, |d| d.justify_start())
            .cursor_pointer()
            .child(
                div()
                    .size(px(13.))
                    .rounded_full()
                    .bg(rgb(if advanced_on { p.accent_fg } else { p.muted })),
            )
            .on_click(cx.listener(move |s, _, _, cx| {
                let mut v = s.prefs.clone();
                v.advanced_mode = !v.advanced_mode;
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
                    .child(p.muted("0.16.0 (gpui)"))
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
                            .child(body),
                    ),
            )
            .into_any_element()
    }

    fn appearance(&self, cx: &Context<Self>, p: Palette, enabled: bool) -> AnyElement {
        // Style cards with theme-aware proportional inner previews (zero overflow!).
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

        // Theme cards with exact moon / sun / monitor icons.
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
                            .border_color(rgb(if theme == Theme::Light { 0xcfd8e6 } else { 0x262c38 }))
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

        // Exact RC8 52-color accent palette with WCAG contrast checkmarks.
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

        let group = || {
            div()
                .w_full()
                .min_w_0()
                .bg(rgb(p.panel))
                .border_1()
                .border_color(rgb(p.border_subtle))
                .rounded(px(6.))
                .p(px(14.))
                .flex()
                .flex_col()
                .gap(px(10.))
        };

        div()
            .w_full()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(px(12.))
            .child(
                div()
                    .w_full()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(
                        div()
                            .text_size(px(18.))
                            .font_weight(FontWeight::BOLD)
                            .child("Apariencia"),
                    )
                    .child(p.muted(
                        "Estilo, color y legibilidad. Los cambios se aplican al instante y no modifican el rendimiento del juego.",
                    )),
            )
            .child(
                group()
                    .child(div().text_size(px(14.)).font_weight(FontWeight::BOLD).child("Estilo visual"))
                    .child(p.muted("Dos identidades completas. Tus mundos y ajustes se conservan."))
                    .child(styles),
            )
            .child(
                group()
                    .child(div().text_size(px(14.)).font_weight(FontWeight::BOLD).child("Temas"))
                    .child(themes),
            )
            .child(
                group()
                    .child(div().text_size(px(14.)).font_weight(FontWeight::BOLD).child("Color de acento"))
                    .child(accents),
            )
            .child(
                group()
                    .child(div().text_size(px(14.)).font_weight(FontWeight::BOLD).child("Organización del inicio"))
                    .child(toggles),
            )
            .into_any_element()
    }

    fn account_settings(&self, cx: &Context<Self>, p: Palette, enabled: bool) -> AnyElement {
        let mut account = p
            .panel()
            .child(
                div()
                    .font_weight(FontWeight::BOLD)
                    .child(format!("Cuenta activa · {}", self.account_name())),
            )
            .child(p.muted(
                "El inicio Microsoft se realiza en el navegador oficial; los tokens se conservan solo en memoria durante esta vista previa.",
            ));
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
                                        .child(div().flex_1().min_w_0().child(Input::new(&self.username).appearance(false))),
                                )
                                .child(self.button(
                                    cx,
                                    "save-account",
                                    "Usar nombre",
                                    false,
                                    enabled,
                                    |s, cx| {
                                        let name = s.username.read(cx).value().trim().to_owned();
                                        let mut v = s.prefs.clone();
                                        v.username = name.clone();
                                        v.ensure_account_listed(&name);
                                        s.save(v);
                                    },
                                )),
                        ),
                );
        }

        let mut list = p
            .panel()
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
                            let mut v = s.prefs.clone();
                            v.username = pick.clone();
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
            .gap_3()
            .child(Self::header(p, "Cuentas", "Gestiona tus sesiones de Minecraft."))
            .child(account)
            .child(list)
            .into_any_element()
    }
}
