use std::path::PathBuf;

use super::state::{AppState, Status};
use crate::platform::windows::startup;

impl AppState {
    /// Rescans the library. Does not touch the applied wallpaper.
    pub(super) fn refresh_library(&mut self, announce: bool) {
        match self.manager.refresh() {
            Ok(report) => {
                self.status = if announce {
                    Status::Info(format!(
                        "Library updated: {} found (+{} / -{})",
                        report.total, report.added, report.removed
                    ))
                } else {
                    Status::None
                };
            }
            Err(e) => self.status = Status::Error(format!("{e:#}")),
        }
    }

    pub fn choose_directory(&mut self, dir: PathBuf) {
        self.settings.general.wallpaper_directory = Some(dir.clone());
        self.manager.set_directory(dir);
        self.refresh_library(false);
        self.persist();
    }

    pub fn update_library(&mut self) {
        self.refresh_library(true);
        self.persist();
    }

    /// Returns `true` when the caller should follow up with [`persist`][Self::persist].
    pub fn next_wallpaper(&mut self) -> bool {
        self.status = Status::None;
        match self.manager.next() {
            Ok(path) => {
                tracing::info!("Applied {}", path.display());
                true
            }
            Err(e) => {
                self.status = Status::Error(format!("{e:#}"));
                false
            }
        }
    }

    /// Returns `true` when the caller should follow up with [`persist`][Self::persist].
    pub fn random_wallpaper(&mut self) -> bool {
        self.status = Status::None;
        match self.manager.random() {
            Ok(path) => {
                tracing::info!("Applied {}", path.display());
                true
            }
            Err(e) => {
                self.status = Status::Error(format!("{e:#}"));
                false
            }
        }
    }

    pub fn set_include_subdirectories(&mut self, value: bool) {
        self.settings.general.include_subdirectories = value;
        self.manager.set_include_subdirectories(value);
        if self.manager.directory().is_some() {
            self.refresh_library(false);
        }
        self.persist();
    }

    pub fn set_apply_to_lockscreen(&mut self, value: bool) {
        self.settings.general.apply_to_lockscreen = value;
        self.manager.set_apply_to_lockscreen(value);

        // Switching the option on should also update the current lock screen.
        if value && self.manager.current().is_some() {
            match self.manager.apply_current_to_lock_screen() {
                Ok(()) => self.status = Status::None,
                Err(e) => self.status = Status::Error(format!("Lock screen: {e:#}")),
            }
        }

        self.persist();
    }

    pub fn set_start_with_windows(&mut self, value: bool) {
        match startup::set_enabled(value) {
            Ok(()) => {
                self.settings.general.start_with_windows = value;
                self.status = Status::None;
            }
            Err(e) => self.status = Status::Error(format!("{e:#}")),
        }
        self.persist();
    }

    pub fn set_run_in_background(&mut self, value: bool) {
        self.settings.general.run_in_background = value;
        self.persist();
    }

    /// Saves the latest selection and preferences to the TOML config.
    pub fn persist(&mut self) {
        self.settings.wallpaper.last_applied = self.manager.current().cloned();
        self.settings.wallpaper.last_index = self.manager.last_index();
        self.settings.wallpaper.random_pending = self.manager.random_pending().to_vec();
        if let Err(e) = self.settings.save() {
            tracing::error!("Cannot save settings: {e:#}");
        }
    }
}
