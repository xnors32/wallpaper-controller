use std::path::Path;

use anyhow::{Context, Result};
use windows::{
    core::HSTRING,
    Storage::StorageFile,
    System::UserProfile::LockScreen,
    Win32::System::WinRT::{RoInitialize, RO_INIT_MULTITHREADED},
};

/// Applies `path` as the current user's lock screen image.
///
/// Uses the Windows Runtime API rather than the enterprise policy registry
/// keys, so the image is stored exactly like one chosen in Settings.
pub fn set_lock_screen(path: &Path) -> Result<()> {
    // WinRT activation requires the calling thread to be initialized. Calling
    // this more than once on the same thread is harmless.
    unsafe {
        let _ = RoInitialize(RO_INIT_MULTITHREADED);
    }

    let absolute = std::path::absolute(path)
        .with_context(|| format!("Invalid lock screen path {}", path.display()))?;
    tracing::info!("Setting lock screen: {}", absolute.display());

    let file = StorageFile::GetFileFromPathAsync(&HSTRING::from(absolute.as_path()))
        .context("Cannot open the lock screen image")?
        .get()
        .context("Cannot read the lock screen image")?;

    LockScreen::SetImageFileAsync(&file)
        .context("Cannot start setting the lock screen image")?
        .get()
        .context("Windows refused to set the lock screen image")?;

    tracing::info!("Lock screen updated");
    Ok(())
}
