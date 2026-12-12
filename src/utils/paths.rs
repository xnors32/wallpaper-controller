use std::{env, fs, path::PathBuf};

use anyhow::{Context, Result};

const APP_DIR: &str = "WallpaperController";

/// `%APPDATA%\WallpaperController` (falls back to `./config`).
pub fn config_dir() -> PathBuf {
    env::var_os("APPDATA")
        .map(|p| PathBuf::from(p).join(APP_DIR))
        .unwrap_or_else(|| PathBuf::from("config"))
}

pub fn config_file() -> PathBuf {
    config_dir().join("config.toml")
}

/// `%LOCALAPPDATA%\WallpaperController\cache`, created on demand.
pub fn cache_dir() -> Result<PathBuf> {
    let base = env::var_os("LOCALAPPDATA")
        .map(|p| PathBuf::from(p).join(APP_DIR))
        .unwrap_or_else(|| env::temp_dir().join(APP_DIR));
    let dir = base.join("cache");
    fs::create_dir_all(&dir)
        .with_context(|| format!("Cannot create cache directory {}", dir.display()))?;
    Ok(dir)
}
