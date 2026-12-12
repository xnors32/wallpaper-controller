pub mod manager;
pub mod scanner;
pub mod selector;

pub use manager::WallpaperManager;

use thiserror::Error;

#[derive(Debug, Error)]
pub enum WallpaperError {
    #[error("No wallpaper directory selected")]
    NoDirectory,
    #[error("No wallpapers available")]
    Empty,
    #[error("None of the wallpapers could be applied (missing or unreadable files)")]
    NoneApplicable,
}
