pub mod actions;
pub mod state;
pub mod window;
pub mod worker;

use std::sync::{Arc, Mutex};

use eframe::egui;
use raw_window_handle::{HasWindowHandle, RawWindowHandle};

pub use state::{lock, AppState, Shared, Status, UiCommand};
pub use worker::{Action, ActionSender};

use crate::{
    icon::icon_rgba,
    platform::windows::{hotkeys, instance::PrimaryInstance},
    ui::main_window,
};

pub fn run(start_minimized: bool, instance: PrimaryInstance) -> anyhow::Result<()> {
    let (rgba, width, height) = icon_rgba();

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Wallpaper Controller")
            .with_inner_size(window::MAIN_SIZE)
            .with_min_inner_size([360.0, 520.0])
            .with_visible(!start_minimized)
            .with_icon(egui::IconData {
                rgba,
                width,
                height,
            }),
        ..Default::default()
    };

    eframe::run_native(
        "Wallpaper Controller",
        options,
        Box::new(move |cc| Ok(Box::new(WallpaperApp::new(cc, start_minimized, instance)))),
    )
    .map_err(|e| anyhow::anyhow!("{e}"))
}

struct WallpaperApp {
    shared: Shared,
    actions: ActionSender,
    /// Kept alive so the named mutex and show event live as long as the app.
    _instance: PrimaryInstance,
    /// Number of frames left before hiding a `--background` startup.
    startup_hide_pending: u8,
}

impl WallpaperApp {
    fn new(
        cc: &eframe::CreationContext<'_>,
        start_minimized: bool,
        instance: PrimaryInstance,
    ) -> Self {
        let shared: Shared = Arc::new(Mutex::new(AppState::load(start_minimized)));
        let actions = ActionSender::spawn(cc.egui_ctx.clone(), shared.clone());
        let mut startup_hide_pending = if start_minimized { 2 } else { 0 };

        // Keep the native handle so the hotkey thread can show/hide the window
        // directly, even while eframe is idle with a hidden window.
        if let Ok(handle) = cc.window_handle() {
            if let RawWindowHandle::Win32(h) = handle.as_raw() {
                lock(&shared).window_handle = h.hwnd.get();
            }
        }

        match hotkeys::install(cc.egui_ctx.clone(), shared.clone(), actions.clone()) {
            Ok(unavailable) => {
                if !unavailable.is_empty() {
                    lock(&shared).status =
                        Status::Error(format!("Hotkey already in use: {}", unavailable.join(", ")));
                }
            }
            Err(e) => {
                tracing::error!("Global hotkeys unavailable: {e:#}");
                {
                    let mut s = lock(&shared);
                    s.status = Status::Error(
                        "Ctrl+Alt+W is unavailable. The window will not hide.".to_owned(),
                    );
                    s.settings.general.run_in_background = false;
                    s.window_visible = true;
                }
                // Without a working toggle the window must stay reachable.
                window::show_main(&cc.egui_ctx, &shared);
                startup_hide_pending = 0;
            }
        }

        // Launching the app again (for example from a shortcut) reveals this
        // hidden background window instead of starting a second process.
        let listener_ctx = cc.egui_ctx.clone();
        let listener_shared = shared.clone();
        if let Err(e) = instance.on_show_request(move || {
            window::show_main(&listener_ctx, &listener_shared);
        }) {
            tracing::warn!("Cannot listen for second launches: {e}");
        }

        Self {
            shared,
            actions,
            _instance: instance,
            startup_hide_pending,
        }
    }
}

impl eframe::App for WallpaperApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let (close_requested, minimized) = ctx.input(|i| {
            let v = i.viewport();
            (v.close_requested(), v.minimized.unwrap_or(false))
        });
        let (run_in_background, exiting) = {
            let s = lock(&self.shared);
            (s.settings.general.run_in_background, s.exiting)
        };

        if self.startup_hide_pending > 0 {
            // eframe shows every window after the first paint, even when it was
            // created hidden. Hide it again one frame later for `--background`.
            self.startup_hide_pending -= 1;
            if self.startup_hide_pending == 0 {
                window::hide(ctx, &self.shared);
            } else {
                ctx.request_repaint();
            }
        }

        if minimized {
            lock(&self.shared).window_visible = false;
        }

        // Closing or minimizing keeps the process (and its hotkeys) alive.
        if close_requested && !exiting && run_in_background {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            window::hide(ctx, &self.shared);
        } else if minimized && run_in_background {
            window::hide(ctx, &self.shared);
        }

        let command = {
            let mut state = lock(&self.shared);
            egui::CentralPanel::default()
                .show(ctx, |ui| main_window::show(ui, &mut state))
                .inner
        };

        match command {
            Some(UiCommand::Exit) => window::request_exit(ctx, &self.shared),
            Some(UiCommand::Random) => self.actions.send(Action::Random),
            Some(UiCommand::Sync) => self.actions.send(Action::Sync),
            Some(UiCommand::PickDirectory) => {
                // Open the modal folder picker without holding the state lock,
                // so hotkeys keep working while the dialog is open.
                let mut dialog = rfd::FileDialog::new();
                if let Some(dir) = lock(&self.shared).manager.directory() {
                    dialog = dialog.set_directory(dir);
                }
                if let Some(dir) = dialog.pick_folder() {
                    lock(&self.shared).choose_directory(dir);
                }
                ctx.request_repaint();
            }
            None => {}
        }
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        lock(&self.shared).persist();
    }
}
