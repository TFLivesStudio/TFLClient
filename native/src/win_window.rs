//! Native window drag and maximize/restore helpers.
//! Works around GPUI 0.2.2 on Windows where `zoom_window()` only sends `SW_MAXIMIZE`
//! and never calls `SW_RESTORE`, and provides immediate Win32 caption dragging.
use gpui::Window;

#[cfg(windows)]
mod win32 {
    #[link(name = "user32")]
    unsafe extern "system" {
        pub fn IsZoomed(hwnd: isize) -> i32;
        pub fn ShowWindow(hwnd: isize, n_cmd_show: i32) -> i32;
        pub fn ReleaseCapture() -> i32;
        pub fn SendMessageW(hwnd: isize, msg: u32, wparam: usize, lparam: isize) -> isize;
    }
    pub const SW_MAXIMIZE: i32 = 3;
    pub const SW_RESTORE: i32 = 9;
    pub const WM_NCLBUTTONDOWN: u32 = 0x00A1;
    pub const HTCAPTION: usize = 2;
}

#[cfg(windows)]
fn hwnd(window: &Window) -> Option<isize> {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    match HasWindowHandle::window_handle(window).ok()?.as_raw() {
        RawWindowHandle::Win32(h) => Some(h.hwnd.get()),
        _ => None,
    }
}

pub fn is_maximized(window: &Window) -> bool {
    #[cfg(windows)]
    {
        if let Some(h) = hwnd(window) {
            return unsafe { win32::IsZoomed(h) != 0 };
        }
    }
    window.is_maximized()
}

pub fn toggle_maximize(window: &Window) {
    #[cfg(windows)]
    {
        if let Some(h) = hwnd(window) {
            let cmd = if unsafe { win32::IsZoomed(h) != 0 } {
                win32::SW_RESTORE
            } else {
                win32::SW_MAXIMIZE
            };
            unsafe {
                win32::ShowWindow(h, cmd);
            }
            return;
        }
    }
    window.zoom_window();
}

pub fn start_drag(window: &Window) {
    #[cfg(windows)]
    {
        if let Some(h) = hwnd(window) {
            unsafe {
                win32::ReleaseCapture();
                win32::SendMessageW(h, win32::WM_NCLBUTTONDOWN, win32::HTCAPTION, 0);
            }
            return;
        }
    }
    window.start_window_move();
}
