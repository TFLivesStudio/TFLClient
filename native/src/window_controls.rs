//! Window operations owned by the launcher’s custom title bar.
//! Keep the buttons in client space, so GPUI receives ordinary click events.
use gpui::{App, MouseDownEvent, Window};

pub fn drag(event: &MouseDownEvent, window: &mut Window, _: &mut App) {
    if event.click_count == 2 {
        toggle_maximize(window);
        return;
    }
    #[cfg(windows)]
    win32::begin_move(window);
    #[cfg(not(windows))]
    window.start_window_move();
}

pub fn toggle_maximize(window: &mut Window) {
    #[cfg(windows)]
    if win32::toggle(window) {
        return;
    }
    window.zoom_window();
}

#[cfg(windows)]
pub use win32::install;

#[cfg(windows)]
mod win32 {
    use gpui::Window;
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use windows_sys::Win32::{
        Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM},
        Graphics::Gdi::ScreenToClient,
        System::LibraryLoader::GetModuleHandleW,
        UI::{
            HiDpi::GetDpiForWindow,
            Input::KeyboardAndMouse::ReleaseCapture,
            Shell::{DefSubclassProc, RemoveWindowSubclass, SetWindowSubclass},
            WindowsAndMessaging::*,
        },
    };

    fn hwnd(window: &Window) -> Option<HWND> {
        match HasWindowHandle::window_handle(window).ok()?.as_raw() {
            RawWindowHandle::Win32(handle) => Some(handle.hwnd.get() as HWND),
            _ => None,
        }
    }

    pub(super) fn toggle(window: &Window) -> bool {
        let Some(handle) = hwnd(window) else { return false };
        // SAFETY: the handle belongs to this live GPUI window. Queue the
        // state change so no nested resize enters a borrowed GPUI context.
        unsafe {
            let show = if IsZoomed(handle) != 0 { SW_RESTORE } else { SW_MAXIMIZE };
            ShowWindowAsync(handle, show) != 0
        }
    }

    pub(super) fn begin_move(window: &Window) {
        let Some(handle) = hwnd(window) else { return };
        // GPUI captures the pointer on WM_LBUTTONDOWN. Release it before
        // asking the OS to own this drag, including snapping across monitors.
        // Post a move command instead of recursively dispatching mouse input.
        unsafe {
            let mut point = POINT { x: 0, y: 0 };
            if GetCursorPos(&mut point) == 0 {
                return;
            }
            let position = (point.x as u16 as u32) | ((point.y as u16 as u32) << 16);
            ReleaseCapture();
            PostMessageW(
                handle,
                WM_SYSCOMMAND,
                (SC_MOVE | HTCAPTION) as WPARAM,
                position as LPARAM,
            );
        }
    }

    // A custom frame extends the client area to the upper border. Let
    // Windows own that strip and its corners before GPUI processes drag.
    fn top_hit(x: i32, y: i32, width: i32, dpi: u32) -> Option<u32> {
        let edge = ((6 * dpi.clamp(96, 960) + 48) / 96) as i32;
        if y < 0 || y >= edge || x < 0 || x >= width {
            return None;
        }
        Some(if x < edge {
            HTTOPLEFT
        } else if x >= width - edge {
            HTTOPRIGHT
        } else {
            HTTOP
        })
    }

    unsafe extern "system" fn frame_proc(
        handle: HWND,
        msg: u32,
        wp: WPARAM,
        lp: LPARAM,
        id: usize,
        _: usize,
    ) -> LRESULT {
        // SAFETY: comctl32 calls this on the owner's thread for the lifetime
        // of handle. No Rust object or user-data pointer is retained.
        unsafe {
            if msg == WM_NCHITTEST && IsZoomed(handle) == 0
                && (GetWindowLongW(handle, GWL_STYLE) as u32 & WS_THICKFRAME) != 0
            {
                // WM_NCHITTEST screen coordinates are signed on multi-monitor setups.
                let mut cursor = POINT { x: lp as i16 as i32, y: (lp >> 16) as i16 as i32 };
                let mut rect = RECT { left: 0, top: 0, right: 0, bottom: 0 };
                if ScreenToClient(handle, &mut cursor) != 0
                    && GetClientRect(handle, &mut rect) != 0
                    && let Some(hit) = top_hit(cursor.x, cursor.y, rect.right, GetDpiForWindow(handle))
                {
                    return hit as LRESULT;
                }
            }
            if msg == WM_NCLBUTTONDOWN && matches!(wp as u32, HTTOP | HTTOPLEFT | HTTOPRIGHT) {
                // GPUI forwards non-client button presses into its UI tree.
                // Keep a resize out of the title bar's drag callback.
                return DefWindowProcW(handle, msg, wp, lp);
            }
            if msg == WM_NCDESTROY {
                RemoveWindowSubclass(handle, Some(frame_proc), id);
            }
            DefSubclassProc(handle, msg, wp, lp)
        }
    }

    pub fn install(window: &Window) {
        let Some(handle) = hwnd(window) else { return };
        // SAFETY: installed once on the UI thread for our own window.
        // Shared icon handles are owned by the process resource loader.
        unsafe {
            if SetWindowSubclass(handle, Some(frame_proc), 1, 0) == 0 {
                eprintln!("Could not install the TFL Client top resize handler");
            }
            let module = GetModuleHandleW(std::ptr::null());
            if module.is_null() {
                return;
            }
            for (kind, size) in [(ICON_SMALL, 16), (ICON_BIG, 32)] {
                let icon = LoadImageW(module, 1usize as *const u16, IMAGE_ICON, size, size, LR_SHARED);
                if !icon.is_null() {
                    SendMessageW(handle, WM_SETICON, kind as WPARAM, icon as LPARAM);
                }
            }
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn top_edge_is_dpi_aware_and_does_not_overlap_title_controls() {
            assert_eq!(top_hit(0, 0, 1000, 96), Some(HTTOPLEFT));
            assert_eq!(top_hit(999, 2, 1000, 96), Some(HTTOPRIGHT));
            assert_eq!(top_hit(500, 5, 1000, 96), Some(HTTOP));
            assert_eq!(top_hit(500, 6, 1000, 96), None);
            assert_eq!(top_hit(500, 8, 1000, 144), Some(HTTOP));
            assert_eq!(top_hit(500, 12, 1000, 192), None);
            assert_eq!(top_hit(-1, 0, 1000, 96), None);
            assert_eq!(top_hit(1000, 0, 1000, 96), None);
            assert_eq!(top_hit(500, -1, 1000, 96), None);
        }
    }
}
