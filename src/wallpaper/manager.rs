use std::{
    collections::{hash_map::DefaultHasher, HashSet},
    hash::{Hash, Hasher},
    path::{Path, PathBuf},
};

use anyhow::{Context, Result};

use super::{scanner, selector, WallpaperError};
use crate::{
    platform::windows::{
        lockscreen::{queue_lock_screen, set_lock_screen},
        wallpaper::set_wallpaper,
    },
    utils::paths,
};

#[derive(Debug, Clone, Copy)]
pub struct RefreshReport {
    pub total: usize,
    pub added: usize,
    pub removed: usize,
}

/// Holds the scanned wallpaper list and the random selection state.
pub struct WallpaperManager {
    directory: Option<PathBuf>,
    include_subdirectories: bool,
    apply_to_lockscreen: bool,
    wallpapers: Vec<PathBuf>,
    /// Currently applied wallpaper (kept even if it is no longer in the list).
    current: Option<PathBuf>,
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
        self.current_index().unwrap_or(0)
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
        self.random_bag.clear();
    }

    /// Restores the last applied wallpaper from the config.
    pub fn restore(&mut self, last_applied: Option<PathBuf>) {
        self.current = last_applied;
    }

    /// Wallpapers still pending in the current random cycle.
    pub fn random_pending(&self) -> &[PathBuf] {
        self.random_bag.pending()
    }

    /// Recently applied wallpapers remembered across random cycles.
    pub fn random_history(&self) -> Vec<PathBuf> {
        self.random_bag.history()
    }

    /// Restores the random cycle saved in the config.
    pub fn restore_random_pending(&mut self, pending: Vec<PathBuf>) {
        self.random_bag.restore(pending, self.current.as_deref());
    }

    /// Restores the recent random history saved in the config.
    pub fn restore_random_history(&mut self, history: Vec<PathBuf>) {
        self.random_bag.restore_history(history);
    }

    /// Rescans the directory, keeping the current wallpaper and random state.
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

        // Keep the pending cycle and history, minus wallpapers that disappeared.
        self.random_bag.retain(&new_list);
        self.wallpapers = new_list;

        Ok(report)
    }

    /// Applies a random wallpaper using a smart shuffle bag:
    /// every wallpaper is used once per cycle, recent wallpapers are avoided
    /// across cycle boundaries, and consecutive picks try to come from
    /// different folders.
    pub fn random(&mut self) -> Result<PathBuf> {
        let len = self.wallpapers.len();
        if len == 0 {
            return Err(WallpaperError::Empty.into());
        }

        let mut last_error = None;
        for _ in 0..len {
            let Some(path) = self
                .random_bag
                .next(&self.wallpapers, self.current.as_deref())
            else {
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
            queue_lock_screen(prepared);
        }

        self.current = Some(path.clone());
        self.random_bag.record(&path);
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

    // One cache file per source path so a quick next pick cannot overwrite the
    // converted image while Windows is still reading it.
    let mut hasher = DefaultHasher::new();
    path.hash(&mut hasher);
    let out = paths::cache_dir()?.join(format!("converted-{:016x}.png", hasher.finish()));
    image::open(path)
        .with_context(|| format!("Cannot decode {}", path.display()))?
        .save_with_format(&out, image::ImageFormat::Png)
        .with_context(|| format!("Cannot write {}", out.display()))?;
    Ok(out)
}
