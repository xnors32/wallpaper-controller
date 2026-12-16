use std::sync::mpsc;

use anyhow::{anyhow, Context as _, Result};
use eframe::egui;
use windows::Win32::{
    Foundation::HWND,
    UI::{
        Input::KeyboardAndMouse::{
            RegisterHotKey, HOT_KEY_MODIFIERS, MOD_ALT, MOD_CONTROL, MOD_NOREPEAT, MOD_SHIFT,
            VIRTUAL_KEY, VK_Q, VK_U, VK_W,
        },
        WindowsAndMessaging::{GetMessageW, MSG, WM_HOTKEY},
    },
};

use crate::app::{lock, window, AppState, Shared};

/// Ctrl + Alt, without auto-repeat.
const CTRL_ALT: HOT_KEY_MODIFIERS = HOT_KEY_MODIFIERS(MOD_CONTROL.0 | MOD_ALT.0 | MOD_NOREPEAT.0);
/// Alt + Shift, ergonomic for one-handed use with the left hand.
const ALT_SHIFT: HOT_KEY_MODIFIERS = HOT_KEY_MODIFIERS(MOD_ALT.0 | MOD_SHIFT.0 | MOD_NOREPEAT.0);

const ID_TOGGLE: i32 = 1;
const ID_NEXT: i32 = 2;
const ID_RANDOM: i32 = 3;
const ID_UPDATE: i32 = 4;

struct Binding {
    id: i32,
    modifiers: HOT_KEY_MODIFIERS,
    key: VIRTUAL_KEY,
    label: &'static str,
}

const BINDINGS: [Binding; 4] = [
    Binding {
        id: ID_TOGGLE,
        modifiers: CTRL_ALT,
        key: VK_W,
        label: "Ctrl+Alt+W",
    },
    Binding {
        id: ID_NEXT,
        modifiers: ALT_SHIFT,
        key: VK_Q,
        label: "Alt+Shift+Q",
    },
    Binding {
        id: ID_RANDOM,
        modifiers: ALT_SHIFT,
        key: VK_W,
        label: "Alt+Shift+W",
    },
    Binding {
        id: ID_UPDATE,
        modifiers: CTRL_ALT,
        key: VK_U,
        label: "Ctrl+Alt+U",
    },
];

/// Registers the global hotkeys and starts their message loop.
///
/// Returns the bindings Windows refused to register (for example because
/// another application already owns them). An error means even the window
/// toggle is unavailable, so the caller must not hide the main window.
pub fn install(ctx: egui::Context, shared: Shared) -> Result<Vec<&'static str>> {
    let (ready_tx, ready_rx) = mpsc::channel();

    std::thread::Builder::new()
        .name("wallpaper-hotkeys".to_owned())
        .spawn(move || run(ctx, shared, ready_tx))
        .context("Cannot start the global hotkey thread")?;

    ready_rx
        .recv_timeout(std::time::Duration::from_secs(2))
        .context("Timed out while registering global hotkeys")?
}

fn run(ctx: egui::Context, shared: Shared, ready: mpsc::Sender<Result<Vec<&'static str>>>) {
    let mut failed = Vec::new();

    for binding in &BINDINGS {
        let result = unsafe {
            RegisterHotKey(
                HWND::default(),
                binding.id,
                binding.modifiers,
                binding.key.0 as u32,
            )
        };
        if let Err(e) = result {
            tracing::warn!("Cannot register {}: {e}", binding.label);
            failed.push(binding.label);
        }
    }

    if failed.contains(&"Ctrl+Alt+W") {
        let _ = ready.send(Err(anyhow!(
            "Ctrl+Alt+W is already used by another application"
        )));
        return;
    }

    if ready.send(Ok(failed)).is_err() {
        return;
    }

    // WM_HOTKEY is posted to the thread that called RegisterHotKey, so this
    // thread owns a small Win32 message loop for the lifetime of the process.
    let mut msg = MSG::default();
    loop {
        let result = unsafe { GetMessageW(&mut msg, HWND::default(), 0, 0) };
        if result.0 <= 0 {
            break;
        }
        if msg.message == WM_HOTKEY {
            match msg.wParam.0 as i32 {
                ID_TOGGLE => toggle_window(&ctx, &shared),
                ID_NEXT => spawn_wallpaper_action(&shared, &ctx, AppState::next_wallpaper),
                ID_RANDOM => spawn_wallpaper_action(&shared, &ctx, AppState::random_wallpaper),
                ID_UPDATE => spawn_simple_action(&shared, &ctx, AppState::update_library),
                _ => {}
            }
        }
    }
}

fn toggle_window(ctx: &egui::Context, shared: &Shared) {
    let visible = lock(shared).window_visible;
    if visible {
        window::hide(ctx, shared);
    } else {
        window::show_main(ctx, shared);
    }
}

fn spawn_wallpaper_action(shared: &Shared, ctx: &egui::Context, action: fn(&mut AppState) -> bool) {
    let (shared, ctx) = (shared.clone(), ctx.clone());
    std::thread::spawn(move || {
        // Release the mutex before persisting so the UI thread is never blocked
        // by the disk write.
        let should_persist = action(&mut lock(&shared));
        ctx.request_repaint();
        if should_persist {
            lock(&shared).persist();
        }
    });
}

fn spawn_simple_action(shared: &Shared, ctx: &egui::Context, action: fn(&mut AppState)) {
    let (shared, ctx) = (shared.clone(), ctx.clone());
    std::thread::spawn(move || {
        action(&mut lock(&shared));
        ctx.request_repaint();
    });
}
