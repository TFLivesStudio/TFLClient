//! Overlays: Command Palette (Ctrl+K), Account dropdown menu, and Create Instance dialog.
use super::{Launcher, Page, SettingsTab};
use crate::theme::Palette;
use crate::visual::icon;
use gpui::{AnyElement, Context, FontWeight, SharedString, div, px, rgb, rgba, prelude::*};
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
            let hint = format!("{} · {}", inst.mc_version, inst.loader.label());
            items.push((
                inst.name.clone(),
                hint,
                "boxes",
                Box::new(move |s: &mut Self| {
                    s.selected = Some(name.clone());
                    s.open_manage();
                    s.command_palette_open = false;
                }),
            ));
        }
        items.push((
            "Ir a Jugar".into(),
            "Inicio".into(),
            "gamepad",
            Box::new(|s: &mut Self| {
                s.choose(Page::Home);
                s.command_palette_open = false;
            }),
        ));
        items.push((
            "Ir a Biblioteca".into(),
            "Instancias".into(),
            "boxes",
            Box::new(|s: &mut Self| {
                s.choose(Page::Library);
                s.command_palette_open = false;
            }),
        ));
        items.push((
            "Crear instancia".into(),
            "Acción".into(),
            "plus",
            Box::new(|s: &mut Self| {
                s.choose(Page::Create);
                s.command_palette_open = false;
            }),
        ));
        items.push((
            "Servidores".into(),
            "Favoritos".into(),
            "globe",
            Box::new(|s: &mut Self| {
                s.choose(Page::Servers);
                s.command_palette_open = false;
            }),
        ));
        items.push((
            "Personalizar personaje".into(),
            "Studio".into(),
            "shirt",
            Box::new(|s: &mut Self| {
                s.choose(Page::Studio);
                s.command_palette_open = false;
            }),
        ));
        items.push((
            "Configuración y apariencia".into(),
            "Ajustes".into(),
            "settings",
            Box::new(|s: &mut Self| {
                s.settings_tab = SettingsTab::Appearance;
                s.choose(Page::Settings);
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
                    .child("Sin resultados."),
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

        div()
            .id("command-palette-backdrop")
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .bg(rgba(0x050914aa))
            .flex()
            .items_start()
            .justify_center()
            .pt(px(90.))
            .on_click(cx.listener(|s, _, _, cx| {
                s.command_palette_open = false;
                cx.notify();
            }))
            .child(
                p.surface(p.workspace, false)
                    .id("command-palette-card")
                    .w(px(520.))
                    .p_3()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .on_click(|_, _, _| {})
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
            )
            .into_any_element()
    }

    pub(super) fn account_menu_overlay(&self, cx: &Context<Self>, p: Palette) -> AnyElement {
        let account_type = if self.microsoft.is_some() {
            "Microsoft"
        } else {
            "Cuenta offline"
        };
        let menu = p
            .surface(p.workspace, false)
            .id("account-flyout")
            .w(px(220.))
            .p_2()
            .flex()
            .flex_col()
            .gap_1()
            .on_click(|_, _, _| {})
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
                    .child("Gestionar cuentas")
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
                    .child("Personalizar personaje")
                    .on_click(cx.listener(|s, _, _, cx| {
                        s.account_menu_open = false;
                        s.choose(Page::Studio);
                        cx.notify();
                    })),
            );

        div()
            .id("account-menu-backdrop")
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .flex()
            .justify_end()
            .items_start()
            .pt(px(58.))
            .pr(px(116.))
            .on_click(cx.listener(|s, _, _, cx| {
                s.account_menu_open = false;
                cx.notify();
            }))
            .child(menu)
            .into_any_element()
    }
}
