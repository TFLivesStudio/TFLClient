//! Library workspace matching RC8 (`LibraryView.tsx`, `library-reference.css`).
use super::Launcher;
use crate::backend::Command;
use crate::theme::Palette;
use crate::visual::icon;
use gpui::{AnyElement, Context, FontWeight, SharedString, div, px, rgb, prelude::*};
use gpui_component::input::Input;

impl Launcher {
    pub(super) fn pick_mrpack(&mut self, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        let result = cx.prompt_for_paths(gpui::PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some("Importar modpack (.mrpack)".into()),
        });
        cx.spawn(async move |weak, cx| {
            if let Ok(Ok(Some(paths))) = result.await
                && let Some(path) = paths.into_iter().next()
            {
                let _ = weak.update(cx, |s, cx| {
                    if !s.busy {
                        s.send(Command::ImportMrpack(path), true);
                        cx.notify();
                    }
                });
            }
        })
        .detach();
    }

    pub(super) fn library(
        &self,
        cx: &Context<Self>,
        p: Palette,
        width: f32,
        servers: bool,
    ) -> AnyElement {
        let query = self.search.read(cx).value().to_string().to_lowercase();
        let sort_labels = [
            self.t("Última partida (desc.)", "Last played (desc.)"),
            self.t("Última partida (asc.)", "Last played (asc.)"),
            self.t("Nombre (A–Z)", "Name (A–Z)"),
            self.t("Nombre (Z–A)", "Name (Z–A)"),
        ];
        let sort_label = sort_labels[self.sort_by as usize].clone();

        let toolbar = div()
            .flex()
            .items_center()
            .gap(px(10.))
            .flex_shrink_0()
            .child(
                p.surface(p.input, false)
                    .flex_grow()
                    .flex_shrink()
                    .flex_basis(px(260.))
                    .min_w(px(220.))
                    .h(px(34.))
                    .px(px(10.))
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(icon("search", 15., p.muted))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .child(Input::new(&self.search).appearance(false)),
                    ),
            )
            .child(self.control(
                cx,
                "library-sort",
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .whitespace_nowrap()
                    .child(icon("sort", 14., p.text))
                    .child(div().text_size(px(11.5)).child(sort_label))
                    .child(icon("chevron", 12., p.muted))
                    .into_any_element(),
                false,
                true,
                |s, _| s.sort_by = (s.sort_by + 1) % 4,
            ))
            .child(if servers {
                div().into_any_element()
            } else {
                self.control(
                    cx,
                    "library-import",
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .whitespace_nowrap()
                        .child(icon("download", 14., p.text))
                        .child(self.t("Importar", "Import"))
                        .into_any_element(),
                    false,
                    self.ready && !self.busy,
                    |s, cx| s.pick_mrpack(cx),
                )
            })
            .child(self.control(
                cx,
                "library-create",
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .whitespace_nowrap()
                    .child(icon("plus", 15., p.accent_fg))
                    .child(self.t("Crear instancia", "Create instance"))
                    .into_any_element(),
                true,
                self.ready && !self.busy,
                |s, _| {
                    s.open_create_chooser();
                },
            ));

        if servers {
            return self.servers_view(cx, p, width);
        }

        let mut instances: Vec<_> = self
            .instances
            .iter()
            .filter(|i| i.extra.get("server_type").is_none_or(|v| v.is_null()))
            .filter(|i| {
                format!("{} {} {} {}", i.name, i.mc_version, i.loader.label(), i.extra.get("group").and_then(|v| v.as_str()).unwrap_or(""))
                    .to_lowercase()
                    .contains(&query)
            })
            .collect();
        match self.sort_by {
            1 => instances.sort_by_key(|i| i.last_played),
            2 => instances.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase())),
            3 => instances.sort_by(|a, b| b.name.to_lowercase().cmp(&a.name.to_lowercase())),
            _ => instances.sort_by_key(|i| (std::cmp::Reverse(i.last_played), i.uuid.clone())),
        }

        let available = (width - 86. - 14. - 40.).max(300.);
        let cols: usize = if available >= 780. {
            3
        } else if available >= 520. {
            2
        } else {
            1
        };
        let gap = if self.prefs.compact_density { 8.0_f32 } else { 14.0_f32 };
        let card_w = ((available - (cols as f32 - 1.) * gap) / cols as f32).floor();

        let mut list = div().flex().flex_wrap().gap(px(gap));
        for i in &instances {
            let name = i.name.clone();
            let launch_name = name.clone();
            let enabled = i.is_supported() && !self.busy && self.ready;
            let row = if self.prefs.minimal_cards {
                div().bg(rgb(p.library_card)).rounded(px(3.))
            } else {
                p.surface(p.library_card, true)
            }
                .w(px(card_w - 1.))
                .h(px(if self.prefs.compact_density { 48. } else { 60. }))
                .flex()
                .items_center()
                .child(
                    div()
                        .id(SharedString::from(format!("instance-{}", i.uuid)))
                        .flex_1()
                        .h_full()
                        .min_w_0()
                        .flex()
                        .items_center()
                        .gap(px(12.))
                        .px(px(14.))
                        .cursor_pointer()
                        .hover(move |s| s.opacity(0.84))
                        .child(self.instance_mark(i, p, if self.prefs.compact_density { 30. } else { 38. }))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .overflow_hidden()
                                .flex()
                                .flex_col()
                                .gap(px(2.))
                                .child(
                                    div()
                                        .font_weight(FontWeight::BOLD)
                                        .text_size(px(14.))
                                        .whitespace_nowrap()
                                        .overflow_hidden()
                                        .child(name.clone()),
                                )
                                .child(
                                    div()
                                        .text_size(px(11.5))
                                        .text_color(rgb(p.muted))
                                        .whitespace_nowrap()
                                        .child(match i.extra.get("group").and_then(|v| v.as_str()) {
                                            Some(group) => format!("{} · {} · {group}", i.mc_version, i.loader.label()),
                                            None => format!("{} · {}", i.mc_version, i.loader.label()),
                                        }),
                                ),
                        )
                        .on_click(cx.listener(move |s, _, _, cx| {
                            s.selected = Some(name.clone());
                            s.open_manage();
                            cx.notify();
                        })),
                )
                .child(
                    div()
                        .id(SharedString::from(format!("play-{}", i.uuid)))
                        .w(px(62.))
                        .h_full()
                        .border_l_1()
                        .border_color(rgb(if p.pixel { p.frame.edge } else { p.border }))
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .opacity(if enabled { 1. } else { 0.45 })
                        .hover(move |s| s.bg(rgb(p.elevated)))
                        .child(icon("play", 16., p.muted))
                        .on_click(cx.listener(move |s, _, _, cx| {
                            if enabled {
                                s.selected = Some(launch_name.clone());
                                s.launch_selected();
                            }
                            cx.notify();
                        })),
                );
            list = list.child(row);
        }

        div()
            .size_full()
            .bg(rgb(p.library))
            .border_1()
            .border_color(rgb(if p.pixel { p.frame.edge } else { p.border }))
            .rounded(px(if p.pixel { 0. } else { 6. }))
            .flex()
            .flex_col()
            .gap(px(16.))
            .p(px(20.))
            .child(toolbar)
            .child(
                div()
                    .id("library-scroll")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .child(if instances.is_empty() {
                        div()
                            .flex()
                            .flex_col()
                            .items_center()
                            .justify_center()
                            .min_h(px(200.))
                            .gap_2()
                            .child(icon("boxes", 34., p.muted))
                            .child(p.muted(if query.is_empty() {
                                self.t(
                                    "No hay instancias. Crea tu primera instancia o importa un .mrpack.",
                                    "No instances yet. Create your first instance or import a .mrpack.",
                                )
                            } else {
                                self.t(
                                    "No se encontraron instancias para tu búsqueda.",
                                    "No instances match your search.",
                                )
                            }))
                            .into_any_element()
                    } else {
                        list.into_any_element()
                    }),
            )
            .child(
                div()
                    .text_size(px(11.))
                    .text_color(rgb(p.muted))
                    .text_align(gpui::TextAlign::Center)
                    .child(self.t(
                        "Haz clic en una instancia para abrirla.",
                        "Click an instance to open it.",
                    )),
            )
            .into_any_element()
    }
}
