//! Overlays: Command Palette (Ctrl+K), Account dropdown menu, and unified
//! RIGHT-docked Notifications + Activity sidebar drawer (allows multitasking).
//! Uses sibling backdrop + card containers so inner button clicks NEVER trigger backdrop close.
use super::{Launcher, NoticeKind, Page, SettingsTab};
use crate::backend::Command;
use crate::theme::Palette;
use crate::visual::icon;
use gpui::{
    AnyElement, Context, FontWeight, MouseButton, SharedString, div, px, rgb, rgba, prelude::*,
};
use gpui_component::input::Input;

impl Launcher {
    pub(super) fn command_palette_overlay(
        &self,
        cx: &Context<Self>,
        p: Palette,
    ) -> AnyElement {
        let q = self.palette_query.read(cx).value().trim().to_lowercase();
        let mut items: Vec<(String, String, &'static str, Box<dyn Fn(&mut Self) + 'static>)> =
            Vec::new();

        for inst in &self.instances {
            let name = inst.name.clone();
            let hint = if inst.is_server() {
                format!("{} · {}", self.t("Servidor", "Server"), inst.mc_version)
            } else {
                format!("{} · {}", inst.mc_version, inst.loader.label())
            };
            let is_srv = inst.is_server();
            items.push((
                inst.name.clone(),
                hint,
                if is_srv { "server" } else { "boxes" },
                Box::new(move |s: &mut Self| {
                    s.selected = Some(name.clone());
                    s.open_manage();
                    if is_srv {
                        s.send(Command::ReadServerProperties(name.clone()), false);
                    }
                    s.command_palette_open = false;
                }),
            ));
        }
        items.push((
            self.t("Ir a Jugar", "Play"),
            self.t("Inicio", "Home"),
            "gamepad",
            Box::new(|s: &mut Self| {
                s.choose(Page::Home);
                s.command_palette_open = false;
            }),
        ));
        items.push((
            self.t("Biblioteca", "Library"),
            self.t("Instancias", "Instances"),
            "boxes",
            Box::new(|s: &mut Self| {
                s.choose(Page::Library);
                s.command_palette_open = false;
            }),
        ));
        items.push((
            self.t("Crear instancia", "Create instance"),
            "TFL Selection / Modpack".into(),
            "plus",
            Box::new(|s: &mut Self| {
                s.open_create_chooser();
                s.command_palette_open = false;
            }),
        ));
        items.push((
            "TFL Selection".into(),
            self.t("Clientes preparados por TFL", "Clients curated by TFL"),
            "logo",
            Box::new(|s: &mut Self| {
                s.open_tfl_selection();
                s.command_palette_open = false;
            }),
        ));
        items.push((
            self.t("Crear servidor", "Create server"),
            self.t("Servidores", "Servers"),
            "server",
            Box::new(|s: &mut Self| {
                s.choose(Page::Servers);
                s.open_create_server();
                s.command_palette_open = false;
            }),
        ));
        items.push((
            self.t("Servidores", "Servers"),
            self.t("Públicos", "Public"),
            "globe-2",
            Box::new(|s: &mut Self| {
                s.choose(Page::Servers);
                s.command_palette_open = false;
            }),
        ));
        items.push((
            self.t("Personaje", "Character"),
            "Studio".into(),
            "shirt",
            Box::new(|s: &mut Self| {
                s.choose(Page::Studio);
                s.command_palette_open = false;
            }),
        ));
        items.push((
            self.t("Apariencia", "Appearance"),
            self.t("Configuración", "Settings"),
            "settings",
            Box::new(|s: &mut Self| {
                s.settings_tab = SettingsTab::Appearance;
                s.choose(Page::Settings);
                s.command_palette_open = false;
            }),
        ));
        items.push((
            self.t("Notificaciones y actividad", "Notifications & activity"),
            self.t("Panel lateral", "Side panel"),
            "bell",
            Box::new(|s: &mut Self| {
                s.activity_drawer_open = true;
                s.unread_notices = 0;
                s.command_palette_open = false;
            }),
        ));

        let filtered: Vec<_> = items
            .into_iter()
            .filter(|(label, hint, _, _)| {
                q.is_empty()
                    || label.to_lowercase().contains(&q)
                    || hint.to_lowercase().contains(&q)
            })
            .collect();

        let mut list = div()
            .id("palette-items")
            .flex()
            .flex_col()
            .gap_1()
            .max_h(px(300.))
            .overflow_y_scroll();

        if filtered.is_empty() {
            list = list.child(
                div()
                    .p_4()
                    .text_color(rgb(p.muted))
                    .child(self.t("Sin resultados.", "No results")),
            );
        } else {
            for (idx, (label, hint, glyph, action)) in filtered.into_iter().enumerate() {
                list = list.child(
                    div()
                        .id(SharedString::from(format!("pal-{idx}")))
                        .px_3()
                        .py_2()
                        .rounded(px(4.))
                        .flex()
                        .items_center()
                        .gap_3()
                        .cursor_pointer()
                        .hover(move |s| s.bg(rgb(p.elevated)))
                        .child(icon(glyph, 15., p.accent))
                        .child(
                            div()
                                .flex_1()
                                .text_size(px(13.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .child(label),
                        )
                        .child(p.muted(hint))
                        .on_click(cx.listener(move |s, _, _, cx| {
                            action(s);
                            cx.notify();
                        })),
                );
            }
        }

        // Sibling backdrop + card so inner clicks never close prematurely.
        div()
            .id("command-palette-root")
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .child(
                div()
                    .id("command-palette-backdrop")
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full()
                    .bg(rgba(0x050914aa))
                    .on_click(cx.listener(|s, _, _, cx| {
                        s.command_palette_open = false;
                        cx.notify();
                    })),
            )
            .child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full()
                    .flex()
                    .items_start()
                    .justify_center()
                    .pt(px(90.))
                    .child(
                        p.surface(p.workspace, false)
                            .id("command-palette-card")
                            .w(px(520.))
                            .p_3()
                            .flex()
                            .flex_col()
                            .gap_2()
                            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                            .child(
                                p.surface(p.input, false)
                                    .h(px(38.))
                                    .px_3()
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .child(icon("search", 15., p.muted))
                                    .child(
                                        div()
                                            .flex_1()
                                            .min_w_0()
                                            .child(Input::new(&self.palette_query).appearance(false)),
                                    )
                                    .child(
                                        div()
                                            .id("pal-close")
                                            .px_2()
                                            .py(px(2.))
                                            .rounded(px(3.))
                                            .bg(rgb(p.elevated))
                                            .text_size(px(10.5))
                                            .text_color(rgb(p.muted))
                                            .cursor_pointer()
                                            .child("Esc")
                                            .on_click(cx.listener(|s, _, _, cx| {
                                                s.command_palette_open = false;
                                                cx.notify();
                                            })),
                                    ),
                            )
                            .child(list),
                    ),
            )
            .into_any_element()
    }

    pub(super) fn account_menu_overlay(&self, cx: &Context<Self>, p: Palette) -> AnyElement {
        let account_type = if self.microsoft.is_some() {
            "Microsoft".into()
        } else {
            self.t("Cuenta offline", "Offline account")
        };
        let menu = p
            .surface(p.workspace, false)
            .id("account-flyout")
            .w(px(220.))
            .p_2()
            .flex()
            .flex_col()
            .gap_1()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(
                div()
                    .px_2()
                    .py_2()
                    .mb_1()
                    .border_b_1()
                    .border_color(rgb(p.border_subtle))
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .font_weight(FontWeight::BOLD)
                            .text_size(px(13.))
                            .child(self.account_name().to_owned()),
                    )
                    .child(p.muted(account_type)),
            )
            .child(
                div()
                    .id("acc-menu-manage")
                    .px_2()
                    .py_2()
                    .rounded(px(4.))
                    .flex()
                    .items_center()
                    .gap_2()
                    .text_size(px(12.5))
                    .cursor_pointer()
                    .hover(move |s| s.bg(rgb(p.elevated)))
                    .child(icon("users", 15., p.muted))
                    .child(self.t("Gestionar cuentas", "Accounts"))
                    .on_click(cx.listener(|s, _, _, cx| {
                        s.account_menu_open = false;
                        s.settings_tab = SettingsTab::Accounts;
                        s.choose(Page::Settings);
                        cx.notify();
                    })),
            )
            .child(
                div()
                    .id("acc-menu-studio")
                    .px_2()
                    .py_2()
                    .rounded(px(4.))
                    .flex()
                    .items_center()
                    .gap_2()
                    .text_size(px(12.5))
                    .cursor_pointer()
                    .hover(move |s| s.bg(rgb(p.elevated)))
                    .child(icon("shirt", 15., p.muted))
                    .child(self.t("Personaje", "Character"))
                    .on_click(cx.listener(|s, _, _, cx| {
                        s.account_menu_open = false;
                        s.choose(Page::Studio);
                        cx.notify();
                    })),
            );

        div()
            .id("account-menu-root")
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .child(
                div()
                    .id("account-menu-backdrop")
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full()
                    .on_click(cx.listener(|s, _, _, cx| {
                        s.account_menu_open = false;
                        cx.notify();
                    })),
            )
            .child(
                div()
                    .absolute()
                    .top(px(58.))
                    .right(px(116.))
                    .child(menu),
            )
            .into_any_element()
    }

    /// Unified RIGHT-docked Notifications + Activity sidebar drawer (360px wide, never fullscreen).
    pub(super) fn activity_drawer_overlay(
        &self,
        cx: &Context<Self>,
        p: Palette,
        top_h: f32,
    ) -> AnyElement {
        let running_servers: Vec<String> = self
            .server_status
            .iter()
            .filter_map(|(k, st)| st.0.then(|| k.clone()))
            .collect();

        let mut active_sec = div().flex().flex_col().gap_2();
        let has_active = self.busy || self.running.is_some()
            || !self.modrinth_installs.is_empty() || !running_servers.is_empty();
        if !has_active {
            active_sec = active_sec.child(
                p.surface(p.panel, false)
                    .p_3()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(icon("check", 14., p.muted))
                    .child(p.muted(self.t(
                        "Sin tareas activas en este momento.",
                        "No active tasks right now.",
                    ))),
            );
        } else {
            for (key, title) in &self.modrinth_installs {
                active_sec = active_sec.child(
                    p.surface(p.panel, false).p_3().flex().flex_col().gap_1()
                        .child(div().font_weight(FontWeight::SEMIBOLD).child(title.clone()))
                        .child(p.muted(format!("Modrinth · {} · {}", key.instance, key.kind.label()))),
                );
            }
            if self.busy || self.running.is_some() {
                let mut card = p
                    .surface(p.panel, false)
                    .p_3()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(
                                div()
                                    .size(px(8.))
                                    .rounded_full()
                                    .bg(rgb(if self.error {
                                        p.error
                                    } else if self.running.is_some() {
                                        0x22c55e
                                    } else {
                                        p.accent
                                    })),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .font_weight(FontWeight::BOLD)
                                    .text_size(px(12.5))
                                    .overflow_hidden()
                                    .whitespace_nowrap()
                                    .child(self.status.clone()),
                            ),
                    );
                if let Some((cur, tot)) = self.progress {
                    let frac = if tot == 0 {
                        0.0
                    } else {
                        (cur as f32 / tot as f32).clamp(0.0, 1.0)
                    };
                    card = card.child(
                        div()
                            .h(px(4.))
                            .w_full()
                            .bg(rgb(p.border))
                            .child(div().h(px(4.)).bg(rgb(p.accent)).w(gpui::relative(frac))),
                    );
                }
                let mut actions = div().flex().items_center().gap_2();
                if self.preparing_game {
                    actions = actions.child(self.button(
                        cx,
                        "drawer-cancel-prep",
                        if self.cancel_requested {
                            self.t("Cancelando…", "Cancelling…")
                        } else {
                            self.t("Cancelar", "Cancel")
                        },
                        false,
                        !self.cancel_requested,
                        |s, _| s.cancel_preparation(),
                    ));
                }
                if self.running.is_some() {
                    actions = actions.child(self.button(
                        cx,
                        "drawer-stop-game",
                        self.t("Detener", "Stop"),
                        false,
                        true,
                        |s, _| {
                            s.running = None;
                            s.send(Command::Stop, false);
                        },
                    ));
                }
                actions = actions.child(self.button(
                    cx,
                    "drawer-toggle-console",
                    if self.drawer_show_console {
                        self.t("Ocultar consola", "Hide console")
                    } else {
                        self.t("Ver consola", "Show console")
                    },
                    false,
                    true,
                    |s, _| s.drawer_show_console = !s.drawer_show_console,
                ));
                card = card.child(actions);
                if self.drawer_show_console {
                    let mut log = div()
                        .id("drawer-console-scroll")
                        .max_h(px(150.))
                        .overflow_y_scroll()
                        .bg(rgb(p.input))
                        .p_2()
                        .rounded(px(4.))
                        .flex()
                        .flex_col()
                        .gap(px(2.));
                    if self.logs.is_empty() {
                        log = log.child(p.muted(self.t(
                            "Sin salida de consola todavía.",
                            "No console output yet.",
                        )));
                    } else {
                        for line in self.logs.iter().rev().take(40).rev() {
                            log = log.child(
                                div()
                                    .text_size(px(10.5))
                                    .text_color(rgb(p.secondary))
                                    .child(line.clone()),
                            );
                        }
                    }
                    card = card.child(log);
                }
                active_sec = active_sec.child(card);
            }

            for (idx, srv_name) in running_servers.into_iter().enumerate() {
                let n = srv_name.clone();
                active_sec = active_sec.child(
                    p.surface(p.panel, false)
                        .p_3()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(icon("server", 15., 0x22c55e))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .flex()
                                .flex_col()
                                .child(
                                    div()
                                        .font_weight(FontWeight::BOLD)
                                        .overflow_hidden()
                                        .whitespace_nowrap()
                                        .child(srv_name),
                                )
                                .child(p.muted(self.t("Servidor en línea", "Server online"))),
                        )
                        .child(self.button(
                            cx,
                            SharedString::from(format!("drawer-stop-srv-{idx}")),
                            self.t("Detener", "Stop"),
                            false,
                            true,
                            move |s, _| s.send(Command::StopServer(n.clone()), false),
                        )),
                );
            }
        }

        let mut history = div().flex().flex_col().gap_2();
        if self.notifications.is_empty() {
            history = history.child(
                p.surface(p.panel, false)
                    .p_3()
                    .child(p.muted(self.t("No hay avisos recientes.", "No recent notices."))),
            );
        } else {
            for (idx, n) in self.notifications.iter().enumerate() {
                let (glyph, color) = match n.kind {
                    NoticeKind::Success => ("check", 0x22c55e),
                    NoticeKind::Error => ("x", p.error),
                    NoticeKind::Info => ("bell", p.accent),
                };
                history = history.child(
                    p.surface(p.panel, false)
                        .id(SharedString::from(format!("notice-{idx}")))
                        .p_3()
                        .flex()
                        .items_start()
                        .gap_2()
                        .child(div().pt(px(2.)).child(icon(glyph, 14., color)))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .flex()
                                .flex_col()
                                .gap(px(2.))
                                .child(
                                    div()
                                        .text_size(px(12.))
                                        .font_weight(FontWeight::BOLD)
                                        .child(n.title.clone()),
                                )
                                .child(
                                    div()
                                        .text_size(px(11.5))
                                        .text_color(rgb(p.muted))
                                        .child(n.message.clone()),
                                ),
                        ),
                );
            }
        }

        div()
            .id("activity-drawer-shell")
            .absolute()
            .top(px(top_h))
            .right_0()
            .bottom_0()
            .w(px(360.))
            .bg(rgb(p.workspace))
            .border_l_1()
            .border_t_1()
            .border_color(rgb(p.border))
            .flex()
            .flex_col()
            .shadow_lg()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(
                div()
                    .h(px(48.))
                    .flex_shrink_0()
                    .px_4()
                    .border_b_1()
                    .border_color(rgb(p.border_subtle))
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .font_weight(FontWeight::BOLD)
                            .text_size(px(14.))
                            .child(icon("bell", 15., p.accent))
                            .child(self.t("Notificaciones y actividad", "Notifications & activity")),
                    )
                    .child(self.control(
                        cx,
                        "drawer-close",
                        icon("x", 14., p.text).into_any_element(),
                        false,
                        true,
                        |s, _| s.activity_drawer_open = false,
                    )),
            )
            .child(
                div()
                    .id("drawer-scroll")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .p_4()
                    .flex()
                    .flex_col()
                    .gap_4()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_2()
                            .child(
                                div()
                                    .text_size(px(11.))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(rgb(p.secondary))
                                    .child(self.t("En curso", "In progress").to_uppercase()),
                            )
                            .child(active_sec),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_2()
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .child(
                                        div()
                                            .text_size(px(11.))
                                            .font_weight(FontWeight::BOLD)
                                            .text_color(rgb(p.secondary))
                                            .child(self.t("Historial", "History").to_uppercase()),
                                    )
                                    .when(!self.notifications.is_empty(), |d| {
                                        d.child(self.button(
                                            cx,
                                            "drawer-clear-notices",
                                            self.t("Limpiar", "Clear"),
                                            false,
                                            true,
                                            |s, _| {
                                                s.notifications.clear();
                                                s.unread_notices = 0;
                                            },
                                        ))
                                    }),
                            )
                            .child(history),
                    ),
            )
            .into_any_element()
    }
}
