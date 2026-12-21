//! Shared native drawing primitives, ported from RC8's pixel-reference.css and
//! static/ui/pixel-frame-{dark,light,oled}.svg. No browser or raster UI mockup.
use gpui::{
    canvas, div, fill, point, px, rgb, rgba, size, svg, AnyElement, AssetSource, Bounds,
    SharedString, Styled, prelude::*,
};
use std::borrow::Cow;

pub struct Assets;
impl AssetSource for Assets {
    fn load(&self, path: &str) -> anyhow::Result<Option<Cow<'static, [u8]>>> {
        if path == "logo" {
            let logo = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64" width="64" height="64" fill="currentColor"><rect x="10.7" y="24.2" width="15.6" height="15.6" rx="2" transform="rotate(45 18.5 32)"/><rect x="37.7" y="24.2" width="15.6" height="15.6" rx="2" transform="rotate(45 45.5 32)"/><rect x="24.2" y="10.7" width="15.6" height="15.6" rx="2" transform="rotate(45 32 18.5)"/><rect x="24.2" y="37.7" width="15.6" height="15.6" rx="2" transform="rotate(45 32 45.5)"/></svg>"#;
            return Ok(Some(Cow::Owned(logo.as_bytes().to_vec())));
        }
        let body = match path {
            "gamepad" => r#"<path d="M6 12h4m-2-2v4m7-1h.01m3-3h.01M6.5 6h11a4 4 0 0 1 3.9 3.1l1.1 5a3 3 0 0 1-5 2.9l-3-3h-5l-3 3a3 3 0 0 1-5-2.9l1.1-5A4 4 0 0 1 6.5 6Z"/>"#,
            "boxes" => r#"<path d="m12 2 5 3v6l-5 3-5-3V5l5-3Zm0 12v6m-5-9-5 3v6l5 3 5-3 5 3 5-3v-6l-5-3M2 14l5 3 5-3 5 3 5-3M7 17v6m10-6v6M7 5l5 3 5-3m-5 3v6"/>"#,
            "globe" | "globe-2" => r#"<circle cx="12" cy="12" r="9"/><path d="M3 12h18M12 3c5 5 5 13 0 18-5-5-5-13 0-18Z"/>"#,
            "server" => r#"<rect width="20" height="8" x="2" y="2" rx="2" ry="2"/><rect width="20" height="8" x="2" y="14" rx="2" ry="2"/><line x1="6" x2="6.01" y1="6" y2="6"/><line x1="6" x2="6.01" y1="18" y2="18"/>"#,
            "signal" => r#"<path d="M2 20h.01"/><path d="M7 20v-4"/><path d="M12 20v-8"/><path d="M17 20V8"/><path d="M22 4v16"/>"#,
            "star" => r#"<polygon points="12 2 15.09 8.26 22 9.27 17 14.14 18.18 21.02 12 17.77 5.82 21.02 7 14.14 2 9.27 8.91 8.26 12 2"/>"#,
            "star-filled" => r#"<polygon points="12 2 15.09 8.26 22 9.27 17 14.14 18.18 21.02 12 17.77 5.82 21.02 7 14.14 2 9.27 8.91 8.26 12 2" fill="currentColor"/>"#,
            "grid" => r#"<rect width="7" height="7" x="3" y="3" rx="1"/><rect width="7" height="7" x="14" y="3" rx="1"/><rect width="7" height="7" x="14" y="14" rx="1"/><rect width="7" height="7" x="3" y="14" rx="1"/>"#,
            "list-checks" => r#"<path d="m3 6 2 2 4-4M12 6h9M3 13l2 2 4-4M12 13h9M4 20h2M12 20h9"/>"#,
            "list" => r#"<line x1="8" x2="21" y1="6" y2="6"/><line x1="8" x2="21" y1="12" y2="12"/><line x1="8" x2="21" y1="18" y2="18"/><line x1="3" x2="3.01" y1="6" y2="6"/><line x1="3" x2="3.01" y1="12" y2="12"/><line x1="3" x2="3.01" y1="18" y2="18"/>"#,
            "upload" => r#"<path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"/><polyline points="17 8 12 3 7 8"/><line x1="12" x2="12" y1="3" y2="15"/>"#,
            "image-plus" => r#"<path d="M21 12v7a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h7"/><line x1="16" x2="22" y1="5" y2="5"/><line x1="19" x2="19" y1="2" y2="8"/><circle cx="9" cy="9" r="2"/><path d="m21 15-3.086-3.086a2 2 0 0 0-2.828 0L6 21"/>"#,
            "send" => r#"<path d="m22 2-7 20-4-9-9-4Z"/><path d="M22 2 11 13"/>"#,
            "power" => r#"<path d="M12 2v10"/><path d="M18.4 6.6a9 9 0 1 1-12.77.04"/>"#,
            "stop" => r#"<rect width="14" height="14" x="5" y="5" rx="2" fill="currentColor"/>"#,
            "plug" => r#"<path d="M12 22v-5"/><path d="M9 8V2"/><path d="M15 8V2"/><path d="M18 8v5a4 4 0 0 1-4 4h-4a4 4 0 0 1-4-4V8Z"/>"#,
            "shield" => r#"<path d="M20 13c0 5-3.5 7.5-7.66 8.95a1 1 0 0 1-.67-.01C7.5 20.5 4 18 4 13V6a1 1 0 0 1 1-1c2 0 4.5-1.2 6.24-2.72a1.17 1.17 0 0 1 1.52 0C14.51 3.81 17 5 19 5a1 1 0 0 1 1 1z"/><path d="m9 12 2 2 4-4"/>"#,
            "key" => r#"<circle cx="7.5" cy="15.5" r="5.5"/><path d="m21 2-9.6 9.6"/><path d="m15.5 7.5 3 3L22 7l-3-3"/>"#,
            "bell-ring" => r#"<path d="M6 8a6 6 0 0 1 12 0c0 7 3 9 3 9H3s3-2 3-9"/><path d="M10.3 21a1.94 1.94 0 0 0 3.4 0"/><path d="M4 2C2.8 3.7 2 5.7 2 8"/><path d="M22 8c0-2.3-.8-4.3-2-6"/>"#,
            "chevron-left" => r#"<path d="m15 18-6-6 6-6"/>"#,
            "chevron-right" => r#"<path d="m9 18 6-6-6-6"/>"#,
            "shirt" => r#"<path d="M8 3 2 7l3 5 3-2v11h8V10l3 2 3-5-6-4a4 4 0 0 1-8 0Z"/>"#,
            "settings" | "sliders" => r#"<path d="M4 7h16M4 17h16"/><circle cx="9" cy="7" r="3"/><circle cx="15" cy="17" r="3"/>"#,
            "palette" => r#"<circle cx="13.5" cy="6.5" r=".5" fill="currentColor"/><circle cx="17.5" cy="10.5" r=".5" fill="currentColor"/><circle cx="8.5" cy="7.5" r=".5" fill="currentColor"/><circle cx="6.5" cy="12.5" r=".5" fill="currentColor"/><path d="M12 2C6.5 2 2 6.5 2 12s4.5 10 10 10c.926 0 1.648-.746 1.648-1.688 0-.437-.18-.835-.437-1.125-.29-.289-.438-.652-.438-1.125a1.64 1.64 0 0 1 1.668-1.668h1.996c3.051 0 5.555-2.503 5.555-5.554C21.965 6.012 17.461 2 12 2z"/>"#,
            "sparkles" => r#"<path d="M9.937 15.5A2 2 0 0 0 8.5 14.063l-6.135-1.582a.5.5 0 0 1 0-.962L8.5 9.936A2 2 0 0 0 9.937 8.5l1.582-6.135a.5.5 0 0 1 .963 0L14.063 8.5A2 2 0 0 0 15.5 9.937l6.135 1.581a.5.5 0 0 1 0 .964L15.5 14.063a2 2 0 0 0-1.437 1.437l-1.582 6.135a.5.5 0 0 1-.963 0z"/><path d="M20 3v4M22 5h-4"/>"#,
            "terminal" => r#"<polyline points="4 17 10 11 4 5"/><line x1="12" x2="20" y1="19" y2="19"/>"#,
            "refresh" => r#"<path d="M3 12a9 9 0 0 1 9-9 9.75 9.75 0 0 1 6.74 2.74L21 8"/><path d="M21 3v5h-5"/><path d="M21 12a9 9 0 0 1-9 9 9.75 9.75 0 0 1-6.74-2.74L3 16"/><path d="M3 21v-5h5"/>"#,
            "moon" => r#"<path d="M12 3a6 6 0 0 0 9 9 9 9 0 1 1-9-9Z"/>"#,
            "sun" => r#"<circle cx="12" cy="12" r="4"/><path d="M12 2v2m0 16v2M4.93 4.93l1.41 1.41m11.32 11.32 1.41 1.41M2 12h2m16 0h2M6.34 17.66l-1.41 1.41M19.07 4.93l-1.41 1.41"/>"#,
            "monitor" => r#"<rect width="20" height="14" x="2" y="3" rx="2"/><line x1="8" x2="16" y1="21" y2="21"/><line x1="12" x2="12" y1="17" y2="21"/>"#,
            "puzzle" => r#"<path d="M15.39 4.39a1 1 0 0 0 1.68-.474 2.5 2.5 0 1 1 3.014 3.015 1 1 0 0 0-.474 1.68l1.683 1.682a2.414 2.414 0 0 1 0 3.414L19.61 15.39a1 1 0 0 1-1.68-.474 2.5 2.5 0 1 0-3.014 3.015 1 1 0 0 1 .474 1.68l-1.683 1.682a2.414 2.414 0 0 1-3.414 0L8.61 19.61a1 1 0 0 0-1.68.474 2.5 2.5 0 1 1-3.014-3.015 1 1 0 0 0 .474-1.68l-1.683-1.682a2.414 2.414 0 0 1 0-3.414L4.39 8.61a1 1 0 0 1 1.68.474 2.5 2.5 0 1 0 3.014-3.015 1 1 0 0 1-.474-1.68l1.683-1.682a2.414 2.414 0 0 1 3.414 0Z"/>"#,
            "layers" => r#"<path d="m12.83 2.18a2 2 0 0 0-1.66 0L2.6 6.08a1 1 0 0 0 0 1.83l8.58 3.91a2 2 0 0 0 1.66 0l8.58-3.9a1 1 0 0 0 0-1.83Z"/><path d="m22 17.65-9.17 4.16a2 2 0 0 1-1.66 0L2 17.65"/><path d="m22 12.65-9.17 4.16a2 2 0 0 1-1.66 0L2 12.65"/>"#,
            "layout-dashboard" => r#"<rect width="7" height="9" x="3" y="3" rx="1"/><rect width="7" height="5" x="14" y="3" rx="1"/><rect width="7" height="9" x="14" y="12" rx="1"/><rect width="7" height="5" x="3" y="16" rx="1"/>"#,
            "images" => r#"<path d="M18 22H4a2 2 0 0 1-2-2V6"/><path d="m22 13-1.296-1.296a2.41 2.41 0 0 0-3.408 0L11 18"/><circle cx="12" cy="8" r="2"/><rect width="16" height="16" x="6" y="2" rx="2"/>"#,
            "archive" => r#"<rect width="20" height="5" x="2" y="3" rx="1"/><path d="M4 8v11a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8"/><path d="M10 12h4"/>"#,
            "file-output" => r#"<path d="M14 2v4a2 2 0 0 0 2 2h4"/><path d="M4 7V4a2 2 0 0 1 2-2 2 2 0 0 0-2 2"/><path d="M4.063 20.999a2 2 0 0 0 2 1L18 22a2 2 0 0 0 2-2V7l-5-5H6"/><path d="m5 11-3 3"/><path d="m5 17-3-3h10"/>"#,
            "check" => r#"<polyline points="20 6 9 17 4 12"/>"#,
            "users" => r#"<path d="M16 21v-2a4 4 0 0 0-4-4H6a4 4 0 0 0-4 4v2"/><circle cx="9" cy="7" r="4"/><path d="M22 21v-2a4 4 0 0 0-3-3.87"/><path d="M16 3.13a4 4 0 0 1 0 7.75"/>"#,
            "trash" => r#"<path d="M3 6h18"/><path d="M19 6v14c0 1-1 2-2 2H7c-1 0-2-1-2-2V6"/><path d="M8 6V4c0-1 1-2 2-2h4c1 0 2 1 2 2v2"/>"#,
            "bar-chart" => r#"<line x1="12" x2="12" y1="20" y2="10"/><line x1="18" x2="18" y1="20" y2="4"/><line x1="6" x2="6" y1="20" y2="16"/>"#,
            "hard-drive" => r#"<line x1="22" x2="2" y1="12" y2="12"/><path d="M5.45 5.11 2 12v6a2 2 0 0 0 2 2h16a2 2 0 0 0 2-2v-6l-3.45-6.89A2 2 0 0 0 16.76 4H7.24a2 2 0 0 0-1.79 1.11z"/><line x1="6" x2="6.01" y1="16" y2="16"/><line x1="10" x2="10.01" y1="16" y2="16"/>"#,
            "memory" => r#"<path d="M6 19v-3M10 19v-3M14 19v-3M18 19v-3M8 11V9M16 11V9M12 11V9M2 15h20M2 7a2 2 0 0 1 2-2h16a2 2 0 0 1 2 2v1.1a2 2 0 0 0 0 3.837V17a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2v-5.1a2 2 0 0 0 0-3.837Z"/>"#,
            "cpu" => r#"<rect x="6" y="6" width="12" height="12" rx="2"/><rect x="9" y="9" width="6" height="6"/><path d="M9 2v4m6-4v4M9 18v4m6-4v4M2 9h4m-4 6h4m12-6h4m-4 6h4"/>"#,
            "copy-plus" => r#"<line x1="15" x2="15" y1="12" y2="18"/><line x1="12" x2="18" y1="15" y2="15"/><rect width="14" height="14" x="8" y="8" rx="2" ry="2"/><path d="M4 16c-1.1 0-2-.9-2-2V4c0-1.1.9-2 2-2h10c1.1 0 2 .9 2 2"/>"#,
            "external-link" => r#"<path d="M15 3h6v6"/><path d="M10 14 21 3"/><path d="M18 13v6a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h6"/>"#,
            "info" => r#"<circle cx="12" cy="12" r="10"/><path d="M12 16v-4"/><path d="M12 8h.01"/>"#,
            "alert" => r#"<path d="m21.73 18-8-14a2 2 0 0 0-3.48 0l-8 14A2 2 0 0 0 4 21h16a2 2 0 0 0 1.73-3Z"/><path d="M12 9v4"/><path d="M12 17h.01"/>"#,
            "hand" => r#"<path d="M18 11V6a2 2 0 0 0-2-2a2 2 0 0 0-2 2"/><path d="M14 10V4a2 2 0 0 0-2-2a2 2 0 0 0-2 2v2"/><path d="M10 10.5V6a2 2 0 0 0-2-2a2 2 0 0 0-2 2v8"/><path d="M18 8a2 2 0 1 1 4 0v6a8 8 0 0 1-8 8h-2c-2.8 0-4.5-.86-5.99-2.34l-3.6-3.6a2 2 0 0 1 2.83-2.82L7 15"/>"#,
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
            "play" => r#"<polygon points="6 3 20 12 6 21 6 3" fill="currentColor" stroke="currentColor" stroke-width="2" stroke-linejoin="round"/>"#,
            "history" => r#"<path d="M3 12a9 9 0 1 0 3-7L3 8m0-5v5h5m4-1v5l3 2"/>"#,
            "download" => r#"<path d="M12 3v12m-5-5 5 5 5-5M4 16v4h16v-4"/>"#,
            "sort" => r#"<path d="M4 4v16m-3-3 3 3 3-3M9 5h12M9 10h9M9 15h6M9 20h3"/>"#,
            "folder" => r#"<path d="M3 5h7l2 2h9v13H3Z"/>"#,
            "user" => r#"<circle cx="12" cy="8" r="4"/><path d="M4 21v-2a8 8 0 0 1 16 0v2"/>"#,
            _ => return Ok(None),
        };
        let data = format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round">{body}</svg>"#
        );
        Ok(Some(Cow::Owned(data.into_bytes())))
    }
    fn list(&self, _path: &str) -> anyhow::Result<Vec<SharedString>> {
        Ok(Vec::new())
    }
}

pub fn icon(name: &'static str, side: f32, color: u32) -> impl IntoElement {
    svg().path(name).size(px(side)).flex_shrink_0().text_color(rgb(color))
}

#[derive(Clone, Copy, Debug)]
pub struct Frame {
    pub edge: u32,
    pub high: u32,
    pub low: u32,
}

/// Crisp 1/2/3px corner cuts from RC8; the center scales without scaling the bevel.
pub fn stepped(bg: u32, frame: Frame, bevel: bool) -> AnyElement {
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let w = f32::from(bounds.size.width);
            let h = f32::from(bounds.size.height);
            if w < 7. || h < 7. {
                return;
            }
            let mut rect = |x: f32, y: f32, width: f32, height: f32, color: u32| {
                if width > 0. && height > 0. {
                    window.paint_quad(fill(
                        Bounds {
                            origin: bounds.origin + point(px(x), px(y)),
                            size: size(px(width), px(height)),
                        },
                        rgb(color),
                    ));
                }
            };
            // Base polygon: 3px cut, then 1px cut, then the full middle.
            rect(0., 3., w, h - 6., frame.edge);
            rect(1., 1., w - 2., h - 2., frame.edge);
            rect(3., 0., w - 6., h, frame.edge);
            // Fill contour is one pixel inside panel frames and two inside key frames.
            let b = if bevel { 2. } else { 1. };
            rect(b, 4., w - 2. * b, h - 8., bg);
            rect(4., b, w - 8., h - 2. * b, bg);
            rect(3., 3., w - 6., h - 6., bg);
            if bevel {
                rect(4., 2., w - 8., 2., frame.high);
                rect(2., 4., 2., 1., frame.high);
                rect(w - 4., 4., 2., 1., frame.high);
                rect(4., h - 4., w - 8., 2., frame.low);
                rect(2., h - 5., 2., 1., frame.low);
                rect(w - 4., h - 5., 2., 1., frame.low);
            }
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
    .into_any_element()
}

/// Split Play + Picker background frame matching RC8 `pixel-reference.css` (lines 991-1064)
/// and `deck.css` (lines 241-269).
pub fn play_key_left(pixel: bool, bg: u32) -> AnyElement {
    let edge = if pixel { 0x080b12 } else { 0xd4dfee };
    let high = if pixel { 0xffffff } else { 0xf8fbff };
    let low = if pixel { 0xa2a8b5 } else { 0xb6c3d1 };
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let w = f32::from(bounds.size.width);
            let h = f32::from(bounds.size.height);
            if w < 8. || h < 8. {
                return;
            }
            if pixel {
                let mut rect = |x: f32, y: f32, width: f32, height: f32, color: u32| {
                    if width > 0. && height > 0. {
                        window.paint_quad(fill(
                            Bounds {
                                origin: bounds.origin + point(px(x), px(y)),
                                size: size(px(width), px(height)),
                            },
                            rgb(color),
                        ));
                    }
                };
                // Left-cut stepped outer border (flush flat edge on the right).
                rect(0., 3., w, h - 6., edge);
                rect(1., 1., w - 1., h - 2., edge);
                rect(3., 0., w - 3., h, edge);
                // Fill inside 2px edge on top/bottom/left, 1px divider on right.
                rect(2., 4., w - 3., h - 8., bg);
                rect(4., 2., w - 5., h - 4., bg);
                rect(3., 3., w - 4., h - 6., bg);
                // Top & bottom bevels.
                rect(4., 2., w - 5., 2., high);
                rect(2., 4., 2., 1., high);
                rect(4., h - 5., w - 5., 3., low);
                rect(2., h - 5., 2., 1., low);
            } else {
                // Modern soft button with subtle border and 3px bottom lip.
                window.paint_quad(
                    fill(bounds, rgb(bg))
                        .corner_radii(gpui::Corners {
                            top_left: px(5.),
                            bottom_left: px(5.),
                            top_right: px(0.),
                            bottom_right: px(0.),
                        })
                        .border_widths(gpui::Edges {
                            top: px(1.),
                            bottom: px(1.),
                            left: px(1.),
                            right: px(0.),
                        })
                        .border_color(rgb(edge)),
                );
                let mut rect = |x: f32, y: f32, width: f32, height: f32, color: u32| {
                    if width > 0. && height > 0. {
                        window.paint_quad(fill(
                            Bounds {
                                origin: bounds.origin + point(px(x), px(y)),
                                size: size(px(width), px(height)),
                            },
                            rgb(color),
                        ));
                    }
                };
                rect(1., 1., w - 1., 1., high);
                rect(2., h - 4., w - 2., 3., low);
            }
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
    .into_any_element()
}

pub fn play_key_right(pixel: bool, bg: u32) -> AnyElement {
    let edge = if pixel { 0x080b12 } else { 0xd4dfee };
    let divider = if pixel { 0x080b12 } else { 0x9baabb };
    let high = if pixel { 0xffffff } else { 0xf4f8ff };
    let low = if pixel { 0xa2a8b5 } else { 0xa3b2c0 };
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let w = f32::from(bounds.size.width);
            let h = f32::from(bounds.size.height);
            if w < 8. || h < 8. {
                return;
            }
            if pixel {
                let mut rect = |x: f32, y: f32, width: f32, height: f32, color: u32| {
                    if width > 0. && height > 0. {
                        window.paint_quad(fill(
                            Bounds {
                                origin: bounds.origin + point(px(x), px(y)),
                                size: size(px(width), px(height)),
                            },
                            rgb(color),
                        ));
                    }
                };
                // Right-cut stepped outer border (flush flat edge on the left).
                rect(0., 3., w, h - 6., edge);
                rect(0., 1., w - 1., h - 2., edge);
                rect(0., 0., w - 3., h, edge);
                // Fill inside 2px edge on top/bottom/right, 1px divider on left.
                rect(1., 4., w - 3., h - 8., bg);
                rect(1., 2., w - 5., h - 4., bg);
                rect(1., 3., w - 4., h - 6., bg);
                // Top & bottom bevels.
                rect(1., 2., w - 5., 2., high);
                rect(w - 4., 4., 2., 1., high);
                rect(1., h - 5., w - 5., 3., low);
                rect(w - 4., h - 5., 2., 1., low);
                // Left divider.
                rect(0., 0., 1., h, divider);
            } else {
                window.paint_quad(
                    fill(bounds, rgb(bg))
                        .corner_radii(gpui::Corners {
                            top_left: px(0.),
                            bottom_left: px(0.),
                            top_right: px(5.),
                            bottom_right: px(5.),
                        })
                        .border_widths(gpui::Edges {
                            top: px(1.),
                            bottom: px(1.),
                            left: px(1.),
                            right: px(1.),
                        })
                        .border_color(rgb(edge)),
                );
                let mut rect = |x: f32, y: f32, width: f32, height: f32, color: u32| {
                    if width > 0. && height > 0. {
                        window.paint_quad(fill(
                            Bounds {
                                origin: bounds.origin + point(px(x), px(y)),
                                size: size(px(width), px(height)),
                            },
                            rgb(color),
                        ));
                    }
                };
                rect(0., 1., 1., h - 2., divider);
                rect(1., 1., w - 3., 1., high);
                rect(1., h - 4., w - 3., 3., low);
            }
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
    .into_any_element()
}

/// Dashed border box matching Studio's "Probar un PNG" upload dropzone.
pub fn dashed_box(color: u32, radius: f32) -> AnyElement {
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let w = f32::from(bounds.size.width);
            let h = f32::from(bounds.size.height);
            if w < 12. || h < 12. {
                return;
            }
            let c = rgba((color << 8) | 0x68);
            let dash = 6.0_f32;
            let gap = 5.0_f32;
            let step = dash + gap;
            let thick = 2.0_f32;
            let pad = radius.min(4.);
            let mut x = pad;
            while x < w - pad {
                let len = (dash).min(w - pad - x);
                window.paint_quad(fill(
                    Bounds {
                        origin: bounds.origin + point(px(x), px(0.)),
                        size: size(px(len), px(thick)),
                    },
                    c,
                ));
                window.paint_quad(fill(
                    Bounds {
                        origin: bounds.origin + point(px(x), px(h - thick)),
                        size: size(px(len), px(thick)),
                    },
                    c,
                ));
                x += step;
            }
            let mut y = pad;
            while y < h - pad {
                let len = (dash).min(h - pad - y);
                window.paint_quad(fill(
                    Bounds {
                        origin: bounds.origin + point(px(0.), px(y)),
                        size: size(px(thick), px(len)),
                    },
                    c,
                ));
                window.paint_quad(fill(
                    Bounds {
                        origin: bounds.origin + point(px(w - thick), px(y)),
                        size: size(px(thick), px(len)),
                    },
                    c,
                ));
                y += step;
            }
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
    .into_any_element()
}

/// Dashed circular ring around the '+' icon in Studio's upload tile.
pub fn dashed_circle(_side: f32, color: u32) -> AnyElement {
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let cx = f32::from(bounds.size.width) * 0.5;
            let cy = f32::from(bounds.size.height) * 0.5;
            let r = cx.min(cy) - 1.5;
            let c = rgba((color << 8) | 0x6e);
            let segments = 16usize;
            for i in 0..segments {
                let a0 = (i as f32 / segments as f32) * std::f32::consts::TAU;
                for sub in 0..4 {
                    let a = a0 + (sub as f32 / 4.0) * (std::f32::consts::TAU / segments as f32) * 0.58;
                    let px_x = cx + r * a.cos() - 1.0;
                    let px_y = cy + r * a.sin() - 1.0;
                    window.paint_quad(fill(
                        Bounds {
                            origin: bounds.origin + point(px(px_x), px(px_y)),
                            size: size(px(2.0), px(2.0)),
                        },
                        c,
                    ));
                }
            }
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
    .into_any_element()
}

/// Smooth radial vignette halo for Studio character stage (no horizontal bands).
pub fn studio_stage_glow(light: bool) -> AnyElement {
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let w = f32::from(bounds.size.width);
            let h = f32::from(bounds.size.height);
            let rings = 24usize;
            for i in (0..rings).rev() {
                let t = (i as f32 + 1.0) / rings as f32;
                let frac = t.powf(0.85);
                let rw = w * 0.92 * frac;
                let rh = h * 0.92 * frac;
                let alpha = 2u32;
                let color = if light {
                    rgba((0x3b6cb5 << 8) | alpha)
                } else {
                    rgba((0x7c97c4 << 8) | alpha)
                };
                window.paint_quad(
                    fill(
                        Bounds {
                            origin: bounds.origin
                                + point(px((w - rw) * 0.5), px((h - rh) * 0.48)),
                            size: size(px(rw), px(rh)),
                        },
                        color,
                    )
                    .corner_radii(gpui::Corners::all(px(rw.min(rh) * 0.5))),
                );
            }
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
    .into_any_element()
}

pub fn surface(pixel: bool, bg: u32, frame: Frame, bevel: bool, radius: f32) -> gpui::Div {
    let element = div().relative();
    if pixel {
        element.child(stepped(bg, frame, bevel))
    } else {
        element
            .bg(rgb(bg))
            .border_1()
            .border_color(rgb(frame.edge))
            .rounded(px(radius))
    }
}

pub fn asset(path: &str, fallback: &str) -> std::path::PathBuf {
    // Portable archive and development checkout share the same artwork.
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|p| p.join("art").join(path)))
        .filter(|p| p.is_file())
        .unwrap_or_else(|| std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(fallback))
}

pub fn minecraft_family(version: &str) -> Option<String> {
    let mut parts = version.split('.');
    let major = parts.next()?;
    let minor = parts.next()?;
    let major_ok = major == "1"
        || (major.len() == 2 && major.bytes().all(|b| b.is_ascii_digit()) && major >= "26");
    if major_ok && !minor.is_empty() && minor.bytes().all(|b| b.is_ascii_digit()) {
        Some(format!("{major}.{minor}"))
    } else {
        None
    }
}

pub fn banner_asset(mc_version: &str) -> Option<std::path::PathBuf> {
    let family = minecraft_family(mc_version);
    let exact_candidate = format!("minecraft-{mc_version}.webp");
    let mapped = match (mc_version, family.as_deref()) {
        ("1.21.11" | "1.21.9" | "1.21.6" | "1.21.5" | "1.21.4" | "1.21.3" | "1.21.1", _) => {
            exact_candidate
        }
        ("1.20.6" | "1.20.4" | "1.20.1" | "1.19.4" | "1.18.2" | "1.17.1" | "1.16.5", _) => {
            exact_candidate
        }
        ("1.15.2" | "1.14.4" | "1.13.2" | "1.12.2" | "1.11.2" | "1.10.2" | "1.9.4" | "1.8.9", _) => {
            exact_candidate
        }
        ("26.3" | "26.2" | "26.1", _) => exact_candidate,
        (_, Some("1.21")) => "minecraft-1.21.4.webp".into(),
        (_, Some("1.20")) => "minecraft-1.20.4.webp".into(),
        (_, Some("1.19")) => "minecraft-1.19.4.webp".into(),
        (_, Some("1.18")) => "minecraft-1.18.2.webp".into(),
        (_, Some("1.17")) => "minecraft-1.17.1.webp".into(),
        (_, Some("1.16")) => "minecraft-1.16.5.webp".into(),
        (_, Some("1.15")) => "minecraft-1.15.2.webp".into(),
        (_, Some("1.14")) => "minecraft-1.14.4.webp".into(),
        (_, Some("1.13")) => "minecraft-1.13.2.webp".into(),
        (_, Some("1.12")) => "minecraft-1.12.2.webp".into(),
        (_, Some("1.11")) => "minecraft-1.11.2.webp".into(),
        (_, Some("1.10")) => "minecraft-1.10.2.webp".into(),
        (_, Some("1.9")) => "minecraft-1.9.4.webp".into(),
        (_, Some("1.8")) => "minecraft-1.8.9.webp".into(),
        (_, Some("26.3")) => "minecraft-26.3.webp".into(),
        (_, Some("26.2")) => "minecraft-26.2.webp".into(),
        (_, Some("26.1")) => "minecraft-26.1.webp".into(),
        _ => "minecraft-1.21.4.webp".into(),
    };
    let path = asset(
        &format!("banners/thumbnails/{mapped}"),
        &format!("../static/banners/thumbnails/{mapped}"),
    );
    path.is_file().then_some(path)
}
