use std::path::{Path, PathBuf};
use std::sync::{Condvar, Mutex, Once, OnceLock};
use std::time::{Duration, Instant};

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

/// One long-lived worker serializes lock screen updates. If a newer image is
/// queued before the previous one finishes, only the latest image is applied,
/// which avoids spawning a thread per wallpaper change and prevents stale
/// requests from piling up.
pub fn queue_lock_screen(path: PathBuf) {
    static WORKER: Once = Once::new();
    WORKER.call_once(|| {
        let _ = std::thread::Builder::new()
            .name("wallpaper-lockscreen".to_owned())
            .spawn(worker_loop);
    });

    let (lock, ready) = queue();
    *lock.lock().unwrap_or_else(|e| e.into_inner()) = Some(path);
    ready.notify_one();
}

fn queue() -> &'static (Mutex<Option<PathBuf>>, Condvar) {
    static QUEUE: OnceLock<(Mutex<Option<PathBuf>>, Condvar)> = OnceLock::new();
    QUEUE.get_or_init(|| (Mutex::new(None), Condvar::new()))
}

fn worker_loop() {
    const QUIET_WINDOW: Duration = Duration::from_millis(120);
    let (lock, ready) = queue();
    loop {
        let mut guard = lock.lock().unwrap_or_else(|e| e.into_inner());
        while guard.is_none() {
            guard = ready.wait(guard).unwrap_or_else(|e| e.into_inner());
        }

        // Coalesce rapid wallpaper changes: wait for a short quiet period and
        // apply only the newest image. This avoids heavy WinRT lock screen work
        // competing with fast desktop wallpaper switches.
        let mut deadline = Instant::now() + QUIET_WINDOW;
        loop {
            let now = Instant::now();
            if now >= deadline {
                break;
            }
            let (next_guard, wait_result) = ready
                .wait_timeout(guard, deadline - now)
                .unwrap_or_else(|e| e.into_inner());
            guard = next_guard;
            // Extend the quiet window only when a new path actually arrived;
            // a plain timeout means the queue has settled and can be applied.
            if !wait_result.timed_out() {
                deadline = Instant::now() + QUIET_WINDOW;
            }
        }

        let Some(path) = guard.take() else {
            continue;
        };
        drop(guard);

        if let Err(e) = set_lock_screen(&path) {
            tracing::warn!("Cannot set lock screen {}: {e:#}", path.display());
        }
    }
}
