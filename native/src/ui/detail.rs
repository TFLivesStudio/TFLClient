//! Instance Detail workspace matching RC8 (`InstanceDetail.tsx`, `reference-detail.css`):
//! - Header bar with icon, version/loader chips, Export, Play button
//! - Single-row recessed ghost tab strip (ONLY active tab gets accent!)
//! - Non-clipping Overview cards + real session heatmap
//! - Mods/Resource Packs/Shaders with `Instalados | Explorar Modrinth` toggle + switch
//! - Real Worlds (+ ZIP backup), Backups, Screenshots grid, Logs viewer, Management (Duplicate/Rename/RAM/Archive)
use super::{DetailTab, Launcher, NoticeKind, Page};
use crate::modrinth::browser::InstallKey;
use crate::backend::Command;
use crate::content::Kind;
use crate::model::{Instance, Loader, format_date};
use crate::theme::Palette;
use crate::visual::icon;
use gpui::{AnyElement, Context, FontWeight, SharedString, StyledImage, div, px, rgb, prelude::*};
use gpui_component::input::Input;

impl Launcher {
    pub(super) fn reset_explorer(&mut self) {
        self.content_browse_online = false;
        self.modrinth_loading = false;
        self.modrinth_request = self.modrinth_request.wrapping_add(1);
        self.modrinth_hits.clear();
        self.modrinth_clear_query = true;
    }

    fn search_modrinth(&mut self, cx: &Context<Self>) {
        if self.busy || self.visual_fixture { return; }
        let Some(instance) = self.selected.clone() else { return };
        let query = self.modrinth_query.read(cx).value().to_string();
        self.modrinth_request = self.modrinth_request.wrapping_add(1);
        let command = Command::SearchModrinth {
            instance, kind: self.content_kind, query, request: self.modrinth_request,
        };
        self.modrinth_loading = self.tx.try_send(command).is_ok();
        if self.modrinth_loading {
            self.content_browse_online = true;
            self.modrinth_hits.clear();
        } else {
            self.push_notice(NoticeKind::Error, "Modrinth", "No se pudo iniciar la búsqueda.");
        }
    }

    fn start_download(&mut self, key: InstallKey, title: String) {
        if self.busy || self.visual_fixture || self.modrinth_installs.contains_key(&key)
            || self.modrinth_installed.contains_key(&key)
        {
            return;
        }
        if self.tx.try_send(Command::InstallModrinth(key.clone())).is_ok() {
            self.modrinth_installs.insert(key, title);
        } else {
            self.push_notice(NoticeKind::Error, title, "No se pudo iniciar la descarga.");
        }
    }

    pub(super) fn load_content(&mut self) {
        self.content_items.clear();
        self.content_archive = None;
        if let Some(name) = self.selected.clone() {
            self.send(Command::ListContent(name, self.content_kind), true);
        }
    }

    pub(super) fn open_detail_tab(&mut self, tab: DetailTab) {
        if self.detail_tab != tab {
            self.reset_explorer();
        }
        self.detail_tab = tab;
        self.page = match tab {
            DetailTab::Mods => {
                self.content_kind = Kind::Mods;
                self.load_content();
                Page::Content
            }
            DetailTab::Resources => {
                self.content_kind = Kind::Resources;
                self.load_content();
                Page::Content
            }
            DetailTab::Shaders => {
                self.content_kind = Kind::Shaders;
                self.load_content();
                Page::Content
            }
            DetailTab::Worlds => {
                if let Some(name) = self.selected.clone() {
                    self.send(Command::ListWorlds(name), false);
                }
                Page::Manage
            }
            DetailTab::Backups => {
                if let Some(name) = self.selected.clone() {
                    self.send(Command::ListBackups(name), false);
                }
                Page::Manage
            }
            DetailTab::Screenshots => {
                if let Some(name) = self.selected.clone() {
                    self.send(Command::ListScreenshots(name), false);
                }
                Page::Manage
            }
            DetailTab::Logs => {
                if let Some(name) = self.selected.clone() {
                    self.send(Command::ReadLatestLog(name), false);
                }
                Page::Manage
            }
            _ => Page::Manage,
        };
    }

    fn pick_content(&mut self, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        let Some(name) = self.selected.clone() else {
            return;
        };
        let kind = self.content_kind;
        let result = cx.prompt_for_paths(gpui::PathPromptOptions {
            files: true,
            directories: false,
            multiple: true,
            prompt: Some(format!("Añadir {}", kind.label()).into()),
        });
        cx.spawn(async move |weak, cx| {
            if let Ok(Ok(Some(paths))) = result.await
                && !paths.is_empty()
            {
                let _ = weak.update(cx, |s, cx| {
                    if !s.busy
                        && s.selected.as_deref() == Some(name.as_str())
                        && s.content_kind == kind
                    {
                        s.send(Command::AddContent(name.clone(), kind, paths), true);
                        cx.notify();
                    }
                });
            }
        })
        .detach();
    }

    pub(super) fn detail(&self, cx: &Context<Self>, p: Palette) -> AnyElement {
        let Some(i) = self.selected_instance() else {
            return div().child("Selecciona una instancia.").into_any_element();
        };
        if i.is_server() {
            return self.server_detail(i, cx, p);
        }

        let header = p
            .surface(p.library, false)
            .min_h(px(86.))
            .flex_shrink_0()
            .px(px(18.))
            .py(px(12.))
            .flex()
            .items_center()
            .gap_4()
            .child(self.instance_mark(i, p, 56.))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(
                        div()
                            .text_size(px(22.))
                            .font_weight(FontWeight::BOLD)
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .child(i.name.clone()),
                    )
                    .child(
                        div()
                            .flex()
                            .gap_2()
                            .child(
                                p.surface(p.library_card, false)
                                    .px_2()
                                    .py(px(2.))
                                    .text_size(px(11.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(i.mc_version.clone()),
                            )
                            .child(
                                p.surface(p.library_card, false)
                                    .px_2()
                                    .py(px(2.))
                                    .text_size(px(11.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(i.loader.label()),
                            ),
                    ),
            )
            .child(self.control(
                cx,
                "detail-folder",
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .whitespace_nowrap()
                    .child(icon("folder", 15., p.text))
                    .child("Carpeta")
                    .into_any_element(),
                false,
                true,
                |s, _| s.send(Command::OpenFolder(s.selected.clone()), false),
            ))
            .child(self.control(
                cx,
                "detail-play",
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .whitespace_nowrap()
                    .child(icon("play", 14., p.accent_fg))
                    .child("Jugar")
                    .into_any_element(),
                true,
                i.is_supported() && !self.busy && self.ready,
                |s, _| s.launch_selected(),
            ));

        // Single-row recessed ghost tab strip: ONLY active tab receives accent background.
        let tab_defs: [(DetailTab, &'static str, &'static str, bool); 10] = [
            (DetailTab::Overview, "layout-dashboard", "Resumen", true),
            (
                DetailTab::Mods,
                "puzzle",
                "Mods",
                i.is_supported() && i.loader != Loader::Vanilla,
            ),
            (DetailTab::Resources, "layers", "Packs", i.is_supported()),
            (DetailTab::Shaders, "sparkles", "Shaders", i.is_supported()),
            (DetailTab::Servers, "globe", "Servidores", true),
            (DetailTab::Worlds, "globe", "Mundos", true),
            (DetailTab::Screenshots, "images", "Capturas", true),
            (DetailTab::Backups, "archive", "Copias", true),
            (DetailTab::Logs, "terminal", "Registro", true),
            (DetailTab::Settings, "settings", "Configuración", i.is_supported()),
        ];

        let mut tabs = div()
            .bg(rgb(p.input))
            .border_1()
            .border_t_0()
            .border_color(rgb(if p.pixel { p.frame.edge } else { p.border }))
            .px(px(8.))
            .py(px(6.))
            .flex()
            .flex_wrap()
            .items_center()
            .justify_between()
            .gap(px(4.))
            .flex_shrink_0();

        for (tab, glyph, label, enabled) in tab_defs {
            let active = self.detail_tab == tab;
            let fg = if active {
                p.accent_fg
            } else if enabled {
                p.secondary
            } else {
                p.muted
            };
            let btn = if active {
                p.surface_accent(p.accent, true)
            } else {
                div().rounded(px(4.))
            }
            .id(SharedString::from(format!("dtab-{label}")))
            .flex_shrink_0()
            .h(px(29.))
            .px(px(6.))
            .flex()
            .items_center()
            .justify_center()
            .gap(px(4.))
            .text_size(px(11.))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(rgb(fg))
            .opacity(if enabled { 1. } else { 0.45 })
            .whitespace_nowrap()
            .child(icon(glyph, 12.5, fg))
            .child(label);

            let btn = if enabled {
                btn.cursor_pointer()
                    .hover(move |s| if active { s.opacity(0.92) } else { s.bg(rgb(p.elevated)) })
                    .on_click(cx.listener(move |s, _, _, cx| {
                        s.open_detail_tab(tab);
                        cx.notify();
                    }))
                    .into_any_element()
            } else {
                btn.into_any_element()
            };
            tabs = tabs.child(btn);
        }

        let body: AnyElement = match self.detail_tab {
            DetailTab::Overview => self.detail_overview(p, i),
            DetailTab::Mods | DetailTab::Resources | DetailTab::Shaders => {
                self.detail_content(cx, p, i)
            }
            DetailTab::Worlds => self.detail_worlds(cx, p, i),
            DetailTab::Backups => self.detail_backups(cx, p, i),
            DetailTab::Screenshots => self.detail_screenshots(cx, p, i),
            DetailTab::Logs => self.detail_logs(cx, p, i),
            DetailTab::Servers => self.detail_servers(cx, p),
            DetailTab::Settings => self.management_panel(cx, p, i),
        };

        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(rgb(p.library))
            .border_1()
            .border_color(rgb(if p.pixel { p.frame.edge } else { p.border }))
            .rounded(px(if p.pixel { 0. } else { 6. }))
            .p(px(18.))
            .child(header)
            .child(tabs)
            .child(
                div()
                    .id("detail-scroll")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .pt(px(14.))
                    .pb(px(8.))
                    .child(body),
            )
            .into_any_element()
    }

    fn detail_overview(&self, p: Palette, i: &Instance) -> AnyElement {
        let stat = |label: &str, value: String| {
            p.surface(p.input, false)
                .flex_1()
                .min_w_0()
                .min_h(px(62.))
                .p(px(9.))
                .flex()
                .flex_col()
                .justify_between()
                .gap_1()
                .child(
                    div()
                        .text_size(px(9.5))
                        .text_color(rgb(p.muted))
                        .whitespace_nowrap()
                        .child(label.to_owned()),
                )
                .child(
                    div()
                        .text_size(px(13.))
                        .font_weight(FontWeight::BOLD)
                        .whitespace_nowrap()
                        .child(value),
                )
        };
        let card = || {
            p.surface(p.library_card, false)
                .p(px(14.))
                .min_w_0()
                .flex()
                .flex_col()
                .gap(px(10.))
        };
        let m = i.play_time_secs / 60;
        let time = if m >= 60 {
            format!("{} h {} min jugadas", m / 60, m % 60)
        } else {
            format!("{m} min jugados")
        };
        let last = if i.last_played <= 0 {
            "Sin partidas".to_owned()
        } else {
            let now = crate::model::now();
            let days = now.saturating_sub(i.last_played).max(0) / 86400;
            if days == 0 {
                "Última partida: Hoy".into()
            } else {
                format!("Última partida: Hace {days} días")
            }
        };

        let sessions: Vec<_> = self
            .prefs
            .sessions
            .iter()
            .filter(|s| s.instance_uuid == i.uuid)
            .collect();
        let sess_count = sessions.len();
        let total_sess_min: u64 = sessions.iter().map(|s| s.duration_secs / 60).sum();
        let avg_txt = if sess_count > 0 {
            format!("{}m", total_sess_min / sess_count as u64)
        } else {
            "—".into()
        };
        let max_txt = sessions
            .iter()
            .map(|s| s.duration_secs / 60)
            .max()
            .map_or("—".into(), |v| format!("{v}m"));

        // Build 7x24 activity heatmap bucketed by UTC weekday & hour.
        let mut heat = [[0u32; 24]; 7];
        for s in &sessions {
            let days_since_epoch = s.started_at.div_euclid(86400);
            let dow = ((days_since_epoch + 3).rem_euclid(7)) as usize; // Monday = 0
            let hour = (s.started_at.rem_euclid(86400) / 3600) as usize;
            heat[dow][hour] = heat[dow][hour].saturating_add(1);
        }
        let max_heat = heat
            .iter()
            .flat_map(|r| r.iter())
            .copied()
            .max()
            .unwrap_or(0);

        let mut graph = div().flex().flex_col().gap(px(3.));
        let mut hours = div().flex().items_center().gap(px(3.)).child(div().w(px(32.)));
        for hour in 0..24 {
            hours = hours.child(
                div()
                    .flex_1()
                    .text_size(px(9.))
                    .text_color(rgb(p.muted))
                    .child(if hour % 2 == 0 {
                        format!("{hour:02}")
                    } else {
                        String::new()
                    }),
            );
        }
        graph = graph.child(hours);
        for (di, day) in ["lun", "mar", "mié", "jue", "vie", "sáb", "dom"].iter().enumerate() {
            let mut row = div()
                .flex()
                .items_center()
                .gap(px(3.))
                .child(div().w(px(32.)).text_size(px(9.5)).text_color(rgb(p.muted)).child(*day));
            for hr in 0..24 {
                let count = heat[di][hr];
                let cell_color = if count == 0 || max_heat == 0 {
                    p.heat_empty
                } else {
                    crate::theme::mix_rgb(p.heat_empty, p.accent, (count as f32 / max_heat as f32).clamp(0.35, 1.0))
                };
                row = row.child(
                    div()
                        .flex_1()
                        .h(px(15.))
                        .bg(rgb(cell_color))
                        .rounded(px(2.)),
                );
            }
            graph = graph.child(row);
        }

        let mut recent_col = card().flex_1().min_h(px(164.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(icon("history", 13., p.muted))
                    .child(div().text_size(px(10.5)).font_weight(FontWeight::BOLD).text_color(rgb(p.muted)).child("SESIONES RECIENTES")),
            );
        if sessions.is_empty() {
            recent_col = recent_col.child(p.muted("Sin sesiones registradas."));
        } else {
            for s in sessions.iter().rev().take(3) {
                recent_col = recent_col.child(
                    p.surface(p.input, false)
                        .px_2()
                        .py_1()
                        .flex()
                        .justify_between()
                        .text_size(px(11.))
                        .child(format_date(s.started_at))
                        .child(format!("{}m", s.duration_secs / 60)),
                );
            }
        }

        div()
            .flex()
            .flex_col()
            .gap(px(14.))
            .child(
                div()
                    .flex()
                    .gap(px(14.))
                    .child(
                        card()
                            .w(gpui::relative(0.47))
                            .min_h(px(164.))
                            .child(
                                div()
                                    .font_weight(FontWeight::BOLD)
                                    .text_size(px(19.))
                                    .overflow_hidden()
                                    .whitespace_nowrap()
                                    .child(i.name.clone()),
                            )
                            .child(
                                div()
                                    .flex()
                                    .justify_end()
                                    .flex_wrap()
                                    .gap_2()
                                    .child(
                                        p.surface(p.input, false)
                                            .px_2()
                                            .py_1()
                                            .flex()
                                            .items_center()
                                            .gap_1()
                                            .text_size(px(11.))
                                            .child(icon("history", 12., p.muted))
                                            .child(last),
                                    )
                                    .child(
                                        p.surface(p.input, false)
                                            .px_2()
                                            .py_1()
                                            .text_size(px(11.))
                                            .child(if self.running.as_deref() == Some(i.name.as_str()) {
                                                "En ejecución"
                                            } else {
                                                "Detenido"
                                            }),
                                    ),
                            )
                            .child(
                                div()
                                    .flex()
                                    .gap_2()
                                    .child(stat("VERSIÓN MC", i.mc_version.clone()))
                                    .child(stat("CARGADOR", i.loader.label().into()))
                                    .child(stat(
                                        "MEMORIA",
                                        i.max_memory.map_or("Global".into(), |v| format!("{v} MB")),
                                    )),
                            ),
                    )
                    .child(
                        card()
                            .w(gpui::relative(0.28))
                            .min_h(px(164.))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .child(icon("history", 13., p.muted))
                                    .child(
                                        div()
                                            .text_size(px(10.5))
                                            .font_weight(FontWeight::BOLD)
                                            .text_color(rgb(p.muted))
                                            .child("TIEMPO DE JUEGO"),
                                    ),
                            )
                            .child(
                                div()
                                    .text_size(px(20.))
                                    .font_weight(FontWeight::BOLD)
                                    .child(time),
                            )
                            .child(
                                div()
                                    .flex()
                                    .gap_2()
                                    .child(stat("PROMEDIO", avg_txt))
                                    .child(stat("MÁS LARGA", max_txt)),
                            ),
                    )
                    .child(recent_col),
            )
            .child(
                div()
                    .flex()
                    .gap(px(14.))
                    .child(
                        card()
                            .w(gpui::relative(0.47))
                            .min_h(px(200.))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .child(icon("bar-chart", 13., p.muted))
                                    .child(
                                        div()
                                            .text_size(px(10.5))
                                            .font_weight(FontWeight::BOLD)
                                            .text_color(rgb(p.muted))
                                            .child("MAPA DE ACTIVIDAD"),
                                    ),
                            )
                            .child(graph),
                    )
                    .child(
                        card()
                            .flex_1()
                            .min_h(px(200.))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .child(icon("history", 13., p.muted))
                                    .child(
                                        div()
                                            .text_size(px(10.5))
                                            .font_weight(FontWeight::BOLD)
                                            .text_color(rgb(p.muted))
                                            .child("ACTIVIDAD REGISTRADA"),
                                    ),
                            )
                            .child(
                                div()
                                    .flex()
                                    .gap_2()
                                    .child(stat("SESIONES", sess_count.to_string()))
                                    .child(stat("TIEMPO REGISTRADO", format!("{total_sess_min}m"))),
                            )
                            .child(p.muted(
                                "Las sesiones se registran automáticamente al ejecutar Minecraft desde GPUI.",
                            )),
                    ),
            )
            .into_any_element()
    }

    fn detail_content(&self, cx: &Context<Self>, p: Palette, instance: &Instance) -> AnyElement {
        let name = instance.name.clone();
        let managed = self.content_kind.managed(instance);
        let managed_hint = self.t(
            "TFL Selection gestiona los mods de este cliente. Para añadir otros, crea una instancia personalizada.",
            "TFL Selection manages this client’s mods. Create a custom instance to install other mods.",
        );
        let mode_strip = p
            .surface(p.input, false)
            .p_1()
            .flex()
            .gap_1()
            .child(self.button(
                cx,
                "content-mode-local",
                "Instalados",
                !self.content_browse_online,
                !self.busy,
                |s, _| {
                    s.reset_explorer();
                    s.load_content();
                },
            ))
            .child(self.button(
                cx,
                "content-mode-online",
                "Explorar Modrinth",
                self.content_browse_online,
                !self.busy && !self.modrinth_loading,
                |s, cx| s.search_modrinth(cx),
            ));

        if self.content_browse_online {
            let search_bar = div()
                .flex()
                .items_center()
                .gap_2()
                .child(mode_strip)
                .child(
                    p.surface(p.input, false)
                        .flex_1()
                        .min_w(px(160.))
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
                                .child(Input::new(&self.modrinth_query).appearance(false)),
                        ),
                )
                .child(self.button(
                    cx,
                    "modrinth-search-go",
                    "Buscar",
                    true,
                    !self.busy && !self.modrinth_loading,
                    |s, cx| s.search_modrinth(cx),
                ));

            let mut results = div().flex().flex_col().gap_2();
            if self.modrinth_loading {
                results = results.child(p.panel().child(p.muted("Buscando en Modrinth…")));
            } else if self.modrinth_hits.is_empty() {
                results = results.child(p.panel().child(p.muted(format!(
                    "Sin resultados todavía. Pulsa Buscar para explorar {} compatibles con {} ({}).",
                    self.content_kind.label(),
                    instance.mc_version,
                    instance.loader.label()
                ))));
            } else {
                for hit in &self.modrinth_hits {
                    let key = InstallKey {
                        instance: instance.name.clone(),
                        kind: self.content_kind,
                        project_id: hit.project_id.clone(),
                    };
                    let title = hit.title.clone();
                    let installed = self.modrinth_installed.contains_key(&key);
                    let pending = self.modrinth_installs.contains_key(&key);
                    let label = if installed {
                        self.t("Instalado", "Installed")
                    } else if managed {
                        self.t("Solo lectura", "Read only")
                    } else if pending {
                        self.t("Descargando…", "Downloading…")
                    } else {
                        self.t("Instalar", "Install")
                    };
                    results = results.child(
                        p.surface(p.library_card, false)
                            .p_3()
                            .flex()
                            .items_center()
                            .gap_3()
                            .child(self.project_icon(hit, p))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .flex()
                                    .flex_col()
                                    .gap(px(2.))
                                    .child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .gap_2()
                                            .child(
                                                div()
                                                    .font_weight(FontWeight::BOLD)
                                                    .text_size(px(13.))
                                                    .child(hit.title.clone()),
                                            )
                                            .child(p.muted(format!("por {} · {} descargas", hit.author, hit.downloads))),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(11.5))
                                            .text_color(rgb(p.secondary))
                                            .child(hit.description.clone()),
                                    ),
                            )
                            .child(self.button(
                                cx,
                                format!("mr-install-{}", hit.slug),
                                label,
                                !managed && !installed && !pending,
                                !self.busy && !managed && !installed && !pending,
                                move |s, _| s.start_download(key.clone(), title.clone()),
                            )),
                    );
                }
            }
            return div()
                .flex()
                .flex_col()
                .gap_3()
                .child(search_bar)
                .when(managed, |d| d.child(p.muted(managed_hint.clone())))
                .child(p.muted(format!(
                    "{} · Minecraft {} · Descargas verificadas por SHA-512",
                    self.content_kind.label(), instance.mc_version,
                )))
                .child(results)
                .into_any_element();
        }

        let top_bar = div()
            .flex()
            .items_center()
            .flex_wrap()
            .gap_2()
            .child(mode_strip)
            .child(div().flex_1())
            .when(!managed, |d| d.child(self.button(
                cx, "pick-content", "Añadir archivo", true, !self.busy, |s, cx| s.pick_content(cx),
            )))
            .child(self.button(
                cx,
                "open-content-folder",
                "Abrir carpeta",
                false,
                !self.busy,
                move |s, _| s.send(Command::OpenContentFolder(name.clone(), s.content_kind), false),
            ))
            .child(self.button(cx, "reload-content", "Actualizar", false, !self.busy, |s, _| {
                s.load_content()
            }));

        let mut list = div().flex().flex_col().gap_2();
        if self.content_items.is_empty() {
            list = list.child(
                p.panel()
                    .child(p.muted("No hay archivos instalados en esta categoría.")),
            );
        }
        for (index, item) in self.content_items.iter().enumerate() {
            let filename = item.name.clone();
            let archive = filename.clone();
            let confirmed = self.content_archive.as_deref() == Some(filename.as_str());
            let toggle_switch = div()
                .id(SharedString::from(format!("toggle-{index}")))
                .w(px(34.))
                .h(px(18.))
                .rounded_full()
                .bg(rgb(if item.enabled { p.accent } else { p.input }))
                .border_1()
                .border_color(rgb(p.border))
                .p(px(2.))
                .flex()
                .items_center()
                .justify_end()
                .when(!item.enabled, |d| d.justify_start())
                .cursor_pointer()
                .child(
                    div()
                        .size(px(12.))
                        .rounded_full()
                        .bg(rgb(if item.enabled { p.accent_fg } else { p.muted })),
                )
                .on_click(cx.listener(move |s, _, _, cx| {
                    if !s.busy
                        && let Some(n) = s.selected.clone()
                    {
                        s.send(Command::ToggleContent(n, s.content_kind, filename.clone()), true);
                    }
                    cx.notify();
                }));

            list = list.child(
                p.surface(p.library_card, false)
                    .px_3()
                    .py_2()
                    .flex()
                    .items_center()
                    .gap_3()
                    .child(icon("puzzle", 18., if item.enabled { p.accent } else { p.muted }))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .child(
                                div()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_size(px(13.))
                                    .overflow_hidden()
                                    .whitespace_nowrap()
                                    .child(item.name.clone()),
                            )
                            .child(p.muted(format!(
                                "{} · {:.2} MB",
                                if item.enabled { "Activado" } else { "Desactivado" },
                                item.bytes as f64 / 1_048_576.
                            ))),
                    )
                    .when(!managed, |d| d.child(toggle_switch).child(self.button(
                        cx,
                        format!("archive-content-{index}"),
                        if confirmed { "Confirmar" } else { "Archivar" },
                        confirmed,
                        !self.busy,
                        move |s, _| {
                            if s.content_archive.as_deref() == Some(archive.as_str()) {
                                if let Some(n) = s.selected.clone() {
                                    s.send(
                                        Command::ArchiveContent(n, s.content_kind, archive.clone()),
                                        true,
                                    );
                                }
                                s.content_archive = None;
                            } else {
                                s.content_archive = Some(archive.clone());
                            }
                        },
                    ))),
            );
        }
        div().flex().flex_col().gap_3().child(top_bar)
            .when(managed, |d| d.child(p.muted(managed_hint)))
            .child(list).into_any_element()
    }

    fn detail_worlds(&self, cx: &Context<Self>, p: Palette, i: &Instance) -> AnyElement {
        let name = i.name.clone();
        let mut list = div().flex().flex_col().gap_2();
        if self.worlds.is_empty() {
            list = list.child(p.panel().child(p.muted("No se encontraron mundos en saves/.")));
        }
        for (idx, w) in self.worlds.iter().enumerate() {
            let inst_c = name.clone();
            let world_c = w.name.clone();
            list = list.child(
                p.surface(p.library_card, false)
                    .p_3()
                    .flex()
                    .items_center()
                    .gap_3()
                    .child(icon("globe", 20., p.accent))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .child(div().font_weight(FontWeight::BOLD).child(w.name.clone()))
                            .child(p.muted(format!(
                                "{:.1} MB · {}",
                                w.bytes as f64 / 1_048_576.,
                                format_date(w.modified)
                            ))),
                    )
                    .child(self.button(
                        cx,
                        format!("backup-world-{idx}"),
                        "Crear copia",
                        false,
                        !self.busy,
                        move |s, _| {
                            s.send(Command::BackupWorld(inst_c.clone(), world_c.clone()), true);
                        },
                    )),
            );
        }
        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(
                div()
                    .flex()
                    .gap_2()
                    .child(self.button(cx, "worlds-folder", "Abrir saves/", false, true, move |s, _| {
                        s.send(Command::OpenSubfolder(name.clone(), "saves".into()), false)
                    }))
                    .child(self.button(cx, "worlds-refresh", "Actualizar", false, true, |s, _| {
                        if let Some(n) = s.selected.clone() {
                            s.send(Command::ListWorlds(n), false);
                        }
                    })),
            )
            .child(list)
            .into_any_element()
    }

    fn detail_backups(&self, cx: &Context<Self>, p: Palette, i: &Instance) -> AnyElement {
        let name = i.name.clone();
        let mut list = div().flex().flex_col().gap_2();
        if self.backups.is_empty() {
            list = list.child(p.panel().child(p.muted("Aún no hay copias en backups/.")));
        }
        for b in &self.backups {
            list = list.child(
                p.surface(p.library_card, false)
                    .p_3()
                    .flex()
                    .items_center()
                    .gap_3()
                    .child(icon("archive", 18., p.accent))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .child(div().font_weight(FontWeight::BOLD).child(b.name.clone()))
                            .child(p.muted(format!(
                                "{:.2} MB · {}",
                                b.bytes as f64 / 1_048_576.,
                                format_date(b.modified)
                            ))),
                    ),
            );
        }
        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(
                div()
                    .flex()
                    .gap_2()
                    .child(self.button(cx, "backups-folder", "Abrir backups/", false, true, move |s, _| {
                        s.send(Command::OpenSubfolder(name.clone(), "backups".into()), false)
                    }))
                    .child(self.button(cx, "backups-refresh", "Actualizar", false, true, |s, _| {
                        if let Some(n) = s.selected.clone() {
                            s.send(Command::ListBackups(n), false);
                        }
                    })),
            )
            .child(list)
            .into_any_element()
    }

    fn detail_screenshots(&self, cx: &Context<Self>, p: Palette, i: &Instance) -> AnyElement {
        let name = i.name.clone();
        let mut grid = div().flex().flex_wrap().gap_3();
        if self.screenshots.is_empty() {
            grid = grid.child(p.panel().w_full().child(p.muted("No hay capturas en screenshots/.")));
        } else {
            for s_item in &self.screenshots {
                let p_open = s_item.path.clone();
                grid = grid.child(
                    p.surface(p.library_card, false)
                        .id(SharedString::from(format!("shot-{}", s_item.name)))
                        .w(px(230.))
                        .p_2()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .cursor_pointer()
                        .child(
                            gpui::img(s_item.thumbnail.clone())
                                .w_full()
                                .h(px(124.))
                                .object_fit(gpui::ObjectFit::Cover),
                        )
                        .child(p.muted(s_item.name.clone()))
                        .on_click(cx.listener(move |_, _, _, cx| {
                            let _ = p_open.parent().map(|dir| {
                                #[cfg(windows)]
                                let _ = std::process::Command::new("explorer.exe").arg(dir).spawn();
                                #[cfg(all(unix, not(target_os = "macos")))]
                                let _ = std::process::Command::new("xdg-open").arg(dir).spawn();
                            });
                            cx.notify();
                        })),
                );
            }
        }
        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(
                div()
                    .flex()
                    .gap_2()
                    .child(self.button(cx, "shots-folder", "Abrir screenshots/", false, true, move |s, _| {
                        s.send(Command::OpenSubfolder(name.clone(), "screenshots".into()), false)
                    }))
                    .child(self.button(cx, "shots-refresh", "Actualizar", false, true, |s, _| {
                        if let Some(n) = s.selected.clone() {
                            s.send(Command::ListScreenshots(n), false);
                        }
                    })),
            )
            .child(grid)
            .into_any_element()
    }

    fn detail_logs(&self, cx: &Context<Self>, p: Palette, i: &Instance) -> AnyElement {
        let name = i.name.clone();
        let copy_text = if !self.logs.is_empty() {
            self.logs.iter().cloned().collect::<Vec<_>>().join("\n")
        } else {
            self.instance_log.join("\n")
        };
        let mut box_el = p
            .surface(p.input, false)
            .id("detail-log-box")
            .p_3()
            .max_h(px(360.))
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .gap(px(2.));
        let lines: Vec<&String> = if !self.logs.is_empty() {
            self.logs.iter().collect()
        } else {
            self.instance_log.iter().collect()
        };
        if lines.is_empty() {
            box_el = box_el.child(p.muted("No hay líneas registradas todavía."));
        } else {
            for line in lines {
                box_el = box_el.child(
                    div()
                        .text_size(px(11.))
                        .text_color(rgb(p.secondary))
                        .child((*line).clone()),
                );
            }
        }
        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(
                div()
                    .flex()
                    .gap_2()
                    .child(self.button(cx, "log-refresh", "Cargar latest.log", false, true, |s, _| {
                        if let Some(n) = s.selected.clone() {
                            s.send(Command::ReadLatestLog(n), false);
                        }
                    }))
                    .child(self.button(cx, "log-copy", "Copiar registro", false, !copy_text.is_empty(), move |s, cx| {
                        cx.write_to_clipboard(gpui::ClipboardItem::new_string(copy_text.clone()));
                        s.status = "Registro copiado al portapapeles".into();
                    }))
                    .child(self.button(cx, "log-folder", "Abrir logs/", false, true, move |s, _| {
                        s.send(Command::OpenSubfolder(name.clone(), "logs".into()), false)
                    })),
            )
            .child(box_el)
            .into_any_element()
    }

    fn detail_servers(&self, cx: &Context<Self>, p: Palette) -> AnyElement {
        let mut list = div().flex().flex_col().gap_2();
        if self.prefs.favorite_servers.is_empty() {
            list = list.child(p.panel().child(p.muted("Añade servidores desde la sección Servidores.")));
        } else {
            for srv in &self.prefs.favorite_servers {
                let addr = srv.address.clone();
                list = list.child(
                    p.surface(p.library_card, false)
                        .p_3()
                        .flex()
                        .items_center()
                        .gap_3()
                        .child(icon("globe", 18., p.accent))
                        .child(div().flex_1().child(div().font_weight(FontWeight::BOLD).child(srv.name.clone())).child(p.muted(srv.address.clone())))
                        .child(self.button(cx, format!("dsrv-cp-{}", srv.id), "Copiar IP", false, true, move |s, cx| {
                            cx.write_to_clipboard(gpui::ClipboardItem::new_string(addr.clone()));
                            s.status = format!("Copiada: {addr}");
                        })),
                );
            }
        }
        div().flex().flex_col().gap_3().child(list).into_any_element()
    }

    fn management_panel(&self, cx: &Context<Self>, p: Palette, instance: &Instance) -> AnyElement {
        let mut ram = div().flex().gap_2().flex_wrap();
        for memory in crate::model::memory_presets() {
            let label = memory.map_or("Global".into(), |v| if v % 1024 == 0 { format!("{} GiB", v / 1024) } else { format!("{v} MiB") });
            ram = ram.child(self.button(
                cx,
                format!("instance-ram-{label}"),
                label,
                self.edit_memory == memory,
                !self.busy,
                move |s, _| s.edit_memory = memory,
            ));
        }
        let dup_name = instance.name.clone();
        let mut archive = p
            .panel()
            .child(div().font_weight(FontWeight::BOLD).child("Archivar instancia"))
            .child(p.muted(
                "Mueve la instancia completa a archived/. Puedes restaurarla desde Configuración → General.",
            ));
        if self.confirm_archive {
            archive = archive.child(
                div()
                    .flex()
                    .gap_2()
                    .child(self.button(
                        cx,
                        "archive-confirm",
                        "Confirmar archivo",
                        true,
                        !self.busy,
                        |s, _| {
                            if let Some(name) = s.selected.clone() {
                                s.send(Command::ArchiveInstance(name), true);
                                s.page = Page::Library;
                                s.confirm_archive = false;
                            }
                        },
                    ))
                    .child(self.button(cx, "archive-cancel", "Cancelar", false, true, |s, _| {
                        s.confirm_archive = false
                    })),
            );
        } else {
            archive = archive.child(
                div()
                    .flex()
                    .gap_2()
                    .child(self.button(
                        cx,
                        "duplicate-instance",
                        "Duplicar instancia",
                        false,
                        !self.busy,
                        move |s, _| {
                            s.send(Command::DuplicateInstance(dup_name.clone()), true);
                            s.page = Page::Library;
                        },
                    ))
                    .child(self.button(cx, "archive", "Archivar", false, !self.busy, |s, _| {
                        s.confirm_archive = true
                    })),
            );
        }
        div()
            .flex()
            .flex_col()
            .gap_4()
            .child(
                p.panel()
                    .child(div().font_weight(FontWeight::BOLD).child("Cambiar nombre"))
                    .child(
                        p.surface(p.input, false)
                            .h(px(36.))
                            .px_2()
                            .flex()
                            .items_center()
                            .child(div().flex_1().min_w_0().child(Input::new(&self.edit_name).appearance(false))),
                    )
                    .child(div().font_weight(FontWeight::BOLD).child("Memoria dedicada"))
                    .child(ram)
                    .child(
                        div().child(self.button(
                            cx,
                            "save-management",
                            "Guardar cambios",
                            true,
                            !self.busy,
                            |s, cx| {
                                if let Some(name) = s.selected.clone() {
                                    let entered = s.edit_name.read(cx).value().to_string();
                                    let new_name = if entered.trim().is_empty() {
                                        name.clone()
                                    } else {
                                        entered.trim().into()
                                    };
                                    s.send(
                                        Command::UpdateInstance {
                                            name,
                                            new_name,
                                            memory: s.edit_memory,
                                        },
                                        true,
                                    );
                                    s.page = Page::Library;
                                }
                            },
                        )),
                    ),
            )
            .child(archive)
            .into_any_element()
    }

    fn server_detail(&self, i: &Instance, cx: &Context<Self>, p: Palette) -> AnyElement {
        let name = i.name.clone();
        let name_toggle = name.clone();
        let name_eula = name.clone();
        let name_cmd = name.clone();
        let name_reload = name.clone();
        let name_save_props = name.clone();
        let name_folder = name.clone();
        let engine = i
            .extra
            .get("server_type")
            .and_then(|v| v.as_str())
            .unwrap_or("vanilla")
            .to_ascii_uppercase();
        let (running, local_ip, port, eula_accepted) = self
            .server_status
            .get(&name)
            .cloned()
            .unwrap_or((false, None, 25565, true));
        let local_addr = format!("localhost:{port}");
        let lan_addr = local_ip.map(|ip| format!("{ip}:{port}"));

        let header = p
            .surface(p.library, false)
            .min_h(px(86.))
            .flex_shrink_0()
            .px(px(18.))
            .py(px(12.))
            .flex()
            .items_center()
            .gap_4()
            .child(self.instance_mark(i, p, 56.))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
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
                                    .text_size(px(22.))
                                    .font_weight(FontWeight::BOLD)
                                    .overflow_hidden()
                                    .whitespace_nowrap()
                                    .child(name.clone()),
                            )
                            .child(
                                div()
                                    .px_2()
                                    .py(px(2.))
                                    .rounded(px(99.))
                                    .bg(rgb(if running { 0x166534 } else { p.elevated }))
                                    .text_size(px(10.5))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(if running { 0x86efac } else { p.muted }))
                                    .child(if running { "En línea" } else { "Detenido" }),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(
                                p.surface(p.library_card, false)
                                    .px_2()
                                    .py(px(2.))
                                    .text_size(px(11.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(i.mc_version.clone()),
                            )
                            .child(
                                p.surface(p.library_card, false)
                                    .px_2()
                                    .py(px(2.))
                                    .text_size(px(11.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(engine),
                            )
                            .child(p.muted(format!("Puerto {port}"))),
                    ),
            )
            .child(self.control(
                cx,
                "srv-det-folder",
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .whitespace_nowrap()
                    .child(icon("folder", 15., p.text))
                    .child("Carpeta")
                    .into_any_element(),
                false,
                true,
                move |s, _| s.send(Command::OpenFolder(Some(name_folder.clone())), false),
            ))
            .child(self.control(
                cx,
                "srv-det-power",
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .whitespace_nowrap()
                    .child(icon(
                        if running { "stop" } else { "play" },
                        14.,
                        if running { 0xffffff } else { p.accent_fg },
                    ))
                    .child(if running { "Detener" } else { "Iniciar" })
                    .into_any_element(),
                !running,
                running || eula_accepted,
                move |s, _| {
                    if running {
                        s.send(Command::StopServer(name_toggle.clone()), false);
                    } else {
                        s.send(Command::LaunchServer(name_toggle.clone()), false);
                    }
                },
            ));

        let tab_bar = div()
            .bg(rgb(p.input))
            .border_1()
            .border_t_0()
            .border_color(rgb(if p.pixel { p.frame.edge } else { p.border }))
            .px(px(10.))
            .py(px(6.))
            .flex()
            .items_center()
            .gap_2()
            .flex_shrink_0()
            .child(self.button(
                cx,
                "srv-dtab-console",
                "Consola",
                !matches!(self.detail_tab, DetailTab::Logs | DetailTab::Settings),
                true,
                |s, _| s.detail_tab = DetailTab::Overview,
            ))
            .child(self.button(
                cx,
                "srv-dtab-props",
                "server.properties",
                self.detail_tab == DetailTab::Logs,
                true,
                move |s, _| {
                    s.detail_tab = DetailTab::Logs;
                    if let Some(sel) = s.selected.clone() {
                        s.send(Command::ReadServerProperties(sel), false);
                    }
                },
            ))
            .child(self.button(
                cx,
                "srv-dtab-settings",
                "Configuración",
                self.detail_tab == DetailTab::Settings,
                true,
                |s, _| s.detail_tab = DetailTab::Settings,
            ));

        let local_copy = local_addr.clone();
        let conn_strip = p
            .surface(p.panel, false)
            .px_3()
            .py_2()
            .flex()
            .flex_wrap()
            .items_center()
            .justify_between()
            .gap_3()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_4()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(icon("signal", 14., p.accent))
                            .child(div().text_size(px(12.)).font_weight(FontWeight::SEMIBOLD).child(format!("Local: {local_addr}"))),
                    )
                    .when_some(lan_addr.clone(), |d, lan| {
                        d.child(
                            div()
                                .flex()
                                .items_center()
                                .gap_2()
                                .child(icon("globe-2", 14., p.muted))
                                .child(p.muted(format!("LAN: {lan}"))),
                        )
                    }),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(self.button(
                        cx,
                        "srv-copy-local",
                        "Copiar local",
                        false,
                        true,
                        move |s, cx| {
                            cx.write_to_clipboard(gpui::ClipboardItem::new_string(local_copy.clone()));
                            s.push_notice(super::NoticeKind::Info, "Dirección copiada", local_copy.clone());
                        },
                    ))
                    .when_some(lan_addr, |d, lan| {
                        d.child(self.button(
                            cx,
                            "srv-copy-lan",
                            "Copiar LAN",
                            false,
                            true,
                            move |s, cx| {
                                cx.write_to_clipboard(gpui::ClipboardItem::new_string(lan.clone()));
                                s.push_notice(super::NoticeKind::Info, "IP LAN copiada", lan.clone());
                            },
                        ))
                    }),
            );

        let body: AnyElement = match self.detail_tab {
            DetailTab::Logs => p
                .panel()
                .flex_1()
                .min_h_0()
                .gap_3()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(div().font_weight(FontWeight::BOLD).child("Editor de server.properties"))
                        .child(
                            div()
                                .flex()
                                .gap_2()
                                .child(self.button(
                                    cx,
                                    "srv-props-reload",
                                    "Recargar",
                                    false,
                                    true,
                                    move |s, _| {
                                        s.send(Command::ReadServerProperties(name_reload.clone()), false);
                                    },
                                ))
                                .child(self.button(
                                    cx,
                                    "srv-props-save",
                                    "Guardar",
                                    true,
                                    true,
                                    move |s, cx| {
                                        let content = s.server_props_input.read(cx).value().to_string();
                                        s.send(
                                            Command::SaveServerProperties(name_save_props.clone(), content),
                                            false,
                                        );
                                    },
                                )),
                        ),
                )
                .child(
                    p.surface(p.input, false)
                        .flex_1()
                        .min_h(px(180.))
                        .p_2()
                        .child(Input::new(&self.server_props_input).appearance(false)),
                )
                .child(p.muted("Reinicia el servidor después de guardar cambios para que surtan efecto."))
                .into_any_element(),
            DetailTab::Settings => self.management_panel(cx, p, i),
            _ => {
                let mut log_el = div()
                    .id("srv-console-scroll")
                    .flex_1()
                    .min_h(px(200.))
                    .overflow_y_scroll()
                    .bg(rgb(p.input))
                    .border_1()
                    .border_color(rgb(p.border_subtle))
                    .rounded(px(4.))
                    .p_3()
                    .flex()
                    .flex_col()
                    .gap(px(2.));
                if let Some(lines) = self.server_logs.get(&name) {
                    if lines.is_empty() {
                        log_el = log_el.child(p.muted("El servidor aún no ha emitido salida."));
                    } else {
                        for line in lines {
                            log_el = log_el.child(
                                div()
                                    .text_size(px(11.5))
                                    .text_color(rgb(p.secondary))
                                    .child(line.clone()),
                            );
                        }
                    }
                } else {
                    log_el = log_el.child(p.muted("Inicia el servidor para ver la consola en tiempo real."));
                }
                div()
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(log_el)
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(
                                p.surface(p.input, false)
                                    .flex_1()
                                    .h(px(36.))
                                    .px_2()
                                    .flex()
                                    .items_center()
                                    .child(Input::new(&self.server_cmd_input).appearance(false)),
                            )
                            .child(self.control(
                                cx,
                                "srv-send-cmd",
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .whitespace_nowrap()
                                    .child(icon("send", 13., p.accent_fg))
                                    .child("Enviar")
                                    .into_any_element(),
                                true,
                                running,
                                move |s, cx| {
                                    let cmd = s.server_cmd_input.read(cx).value().trim().to_owned();
                                    if !cmd.is_empty() {
                                        s.send(Command::SendServerCommand(name_cmd.clone(), cmd), false);
                                        s.server_cmd_clear = true;
                                    }
                                },
                            )),
                    )
                    .into_any_element()
            }
        };

        div()
            .size_full()
            .min_h_0()
            .flex()
            .flex_col()
            .gap_3()
            .p_4()
            .bg(rgb(p.workspace))
            .border_1()
            .border_color(rgb(if p.pixel { p.frame.edge } else { p.border }))
            .rounded(px(if p.pixel { 0. } else { 6. }))
            .child(div().flex().flex_col().child(header).child(tab_bar))
            .when(!eula_accepted, |d| {
                d.child(
                    p.surface_outlined(0x422006, 0xeab308, false, 5.)
                        .p_3()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap_3()
                        .child(
                            div()
                                .flex_1()
                                .text_size(px(12.))
                                .text_color(rgb(0xfef08a))
                                .child("Debes aceptar la EULA de Minecraft antes de iniciar este servidor."),
                        )
                        .child(self.button(
                            cx,
                            "srv-accept-eula",
                            "Aceptar EULA",
                            true,
                            true,
                            move |s, _| {
                                s.send(Command::AcceptServerEula(name_eula.clone()), false);
                            },
                        )),
                )
            })
            .child(conn_strip)
            .child(body)
            .into_any_element()
    }
}
