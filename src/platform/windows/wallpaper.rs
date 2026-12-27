use std::{ffi::c_void, os::windows::ffi::OsStrExt, path::Path};

use ::windows::Win32::UI::WindowsAndMessaging::{
    SystemParametersInfoW, SPIF_UPDATEINIFILE, SPI_SETDESKWALLPAPER,
};
use anyhow::{Context, Result};

/// Applies `path` as the desktop wallpaper and persists it in the user profile.
/// Windows keeps rendering the wallpaper after this process exits.
///
/// `SPIF_SENDCHANGE` is intentionally omitted: it broadcasts a synchronous
/// `WM_SETTINGCHANGE` to every top-level window, which can stall wallpaper
/// switches when another app is busy or hung. Windows still updates and
/// persists the desktop wallpaper with `SPIF_UPDATEINIFILE`.
pub fn set_wallpaper(path: &Path) -> Result<()> {
    let mut wide: Vec<u16> = path.as_os_str().encode_wide().chain(Some(0)).collect();

    unsafe {
        SystemParametersInfoW(
            SPI_SETDESKWALLPAPER,
            0,
            Some(wide.as_mut_ptr() as *mut c_void),
            SPIF_UPDATEINIFILE,
        )
    }
    .with_context(|| format!("Windows refused to set wallpaper {}", path.display()))
}
