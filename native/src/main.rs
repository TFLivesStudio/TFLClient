#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
mod auth;
mod content;
mod backend;
mod model;
mod ui;

use gpui::{App, Application, Bounds, TitlebarOptions, WindowBounds, WindowOptions, px, size, prelude::*};
use gpui_component::Root;

fn main() {
    Application::new().run(|cx: &mut App| {
        gpui_component::init(cx);
        cx.on_window_closed(|cx| {
            if cx.windows().is_empty() { cx.quit(); }
        }).detach();
        let bounds = Bounds::centered(None, size(px(1180.), px(760.)), cx);
        cx.open_window(WindowOptions {
            titlebar: Some(TitlebarOptions { title: Some("TFL Client · GPUI Preview".into()), ..Default::default() }),
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            window_min_size: Some(size(px(900.), px(560.))),
            ..Default::default()
        }, |window, cx| {
            let view = cx.new(|cx| ui::Launcher::new(window, cx));
            let weak = view.downgrade();
            window.on_window_should_close(cx, move |_, cx| weak.update(cx, |view, cx| view.can_close(cx)).unwrap_or(true));
            cx.new(|cx| Root::new(view, window, cx))
        }).expect("No se pudo abrir TFL Client GPUI");
        cx.activate(true);
    });
}
