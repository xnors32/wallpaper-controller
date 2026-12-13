use std::ffi::c_void;

use eframe::egui::{self, vec2, viewport::WindowLevel, ViewportCommand};
use windows::Win32::{
    Foundation::HWND,
    UI::WindowsAndMessaging::{SetForegroundWindow, ShowWindow, SW_HIDE, SW_RESTORE, SW_SHOW},
};

use super::state::{lock, Shared};

pub const MAIN_SIZE: [f32; 2] = [440.0, 560.0];

/// Shows the regular main window and brings it to the front.
pub fn show_main(ctx: &egui::Context, shared: &Shared) {
    let (handle, restore) = {
        let mut s = lock(shared);
        let restore = !s.window_visible;
        s.window_visible = true;
        (s.window_handle, restore)
    };

    // Make the native window visible first. eframe stops repainting while the
    // window is hidden, so the queued viewport command alone cannot wake it.
    native_show(handle, restore);

    ctx.send_viewport_cmd(ViewportCommand::Decorations(true));
    ctx.send_viewport_cmd(ViewportCommand::WindowLevel(WindowLevel::Normal));
    ctx.send_viewport_cmd(ViewportCommand::InnerSize(vec2(MAIN_SIZE[0], MAIN_SIZE[1])));
    ctx.send_viewport_cmd(ViewportCommand::Minimized(false));
    ctx.send_viewport_cmd(ViewportCommand::Visible(true));
    ctx.send_viewport_cmd(ViewportCommand::Focus);
    ctx.request_repaint();
}

/// Hides the window; the process keeps running so the hotkeys stay active.
pub fn hide(ctx: &egui::Context, shared: &Shared) {
    let handle = {
        let mut s = lock(shared);
        s.window_visible = false;
        s.window_handle
    };

    ctx.send_viewport_cmd(ViewportCommand::Visible(false));
    native_hide(handle);
}

/// Closes the window and terminates the process. A fallback timer guarantees
/// the process ends even if a hidden window never processes the close request.
pub fn request_exit(ctx: &egui::Context, shared: &Shared) {
    lock(shared).exiting = true;
    ctx.send_viewport_cmd(ViewportCommand::Close);
    ctx.request_repaint();

    let shared = shared.clone();
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(1500));
        lock(&shared).persist();
        std::process::exit(0);
    });
}

fn native_show(handle: isize, restore: bool) {
    if handle == 0 {
        return;
    }

    let hwnd = HWND(handle as *mut c_void);
    unsafe {
        let _ = ShowWindow(hwnd, if restore { SW_RESTORE } else { SW_SHOW });
        let _ = SetForegroundWindow(hwnd);
    }
}

fn native_hide(handle: isize) {
    if handle == 0 {
        return;
    }

    unsafe {
        let _ = ShowWindow(HWND(handle as *mut c_void), SW_HIDE);
    }
}
