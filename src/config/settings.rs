use std::{fs, path::PathBuf};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

use crate::utils::paths;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Settings {
    #[serde(default)]
    pub general: General,
    #[serde(default)]
    pub wallpaper: WallpaperState,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct General {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wallpaper_directory: Option<PathBuf>,
    #[serde(default)]
    pub include_subdirectories: bool,
    #[serde(default = "default_true")]
    pub apply_to_lockscreen: bool,
    #[serde(default)]
    pub start_with_windows: bool,
    #[serde(default = "default_true")]
    pub run_in_background: bool,
}

impl Default for General {
    fn default() -> Self {
        Self {
            wallpaper_directory: None,
            include_subdirectories: false,
            apply_to_lockscreen: true,
            start_with_windows: false,
            run_in_background: true,
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct WallpaperState {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_applied: Option<PathBuf>,
    #[serde(default)]
    pub last_index: usize,
    /// Wallpapers still waiting in the current random cycle.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub random_pending: Vec<PathBuf>,
    /// Recently applied wallpapers avoided by the smart random picker.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub random_history: Vec<PathBuf>,
}

fn default_true() -> bool {
    true
}

impl Settings {
    /// Loads settings, falling back to defaults when the file is missing or invalid.
    pub fn load() -> Self {
        let path = paths::config_file();
        match fs::read_to_string(&path) {
            Ok(text) => toml::from_str(&text).unwrap_or_else(|e| {
                tracing::warn!("Invalid config {}: {e}", path.display());
                Self::default()
            }),
            Err(_) => Self::default(),
        }
    }

    /// Saves settings atomically (write to temp file, then rename).
    pub fn save(&self) -> Result<()> {
        let path = paths::config_file();
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir).with_context(|| format!("Cannot create {}", dir.display()))?;
        }
        let text = toml::to_string_pretty(self).context("Cannot serialize settings")?;
        let tmp = path.with_extension("toml.tmp");
        fs::write(&tmp, text).with_context(|| format!("Cannot write {}", tmp.display()))?;
        fs::rename(&tmp, &path).with_context(|| format!("Cannot replace {}", path.display()))?;
        Ok(())
    }
}
