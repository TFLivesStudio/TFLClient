//! RC8-parity instance & server creation modals:
//! 1) Create Chooser (`Personalizada`, `Modpack (Modrinth)`, `Importar (.mrpack)`, `Crear servidor`)
//! 2) 2-step Custom Instance Wizard (Grid with family banners / List, Experimental toggle, engines, dynamic loader versions)
//! 3) 2-step Create Server Wizard (all 11 ServerEngine types, dynamic versions, RAM, advanced port, EULA)
//! 4) Modrinth Modpack Browser
use super::Launcher;
use crate::backend::Command;
use crate::model::Loader;
use crate::servers::ServerEngine;
use crate::theme::Palette;
use crate::visual::{self, icon};
use gpui::{
    AnyElement, Context, FontWeight, ObjectFit, SharedString, StyledImage, div, px, rgb, rgba,
    prelude::*,
};
use gpui_component::input::Input;
use std::collections::BTreeMap;

impl Launcher {
    pub(super) fn open_create_chooser(&mut self) {
        self.create_modal = 1;
        self.create_step = 0;
    }

    pub(super) fn open_create_custom(&mut self) {
        self.create_modal = 2;
        self.create_step = 0;
        if self.catalog_versions.is_empty() {
            self.send(Command::FetchVersions, false);
        }
    }

    pub(super) fn open_create_server(&mut self) {
        self.create_modal = 3;
        self.create_step = 0;
        if self.create_server_versions.is_empty() {
            self.send(Command::FetchServerVersions(self.create_server_engine), false);
        }
    }

    pub(super) fn open_create_modpacks(&mut self) {
        self.create_modal = 4;
        if self.modpack_hits.is_empty() {
            self.send(Command::BrowseModrinthModpacks(String::new()), false);
        }
    }

    pub(super) fn creation_overlay(
        &self,
        cx: &Context<Self>,
        p: Palette,
        height: f32,
    ) -> AnyElement {
        let content: AnyElement = match self.create_modal {
            1 => self.create_chooser_body(cx, p),
            2 => self.create_custom_body(cx, p, height),
            3 => self.create_server_body(cx, p, height),
            4 => self.create_modpack_body(cx, p, height),
            _ => div().into_any_element(),
        };

        let card_w = match self.create_modal {
            1 => px(660.),
            2 | 3 => px(820.),
            _ => px(720.),
        };

        div()
            .id("creation-backdrop")
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .bg(rgba(0x050914bb))
            .flex()
            .items_center()
            .justify_center()
            .on_click(cx.listener(|s, _, _, cx| {
                s.create_modal = 0;
                cx.notify();
            }))
            .child(
                p.surface(p.workspace, false)
                    .id("creation-card")
                    .w(card_w)
                    .max_h(px((height - 56.).max(400.)))
                    .p_5()
                    .flex()
                    .flex_col()
                    .gap_4()
                    .overflow_hidden()
                    .on_click(|_, _, _| {})
                    .child(content),
            )
            .into_any_element()
    }

    fn modal_header(&self, cx: &Context<Self>, p: Palette, title: &str, subtitle: &str) -> AnyElement {
        div()
            .flex()
            .items_start()
            .justify_between()
            .gap_3()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .child(
                        div()
                            .text_size(px(18.))
                            .font_weight(FontWeight::BOLD)
                            .child(title.to_owned()),
                    )
                    .child(p.muted(subtitle.to_owned())),
            )
            .child(self.control(
                cx,
                "create-close-btn",
                icon("x", 15., p.text).into_any_element(),
                false,
                true,
                |s, _| s.create_modal = 0,
            ))
            .into_any_element()
    }

    fn create_chooser_body(&self, cx: &Context<Self>, p: Palette) -> AnyElement {
        let cards: [(&str, &str, &str, &str, u8); 4] = [
            (
                "choice-custom",
                "boxes",
                "Personalizada",
                "Elige versión de Minecraft y loader (Vanilla, Fabric, Forge, NeoForge, Quilt).",
                2,
            ),
            (
                "choice-modpack",
                "globe-2",
                "Modpack (Modrinth)",
                "Explora e instala modpacks comunitarios en un clic.",
                4,
            ),
            (
                "choice-import",
                "upload",
                "Importar (.mrpack)",
                "Carga un paquete Modrinth local desde tu equipo.",
                99,
            ),
            (
                "choice-server",
                "server",
                "Crear servidor",
                "Instala tu propio servidor Vanilla, Paper, Purpur, Folia, Fabric, Forge y más.",
                3,
            ),
        ];

        let mut grid = div().grid().grid_cols(2).gap_3();
        for (id, glyph, title, desc, target) in cards {
            grid = grid.child(
                p.surface(p.panel, false)
                    .id(id)
                    .p_4()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .cursor_pointer()
                    .hover(move |s| s.border_color(rgb(p.accent)).bg(rgb(p.elevated)))
                    .child(
                        div()
                            .size(px(36.))
                            .rounded(px(if p.pixel { 2. } else { 7. }))
                            .bg(rgb(p.elevated))
                            .border_1()
                            .border_color(rgb(p.border_subtle))
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(icon(glyph, 18., p.accent)),
                    )
                    .child(
                        div()
                            .text_size(px(14.))
                            .font_weight(FontWeight::BOLD)
                            .child(title),
                    )
                    .child(p.muted(desc))
                    .on_click(cx.listener(move |s, _, _, cx| {
                        match target {
                            2 => s.open_create_custom(),
                            3 => s.open_create_server(),
                            4 => s.open_create_modpacks(),
                            99 => {
                                s.create_modal = 0;
                                s.pick_mrpack(cx);
                            }
                            _ => {}
                        }
                        cx.notify();
                    })),
            );
        }

        div()
            .flex()
            .flex_col()
            .gap_4()
            .child(self.modal_header(
                cx,
                p,
                "Nueva instancia",
                "Selecciona cómo quieres crear tu entorno de juego o servidor.",
            ))
            .child(grid)
            .into_any_element()
    }

    fn create_custom_body(&self, cx: &Context<Self>, p: Palette, height: f32) -> AnyElement {
        let header = self.modal_header(
            cx,
            p,
            "Crear instancia personalizada",
            if self.create_step == 0 {
                "Paso 1 de 2 · Selecciona versión y loader"
            } else {
                "Paso 2 de 2 · Nombre y versión del loader"
            },
        );

        let body: AnyElement = if self.create_step == 0 {
            let q = self.version.read(cx).value().trim().to_lowercase();
            let list: Vec<(String, bool)> = if self.catalog_versions.is_empty() {
                [
                    "1.21.5", "1.21.4", "1.21.3", "1.21.1", "1.20.6", "1.20.4", "1.20.1", "1.19.4",
                    "1.18.2", "1.17.1", "1.16.5", "1.12.2", "1.8.9",
                ]
                .into_iter()
                .map(|v| (v.to_owned(), true))
                .collect()
            } else {
                self.catalog_versions
                    .iter()
                    .map(|v| (v.id.clone(), v.is_release))
                    .collect()
            };

            let allow_exp = self.loader == Loader::Vanilla && self.create_experimental;
            let filtered: Vec<(String, bool)> = list
                .into_iter()
                .filter(|(v, rel)| {
                    (allow_exp || *rel) && (q.is_empty() || v.to_lowercase().contains(&q))
                })
                .take(120)
                .collect();

            let toolbar = div()
                .flex()
                .items_center()
                .gap_2()
                .flex_wrap()
                .child(
                    p.surface(p.input, false)
                        .flex_1()
                        .min_w(px(180.))
                        .h(px(34.))
                        .px_2()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(icon("search", 14., p.muted))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .child(Input::new(&self.version).appearance(false)),
                        ),
                )
                .when(self.loader == Loader::Vanilla, |d| {
                    d.child(self.button(
                        cx,
                        "ver-exp-toggle",
                        if self.create_experimental {
                            "Experimentales: Sí"
                        } else {
                            "Experimentales: No"
                        },
                        self.create_experimental,
                        true,
                        |s, _| s.create_experimental = !s.create_experimental,
                    ))
                })
                .child(self.control(
                    cx,
                    "ver-view-grid",
                    icon("grid", 14., if self.create_grid { p.accent_fg } else { p.text })
                        .into_any_element(),
                    self.create_grid,
                    true,
                    |s, _| s.create_grid = true,
                ))
                .child(self.control(
                    cx,
                    "ver-view-list",
                    icon("list", 14., if !self.create_grid { p.accent_fg } else { p.text })
                        .into_any_element(),
                    !self.create_grid,
                    true,
                    |s, _| s.create_grid = false,
                ));

            let scroll_max = (height - 320.).max(180.);
            let picker_area: AnyElement = if self.create_grid {
                // Group versions by Minecraft family
                let mut groups: BTreeMap<String, Vec<String>> = BTreeMap::new();
                for (ver, _) in &filtered {
                    let key = visual::minecraft_family(ver).unwrap_or_else(|| "Otras".into());
                    groups.entry(key).or_default().push(ver.clone());
                }
                let mut ordered: Vec<(String, Vec<String>)> = groups.into_iter().collect();
                ordered.reverse();

                let mut grid = div()
                    .id("ver-grid-scroll")
                    .max_h(px(scroll_max))
                    .overflow_y_scroll()
                    .grid()
                    .grid_cols(3)
                    .gap_2();
                for (gi, (family, patches)) in ordered.into_iter().enumerate() {
                    let cover_ver = patches.first().cloned().unwrap_or_else(|| family.clone());
                    let is_fam_selected = patches.iter().any(|v| v == &self.chosen_version);
                    let banner: AnyElement = if let Some(path) = visual::banner_asset(&cover_ver) {
                        gpui::img(path)
                            .absolute()
                            .top_0()
                            .left_0()
                            .size_full()
                            .object_fit(ObjectFit::Cover)
                            .into_any_element()
                    } else {
                        div()
                            .absolute()
                            .top_0()
                            .left_0()
                            .size_full()
                            .bg(rgb(p.elevated))
                            .into_any_element()
                    };
                    let mut patch_row = div().flex().flex_wrap().gap_1();
                    for (pi, ver) in patches.into_iter().take(5).enumerate() {
                        let sel = ver == self.chosen_version;
                        let ver_c = ver.clone();
                        patch_row = patch_row.child(
                            div()
                                .id(SharedString::from(format!("vp-{gi}-{pi}")))
                                .px(px(6.))
                                .py(px(2.))
                                .rounded(px(3.))
                                .bg(rgb(if sel { p.accent } else { p.elevated }))
                                .text_size(px(10.5))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(rgb(if sel { p.accent_fg } else { p.text }))
                                .cursor_pointer()
                                .child(ver)
                                .on_click(cx.listener(move |s, _, _, cx| {
                                    s.chosen_version = ver_c.clone();
                                    cx.notify();
                                })),
                        );
                    }
                    grid = grid.child(
                        p.surface_outlined(
                            p.panel,
                            if is_fam_selected { p.accent } else { p.border },
                            false,
                            if p.pixel { 0. } else { 6. },
                        )
                        .overflow_hidden()
                        .flex()
                        .flex_col()
                        .child(
                            div()
                                .relative()
                                .h(px(68.))
                                .w_full()
                                .overflow_hidden()
                                .child(banner)
                                .child(
                                    div()
                                        .absolute()
                                        .top_0()
                                        .left_0()
                                        .size_full()
                                        .bg(rgba(0x05081088))
                                        .p_2()
                                        .flex()
                                        .items_end()
                                        .child(
                                            div()
                                                .text_size(px(14.))
                                                .font_weight(FontWeight::BOLD)
                                                .text_color(rgb(0xffffff))
                                                .child(family),
                                        ),
                                ),
                        )
                        .child(div().p_2().child(patch_row)),
                    );
                }
                grid.into_any_element()
            } else {
                let mut list_el = div()
                    .id("ver-list-scroll")
                    .max_h(px(scroll_max))
                    .overflow_y_scroll()
                    .flex()
                    .flex_col()
                    .gap_1();
                for (i, (ver, is_rel)) in filtered.into_iter().enumerate() {
                    let sel = ver == self.chosen_version;
                    let ver_c = ver.clone();
                    list_el = list_el.child(
                        p.surface_outlined(
                            if sel { p.elevated } else { p.panel },
                            if sel { p.accent } else { p.border_subtle },
                            false,
                            if p.pixel { 0. } else { 4. },
                        )
                        .id(SharedString::from(format!("vl-{i}")))
                        .px_3()
                        .py_2()
                        .flex()
                        .items_center()
                        .justify_between()
                        .cursor_pointer()
                        .child(
                            div()
                                .font_weight(FontWeight::SEMIBOLD)
                                .child(ver),
                        )
                        .child(p.muted(if is_rel { "Estable" } else { "Snapshot" }))
                        .on_click(cx.listener(move |s, _, _, cx| {
                            s.chosen_version = ver_c.clone();
                            cx.notify();
                        })),
                    );
                }
                list_el.into_any_element()
            };

            let mut engines = div().flex().items_center().gap_2().flex_wrap();
            for loader in [
                Loader::Vanilla,
                Loader::Fabric,
                Loader::Forge,
                Loader::NeoForge,
                Loader::Quilt,
            ] {
                let active = self.loader == loader;
                let id_str = loader.label().to_ascii_lowercase();
                let asset = visual::asset(
                    &format!("engine-icons/{id_str}.png"),
                    &format!("../static/engine-icons/{id_str}.png"),
                );
                let mark: AnyElement = if asset.is_file() {
                    gpui::img(asset)
                        .size(px(16.))
                        .object_fit(ObjectFit::Contain)
                        .into_any_element()
                } else {
                    icon("boxes", 14., p.accent).into_any_element()
                };
                engines = engines.child(self.control(
                    cx,
                    SharedString::from(format!("eng-{id_str}")),
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(mark)
                        .child(loader.label())
                        .into_any_element(),
                    active,
                    true,
                    move |s, _| {
                        s.loader = loader;
                        if loader != Loader::Vanilla {
                            s.create_experimental = false;
                        }
                    },
                ));
            }

            div()
                .flex()
                .flex_col()
                .gap_3()
                .child(toolbar)
                .child(picker_area)
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap_2()
                        .flex_wrap()
                        .pt_2()
                        .border_t_1()
                        .border_color(rgb(p.border_subtle))
                        .child(engines)
                        .child(self.button(
                            cx,
                            "create-next-step",
                            "Siguiente →",
                            true,
                            !self.chosen_version.is_empty(),
                            |s, _| {
                                s.create_step = 1;
                                s.create_loader_versions.clear();
                                s.selected_loader_version.clear();
                                if s.loader != Loader::Vanilla {
                                    s.send(
                                        Command::FetchLoaderVersions {
                                            mc_version: s.chosen_version.clone(),
                                            loader: s.loader,
                                        },
                                        false,
                                    );
                                }
                            },
                        )),
                )
                .into_any_element()
        } else {
            // Step 2: Summary banner + name + dynamic loader version
            let banner: AnyElement = if let Some(path) = visual::banner_asset(&self.chosen_version) {
                gpui::img(path)
                    .size_full()
                    .object_fit(ObjectFit::Cover)
                    .into_any_element()
            } else {
                div().size_full().bg(rgb(p.elevated)).into_any_element()
            };
            let mut loader_picker = div().flex().flex_wrap().gap_1();
            if self.loader == Loader::Vanilla {
                loader_picker = loader_picker.child(p.muted("Vanilla no requiere loader adicional."));
            } else if self.create_loader_versions.is_empty() {
                loader_picker = loader_picker.child(p.muted("Obteniendo versiones del loader… (o escribe manualmente abajo)"));
            } else {
                for (i, lv) in self.create_loader_versions.iter().take(12).enumerate() {
                    let sel = self.selected_loader_version == *lv
                        || (self.selected_loader_version.is_empty() && i == 0);
                    let lv_c = lv.clone();
                    loader_picker = loader_picker.child(self.button(
                        cx,
                        SharedString::from(format!("lv-pick-{i}")),
                        lv.clone(),
                        sel,
                        true,
                        move |s, _| s.selected_loader_version = lv_c.clone(),
                    ));
                }
            }

            div()
                .flex()
                .flex_col()
                .gap_3()
                .child(
                    div()
                        .relative()
                        .h(px(92.))
                        .w_full()
                        .overflow_hidden()
                        .rounded(px(if p.pixel { 0. } else { 6. }))
                        .border_1()
                        .border_color(rgb(p.border))
                        .child(banner)
                        .child(
                            div()
                                .absolute()
                                .top_0()
                                .left_0()
                                .size_full()
                                .bg(rgba(0x060a14b0))
                                .px_4()
                                .flex()
                                .items_center()
                                .justify_between()
                                .child(
                                    div()
                                        .flex()
                                        .flex_col()
                                        .child(
                                            div()
                                                .text_size(px(16.))
                                                .font_weight(FontWeight::BOLD)
                                                .text_color(rgb(0xffffff))
                                                .child(format!(
                                                    "Minecraft {} · {}",
                                                    self.chosen_version,
                                                    self.loader.label()
                                                )),
                                        )
                                        .child(
                                            div()
                                                .text_size(px(11.5))
                                                .text_color(rgb(0xcbd5e1))
                                                .child("Listo para crear la instancia aislada"),
                                        ),
                                )
                                .child(self.button(
                                    cx,
                                    "create-change-ver",
                                    "Cambiar",
                                    false,
                                    true,
                                    |s, _| s.create_step = 0,
                                )),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .child(div().font_weight(FontWeight::SEMIBOLD).child("Nombre de la instancia"))
                        .child(
                            p.surface(p.input, false)
                                .h(px(36.))
                                .px_2()
                                .flex()
                                .items_center()
                                .child(Input::new(&self.name).appearance(false)),
                        ),
                )
                .when(self.loader != Loader::Vanilla, |d| {
                    d.child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_2()
                            .child(
                                div()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(format!("Versión de {}", self.loader.label())),
                            )
                            .child(loader_picker)
                            .child(
                                p.surface(p.input, false)
                                    .h(px(34.))
                                    .px_2()
                                    .flex()
                                    .items_center()
                                    .child(Input::new(&self.loader_version).appearance(false)),
                            ),
                    )
                })
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .pt_2()
                        .border_t_1()
                        .border_color(rgb(p.border_subtle))
                        .child(self.button(
                            cx,
                            "create-back",
                            "← Atrás",
                            false,
                            true,
                            |s, _| s.create_step = 0,
                        ))
                        .child(self.button(
                            cx,
                            "create-confirm",
                            "Crear instancia",
                            true,
                            !self.busy,
                            |s, cx| {
                                let name = s.name.read(cx).value().trim().to_owned();
                                let manual_lv =
                                    s.loader_version.read(cx).value().trim().to_owned();
                                let lv = if !manual_lv.is_empty() {
                                    manual_lv
                                } else if !s.selected_loader_version.is_empty() {
                                    s.selected_loader_version.clone()
                                } else {
                                    s.create_loader_versions
                                        .first()
                                        .cloned()
                                        .unwrap_or_default()
                                };
                                let final_name = if name.is_empty() {
                                    format!("{} {}", s.loader.label(), s.chosen_version)
                                } else {
                                    name
                                };
                                let ver = s.chosen_version.clone();
                                let loader = s.loader;
                                s.create_modal = 0;
                                s.send(
                                    Command::Create {
                                        name: final_name,
                                        version: ver,
                                        loader,
                                        loader_version: lv,
                                    },
                                    true,
                                );
                            },
                        )),
                )
                .into_any_element()
        };

        div().flex().flex_col().gap_4().child(header).child(body).into_any_element()
    }

    fn create_server_body(&self, cx: &Context<Self>, p: Palette, height: f32) -> AnyElement {
        let header = self.modal_header(
            cx,
            p,
            "Crear instancia de servidor",
            if self.create_step == 0 {
                "Paso 1 de 2 · Elige uno de los 11 motores y su versión"
            } else {
                "Paso 2 de 2 · Memoria, configuración y EULA"
            },
        );

        let body: AnyElement = if self.create_step == 0 {
            let mut engines_grid = div().grid().grid_cols(4).gap_2();
            for engine in ServerEngine::ALL {
                let sel = self.create_server_engine == engine;
                let id_str = engine.id();
                let asset = visual::asset(
                    &format!("engine-icons/{id_str}.png"),
                    &format!("../static/engine-icons/{id_str}.png"),
                );
                let mark: AnyElement = if asset.is_file() {
                    gpui::img(asset)
                        .size(px(20.))
                        .object_fit(ObjectFit::Contain)
                        .into_any_element()
                } else {
                    icon("server", 18., p.accent).into_any_element()
                };
                engines_grid = engines_grid.child(
                    p.surface_outlined(
                        if sel { p.elevated } else { p.panel },
                        if sel { p.accent } else { p.border_subtle },
                        false,
                        if p.pixel { 0. } else { 5. },
                    )
                    .id(SharedString::from(format!("srv-eng-{id_str}")))
                    .p_2()
                    .flex()
                    .items_center()
                    .gap_2()
                    .cursor_pointer()
                    .child(mark)
                    .child(
                        div()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .child(
                                div()
                                    .text_size(px(12.))
                                    .font_weight(FontWeight::BOLD)
                                    .overflow_hidden().whitespace_nowrap()
                                    .child(engine.label()),
                            )
                            .child(
                                div()
                                    .text_size(px(9.5))
                                    .text_color(rgb(p.muted))
                                    .overflow_hidden().whitespace_nowrap()
                                    .child(engine.description()),
                            ),
                    )
                    .on_click(cx.listener(move |s, _, _, cx| {
                        s.create_server_engine = engine;
                        s.create_server_versions.clear();
                        s.create_server_version.clear();
                        s.send(Command::FetchServerVersions(engine), false);
                        cx.notify();
                    })),
                );
            }

            let mut versions_grid = div()
                .id("srv-ver-scroll")
                .max_h(px((height - 400.).max(120.)))
                .overflow_y_scroll()
                .flex()
                .flex_wrap()
                .gap_1();
            if self.create_server_versions.is_empty() {
                versions_grid = versions_grid.child(p.muted("Cargando versiones disponibles…"));
            } else {
                for (i, ver) in self.create_server_versions.iter().take(60).enumerate() {
                    let sel = self.create_server_version == *ver
                        || (self.create_server_version.is_empty() && i == 0);
                    let vc = ver.clone();
                    versions_grid = versions_grid.child(self.button(
                        cx,
                        SharedString::from(format!("srv-v-{i}")),
                        ver.clone(),
                        sel,
                        true,
                        move |s, _| s.create_server_version = vc.clone(),
                    ));
                }
            }

            div()
                .flex()
                .flex_col()
                .gap_3()
                .child(engines_grid)
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .child(
                            div()
                                .font_weight(FontWeight::SEMIBOLD)
                                .child(format!("Versiones de {}", self.create_server_engine.label())),
                        )
                        .child(versions_grid),
                )
                .child(
                    div()
                        .flex()
                        .justify_end()
                        .pt_2()
                        .border_t_1()
                        .border_color(rgb(p.border_subtle))
                        .child(self.button(
                            cx,
                            "srv-step-next",
                            "Siguiente →",
                            true,
                            !self.create_server_versions.is_empty()
                                || !self.create_server_version.is_empty(),
                            |s, _| {
                                if s.create_server_version.is_empty() {
                                    s.create_server_version = s
                                        .create_server_versions
                                        .first()
                                        .cloned()
                                        .unwrap_or_else(|| "1.21.4".into());
                                }
                                s.create_step = 1;
                            },
                        )),
                )
                .into_any_element()
        } else {
            let mut mem_row = div().flex().flex_wrap().gap_1();
            for gb in [1u32, 2, 4, 6, 8, 12, 16] {
                let mb = gb * 1024;
                mem_row = mem_row.child(self.button(
                    cx,
                    SharedString::from(format!("srv-mem-{gb}")),
                    format!("{gb} GB"),
                    self.create_server_mem == mb,
                    true,
                    move |s, _| s.create_server_mem = mb,
                ));
            }
            div()
                .flex()
                .flex_col()
                .gap_3()
                .child(
                    p.panel().child(
                        div().font_weight(FontWeight::BOLD).child(format!(
                            "Servidor {} · Minecraft {}",
                            self.create_server_engine.label(),
                            self.create_server_version
                        )),
                    ),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .child(div().font_weight(FontWeight::SEMIBOLD).child("Nombre del servidor"))
                        .child(
                            p.surface(p.input, false)
                                .h(px(36.))
                                .px_2()
                                .flex()
                                .items_center()
                                .child(Input::new(&self.name).appearance(false)),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .child(div().font_weight(FontWeight::SEMIBOLD).child("Memoria asignada"))
                        .child(mem_row),
                )
                .when(self.prefs.advanced_mode, |d| {
                    d.child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .child(div().font_weight(FontWeight::SEMIBOLD).child("Puerto TCP (avanzado)"))
                            .child(
                                p.surface(p.input, false)
                                    .h(px(34.))
                                    .w(px(160.))
                                    .px_2()
                                    .flex()
                                    .items_center()
                                    .child(Input::new(&self.create_server_port).appearance(false)),
                            ),
                    )
                })
                .child(
                    div()
                        .id("srv-eula-check")
                        .flex()
                        .items_center()
                        .gap_2()
                        .cursor_pointer()
                        .child(
                            div()
                                .size(px(18.))
                                .rounded(px(3.))
                                .border_1()
                                .border_color(rgb(if self.create_server_eula {
                                    p.accent
                                } else {
                                    p.border
                                }))
                                .bg(rgb(if self.create_server_eula {
                                    p.accent
                                } else {
                                    p.input
                                }))
                                .flex()
                                .items_center()
                                .justify_center()
                                .when(self.create_server_eula, |d| {
                                    d.child(icon("check", 12., p.accent_fg))
                                }),
                        )
                        .child("Acepto la EULA de Minecraft (account.mojang.com/documents/minecraft_eula)")
                        .on_click(cx.listener(|s, _, _, cx| {
                            s.create_server_eula = !s.create_server_eula;
                            cx.notify();
                        })),
                )
                .child(
                    div()
                        .flex()
                        .justify_between()
                        .pt_2()
                        .border_t_1()
                        .border_color(rgb(p.border_subtle))
                        .child(self.button(
                            cx,
                            "srv-step-back",
                            "← Atrás",
                            false,
                            true,
                            |s, _| s.create_step = 0,
                        ))
                        .child(self.button(
                            cx,
                            "srv-create-confirm",
                            "Crear servidor",
                            true,
                            !self.busy,
                            |s, cx| {
                                let name = s.name.read(cx).value().trim().to_owned();
                                let final_name = if name.is_empty() {
                                    format!(
                                        "{} {}",
                                        s.create_server_engine.label(),
                                        s.create_server_version
                                    )
                                } else {
                                    name
                                };
                                let port = if s.prefs.advanced_mode {
                                    s.create_server_port
                                        .read(cx)
                                        .value()
                                        .trim()
                                        .parse::<u16>()
                                        .ok()
                                        .filter(|p| *p >= 1024)
                                } else {
                                    None
                                };
                                let engine = s.create_server_engine;
                                let mc_version = s.create_server_version.clone();
                                let memory_mb = s.create_server_mem;
                                let accept_eula = s.create_server_eula;
                                s.create_modal = 0;
                                s.servers_tab = 1;
                                s.send(
                                    Command::CreateServer {
                                        name: final_name,
                                        engine,
                                        mc_version,
                                        memory_mb,
                                        port,
                                        accept_eula,
                                    },
                                    true,
                                );
                            },
                        )),
                )
                .into_any_element()
        };

        div().flex().flex_col().gap_4().child(header).child(body).into_any_element()
    }

    fn create_modpack_body(&self, cx: &Context<Self>, p: Palette, height: f32) -> AnyElement {
        let mut list = div()
            .id("modpack-scroll")
            .max_h(px((height - 220.).max(200.)))
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .gap_2();
        if self.modpack_hits.is_empty() {
            list = list.child(p.muted("Busca modpacks en Modrinth o espera los resultados destacados…"));
        } else {
            for (i, hit) in self.modpack_hits.iter().enumerate() {
                let pid = hit.project_id.clone();
                let title = hit.title.clone();
                list = list.child(
                    p.surface(p.panel, false)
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
                                .gap(px(2.))
                                .child(
                                    div()
                                        .font_weight(FontWeight::BOLD)
                                        .overflow_hidden().whitespace_nowrap()
                                        .child(hit.title.clone()),
                                )
                                .child(p.muted(hit.description.chars().take(110).collect::<String>())),
                        )
                        .child(self.button(
                            cx,
                            SharedString::from(format!("mp-inst-{i}")),
                            "Instalar",
                            true,
                            !self.busy,
                            move |s, _| {
                                s.create_modal = 0;
                                s.send(
                                    Command::InstallModrinthModpack {
                                        project_id: pid.clone(),
                                        name: title.clone(),
                                    },
                                    true,
                                );
                            },
                        )),
                );
            }
        }
        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(self.modal_header(
                cx,
                p,
                "Modpacks en Modrinth",
                "Explora e instala paquetes completos directamente en tu biblioteca.",
            ))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(
                        p.surface(p.input, false)
                            .flex_1()
                            .h(px(34.))
                            .px_2()
                            .flex()
                            .items_center()
                            .child(Input::new(&self.modpack_query).appearance(false)),
                    )
                    .child(self.button(
                        cx,
                        "mp-search-btn",
                        "Buscar",
                        true,
                        true,
                        |s, cx| {
                            let q = s.modpack_query.read(cx).value().trim().to_owned();
                            s.send(Command::BrowseModrinthModpacks(q), false);
                        },
                    )),
            )
            .child(list)
            .into_any_element()
    }
}
