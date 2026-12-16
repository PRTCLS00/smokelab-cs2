//! Showing/hiding the companion window without stealing focus from CS2.
use tauri::{AppHandle, Manager, WebviewWindow};

pub const MAIN: &str = "main";

pub fn main_window(app: &AppHandle) -> Option<WebviewWindow> {
    app.get_webview_window(MAIN)
}

/// Show the window without activating it (Windows: SW_SHOWNOACTIVATE), so the
/// game keeps keyboard and mouse focus.
pub fn show_no_activate(w: &WebviewWindow, on_top: bool) {
    #[cfg(windows)]
    {
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            SetWindowPos, ShowWindow, HWND_NOTOPMOST, HWND_TOPMOST, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE,
            SW_SHOWNOACTIVATE,
        };
        if let Ok(hwnd) = w.hwnd() {
            let h = hwnd.0 as windows_sys::Win32::Foundation::HWND;
            unsafe {
                ShowWindow(h, SW_SHOWNOACTIVATE);
                SetWindowPos(h, if on_top { HWND_TOPMOST } else { HWND_NOTOPMOST }, 0, 0, 0, 0,
                    SWP_NOACTIVATE | SWP_NOMOVE | SWP_NOSIZE);
            }
            return;
        }
    }
    let _ = w.set_always_on_top(on_top);
    let _ = w.show();
}

pub fn hide(w: &WebviewWindow) {
    let _ = w.hide();
}

pub fn is_visible(w: &WebviewWindow) -> bool {
    w.is_visible().unwrap_or(false) && !w.is_minimized().unwrap_or(false)
}
