use eframe::egui::{self, pos2, vec2, viewport::WindowLevel, ViewportCommand};

use super::state::{lock, Shared, UiMode};

pub const MAIN_SIZE: [f32; 2] = [440.0, 440.0];
pub const POPUP_SIZE: [f32; 2] = [260.0, 220.0];

/// Shows the regular main window and brings it to the front.
pub fn show_main(ctx: &egui::Context, shared: &Shared) {
    {
        let mut s = lock(shared);
        s.ui_mode = UiMode::Main;
        s.window_visible = true;
    }
    ctx.send_viewport_cmd(ViewportCommand::Decorations(true));
    ctx.send_viewport_cmd(ViewportCommand::WindowLevel(WindowLevel::Normal));
    ctx.send_viewport_cmd(ViewportCommand::InnerSize(vec2(MAIN_SIZE[0], MAIN_SIZE[1])));
    ctx.send_viewport_cmd(ViewportCommand::Minimized(false));
    ctx.send_viewport_cmd(ViewportCommand::Visible(true));
    ctx.send_viewport_cmd(ViewportCommand::Focus);
    ctx.request_repaint();
}

/// Shows the compact popup, positioned above the tray click (physical pixels).
pub fn show_popup(ctx: &egui::Context, shared: &Shared, anchor: Option<(f64, f64)>) {
    {
        let mut s = lock(shared);
        s.ui_mode = UiMode::Compact;
        s.window_visible = true;
    }
    ctx.send_viewport_cmd(ViewportCommand::Decorations(false));
    ctx.send_viewport_cmd(ViewportCommand::WindowLevel(WindowLevel::AlwaysOnTop));
    ctx.send_viewport_cmd(ViewportCommand::InnerSize(vec2(POPUP_SIZE[0], POPUP_SIZE[1])));

    if let Some((x, y)) = anchor {
        let ppp = ctx.pixels_per_point();
        let px = (x as f32 / ppp - POPUP_SIZE[0] / 2.0).max(0.0);
        let py = (y as f32 / ppp - POPUP_SIZE[1] - 12.0).max(0.0);
        ctx.send_viewport_cmd(ViewportCommand::OuterPosition(pos2(px, py)));
    }

    ctx.send_viewport_cmd(ViewportCommand::Minimized(false));
    ctx.send_viewport_cmd(ViewportCommand::Visible(true));
    ctx.send_viewport_cmd(ViewportCommand::Focus);
    ctx.request_repaint();
}

/// Hides the window (it keeps running in the tray).
pub fn hide(ctx: &egui::Context, shared: &Shared) {
    lock(shared).window_visible = false;
    ctx.send_viewport_cmd(ViewportCommand::Visible(false));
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
