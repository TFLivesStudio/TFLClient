//! Home lobby matching RC8 (`HomeView.tsx`, `HomeHero.tsx`, `launcher.css`, `pixel-reference.css`).
use super::{Launcher, Page, SettingsTab};
use crate::theme::Palette;
use crate::visual::{self, Frame, icon};
use gpui::{AnyElement, Context, FontWeight, StyledImage, div, px, rgb, rgba, prelude::*};

impl Launcher {
    fn feed_panel(p: Palette, name: &str, glyph: &'static str, action: Option<AnyElement>) -> gpui::Div {
        let mut header = div()
            .flex()
            .items_center()
            .gap_2()
            .h(px(38.))
            .flex_shrink_0()
            .px_3()
            .border_b_1()
            .border_color(rgb(p.border_subtle))
            .child(icon(glyph, 14., p.muted))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .text_size(px(12.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(p.secondary))
                    .whitespace_nowrap()
                    .overflow_hidden()
                    .child(name.to_owned()),
            );
        if let Some(btn) = action {
            header = header.child(btn);
        }
        p.surface(p.workspace, false)
            .flex()
            .flex_col()
            .overflow_hidden()
            .child(header)
    }

    pub(super) fn home(&self, cx: &Context<Self>, p: Palette, width: f32, height: f32) -> AnyElement {
        let selected = self
            .selected_instance()
            .filter(|i| i.extra.get("server_type").is_none_or(|v| v.is_null()));
        let show_feed = self.prefs.home_servers || self.prefs.home_activity || self.prefs.home_system;
        let feed_w = if width <= 930. {
            220.
        } else {
            (width * 0.235).clamp(220., 340.)
        };
        let hero_w = (width - 86. - 14. - if show_feed { feed_w + 12. } else { 0. }).max(320.);
        let backdrop: gpui::ImageSource = if !self.prefs.background_id.starts_with("animated:")
            && self.prefs.background_id != "static:dusk"
            && let Some(bg) = self
                .custom_backgrounds
                .iter()
                .find(|b| format!("custom:{}", b.id) == self.prefs.background_id)
        {
            bg.path.clone().into()
        } else if self.prefs.dusk {
            self.dusk_image
                .as_ref()
                .expect("dusk prepared before Home render")
                .clone()
                .into()
        } else {
            self.eldervale.image.clone().into()
        };

        // Window-size-independent hero framing:
        // The fixed Home character ALWAYS spans from just below the user tag
        // down behind the Play button (Play button slightly overlaps the feet!).
        let top_bar_h = if height <= 635. { 44. } else { 58. };
        let quick_h = if self.prefs.home_quick { 70. } else { 22. };
        let play_h = (height * 0.092).clamp(56., 74.);
        let detail_pill_h = 26.;
        let name_size = (width * 0.028).clamp(23., 36.);
        let name_top_pad = ((height - top_bar_h - 14.) * 0.13).clamp(22., 130.);
        let name_block_h = name_top_pad + name_size * 1.15 + 8.;
        let stage_h = (height - top_bar_h - 14.).max(260.);
        let char_top = name_block_h + 2.;
        // Let the character bottom extend slightly past the top of the Play bar so Play overlaps the feet.
        let char_bottom_reserve = quick_h + play_h * 0.65;
        let char_h = (stage_h - char_top - char_bottom_reserve).max(160.);
        let char_w = char_h * (crate::character::CHAR_W as f32 / crate::character::CHAR_H as f32);

        // Split Play + Picker bar matching RC8 pixel/modern geometry.
        let play_bar_w = (hero_w * 0.72).clamp(280., 386.);
        let mut play = div()
            .relative()
            .w(px(play_bar_w))
            .flex_shrink_0()
            .flex()
            .flex_col()
            .items_end();

        if let Some(i) = selected {
            let can_play = i.is_supported() && !self.busy && self.ready;
            let version = i.mc_version.clone();
            let copy = if self.busy {
                self.t("Preparando…", "Preparing…")
            } else {
                format!("{} {}", self.t("Jugar", "Play"), version)
            };
            let detail = visual::surface(
                p.pixel,
                if p.pixel { 0x292d3c } else { 0x1b2434 },
                Frame {
                    edge: if p.pixel { 0x080b12 } else { 0x3b4963 },
                    high: 0x555b62,
                    low: 0x1a1e2a,
                },
                false,
                4.,
            )
            .id("deck-game-details")
            .flex()
            .items_center()
            .gap_1()
            .h(px(detail_pill_h))
            .px_2()
            .mb(if p.pixel { px(-1.) } else { px(4.) })
            .text_color(rgb(0xeef1f6))
            .cursor_pointer()
            .hover(|s| s.bg(rgb(0x3a4152)))
            .child(icon("boxes", 14., 0xeef1f6))
            .child(
                div()
                    .text_size(px(12.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .whitespace_nowrap()
                    .child(i.name.clone()),
            )
            .on_click(cx.listener(|s, _, _, cx| {
                s.open_manage();
                cx.notify();
            }));

            let key_bg = if p.pixel { 0xe7e9ee } else { 0xeff4fa };
            let picker_bg = if p.pixel { 0xd9dce1 } else { 0xdee8f2 };
            let key_content = div()
                .id("home-play")
                .relative()
                .flex_1()
                .h_full()
                .flex()
                .items_center()
                .gap(px(18.))
                .px(px(20.))
                .text_color(rgb(0x080c15))
                .opacity(if can_play { 1. } else { 0.72 })
                .child(visual::play_key_left(p.pixel, key_bg))
                .child(div().relative().child(icon("play", 24., 0x080c15)))
                .child(
                    div()
                        .relative()
                        .flex()
                        .flex_col()
                        .min_w_0()
                        .child(
                            div()
                                .text_size(px((width * 0.0175).clamp(18., 23.)))
                                .font_weight(FontWeight::BOLD)
                                .line_height(px(24.))
                                .whitespace_nowrap()
                                .child(copy),
                        )
                        .child(
                            div()
                                .text_size(px(13.))
                                .text_color(rgb(0x283548))
                                .whitespace_nowrap()
                                .child(format!("{} {}", i.loader.label(), version)),
                        ),
                );
            let key = if can_play {
                key_content
                    .cursor_pointer()
                    .hover(|s| s.opacity(0.92))
                    .on_click(cx.listener(|s, _, _, cx| {
                        s.launch_selected();
                        cx.notify();
                    }))
                    .into_any_element()
            } else {
                key_content.into_any_element()
            };

            let picker_btn = div()
                .id("home-picker")
                .relative()
                .w(px((play_bar_w * 0.20).clamp(54., 74.)))
                .h_full()
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .hover(|s| s.opacity(0.9))
                .child(visual::play_key_right(p.pixel, picker_bg))
                .child(div().relative().child(icon("switch", 19., 0x0c1019)))
                .on_click(cx.listener(|s, _, _, cx| {
                    s.picker = !s.picker;
                    cx.notify();
                }));

            play = play
                .child(detail)
                .child(div().flex().w_full().h(px(play_h)).child(key).child(picker_btn));
        } else {
            play = play.child(
                visual::surface(
                    p.pixel,
                    0xeff4fa,
                    Frame {
                        edge: if p.pixel { 0x080b12 } else { 0xd4dfee },
                        high: 0xffffff,
                        low: 0xa2a8b5,
                    },
                    true,
                    5.,
                )
                .id("home-first")
                .w_full()
                .h(px(62.))
                .flex()
                .items_center()
                .justify_center()
                .gap_3()
                .text_color(rgb(0x080c15))
                .cursor_pointer()
                .child(icon("plus", 22., 0x080c15))
                .child(
                    div()
                        .font_weight(FontWeight::BOLD)
                        .text_size(px(19.))
                        .child(self.t("Abrir Biblioteca", "Open Library")),
                )
                .on_click(cx.listener(|s, _, _, cx| {
                    s.choose(Page::Library);
                    cx.notify();
                })),
            );
        }

        // Authentic Minecraft translucent nametag so the background clearly shows through.
        let uname = self.account_name().to_owned();
        let nametag = div()
            .flex_shrink_0()
            .pt(px(name_top_pad))
            .pb(px(2.))
            .flex()
            .justify_center()
            .child(
                div()
                    .relative()
                    .px(px(12.))
                    .py(px(3.))
                    .bg(rgba(0x00000048))
                    .rounded(px(if p.pixel { 0. } else { 3. }))
                    .font_family("Monocraft")
                    .font_weight(FontWeight::NORMAL)
                    .text_size(px(name_size))
                    .line_height(px(name_size * 1.12))
                    .child(
                        div()
                            .relative()
                            .child(
                                div()
                                    .absolute()
                                    .top(px(2.))
                                    .left(px(2.))
                                    .text_color(rgba(0x0000007a))
                                    .child(uname.clone()),
                            )
                            .child(div().relative().text_color(rgb(0xffffff)).child(uname)),
                    ),
            );

        // Quick access bar matching RC8 Pixel and Modern with crisp Monocraft & real favicons.
        let quick_bar: AnyElement = if self.prefs.home_quick {
            let addresses: Vec<String> = if self.visual_fixture {
                vec![
                    "mc.hypixel.net".into(),
                    "play.wynncraft.com".into(),
                    "mc.universocraft.com".into(),
                    "play.mccisland.net".into(),
                ]
            } else if !self.prefs.favorite_servers.is_empty() {
                self.prefs
                    .favorite_servers
                    .iter()
                    .take(4)
                    .map(|s| s.address.clone())
                    .collect()
            } else {
                vec![
                    "mc.hypixel.net".into(),
                    "play.wynncraft.com".into(),
                    "mc.universocraft.com".into(),
                    "mc.hycraft.us".into(),
                ]
            };
            let max_show = if hero_w < 520. { 2 } else if hero_w < 600. { 3 } else { 4 };
            let compact_addr = hero_w < 780.;
            let truncate_addr = |addr: &str| -> String {
                if !compact_addr || addr.chars().count() <= 11 {
                    addr.to_owned()
                } else {
                    let prefix: String = addr.chars().take(10).collect();
                    format!("{prefix}…")
                }
            };
            let mut row = visual::surface(
                p.pixel,
                p.quick_bg,
                Frame {
                    edge: p.quick_border,
                    high: 0x3b4d6e,
                    low: 0x050810,
                },
                false,
                5.,
            )
            .flex()
            .items_center()
            .justify_center()
            .gap(px(if p.pixel { 10. } else { 6. }))
            .h(px(42.))
            .px(px(12.))
            .max_w(px(hero_w - 20.));

            row = row.child(
                div()
                    .font_family(if p.pixel { "Monocraft" } else { "Inter" })
                    .text_size(px(if p.pixel { 11.5 } else { 9.5 }))
                    .font_weight(if p.pixel {
                        FontWeight::NORMAL
                    } else {
                        FontWeight::SEMIBOLD
                    })
                    .text_color(rgb(if p.pixel {
                        crate::theme::mix_rgb(p.accent, p.text, 0.16)
                    } else {
                        p.accent
                    }))
                    .whitespace_nowrap()
                    .flex_shrink_0()
                    .child(self.t("Acceso rápido", "Quick play").to_uppercase()),
            );

            for (idx, addr) in addresses.into_iter().take(max_show).enumerate() {
                let display = truncate_addr(&addr);
                let fav_icon: AnyElement = if let Some(st) =
                    self.server_pings.get(&addr.to_ascii_lowercase())
                    && let Some(img) = &st.favicon
                {
                    gpui::img(img.clone())
                        .size(px(13.))
                        .object_fit(gpui::ObjectFit::Contain)
                        .into_any_element()
                } else {
                    icon("globe", 12., if p.pixel { 0x9da7ba } else { 0x9de6da }).into_any_element()
                };
                let chip = if p.pixel {
                    div()
                        .id(gpui::SharedString::from(format!("quick-{idx}")))
                        .flex()
                        .items_center()
                        .gap_1()
                        .px_1()
                        .cursor_pointer()
                        .hover(|s| s.opacity(0.82))
                        .child(fav_icon)
                        .child(
                            div()
                                .text_size(px(10.5))
                                .text_color(rgb(0xc6cbd6))
                                .whitespace_nowrap()
                                .child(display),
                        )
                        .on_click(cx.listener(|s, _, _, cx| {
                            s.choose(Page::Servers);
                            cx.notify();
                        }))
                        .into_any_element()
                } else {
                    div()
                        .id(gpui::SharedString::from(format!("quick-{idx}")))
                        .flex()
                        .items_center()
                        .gap_1()
                        .h(px(26.))
                        .px(px(8.))
                        .rounded(px(4.))
                        .bg(rgb(p.quick_pill_bg))
                        .border_1()
                        .border_color(rgb(p.quick_pill_border))
                        .cursor_pointer()
                        .hover(|s| s.bg(rgb(0x26354d)))
                        .child(fav_icon)
                        .child(
                            div()
                                .text_size(px(10.5))
                                .text_color(rgb(0xe5eaf4))
                                .whitespace_nowrap()
                                .child(display),
                        )
                        .on_click(cx.listener(|s, _, _, cx| {
                            s.choose(Page::Servers);
                            cx.notify();
                        }))
                        .into_any_element()
                };
                row = row.child(chip);
            }

            div()
                .flex_shrink_0()
                .pt(px(17.))
                .pb(px(19.))
                .flex()
                .justify_center()
                .child(row)
                .into_any_element()
        } else {
            div().h(px(22.)).flex_shrink_0().into_any_element()
        };

        let mut stage = div()
            .relative()
            .flex_1()
            .min_w_0()
            .h_full()
            .overflow_hidden()
            .border_1()
            .border_color(rgb(if p.pixel { p.frame.edge } else { if p.light { 0x9eb0c8 } else { 0x364052 } }))
            .rounded(px(if p.pixel { 0. } else { 6. }))
            .bg(rgb(0x1b2e4b))
            .child(
                gpui::img(backdrop)
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full()
                    .object_fit(gpui::ObjectFit::Cover),
            )
            .child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full()
                    .bg(rgba(0x101b3622)),
            )
            // Fixed Home character layered BEHIND the Play button, spanning from below nametag to behind feet.
            .child(
                div()
                    .absolute()
                    .left_0()
                    .right_0()
                    .top(px(char_top))
                    .bottom(px(char_bottom_reserve))
                    .flex()
                    .items_end()
                    .justify_center()
                    .child(
                        gpui::img(self.character.home_image.clone())
                            .h(px(char_h))
                            .w(px(char_w))
                            .object_fit(gpui::ObjectFit::Contain),
                    ),
            )
            .child(
                div()
                    .relative()
                    .size_full()
                    .flex()
                    .flex_col()
                    .items_center()
                    .child(nametag)
                    .child(div().flex_1())
                    .child(play)
                    .child(quick_bar),
            );

        if self.picker && selected.is_some() {
            let mut choices = p
                .panel()
                .id("home-picker-menu")
                .absolute()
                .bottom(px(if self.prefs.home_quick { 142. } else { 102. }))
                .left_1_2()
                .w(px(280.))
                .max_h(px(240.))
                .overflow_y_scroll()
                .child(
                    div()
                        .text_size(px(12.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(p.muted))
                        .child(self.t("Elegir instancia", "Choose instance")),
                );
            for instance in self
                .instances
                .iter()
                .filter(|i| i.extra.get("server_type").is_none_or(|v| v.is_null()))
            {
                let name = instance.name.clone();
                let is_sel = self.selected.as_deref() == Some(name.as_str());
                choices = choices.child(self.button(
                    cx,
                    format!("picker-{}", instance.uuid),
                    name.clone(),
                    is_sel,
                    true,
                    move |s, _| {
                        s.selected = Some(name.clone());
                        s.picker = false;
                    },
                ));
            }
            stage = stage.child(choices);
        }

        let mut home = div().size_full().flex().gap(px(12.)).child(stage);

        if show_feed {
            let mut feed = div()
                .id("home-feed")
                .w(px(feed_w))
                .flex_shrink_0()
                .h_full()
                .flex()
                .flex_col()
                .gap(px(10.))
                .overflow_y_scroll();

            if self.prefs.home_servers {
                let arrow_btn = div()
                    .id("feed-servers-open")
                    .cursor_pointer()
                    .p_1()
                    .hover(|s| s.opacity(0.75))
                    .child(icon("arrow", 13., p.muted))
                    .on_click(cx.listener(|s, _, _, cx| {
                        s.choose(Page::Servers);
                        cx.notify();
                    }))
                    .into_any_element();
                let contents: AnyElement = if self.visual_fixture {
                    div()
                        .p_3()
                        .flex()
                        .items_center()
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .flex()
                                .flex_col()
                                .child(
                                    div()
                                        .text_size(px(12.5))
                                        .font_weight(FontWeight::BOLD)
                                        .child("Nuestra comunidad"),
                                )
                                .child(p.muted("play.example.test")),
                        )
                        .child(icon("right", 14., p.muted))
                        .into_any_element()
                } else if !self.prefs.favorite_servers.is_empty() {
                    let mut list = div().flex().flex_col();
                    for srv in self.prefs.favorite_servers.iter().take(3) {
                        list = list.child(
                            div()
                                .px_3()
                                .py_2()
                                .border_b_1()
                                .border_color(rgb(p.border_subtle))
                                .flex()
                                .items_center()
                                .child(
                                    div()
                                        .flex_1()
                                        .min_w_0()
                                        .flex()
                                        .flex_col()
                                        .child(
                                            div()
                                                .text_size(px(12.5))
                                                .font_weight(FontWeight::BOLD)
                                                .child(srv.name.clone()),
                                        )
                                        .child(p.muted(srv.address.clone())),
                                )
                                .child(icon("right", 13., p.muted)),
                        );
                    }
                    list.into_any_element()
                } else {
                    div()
                        .flex_1()
                        .flex()
                        .items_center()
                        .justify_center()
                        .p_3()
                        .child(
                            div()
                                .id("feed-add-server")
                                .flex()
                                .items_center()
                                .gap_1()
                                .text_size(px(12.))
                                .text_color(rgb(p.muted))
                                .cursor_pointer()
                                .hover(|s| s.text_color(rgb(p.text)))
                                .child(self.t("Añadir un servidor", "Add a server"))
                                .child(icon("right", 13., p.muted))
                                .on_click(cx.listener(|s, _, _, cx| {
                                    s.choose(Page::Servers);
                                    cx.notify();
                                })),
                        )
                        .into_any_element()
                };
                feed = feed.child(
                    Self::feed_panel(p, &self.t("Mis servidores", "My servers"), "globe", Some(arrow_btn))
                        .flex_1()
                        .min_h(px(108.))
                        .child(contents),
                );
            }

            if self.prefs.home_activity {
                let arrow_btn = div()
                    .id("feed-activity-open")
                    .cursor_pointer()
                    .p_1()
                    .hover(|s| s.opacity(0.75))
                    .child(icon("arrow", 13., p.muted))
                    .on_click(cx.listener(|s, _, _, cx| {
                        s.choose(Page::Library);
                        cx.notify();
                    }))
                    .into_any_element();
                let mut activity = Self::feed_panel(
                    p,
                    &self.t("Actividad reciente", "Recent activity"),
                    "history",
                    Some(arrow_btn),
                );
                if let Some(i) = self.instances.iter().find(|i| i.last_played > 0) {
                    activity = activity.child(
                        div()
                            .p_3()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(self.instance_mark(i, p, 28.))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .text_size(px(12.5))
                                    .font_weight(FontWeight::BOLD)
                                    .overflow_hidden()
                                    .whitespace_nowrap()
                                    .child(i.name.clone()),
                            )
                            .child(
                                div()
                                    .flex_shrink_0()
                                    .text_size(px(10.5))
                                    .text_color(rgb(p.muted))
                                    .whitespace_nowrap()
                                    .child(format!("{} · {} min", i.mc_version, i.play_time_secs / 60)),
                            ),
                    );
                } else {
                    activity = activity.child(
                        div()
                            .p_3()
                            .child(p.muted(self.t(
                                "Aquí aparecerán tus sesiones.",
                                "Your sessions will appear here.",
                            ))),
                    );
                }
                feed = feed.child(activity);
            }

            if self.prefs.home_system {
                let mut specs = div().w_full().p_3().flex().flex_col().gap(px(8.));
                let mem_label = self.t("Memoria", "Memory");
                let disk_label = self.t("Disco", "Disk");
                let data = if self.visual_fixture {
                    vec![
                        ("cpu", "CPU".to_owned(), "Synthetic test CPU".to_owned()),
                        ("monitor", "GPU".to_owned(), "Synthetic test GPU".to_owned()),
                        ("memory", mem_label, "8.0 GiB / 16 GiB".to_owned()),
                        ("hard-drive", disk_label, "120 GiB / 500 GiB".to_owned()),
                    ]
                } else {
                    let gib = |v: f32| {
                        if v < 10. {
                            format!("{v:.1} GiB")
                        } else {
                            format!("{v:.0} GiB")
                        }
                    };
                    let unknown = || self.t("No disponible", "Unavailable");
                    if let Some(status) = &self.hardware {
                        let gpu = status
                            .gpu_adapters
                            .iter()
                            .take(2)
                            .map(|g| g.name.as_str())
                            .collect::<Vec<_>>()
                            .join(" / ");
                        let memory = if status.ram_total_mb > 0 {
                            format!(
                                "{} / {}",
                                gib(status.ram_available_mb as f32 / 1024.),
                                gib(status.ram_total_mb as f32 / 1024.)
                            )
                        } else {
                            unknown()
                        };
                        let disk = match (status.disk_free_gb, status.disk_total_gb) {
                            (Some(a), Some(b)) => format!("{} / {}", gib(a), gib(b)),
                            _ => unknown(),
                        };
                        vec![
                            ("cpu", "CPU".to_owned(), status.cpu_model.clone().unwrap_or_else(unknown)),
                            ("monitor", "GPU".to_owned(), if gpu.is_empty() { unknown() } else { gpu }),
                            ("memory", mem_label, memory),
                            ("hard-drive", disk_label, disk),
                        ]
                    } else {
                        let value = if self.hardware_loaded {
                            self.t("No disponible", "Unavailable")
                        } else {
                            self.t("Cargando…", "Loading…")
                        };
                        vec![
                            ("cpu", "CPU".to_owned(), value.clone()),
                            ("monitor", "GPU".to_owned(), value.clone()),
                            ("memory", mem_label, value.clone()),
                            ("hard-drive", disk_label, value),
                        ]
                    }
                };
                for (glyph, label, value) in data {
                    specs = specs.child(
                        div()
                            .w_full()
                            .flex()
                            .items_center()
                            .gap_2()
                            .flex_shrink_0()
                            .child(icon(glyph, 14., p.muted))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .flex()
                                    .flex_col()
                                    .gap(px(1.))
                                    .child(
                                        div()
                                            .w_full()
                                            .text_size(px(10.5))
                                            .line_height(px(14.))
                                            .text_color(rgb(p.muted))
                                            .whitespace_nowrap()
                                            .overflow_hidden()
                                            .child(label),
                                    )
                                    .child(
                                        div()
                                            .w_full()
                                            .text_size(px(11.5))
                                            .line_height(px(15.))
                                            .text_color(rgb(p.text))
                                            .overflow_hidden()
                                            .whitespace_nowrap()
                                            .child(value),
                                    ),
                            ),
                    );
                }
                feed = feed.child(
                    Self::feed_panel(
                        p,
                        &self.t("Información del equipo", "System status"),
                        "cpu",
                        None,
                    )
                    .flex_shrink_0()
                    .child(specs),
                );
            }

            feed = feed.child(
                p.surface(p.elevated, true)
                    .id("home-config")
                    .h(px(36.))
                    .flex_shrink_0()
                    .flex()
                    .items_center()
                    .justify_center()
                    .gap_2()
                    .text_size(px(12.))
                    .text_color(rgb(p.text))
                    .cursor_pointer()
                    .hover(|s| s.opacity(0.88))
                    .child(icon("sliders", 14., p.muted))
                    .child(self.t("Personalizar inicio", "Customize home"))
                    .on_click(cx.listener(|s, _, _, cx| {
                        s.settings_tab = SettingsTab::Appearance;
                        s.choose(Page::Settings);
                        cx.notify();
                    })),
            );
            home = home.child(feed);
        }

        home.into_any_element()
    }
}
