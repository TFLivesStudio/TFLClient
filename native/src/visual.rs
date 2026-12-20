//! Shared native drawing primitives, ported from RC8's pixel-reference.css and
//! static/ui/pixel-frame-{dark,light,oled}.svg. No browser or raster UI mockup.
use gpui::{canvas, div, fill, point, px, rgb, size, svg, AnyElement, AssetSource, Bounds, SharedString, Styled, prelude::*};
use std::borrow::Cow;

pub struct Assets;
impl AssetSource for Assets {
    fn load(&self, path: &str) -> anyhow::Result<Option<Cow<'static, [u8]>>> {
        let body = match path {
            "gamepad" => r#"<path d="M6 12h4m-2-2v4m7-1h.01m3-3h.01M6.5 6h11a4 4 0 0 1 3.9 3.1l1.1 5a3 3 0 0 1-5 2.9l-3-3h-5l-3 3a3 3 0 0 1-5-2.9l1.1-5A4 4 0 0 1 6.5 6Z"/>"#,
            "boxes" => r#"<path d="m12 2 5 3v6l-5 3-5-3V5l5-3Zm0 12v6m-5-9-5 3v6l5 3 5-3 5 3 5-3v-6l-5-3M2 14l5 3 5-3 5 3 5-3M7 17v6m10-6v6M7 5l5 3 5-3m-5 3v6"/>"#,
            "globe" => r#"<circle cx="12" cy="12" r="9"/><path d="M3 12h18M12 3c5 5 5 13 0 18-5-5-5-13 0-18Z"/>"#,
            "shirt" => r#"<path d="M8 3 2 7l3 5 3-2v11h8V10l3 2 3-5-6-4a4 4 0 0 1-8 0Z"/>"#,
            "settings" => r#"<path d="M4 7h16M4 17h16"/><circle cx="9" cy="7" r="3"/><circle cx="15" cy="17" r="3"/>"#,
            "search" => r#"<circle cx="10.5" cy="10.5" r="6.5"/><path d="m16 16 5 5"/>"#,
            "bell" => r#"<path d="M18 8a6 6 0 0 0-12 0c0 7-3 7-3 9h18c0-2-3-2-3-9M10 21h4"/>"#,
            "activity" => r#"<path d="m3 5 1 1 2-3M9 5h12M3 12h3m3 0h12M3 19h3m3 0h12"/>"#,
            "minus" => r#"<path d="M5 12h14"/>"#,
            "square" => r#"<rect x="5" y="5" width="14" height="14" rx="1"/>"#,
            "copy" => r#"<rect x="7" y="7" width="13" height="13" rx="1"/><path d="M17 4H4v13"/>"#,
            "x" => r#"<path d="m6 6 12 12M18 6 6 18"/>"#,
            "plus" => r#"<path d="M12 5v14M5 12h14"/>"#,
            "chevron" => r#"<path d="m6 9 6 6 6-6"/>"#,
            "right" => r#"<path d="m9 6 6 6-6 6"/>"#,
            "arrow" => r#"<path d="M7 17 17 7M7 7h10v10"/>"#,
            "back" => r#"<path d="m12 5-7 7 7 7M5 12h14"/>"#,
            "switch" => r#"<path d="M4 8h16m-4-4 4 4-4 4M20 16H4m4-4-4 4 4 4"/>"#,
            "play" => r#"<path d="m8 5 12 7-12 7Z" fill="currentColor"/>"#,
            "cpu" => r#"<rect x="6" y="6" width="12" height="12" rx="2"/><rect x="9" y="9" width="6" height="6"/><path d="M9 2v4m6-4v4M9 18v4m6-4v4M2 9h4m-4 6h4m12-6h4m-4 6h4"/>"#,
            "history" => r#"<path d="M3 12a9 9 0 1 0 3-7L3 8m0-5v5h5m4-1v5l3 2"/>"#,
            "download" => r#"<path d="M12 3v12m-5-5 5 5 5-5M4 16v4h16v-4"/>"#,
            "sort" => r#"<path d="M4 4v16m-3-3 3 3 3-3M9 5h12M9 10h9M9 15h6M9 20h3"/>"#,
            "folder" => r#"<path d="M3 5h7l2 2h9v13H3Z"/>"#,
            "user" => r#"<circle cx="12" cy="8" r="4"/><path d="M4 21v-2a8 8 0 0 1 16 0v2"/>"#,
            "logo" => r#"<g fill="currentColor" stroke="none"><rect x="8.8" y="1.8" width="6.4" height="6.4" rx=".6" transform="rotate(45 12 5)"/><rect x="1.8" y="8.8" width="6.4" height="6.4" rx=".6" transform="rotate(45 5 12)"/><rect x="15.8" y="8.8" width="6.4" height="6.4" rx=".6" transform="rotate(45 19 12)"/><rect x="8.8" y="15.8" width="6.4" height="6.4" rx=".6" transform="rotate(45 12 19)"/></g>"#,
            _ => return Ok(None),
        };
        let data = format!(r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round">{body}</svg>"#);
        Ok(Some(Cow::Owned(data.into_bytes())))
    }
    fn list(&self, _path: &str) -> anyhow::Result<Vec<SharedString>> { Ok(Vec::new()) }
}
pub fn icon(name: &'static str, side: f32, color: u32) -> impl IntoElement {
    svg().path(name).size(px(side)).flex_shrink_0().text_color(rgb(color))
}
#[derive(Clone, Copy)]
pub struct Frame { pub edge: u32, pub high: u32, pub low: u32 }

// Crisp 1/2/3px corner cuts from RC8; the center scales without scaling the bevel.
pub fn stepped(bg: u32, frame: Frame, bevel: bool) -> AnyElement {
    canvas(|_, _, _| (), move |bounds, _, window, _| {
        let w = f32::from(bounds.size.width);
        let h = f32::from(bounds.size.height);
        if w < 7. || h < 7. { return; }
        let mut rect = |x: f32, y: f32, width: f32, height: f32, color: u32| {
            if width > 0. && height > 0. {
                window.paint_quad(fill(Bounds { origin: bounds.origin + point(px(x), px(y)), size: size(px(width), px(height)) }, rgb(color)));
            }
        };
        // Base polygon: 3px cut, then 1px cut, then the full middle.
        rect(0., 3., w, h-6., frame.edge);
        rect(1., 1., w-2., h-2., frame.edge);
        rect(3., 0., w-6., h, frame.edge);
        // Fill contour is one pixel inside panel frames and two inside key frames.
        let b = if bevel { 2. } else { 1. };
        rect(b, 4., w-2.*b, h-8., bg);
        rect(4., b, w-8., h-2.*b, bg);
        rect(3., 3., w-6., h-6., bg);
        if bevel {
            rect(4., 2., w-8., 2., frame.high);
            rect(2., 4., 2., 1., frame.high);
            rect(w-4., 4., 2., 1., frame.high);
            rect(4., h-4., w-8., 2., frame.low);
            rect(2., h-5., 2., 1., frame.low);
            rect(w-4., h-5., 2., 1., frame.low);
        }
    }).absolute().top_0().left_0().size_full().into_any_element()
}
pub fn surface(pixel: bool, bg: u32, frame: Frame, bevel: bool, radius: f32) -> gpui::Div {
    let element = div().relative();
    if pixel { element.child(stepped(bg, frame, bevel)) }
    else { element.bg(rgb(bg)).border_1().border_color(rgb(frame.edge)).rounded(px(radius)) }
}
pub fn asset(path: &str, fallback: &str) -> std::path::PathBuf {
    // Portable archive and development checkout share the same artwork.
    std::env::current_exe().ok().and_then(|p| p.parent().map(|p| p.join("art").join(path)))
        .filter(|p| p.is_file()).unwrap_or_else(|| std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(fallback))
}
