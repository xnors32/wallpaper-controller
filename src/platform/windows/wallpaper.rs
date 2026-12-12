use std::{ffi::c_void, os::windows::ffi::OsStrExt, path::Path};

use anyhow::{Context, Result};
use ::windows::Win32::UI::WindowsAndMessaging::{
    SystemParametersInfoW, SPIF_SENDCHANGE, SPIF_UPDATEINIFILE, SPI_SETDESKWALLPAPER,
};

/// Applies `path` as the desktop wallpaper and persists it in the user profile.
/// Windows keeps rendering the wallpaper after this process exits.
pub fn set_wallpaper(path: &Path) -> Result<()> {
    let mut wide: Vec<u16> = path.as_os_str().encode_wide().chain(Some(0)).collect();

    unsafe {
        SystemParametersInfoW(
            SPI_SETDESKWALLPAPER,
            0,
            Some(wide.as_mut_ptr() as *mut c_void),
            SPIF_UPDATEINIFILE | SPIF_SENDCHANGE,
        )
    }
    .with_context(|| format!("Windows refused to set wallpaper {}", path.display()))
}
