use std::io;

use anyhow::{Context, Result};
use winreg::{enums::HKEY_CURRENT_USER, RegKey};

const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const VALUE_NAME: &str = "WallpaperController";

/// Enables or disables "Start with Windows" for the current user.
/// The app is launched with `--minimized` so it starts in the tray.
pub fn set_enabled(enabled: bool) -> Result<()> {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let (key, _) = hkcu
        .create_subkey(RUN_KEY)
        .context("Cannot open the Windows startup registry key")?;

    if enabled {
        let exe = std::env::current_exe().context("Cannot locate the executable")?;
        key.set_value(VALUE_NAME, &format!("\"{}\" --minimized", exe.display()))
            .context("Cannot write the startup entry")?;
    } else {
        match key.delete_value(VALUE_NAME) {
            Ok(()) => {}
            Err(e) if e.kind() == io::ErrorKind::NotFound => {}
            Err(e) => return Err(e).context("Cannot remove the startup entry"),
        }
    }
    Ok(())
}
