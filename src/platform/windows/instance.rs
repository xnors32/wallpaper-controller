use std::{ffi::c_void, thread};

use anyhow::{Context, Result};
use windows::{
    core::PCWSTR,
    Win32::{
        Foundation::{CloseHandle, GetLastError, ERROR_ALREADY_EXISTS, HANDLE, WAIT_OBJECT_0},
        System::Threading::{
            CreateEventW, CreateMutexW, OpenEventW, SetEvent, WaitForSingleObject,
            EVENT_MODIFY_STATE, INFINITE,
        },
        UI::WindowsAndMessaging::{FindWindowW, SetForegroundWindow, ShowWindow, SW_RESTORE},
    },
};

/// Per-user/session names. The `Local\` namespace keeps separate Windows
/// sessions (for example RDP) independent of each other.
const MUTEX_NAME: &str = r"Local\WallpaperController.SingleInstance";
const SHOW_EVENT_NAME: &str = r"Local\WallpaperController.ShowWindow";
const WINDOW_TITLE: &str = "Wallpaper Controller";

/// Keeps the single-instance mutex and the "show window" event alive for the
/// lifetime of the process.
pub struct PrimaryInstance {
    mutex: HANDLE,
    show_event: HANDLE,
}

impl PrimaryInstance {
    /// Acquires the single-instance mutex.
    ///
    /// Returns `None` when another instance is already running; in that case
    /// the existing instance is asked to show its window and this process
    /// should exit.
    pub fn acquire() -> Result<Option<Self>> {
        let name = wide(MUTEX_NAME);
        let mutex = unsafe { CreateMutexW(None, false, PCWSTR(name.as_ptr())) }
            .context("Cannot create the single-instance mutex")?;

        // GetLastError must be read immediately after CreateMutexW.
        if unsafe { GetLastError() } == ERROR_ALREADY_EXISTS {
            signal_existing_instance();
            unsafe {
                let _ = CloseHandle(mutex);
            }
            return Ok(None);
        }

        let event_name = wide(SHOW_EVENT_NAME);
        let show_event = unsafe { CreateEventW(None, false, false, PCWSTR(event_name.as_ptr())) }
            .context("Cannot create the show-window event")?;

        Ok(Some(Self { mutex, show_event }))
    }

    /// Calls `callback` whenever another launch asks this instance to show its
    /// window. Useful because the main window may be hidden in the background.
    pub fn on_show_request<F>(&self, mut callback: F) -> std::io::Result<()>
    where
        F: FnMut() + Send + 'static,
    {
        // HANDLE is not Send; pass the raw value to the listener thread instead.
        let show_event = self.show_event.0 as isize;

        thread::Builder::new()
            .name("wallpaper-show-listener".to_owned())
            .spawn(move || loop {
                let event = HANDLE(show_event as *mut c_void);
                if unsafe { WaitForSingleObject(event, INFINITE) } != WAIT_OBJECT_0 {
                    break;
                }
                callback();
            })
            .map(|_| ())
    }
}

impl Drop for PrimaryInstance {
    fn drop(&mut self) {
        unsafe {
            let _ = CloseHandle(self.mutex);
            let _ = CloseHandle(self.show_event);
        }
    }
}

/// Tells the already running instance to reveal its main window.
fn signal_existing_instance() {
    let event_name = wide(SHOW_EVENT_NAME);
    let title = wide(WINDOW_TITLE);

    // Retry briefly so a double-click during the first instance's startup still
    // ends up revealing its window once the event or window exists.
    for _ in 0..20 {
        if let Ok(event) =
            unsafe { OpenEventW(EVENT_MODIFY_STATE, false, PCWSTR(event_name.as_ptr())) }
        {
            unsafe {
                let _ = SetEvent(event);
                let _ = CloseHandle(event);
            }
            return;
        }

        if let Ok(hwnd) = unsafe { FindWindowW(PCWSTR::null(), PCWSTR(title.as_ptr())) } {
            unsafe {
                let _ = ShowWindow(hwnd, SW_RESTORE);
                let _ = SetForegroundWindow(hwnd);
            }
            return;
        }

        thread::sleep(std::time::Duration::from_millis(50));
    }
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(Some(0)).collect()
}
