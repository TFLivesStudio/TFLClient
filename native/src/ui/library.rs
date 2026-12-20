//! Library & Servers workspaces matching RC8 (`LibraryView.tsx`, `library-reference.css`).
use super::{Launcher, Page};
use crate::backend::Command;
use crate::model::{Loader, SavedServer};
use crate::theme::Palette;
use crate::visual::icon;
use gpui::{AnyElement, Context, FontWeight, SharedString, div, px, rgb, prelude::*};
use gpui_component::input::Input;
use uuid::Uuid;

impl Launcher {
    fn pick_mrpack(&mut self, cx: &mut Context<Self>) {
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
            "Última partida (desc.)",
            "Última partida (asc.)",
            "Nombre (A–Z)",
            "Nombre (Z–A)",
        ];
        let sort_label = sort_labels[self.sort_by as usize];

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
                        .child("Importar")
                        .into_any_element(),
                    false,
                    self.ready && !self.busy,
                    |s, cx| s.pick_mrpack(cx),
                )
            })
            .child(if servers {
                div().into_any_element()
            } else {
                self.control(
                    cx,
                    "library-create",
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .whitespace_nowrap()
                        .child(icon("plus", 15., p.accent_fg))
                        .child("Crear instancia")
                        .into_any_element(),
                    true,
                    self.ready && !self.busy,
                    |s, _| {
                        s.choose(Page::Create);
                        if s.catalog_versions.is_empty() && !s.visual_fixture {
                            s.send(Command::FetchVersions, false);
                        }
                    },
                )
            });

        if servers {
            return self.servers_page(cx, p, toolbar, &query);
        }

        let mut instances: Vec<_> = self
            .instances
            .iter()
            .filter(|i| i.extra.get("server_type").is_none_or(|v| v.is_null()))
            .filter(|i| {
                format!("{} {} {}", i.name, i.mc_version, i.loader.label())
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
        let gap = 14.0_f32;
        let card_w = ((available - (cols as f32 - 1.) * gap) / cols as f32).floor();

        let mut list = div().flex().flex_wrap().gap(px(gap));
        for i in &instances {
            let name = i.name.clone();
            let launch_name = name.clone();
            let enabled = i.is_supported() && !self.busy && self.ready;
            let row = p
                .surface(p.library_card, true)
                .w(px(card_w - 1.))
                .h(px(60.))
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
                        .child(self.instance_mark(i, p, 38.))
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
                                        .child(format!("{} · {}", i.mc_version, i.loader.label())),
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
                                "No hay instancias. Crea tu primera instancia o importa un .mrpack."
                            } else {
                                "No se encontraron instancias para tu búsqueda."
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
                    .child("Haz clic en una instancia para abrirla."),
            )
            .into_any_element()
    }

    fn servers_page(
        &self,
        cx: &Context<Self>,
        p: Palette,
        toolbar: gpui::Div,
        query: &str,
    ) -> AnyElement {
        let add_bar = p
            .surface(p.panel, false)
            .p_3()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_2()
            .child(
                p.surface(p.input, false)
                    .w(px(200.))
                    .h(px(34.))
                    .px_2()
                    .flex()
                    .items_center()
                    .child(div().flex_1().min_w_0().child(Input::new(&self.server_name).appearance(false))),
            )
            .child(
                p.surface(p.input, false)
                    .flex_1()
                    .min_w(px(200.))
                    .h(px(34.))
                    .px_2()
                    .flex()
                    .items_center()
                    .child(div().flex_1().min_w_0().child(Input::new(&self.server_addr).appearance(false))),
            )
            .child(self.button(
                cx,
                "add-fav-server",
                "Añadir servidor",
                true,
                self.ready && !self.busy,
                |s, cx| {
                    let name = s.server_name.read(cx).value().trim().to_owned();
                    let addr = s.server_addr.read(cx).value().trim().to_owned();
                    if name.is_empty() || crate::model::validate_server_address(&addr).is_err() {
                        s.error = true;
                        s.status = "Introduce un nombre y dirección de servidor válidos.".into();
                        return;
                    }
                    let mut v = s.prefs.clone();
                    v.favorite_servers.push(SavedServer {
                        id: Uuid::new_v4().to_string(),
                        name,
                        address: addr,
                    });
                    s.save(v);
                },
            ));

        let filtered: Vec<_> = self
            .prefs
            .favorite_servers
            .iter()
            .filter(|s| {
                format!("{} {}", s.name, s.address)
                    .to_lowercase()
                    .contains(query)
            })
            .collect();

        let mut list = div().flex().flex_col().gap_2();
        if filtered.is_empty() {
            list = list.child(
                p.surface(p.panel, false)
                    .p_6()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap_2()
                    .child(icon("globe", 30., p.muted))
                    .child(p.muted("Añade tus servidores favoritos arriba; aparecerán también en Inicio.")),
            );
        } else {
            for srv in filtered {
                let id_rm = srv.id.clone();
                let addr_cp = srv.address.clone();
                list = list.child(
                    p.surface(p.library_card, true)
                        .p_3()
                        .flex()
                        .items_center()
                        .gap_3()
                        .child(icon("globe", 22., p.accent))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .flex()
                                .flex_col()
                                .child(div().font_weight(FontWeight::BOLD).child(srv.name.clone()))
                                .child(p.muted(srv.address.clone())),
                        )
                        .child(self.button(
                            cx,
                            format!("copy-srv-{}", srv.id),
                            "Copiar IP",
                            false,
                            true,
                            move |s, cx| {
                                cx.write_to_clipboard(gpui::ClipboardItem::new_string(addr_cp.clone()));
                                s.status = format!("Copiada: {}", addr_cp);
                            },
                        ))
                        .child(self.control(
                            cx,
                            format!("del-srv-{}", srv.id),
                            icon("trash", 14., p.muted).into_any_element(),
                            false,
                            self.ready && !self.busy,
                            move |s, _| {
                                let mut v = s.prefs.clone();
                                v.favorite_servers.retain(|x| x.id != id_rm);
                                s.save(v);
                            },
                        )),
                );
            }
        }

        div()
            .size_full()
            .bg(rgb(p.library))
            .border_1()
            .border_color(rgb(if p.pixel { p.frame.edge } else { p.border }))
            .rounded(px(if p.pixel { 0. } else { 6. }))
            .flex()
            .flex_col()
            .gap(px(14.))
            .p(px(20.))
            .child(toolbar)
            .child(add_bar)
            .child(div().id("servers-scroll").flex_1().min_h_0().overflow_y_scroll().child(list))
            .into_any_element()
    }

    pub(super) fn create_form(&self, cx: &Context<Self>, p: Palette) -> AnyElement {
        let mut loaders = div().flex().gap_2().flex_wrap();
        for loader in [
            Loader::Vanilla,
            Loader::Fabric,
            Loader::Quilt,
            Loader::Forge,
            Loader::NeoForge,
        ] {
            loaders = loaders.child(self.button(
                cx,
                format!("loader-{}", loader.label()),
                loader.label(),
                self.loader == loader,
                !self.busy,
                move |s, _| s.loader = loader,
            ));
        }

        let quick_versions: Vec<String> = if !self.catalog_versions.is_empty() {
            self.catalog_versions
                .iter()
                .filter(|v| v.is_release)
                .take(8)
                .map(|v| v.id.clone())
                .collect()
        } else {
            vec![
                "1.21.4".into(),
                "1.21.1".into(),
                "1.20.4".into(),
                "1.20.1".into(),
                "1.19.4".into(),
                "1.16.5".into(),
                "1.12.2".into(),
                "1.8.9".into(),
            ]
        };
        let mut version_chips = div().flex().gap_1().flex_wrap();
        for ver in quick_versions {
            let active = self.chosen_version == ver;
            let ver_c = ver.clone();
            version_chips = version_chips.child(self.button(
                cx,
                format!("qver-{ver}"),
                ver,
                active,
                !self.busy,
                move |s, _| {
                    s.chosen_version = ver_c.clone();
                },
            ));
        }

        let mut form = div()
            .flex()
            .flex_col()
            .gap_3()
            .child(div().font_weight(FontWeight::SEMIBOLD).child("Nombre de la instancia"))
            .child(
                p.surface(p.input, false)
                    .h(px(36.))
                    .px_2()
                    .flex()
                    .items_center()
                    .child(div().flex_1().min_w_0().child(Input::new(&self.name).appearance(false))),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(div().font_weight(FontWeight::SEMIBOLD).child("Versión de Minecraft"))
                    .child(p.muted(format!("Seleccionada: {}", self.chosen_version))),
            )
            .child(version_chips)
            .child(
                p.surface(p.input, false)
                    .h(px(36.))
                    .px_2()
                    .flex()
                    .items_center()
                    .child(div().flex_1().min_w_0().child(Input::new(&self.version).appearance(false))),
            )
            .child(p.muted("El campo de texto anula el chip rápido si escribes otra versión exacta."))
            .child(div().font_weight(FontWeight::SEMIBOLD).child("Mod loader"))
            .child(loaders);

        if self.loader != Loader::Vanilla {
            form = form
                .child(div().font_weight(FontWeight::SEMIBOLD).child("Versión del loader"))
                .child(
                    p.surface(p.input, false)
                        .h(px(36.))
                        .px_2()
                        .flex()
                        .items_center()
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .child(Input::new(&self.loader_version).appearance(false)),
                        ),
                )
                .child(p.muted(
                    "Fabric y Quilt resuelven automáticamente la última si lo dejas vacío. Forge y NeoForge requieren versión exacta.",
                ));
        }

        form = form.child(
            div()
                .pt_2()
                .flex()
                .justify_end()
                .gap_2()
                .child(self.button(cx, "cancel-create", "Cancelar", false, true, |s, _| {
                    s.choose(Page::Library);
                }))
                .child(self.button(
                    cx,
                    "save-instance",
                    "Crear instancia",
                    true,
                    self.ready && !self.busy,
                    |s, cx| {
                        let name = s.name.read(cx).value().to_string();
                        let typed = s.version.read(cx).value().trim().to_owned();
                        let version = if typed.is_empty() {
                            s.chosen_version.clone()
                        } else {
                            typed
                        };
                        let loader_version = s.loader_version.read(cx).value().to_string();
                        s.send(
                            Command::Create {
                                name,
                                version,
                                loader: s.loader,
                                loader_version,
                            },
                            true,
                        );
                        s.page = Page::Library;
                    },
                )),
        );

        div()
            .flex()
            .flex_col()
            .gap_4()
            .child(Self::header(
                p,
                "Crear instancia",
                "Elige una versión oficial y personaliza el cargador.",
            ))
            .child(form)
            .into_any_element()
    }
}
