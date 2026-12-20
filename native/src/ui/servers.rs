//! Public Servers Directory (24 servers, live TCP ping, spotlights, saved sidebar)
//! and self-hosted local server instances management.
use super::{DetailTab, Launcher, Page};
use crate::backend::Command;
use crate::model::{SavedServer, validate_server_address};
use crate::servers::{PUBLIC_DIRECTORY, SPOTLIGHT_COVERS};
use crate::theme::Palette;
use crate::visual::{self, icon};
use gpui::{
    AnyElement, Context, FontWeight, ObjectFit, SharedString, StyledImage, div, px, rgb, rgba,
    prelude::*,
};
use gpui_component::input::Input;

const PAGE_SIZE: usize = 12;

fn format_players(n: u32) -> String {
    let s = n.to_string();
    let mut out = String::with_capacity(s.len() + 4);
    for (i, ch) in s.chars().rev().enumerate() {
        if i > 0 && i % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    out.chars().rev().collect()
}

fn ping_color(ms: Option<u64>, online: bool, p: Palette) -> u32 {
    if !online {
        return p.muted;
    }
    match ms {
        Some(v) if v < 90 => 0x22c55e,
        Some(v) if v < 180 => 0xeab308,
        Some(_) => 0xef4444,
        None => 0x22c55e,
    }
}

impl Launcher {
    pub(super) fn ping_all_directory(&mut self) {
        let mut addrs: Vec<String> = PUBLIC_DIRECTORY.iter().map(|(_, a, _)| (*a).into()).collect();
        for fav in &self.prefs.favorite_servers {
            if !addrs.iter().any(|a| a.eq_ignore_ascii_case(&fav.address)) {
                addrs.push(fav.address.clone());
            }
        }
        self.send(Command::PingServers(addrs), false);
    }

    pub(super) fn toggle_favorite_server(&mut self, name: &str, address: &str) {
        let mut next = self.prefs.clone();
        if let Some(pos) = next
            .favorite_servers
            .iter()
            .position(|s| s.address.eq_ignore_ascii_case(address))
        {
            next.favorite_servers.remove(pos);
        } else {
            next.favorite_servers.push(SavedServer {
                id: format!("srv-{}", address.to_ascii_lowercase()),
                name: name.to_owned(),
                address: address.to_owned(),
            });
        }
        self.save(next);
    }

    fn server_favicon(&self, address: &str, side: f32, p: Palette) -> AnyElement {
        if let Some(status) = self.server_pings.get(&address.to_ascii_lowercase())
            && let Some(img) = &status.favicon
        {
            return gpui::img(img.clone())
                .size(px(side))
                .rounded(px(if p.pixel { 0. } else { 4. }))
                .object_fit(ObjectFit::Contain)
                .into_any_element();
        }
        div()
            .size(px(side))
            .rounded(px(if p.pixel { 0. } else { 5. }))
            .bg(rgb(p.elevated))
            .border_1()
            .border_color(rgb(p.border_subtle))
            .flex()
            .items_center()
            .justify_center()
            .flex_shrink_0()
            .child(icon("server", side * 0.56, p.accent))
            .into_any_element()
    }

    pub(super) fn servers_view(&self, cx: &Context<Self>, p: Palette, width: f32) -> AnyElement {
        let header = div()
            .flex()
            .items_center()
            .justify_between()
            .gap_3()
            .flex_wrap()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_3()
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
                            .child(icon("globe-2", 18., p.accent)),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .child(
                                div()
                                    .text_size(px(20.))
                                    .font_weight(FontWeight::BOLD)
                                    .child(self.t("Servidores", "Servers")),
                            )
                            .child(if self.prefs.advanced_mode {
                                p.muted(self.t(
                                    "Directorio público en vivo, favoritos guardados y tus propios servidores locales.",
                                    "Live public directory, saved favorites, and your local server instances.",
                                ))
                            } else {
                                p.muted(self.t(
                                    "Explora servidores y administra tus instancias locales.",
                                    "Browse servers and manage your local instances.",
                                ))
                            }),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(self.control(
                        cx,
                        "srv-refresh-ping",
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .whitespace_nowrap()
                            .child(icon("refresh", 14., p.text))
                            .child(self.t("Actualizar ping", "Refresh ping"))
                            .into_any_element(),
                        false,
                        true,
                        |s, _| s.ping_all_directory(),
                    ))
                    .child(self.control(
                        cx,
                        "srv-new-instance",
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .whitespace_nowrap()
                            .child(icon("plus", 14., p.accent_fg))
                            .child(self.t("Crear servidor", "Create server"))
                            .into_any_element(),
                        true,
                        true,
                        |s, _| s.open_create_server(),
                    )),
            );

        let local_count = self.instances.iter().filter(|i| i.is_server()).count();
        let seg_tabs = div().flex().child(
            p.surface(p.panel, false)
                .p(px(3.))
                .flex()
                .items_center()
                .gap_1()
                .child(self.button(
                    cx,
                    "srv-tab-public",
                    format!("{} ({})", self.t("Públicos", "Public"), PUBLIC_DIRECTORY.len()),
                    self.servers_tab == 0,
                    true,
                    |s, _| s.servers_tab = 0,
                ))
                .child(self.button(
                    cx,
                    "srv-tab-local",
                    format!("{} ({local_count})", self.t("Mis instancias", "My instances")),
                    self.servers_tab == 1,
                    true,
                    |s, _| s.servers_tab = 1,
                )),
        );

        let body: AnyElement = if self.servers_tab == 0 {
            self.servers_public_tab(cx, p, width)
        } else {
            self.servers_local_tab(cx, p)
        };

        div()
            .id("servers-scroll")
            .size_full()
            .overflow_y_scroll()
            .p_4()
            .bg(rgb(p.workspace))
            .border_1()
            .border_color(rgb(p.border))
            .rounded(px(if p.pixel { 0. } else { 8. }))
            .flex()
            .flex_col()
            .gap_4()
            .child(header)
            .child(seg_tabs)
            .child(body)
            .into_any_element()
    }

    fn servers_public_tab(&self, cx: &Context<Self>, p: Palette, width: f32) -> AnyElement {
        let wide = width >= 1040.;

        // 4 Featured spotlight cards
        let mut spotlights = div().grid().gap_3();
        spotlights = if width >= 1120. {
            spotlights.grid_cols(4)
        } else {
            spotlights.grid_cols(2)
        };
        for (idx, &(name, addr, lang)) in PUBLIC_DIRECTORY.iter().take(4).enumerate() {
            let ping = self.server_pings.get(&addr.to_ascii_lowercase());
            let online = ping.is_some_and(|s| s.online);
            let players_text = ping
                .and_then(|s| s.players_online)
                .map(format_players)
                .unwrap_or_else(|| "—".into());
            let ms_text = ping
                .and_then(|s| s.latency_ms)
                .map(|m| format!("{m} ms"))
                .unwrap_or_else(|| "Sin ping".into());
            let cover_ver = SPOTLIGHT_COVERS.get(idx).copied().unwrap_or("1.21.4");
            let cover_bg: AnyElement = if let Some(path) = visual::banner_asset(cover_ver) {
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
            let is_fav = self
                .prefs
                .favorite_servers
                .iter()
                .any(|f| f.address.eq_ignore_ascii_case(addr));
            let name_s = name.to_owned();
            let addr_s = addr.to_owned();
            spotlights = spotlights.child(
                div()
                    .id(SharedString::from(format!("spot-{idx}")))
                    .relative()
                    .h(px(122.))
                    .overflow_hidden()
                    .rounded(px(if p.pixel { 0. } else { 8. }))
                    .border_1()
                    .border_color(rgb(p.border))
                    .flex()
                    .flex_col()
                    .justify_between()
                    .p_3()
                    .child(cover_bg)
                    .child(
                        div()
                            .absolute()
                            .top_0()
                            .left_0()
                            .size_full()
                            .bg(rgba(0x070a12b8)),
                    )
                    .child(
                        div()
                            .relative()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap_2()
                            .child(
                                div()
                                    .px_2()
                                    .py(px(2.))
                                    .rounded(px(if p.pixel { 0. } else { 4. }))
                                    .bg(rgba(0x00000088))
                                    .text_size(px(10.))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(rgb(0xf8fafc))
                                    .child(lang.to_ascii_uppercase()),
                            )
                            .child(
                                div()
                                    .id(SharedString::from(format!("spot-fav-{idx}")))
                                    .p_1()
                                    .rounded(px(4.))
                                    .bg(rgba(0x00000077))
                                    .cursor_pointer()
                                    .child(icon(
                                        if is_fav { "star-filled" } else { "star" },
                                        13.,
                                        if is_fav { 0xfacc15 } else { 0xe2e8f0 },
                                    ))
                                    .on_click(cx.listener(move |s, _, _, cx| {
                                        s.toggle_favorite_server(&name_s, &addr_s);
                                        cx.notify();
                                    })),
                            ),
                    )
                    .child(
                        div()
                            .relative()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(self.server_favicon(addr, 30., p))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .flex()
                                    .flex_col()
                                    .child(
                                        div()
                                            .text_size(px(13.5))
                                            .font_weight(FontWeight::BOLD)
                                            .text_color(rgb(0xffffff))
                                            .overflow_hidden().whitespace_nowrap()
                                            .child(name),
                                    )
                                    .child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .gap_2()
                                            .text_size(px(11.))
                                            .text_color(rgb(0xcbd5e1))
                                            .child(
                                                div()
                                                    .size(px(6.))
                                                    .rounded_full()
                                                    .bg(rgb(ping_color(
                                                        ping.and_then(|s| s.latency_ms),
                                                        online,
                                                        p,
                                                    ))),
                                            )
                                            .child(format!("{players_text} jug."))
                                            .child("·")
                                            .child(ms_text),
                                    ),
                            ),
                    ),
            );
        }

        // Toolbar: Search + lang filter + sort
        let q = self.server_search.read(cx).value().trim().to_lowercase();
        let mut entries: Vec<(&'static str, &'static str, &'static str)> = PUBLIC_DIRECTORY
            .iter()
            .copied()
            .filter(|(name, addr, lang)| {
                let lang_ok = self.server_filter_lang == "all" || *lang == self.server_filter_lang;
                let q_ok = q.is_empty()
                    || name.to_lowercase().contains(&q)
                    || addr.to_lowercase().contains(&q);
                lang_ok && q_ok
            })
            .collect();
        match self.server_sort {
            1 => entries.sort_by(|a, b| {
                let pa = self
                    .server_pings
                    .get(&a.1.to_ascii_lowercase())
                    .and_then(|s| s.players_online)
                    .unwrap_or(0);
                let pb = self
                    .server_pings
                    .get(&b.1.to_ascii_lowercase())
                    .and_then(|s| s.players_online)
                    .unwrap_or(0);
                pb.cmp(&pa)
            }),
            2 => entries.sort_by(|a, b| {
                let ma = self
                    .server_pings
                    .get(&a.1.to_ascii_lowercase())
                    .and_then(|s| s.latency_ms)
                    .unwrap_or(u64::MAX);
                let mb = self
                    .server_pings
                    .get(&b.1.to_ascii_lowercase())
                    .and_then(|s| s.latency_ms)
                    .unwrap_or(u64::MAX);
                ma.cmp(&mb)
            }),
            _ => {}
        }

        let total = entries.len();
        let pages = total.div_ceil(PAGE_SIZE).max(1);
        let page = self.server_page.min(pages - 1);
        let start = page * PAGE_SIZE;
        let slice = &entries[start.min(total)..(start + PAGE_SIZE).min(total)];

        let toolbar = div()
            .flex()
            .items_center()
            .flex_wrap()
            .gap_2()
            .child(
                p.surface(p.input, false)
                    .flex_1()
                    .min_w(px(190.))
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
                            .child(Input::new(&self.server_search).appearance(false)),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_1()
                    .child(self.button(
                        cx,
                        "srv-lang-all",
                        "Todos",
                        self.server_filter_lang == "all",
                        true,
                        |s, _| {
                            s.server_filter_lang = "all";
                            s.server_page = 0;
                        },
                    ))
                    .child(self.button(
                        cx,
                        "srv-lang-es",
                        "ES",
                        self.server_filter_lang == "es",
                        true,
                        |s, _| {
                            s.server_filter_lang = "es";
                            s.server_page = 0;
                        },
                    ))
                    .child(self.button(
                        cx,
                        "srv-lang-en",
                        "EN",
                        self.server_filter_lang == "en",
                        true,
                        |s, _| {
                            s.server_filter_lang = "en";
                            s.server_page = 0;
                        },
                    )),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_1()
                    .child(self.button(
                        cx,
                        "srv-sort-orig",
                        "Original",
                        self.server_sort == 0,
                        true,
                        |s, _| s.server_sort = 0,
                    ))
                    .child(self.button(
                        cx,
                        "srv-sort-players",
                        "Más jugadores",
                        self.server_sort == 1,
                        true,
                        |s, _| s.server_sort = 1,
                    ))
                    .child(self.button(
                        cx,
                        "srv-sort-ping",
                        "Menor ping",
                        self.server_sort == 2,
                        true,
                        |s, _| s.server_sort = 2,
                    )),
            );

        let mut dir_grid = div().grid().grid_cols(if wide { 2 } else { 1 }).gap_2();
        for (i, &(name, addr, lang)) in slice.iter().enumerate() {
            let ping = self.server_pings.get(&addr.to_ascii_lowercase());
            let online = ping.is_some_and(|s| s.online);
            let players = match ping.and_then(|s| s.players_online) {
                Some(on) => {
                    if let Some(max) = ping.and_then(|s| s.players_max) {
                        format!("{}/{}", format_players(on), format_players(max))
                    } else {
                        format_players(on)
                    }
                }
                None => "—".into(),
            };
            let ver = ping
                .and_then(|s| s.version.as_deref())
                .unwrap_or("Minecraft")
                .chars()
                .take(24)
                .collect::<String>();
            let ms = ping
                .and_then(|s| s.latency_ms)
                .map(|m| format!("{m} ms"))
                .unwrap_or_else(|| "—".into());
            let motd = ping
                .and_then(|s| s.motd.as_deref())
                .filter(|m| !m.is_empty())
                .unwrap_or(addr)
                .chars()
                .take(64)
                .collect::<String>();
            let is_fav = self
                .prefs
                .favorite_servers
                .iter()
                .any(|f| f.address.eq_ignore_ascii_case(addr));
            let name_s = name.to_owned();
            let addr_s = addr.to_owned();
            let addr_copy = addr.to_owned();

            dir_grid = dir_grid.child(
                p.surface(p.panel, false)
                    .p_3()
                    .flex()
                    .items_center()
                    .gap_3()
                    .min_w_0()
                    .child(self.server_favicon(addr, 38., p))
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
                                            .overflow_hidden().whitespace_nowrap()
                                            .child(name),
                                    )
                                    .child(
                                        div()
                                            .px(px(5.))
                                            .py(px(1.))
                                            .rounded(px(3.))
                                            .bg(rgb(p.elevated))
                                            .text_size(px(9.5))
                                            .text_color(rgb(p.muted))
                                            .child(lang.to_ascii_uppercase()),
                                    ),
                            )
                            .child(
                                div()
                                    .text_size(px(11.))
                                    .text_color(rgb(p.muted))
                                    .overflow_hidden().whitespace_nowrap()
                                    .child(motd),
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .text_size(px(10.5))
                                    .text_color(rgb(p.secondary))
                                    .child(
                                        div()
                                            .size(px(6.))
                                            .rounded_full()
                                            .bg(rgb(ping_color(
                                                ping.and_then(|s| s.latency_ms),
                                                online,
                                                p,
                                            ))),
                                    )
                                    .child(players)
                                    .child("·")
                                    .child(ms)
                                    .child("·")
                                    .child(div().overflow_hidden().whitespace_nowrap().child(ver)),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_1()
                            .flex_shrink_0()
                            .child(self.control(
                                cx,
                                SharedString::from(format!("srv-copy-{i}")),
                                icon("copy", 13., p.muted).into_any_element(),
                                false,
                                true,
                                move |s, cx| {
                                    cx.write_to_clipboard(gpui::ClipboardItem::new_string(
                                        addr_copy.clone(),
                                    ));
                                    s.push_notice(
                                        super::NoticeKind::Info,
                                        "IP copiada",
                                        addr_copy.clone(),
                                    );
                                },
                            ))
                            .child(self.control(
                                cx,
                                SharedString::from(format!("srv-fav-{i}")),
                                icon(
                                    if is_fav { "star-filled" } else { "star" },
                                    13.,
                                    if is_fav { 0xfacc15 } else { p.muted },
                                )
                                .into_any_element(),
                                false,
                                true,
                                move |s, _| s.toggle_favorite_server(&name_s, &addr_s),
                            )),
                    ),
            );
        }

        let pagination = div()
            .flex()
            .items_center()
            .justify_between()
            .pt_1()
            .child(p.muted(format!(
                "Mostrando {} de {total} servidores · Página {}/{pages}",
                slice.len(),
                page + 1
            )))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(self.control(
                        cx,
                        "srv-prev",
                        icon("chevron-left", 14., p.text).into_any_element(),
                        false,
                        page > 0,
                        |s, _| s.server_page = s.server_page.saturating_sub(1),
                    ))
                    .child(self.control(
                        cx,
                        "srv-next",
                        icon("chevron-right", 14., p.text).into_any_element(),
                        false,
                        page + 1 < pages,
                        move |s, _| {
                            if s.server_page + 1 < pages {
                                s.server_page += 1;
                            }
                        },
                    )),
            );

        // Right sidebar: Guardados (favorites) + direct add
        let mut saved = p
            .panel()
            .w(if wide { px(270.) } else { px(0.) })
            .flex_shrink_0()
            .gap_3()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .font_weight(FontWeight::BOLD)
                            .child(icon("star-filled", 14., 0xfacc15))
                            .child("Guardados"),
                    )
                    .child(p.muted(format!("{}", self.prefs.favorite_servers.len()))),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(
                        p.surface(p.input, false)
                            .h(px(32.))
                            .px_2()
                            .flex()
                            .items_center()
                            .child(Input::new(&self.server_name).appearance(false)),
                    )
                    .child(
                        p.surface(p.input, false)
                            .h(px(32.))
                            .px_2()
                            .flex()
                            .items_center()
                            .child(Input::new(&self.server_addr).appearance(false)),
                    )
                    .child(self.button(
                        cx,
                        "srv-add-saved",
                        "+ Añadir servidor",
                        true,
                        true,
                        |s, cx| {
                            let name = s.server_name.read(cx).value().trim().to_owned();
                            let addr = s.server_addr.read(cx).value().trim().to_owned();
                            if addr.is_empty() || validate_server_address(&addr).is_err() {
                                s.push_notice(
                                    super::NoticeKind::Error,
                                    "Dirección inválida",
                                    "Usa un dominio o IP válida (ej. mc.hypixel.net).",
                                );
                                return;
                            }
                            let label = if name.is_empty() { addr.clone() } else { name };
                            s.toggle_favorite_server(&label, &addr);
                            s.send(Command::PingServers(vec![addr]), false);
                        },
                    )),
            );
        if !wide {
            saved = saved.w_full();
        }
        if self.prefs.favorite_servers.is_empty() {
            saved = saved.child(p.muted("Aún no guardas servidores. Marca ★ en cualquiera del directorio o añade una IP."));
        } else {
            for (idx, fav) in self.prefs.favorite_servers.iter().enumerate() {
                let ping = self.server_pings.get(&fav.address.to_ascii_lowercase());
                let online = ping.is_some_and(|s| s.online);
                let ms = ping
                    .and_then(|s| s.latency_ms)
                    .map(|m| format!("{m} ms"))
                    .unwrap_or_else(|| "—".into());
                let n = fav.name.clone();
                let a = fav.address.clone();
                saved = saved.child(
                    p.surface(p.elevated, false)
                        .p_2()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(self.server_favicon(&fav.address, 26., p))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .flex()
                                .flex_col()
                                .child(
                                    div()
                                        .text_size(px(12.))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .overflow_hidden().whitespace_nowrap()
                                        .child(fav.name.clone()),
                                )
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap_1()
                                        .text_size(px(10.5))
                                        .text_color(rgb(p.muted))
                                        .child(
                                            div()
                                                .size(px(5.))
                                                .rounded_full()
                                                .bg(rgb(ping_color(
                                                    ping.and_then(|s| s.latency_ms),
                                                    online,
                                                    p,
                                                ))),
                                        )
                                        .child(ms)
                                        .child("·")
                                        .child(div().overflow_hidden().whitespace_nowrap().child(fav.address.clone())),
                                ),
                        )
                        .child(self.control(
                            cx,
                            SharedString::from(format!("fav-del-{idx}")),
                            icon("x", 12., p.muted).into_any_element(),
                            false,
                            true,
                            move |s, _| s.toggle_favorite_server(&n, &a),
                        )),
                );
            }
        }

        let main_col = div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .gap_3()
            .child(toolbar)
            .child(dir_grid)
            .child(pagination);

        div()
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
                            .flex()
                            .items_center()
                            .gap_2()
                            .font_weight(FontWeight::BOLD)
                            .text_size(px(13.))
                            .child(icon("signal", 14., p.accent))
                            .child("Servidores destacados"),
                    )
                    .child(spotlights),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .when(wide, |d| d.flex_row().items_start())
                    .gap_4()
                    .child(main_col)
                    .child(saved),
            )
            .into_any_element()
    }

    fn servers_local_tab(&self, cx: &Context<Self>, p: Palette) -> AnyElement {
        let local: Vec<_> = self.instances.iter().filter(|i| i.is_server()).collect();
        if local.is_empty() {
            return p
                .panel()
                .p_6()
                .items_center()
                .gap_3()
                .child(icon("server", 32., p.muted))
                .child(
                    div()
                        .font_weight(FontWeight::BOLD)
                        .text_size(px(15.))
                        .child("Aún no tienes instancias de servidor"),
                )
                .child(p.muted(
                    "Crea un servidor Vanilla, Paper, Purpur, Folia, Fabric, Forge, NeoForge, Mohist, Arclight, Leaf o DivineMC con consola integrada.",
                ))
                .child(self.button(
                    cx,
                    "srv-empty-create",
                    "+ Crear mi primer servidor",
                    true,
                    true,
                    |s, _| s.open_create_server(),
                ))
                .into_any_element();
        }

        let mut grid = div().grid().grid_cols(2).gap_3();
        for (idx, inst) in local.into_iter().enumerate() {
            let name = inst.name.clone();
            let name_open = name.clone();
            let name_toggle = name.clone();
            let engine = inst
                .extra
                .get("server_type")
                .and_then(|v| v.as_str())
                .unwrap_or("vanilla")
                .to_owned();
            let running = self
                .server_status
                .get(&name)
                .is_some_and(|st| st.0);
            let port = self.server_status.get(&name).map(|st| st.2).unwrap_or(25565);

            grid = grid.child(
                p.surface(p.panel, false)
                    .id(SharedString::from(format!("srv-inst-{idx}")))
                    .p_3()
                    .flex()
                    .items_center()
                    .gap_3()
                    .cursor_pointer()
                    .hover(move |s| s.border_color(rgb(p.accent)))
                    .child(self.instance_mark(inst, p, 36.))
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
                                            .overflow_hidden().whitespace_nowrap()
                                            .child(name.clone()),
                                    )
                                    .child(
                                        div()
                                            .px(px(6.))
                                            .py(px(1.))
                                            .rounded(px(99.))
                                            .bg(rgb(if running { 0x166534 } else { p.elevated }))
                                            .text_size(px(10.))
                                            .text_color(rgb(if running { 0x86efac } else { p.muted }))
                                            .child(if running { "En línea" } else { "Detenido" }),
                                    ),
                            )
                            .child(p.muted(format!(
                                "{} · MC {} · Puerto {port}",
                                engine.to_ascii_uppercase(),
                                inst.mc_version
                            ))),
                    )
                    .child(self.control(
                        cx,
                        SharedString::from(format!("srv-run-{idx}")),
                        icon(
                            if running { "stop" } else { "play" },
                            13.,
                            if running { 0xffffff } else { p.accent_fg },
                        )
                        .into_any_element(),
                        !running,
                        true,
                        move |s, _| {
                            if running {
                                s.send(Command::StopServer(name_toggle.clone()), false);
                            } else {
                                s.send(Command::LaunchServer(name_toggle.clone()), false);
                            }
                        },
                    ))
                    .on_click(cx.listener(move |s, _, _, cx| {
                        s.selected = Some(name_open.clone());
                        s.detail_tab = DetailTab::Overview;
                        s.choose(Page::Manage);
                        s.send(Command::ReadServerProperties(name_open.clone()), false);
                        cx.notify();
                    })),
            );
        }
        grid.into_any_element()
    }
}
