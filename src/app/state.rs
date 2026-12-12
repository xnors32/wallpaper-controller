use std::sync::{Arc, Mutex, MutexGuard};

use crate::{
    config::Settings,
    platform::windows::startup,
    wallpaper::WallpaperManager,
};

/// State shared between the egui window and the tray event handlers.
pub type Shared = Arc<Mutex<AppState>>;

/// Locks the shared state, recovering from a poisoned mutex.
pub fn lock(shared: &Shared) -> MutexGuard<'_, AppState> {
    shared.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UiMode {
    /// Regular main window.
    Main,
    /// Compact tray popup.
    Compact,
}

#[derive(Debug, Clone)]
pub enum Status {
    None,
    Info(String),
    Error(String),
}

/// Requests from the UI that need access to the egui context / window.
#[derive(Debug, Clone, Copy)]
pub enum UiCommand {
    OpenMainWindow,
    Exit,
}

pub struct AppState {
    pub settings: Settings,
    pub manager: WallpaperManager,
    pub status: Status,
    pub ui_mode: UiMode,
    pub window_visible: bool,
    pub exiting: bool,
}

impl AppState {
    /// Initialization: load config, restore directory, scan, restore position.
    pub fn load(start_minimized: bool) -> Self {
        let settings = Settings::load();

        let mut manager = WallpaperManager::new(
            settings.general.wallpaper_directory.clone(),
            settings.general.include_subdirectories,
        );
        manager.restore(
            settings.wallpaper.last_applied.clone(),
            settings.wallpaper.last_index,
        );

        let mut state = Self {
            settings,
            manager,
            status: Status::None,
            ui_mode: UiMode::Main,
            window_visible: !start_minimized,
            exiting: false,
        };

        if state.manager.directory().is_some() {
            state.refresh_library(false);
        }

        // Keep the startup entry pointing at the current executable.
        if state.settings.general.start_with_windows {
            if let Err(e) = startup::set_enabled(true) {
                tracing::warn!("Cannot refresh startup entry: {e:#}");
            }
        }

        state
    }
}
