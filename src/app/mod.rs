pub mod actions;
pub mod state;
pub mod window;

use std::sync::{Arc, Mutex};

use eframe::egui;

pub use state::{lock, AppState, Shared, Status, UiCommand, UiMode};

use crate::{
    platform::windows::tray::{icon_rgba, TrayController},
    ui::{main_window, tray_popup},
};

pub fn run(start_minimized: bool) -> anyhow::Result<()> {
    let (rgba, width, height) = icon_rgba();

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Wallpaper Controller")
            .with_inner_size(window::MAIN_SIZE)
            .with_min_inner_size([360.0, 400.0])
            .with_visible(!start_minimized)
            .with_icon(egui::IconData { rgba, width, height }),
        ..Default::default()
    };

    eframe::run_native(
        "Wallpaper Controller",
        options,
        Box::new(move |cc| Ok(Box::new(WallpaperApp::new(cc, start_minimized)))),
    )
    .map_err(|e| anyhow::anyhow!("{e}"))
}

struct WallpaperApp {
    shared: Shared,
    _tray: Option<TrayController>,
    popup_seen_focus: bool,
}

impl WallpaperApp {
    fn new(cc: &eframe::CreationContext<'_>, _start_minimized: bool) -> Self {
        let shared: Shared = Arc::new(Mutex::new(AppState::load(_start_minimized)));

        let tray = match TrayController::new(cc.egui_ctx.clone(), shared.clone()) {
            Ok(tray) => Some(tray),
            Err(e) => {
                tracing::error!("System tray unavailable: {e:#}");
                // Without a tray the window is the only way to use the app.
                window::show_main(&cc.egui_ctx, &shared);
                None
            }
        };

        Self {
            shared,
            _tray: tray,
            popup_seen_focus: false,
        }
    }
}

impl eframe::App for WallpaperApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let (close_requested, minimized, focused) = ctx.input(|i| {
            let v = i.viewport();
            (
                v.close_requested(),
                v.minimized.unwrap_or(false),
                v.focused.unwrap_or(true),
            )
        });
        let (mode, minimize_to_tray, exiting) = {
            let s = lock(&self.shared);
            (s.ui_mode, s.settings.general.minimize_to_tray, s.exiting)
        };

        // Close / minimize -> tray.
        if close_requested && !exiting && (minimize_to_tray || mode == UiMode::Compact) {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            window::hide(ctx, &self.shared);
        } else if minimized && minimize_to_tray && mode == UiMode::Main {
            window::hide(ctx, &self.shared);
        }

        // The compact popup closes itself when it loses focus.
        if mode == UiMode::Compact {
            if focused {
                self.popup_seen_focus = true;
            } else if self.popup_seen_focus {
                self.popup_seen_focus = false;
                window::hide(ctx, &self.shared);
            }
        } else {
            self.popup_seen_focus = false;
        }

        let command = {
            let mut state = lock(&self.shared);
            egui::CentralPanel::default()
                .show(ctx, |ui| match mode {
                    UiMode::Main => main_window::show(ui, &mut state),
                    UiMode::Compact => tray_popup::show(ui, &mut state),
                })
                .inner
        };

        match command {
            Some(UiCommand::OpenMainWindow) => window::show_main(ctx, &self.shared),
            Some(UiCommand::Exit) => window::request_exit(ctx, &self.shared),
            None => {}
        }
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        lock(&self.shared).persist();
    }
}
