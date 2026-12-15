use std::{
    collections::HashSet,
    path::{Path, PathBuf},
};

use anyhow::{Context, Result};

use super::{scanner, selector, WallpaperError};
use crate::{
    platform::windows::{lockscreen::set_lock_screen, wallpaper::set_wallpaper},
    utils::paths,
};

#[derive(Debug, Clone, Copy)]
pub struct RefreshReport {
    pub total: usize,
    pub added: usize,
    pub removed: usize,
}

/// Holds the scanned wallpaper list and the "Next" cursor.
pub struct WallpaperManager {
    directory: Option<PathBuf>,
    include_subdirectories: bool,
    apply_to_lockscreen: bool,
    wallpapers: Vec<PathBuf>,
    /// Currently applied wallpaper (kept even if it is no longer in the list).
    current: Option<PathBuf>,
    /// Index that "Next" will try first.
    next_start: usize,
    /// Remaining wallpapers for "Random" (every image once per cycle).
    random_bag: selector::ShuffleBag,
}

impl WallpaperManager {
    pub fn new(
        directory: Option<PathBuf>,
        include_subdirectories: bool,
        apply_to_lockscreen: bool,
    ) -> Self {
        Self {
            directory,
            include_subdirectories,
            apply_to_lockscreen,
            wallpapers: Vec::new(),
            current: None,
            next_start: 0,
            random_bag: selector::ShuffleBag::new(),
        }
    }

    pub fn directory(&self) -> Option<&Path> {
        self.directory.as_deref()
    }

    pub fn count(&self) -> usize {
        self.wallpapers.len()
    }

    pub fn current(&self) -> Option<&PathBuf> {
        self.current.as_ref()
    }

    pub fn current_index(&self) -> Option<usize> {
        let current = self.current.as_ref()?;
        self.wallpapers.iter().position(|p| p == current)
    }

    /// Index persisted to the config file.
    pub fn last_index(&self) -> usize {
        self.current_index()
            .unwrap_or_else(|| self.next_start.saturating_sub(1))
    }

    pub fn set_include_subdirectories(&mut self, value: bool) {
        self.include_subdirectories = value;
    }

    pub fn set_apply_to_lockscreen(&mut self, value: bool) {
        self.apply_to_lockscreen = value;
    }

    /// Applies the current desktop wallpaper to the lock screen as well.
    pub fn apply_current_to_lock_screen(&self) -> Result<()> {
        let path = self
            .current
            .as_ref()
            .context("No wallpaper has been applied yet")?;
        let prepared = prepare_for_windows(path)?;
        set_lock_screen(&prepared)
    }

    /// Selects a new directory. The applied wallpaper is left untouched.
    pub fn set_directory(&mut self, dir: PathBuf) {
        self.directory = Some(dir);
        self.wallpapers.clear();
        self.next_start = 0;
        self.random_bag.clear();
    }

    /// Restores the last applied wallpaper and cursor from the config.
    pub fn restore(&mut self, last_applied: Option<PathBuf>, last_index: usize) {
        if let Some(path) = last_applied {
            self.next_start = last_index.saturating_add(1);
            self.current = Some(path);
        }
    }

    /// Wallpapers still pending in the current random cycle.
    pub fn random_pending(&self) -> &[PathBuf] {
        self.random_bag.pending()
    }

    /// Restores the random cycle saved in the config.
    pub fn restore_random_pending(&mut self, pending: Vec<PathBuf>) {
        self.random_bag.restore(pending, self.current.as_deref());
    }

    /// Rescans the directory, keeping the current wallpaper and cursor position.
    pub fn refresh(&mut self) -> Result<RefreshReport> {
        let dir = self.directory.clone().ok_or(WallpaperError::NoDirectory)?;

        let new_list = match scanner::scan(&dir, self.include_subdirectories) {
            Ok(list) => list,
            Err(e) => {
                self.wallpapers.clear();
                return Err(e);
            }
        };

        let old: HashSet<&PathBuf> = self.wallpapers.iter().collect();
        let new: HashSet<&PathBuf> = new_list.iter().collect();
        let report = RefreshReport {
            total: new_list.len(),
            added: new.difference(&old).count(),
            removed: old.difference(&new).count(),
        };

        let position = self
            .current
            .as_ref()
            .and_then(|c| new_list.iter().position(|p| p == c));
        self.next_start = match position {
            Some(p) => p + 1,
            None => self.next_start.min(new_list.len()),
        };
        // Keep the pending random cycle, minus wallpapers that disappeared.
        self.random_bag.retain(&new_list);
        self.wallpapers = new_list;

        Ok(report)
    }

    /// Applies the next wallpaper, wrapping to the beginning at the end of the list.
    pub fn next(&mut self) -> Result<PathBuf> {
        let len = self.wallpapers.len();
        if len == 0 {
            return Err(WallpaperError::Empty.into());
        }

        let mut index = self.next_start % len;
        let mut last_error = None;
        for _ in 0..len {
            match self.apply(index) {
                Ok(path) => return Ok(path),
                Err(e) => {
                    tracing::warn!("Skipping {}: {e:#}", self.wallpapers[index].display());
                    last_error = Some(e);
                    index = (index + 1) % len;
                }
            }
        }
        Err(last_error.unwrap_or_else(|| WallpaperError::NoneApplicable.into()))
    }

    /// Applies a random wallpaper. Every wallpaper is used once per cycle:
    /// an image cannot be picked again until all others have been shown.
    pub fn random(&mut self) -> Result<PathBuf> {
        let len = self.wallpapers.len();
        if len == 0 {
            return Err(WallpaperError::Empty.into());
        }

        let mut last_error = None;
        for _ in 0..len {
            let Some(path) = self.random_bag.next(&self.wallpapers, self.current.as_deref()) else {
                break;
            };
            let index = match self.wallpapers.iter().position(|p| p == &path) {
                Some(index) => index,
                None => continue,
            };
            match self.apply(index) {
                Ok(path) => return Ok(path),
                Err(e) => {
                    tracing::warn!("Skipping {}: {e:#}", self.wallpapers[index].display());
                    last_error = Some(e);
                }
            }
        }
        Err(last_error.unwrap_or_else(|| WallpaperError::NoneApplicable.into()))
    }

    fn apply(&mut self, index: usize) -> Result<PathBuf> {
        let path = self.wallpapers[index].clone();
        if !path.is_file() {
            anyhow::bail!("File no longer exists: {}", path.display());
        }
        let prepared = prepare_for_windows(&path)?;
        set_wallpaper(&prepared)?;

        if self.apply_to_lockscreen {
            let prepared_clone = prepared.clone();
            std::thread::Builder::new()
                .name("wallpaper-lockscreen".to_owned())
                .spawn(move || {
                    if let Err(e) = set_lock_screen(&prepared_clone) {
                        tracing::warn!("Cannot set lock screen {}: {e:#}", prepared_clone.display());
                    }
                })
                .ok();
        }

        self.current = Some(path.clone());
        self.next_start = index + 1;
        Ok(path)
    }
}

/// Windows sets JPG/PNG/BMP directly. GIF (first frame) and WEBP are converted to PNG first.
fn prepare_for_windows(path: &Path) -> Result<PathBuf> {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .map(str::to_ascii_lowercase)
        .unwrap_or_default();

    if matches!(ext.as_str(), "jpg" | "jpeg" | "png" | "bmp") {
        return std::path::absolute(path)
            .with_context(|| format!("Invalid path {}", path.display()));
    }

    let out = paths::cache_dir()?.join("converted.png");
    image::open(path)
        .with_context(|| format!("Cannot decode {}", path.display()))?
        .save_with_format(&out, image::ImageFormat::Png)
        .with_context(|| format!("Cannot write {}", out.display()))?;
    Ok(out)
}
