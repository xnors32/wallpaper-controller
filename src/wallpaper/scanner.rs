use std::path::{Path, PathBuf};

use anyhow::{bail, Result};
use walkdir::WalkDir;

pub const SUPPORTED_EXTENSIONS: &[&str] = &["jpg", "jpeg", "png", "bmp", "gif", "webp"];

pub fn is_supported(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .map(|e| {
            SUPPORTED_EXTENSIONS
                .iter()
                .any(|s| s.eq_ignore_ascii_case(e))
        })
        .unwrap_or(false)
}

/// Scans `dir` for supported images, optionally descending into subdirectories.
pub fn scan(dir: &Path, recursive: bool) -> Result<Vec<PathBuf>> {
    if !dir.is_dir() {
        bail!("Directory unavailable: {}", dir.display());
    }

    let max_depth = if recursive { usize::MAX } else { 1 };
    let mut found = Vec::new();

    // No sorting: random selection does not depend on order, and skipping
    // the sort keeps large libraries fast and memory-light to scan.
    for entry in WalkDir::new(dir)
        .min_depth(1)
        .max_depth(max_depth)
        .follow_links(false)
    {
        match entry {
            Ok(e) if e.file_type().is_file() && is_supported(e.path()) => {
                found.push(e.into_path());
            }
            Ok(_) => {}
            Err(err) => tracing::debug!("Skipping unreadable entry: {err}"),
        }
    }

    Ok(found)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn supported_extensions_are_case_insensitive() {
        assert!(is_supported(Path::new("a.JPG")));
        assert!(is_supported(Path::new("a.webp")));
        assert!(is_supported(Path::new("dir/b.Png")));
        assert!(!is_supported(Path::new("a.txt")));
        assert!(!is_supported(Path::new("noext")));
    }
}
