use std::sync::{Arc, Mutex, MutexGuard};

use crate::{
    config::Settings, platform::windows::startup, utils::paths, wallpaper::WallpaperManager,
};

/// State shared between the egui window and the global hotkey handlers.
pub type Shared = Arc<Mutex<AppState>>;

/// Locks the shared state, recovering from a poisoned mutex.
pub fn lock(shared: &Shared) -> MutexGuard<'_, AppState> {
    shared
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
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
    Exit,
    PickDirectory,
    Sync,
    Random,
}

pub struct AppState {
    pub settings: Settings,
    pub manager: WallpaperManager,
    pub status: Status,
    pub window_visible: bool,
    pub window_handle: isize,
    pub exiting: bool,
}

impl AppState {
    /// Initialization: load config, restore directory, scan, restore position.
    pub fn load(start_minimized: bool) -> Self {
        let first_run = !paths::config_file().exists();
        let mut settings = Settings::load();

        // A fresh install should keep the hotkeys available after the next
        // sign-in without the user having to open the app first. The checkbox
        // in the main window remains the explicit opt-out.
        if first_run {
            settings.general.start_with_windows = true;
        }

        let mut manager = WallpaperManager::new(
            settings.general.wallpaper_directory.clone(),
            settings.general.include_subdirectories,
            settings.general.apply_to_lockscreen,
        );
        manager.restore(settings.wallpaper.last_applied.clone());
        manager.restore_random_pending(settings.wallpaper.random_pending.clone());
        manager.restore_random_history(settings.wallpaper.random_history.clone());

        let mut state = Self {
            settings,
            manager,
            status: Status::None,
            window_visible: !start_minimized,
            window_handle: 0,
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
