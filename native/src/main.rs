#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
mod addons;
mod auth;
mod backend;
mod character;
mod content;
mod hardware;
mod i18n;
mod model;
mod modrinth;
mod operations;
mod scene;
mod scene_data;
mod selection;
mod servers;
mod theme;
mod ui;
mod updater;
mod visual;
mod window_controls;
mod worlds;

use gpui::{
    App, Application, Bounds, TitlebarOptions, WindowBounds, WindowOptions, px, size, prelude::*,
};
use gpui_component::Root;

fn main() {
    std::panic::set_hook(Box::new(|info| {
        let base = std::env::var_os("LOCALAPPDATA")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(std::env::temp_dir);
        let dir = base.join("TFLClient-GPUI-Preview");
        let _ = std::fs::create_dir_all(&dir);
        let msg = format!("{info}\n{}", std::backtrace::Backtrace::force_capture());
        let _ = std::fs::write(dir.join("panic.log"), &msg);
        eprintln!("{msg}");
    }));
    // Handle Velopack install/update/uninstall lifecycle hooks before opening GPUI.
    // When running as a standalone portable executable, this is a fast no-op.
    velopack::VelopackApp::build().run();
    Application::new().with_assets(visual::Assets).run(|cx: &mut App| {
        gpui_component::init(cx);
        let _ = cx.text_system().add_fonts(vec![std::borrow::Cow::Borrowed(include_bytes!(
            "../../static/fonts/Monocraft.ttf"
        ))]);
        for font in [
            include_bytes!("../assets/inter-400.ttf").as_slice(),
            include_bytes!("../assets/inter-600.ttf").as_slice(),
            include_bytes!("../assets/inter-700.ttf").as_slice(),
            include_bytes!("../assets/nunito-600.ttf").as_slice(),
            include_bytes!("../assets/nunito-700.ttf").as_slice(),
        ] {
            let _ = cx.text_system().add_fonts(vec![std::borrow::Cow::Borrowed(font)]);
        }
        cx.on_window_closed(|cx| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();
        let bounds = Bounds::centered(None, size(px(1280.), px(820.)), cx);
        cx.open_window(
            WindowOptions {
                titlebar: Some(TitlebarOptions {
                    title: Some("TFL Client · GPUI Preview".into()),
                    appears_transparent: true,
                    ..Default::default()
                }),
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                window_min_size: Some(size(px(800.), px(600.))),
                is_movable: true,
                is_resizable: true,
                is_minimizable: true,
                ..Default::default()
            },
            |window, cx| {
                #[cfg(windows)]
                window_controls::install(window);
                let view = cx.new(|cx| ui::Launcher::new(window, cx));
                let weak = view.downgrade();
                window.on_window_should_close(cx, move |_, cx| {
                    weak.update(cx, |view, cx| view.can_close(cx))
                        .unwrap_or(true)
                });
                cx.new(|cx| Root::new(view, window, cx))
            },
        )
        .expect("No se pudo abrir TFL Client GPUI");
        cx.activate(true);
    });
}
