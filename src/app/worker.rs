use std::sync::mpsc::{self, Receiver, Sender};

use eframe::egui;

use super::{lock, Shared, Status};
use crate::wallpaper::manager::apply_to_desktop;

/// Heavy actions run on one background worker instead of blocking the UI or
/// the hotkey message loop. Repeated queued requests are coalesced to the
/// latest one after the current action finishes, so rapid hotkey taps do not
/// build up a growing delay.
#[derive(Debug, Clone, Copy)]
pub enum Action {
    Random,
    Sync,
}

#[derive(Clone)]
pub struct ActionSender(Sender<Action>);

impl ActionSender {
    pub fn spawn(ctx: egui::Context, shared: Shared) -> Self {
        let (tx, rx) = mpsc::channel();
        let _ = std::thread::Builder::new()
            .name("wallpaper-worker".to_owned())
            .spawn(move || worker_loop(rx, ctx, shared));
        Self(tx)
    }

    pub fn send(&self, action: Action) {
        if let Err(e) = self.0.send(action) {
            tracing::warn!("Cannot queue wallpaper action: {e}");
        }
    }
}

fn worker_loop(rx: Receiver<Action>, ctx: egui::Context, shared: Shared) {
    while let Ok(mut action) = rx.recv() {
        loop {
            match action {
                Action::Random => run_random(&ctx, &shared),
                Action::Sync => run_sync(&ctx, &shared),
            }

            // Keep only the newest request that arrived while the previous
            // action was running.
            match rx.try_recv() {
                Ok(next) => {
                    action = next;
                    while let Ok(newer) = rx.try_recv() {
                        action = newer;
                    }
                }
                Err(_) => break,
            }
        }
    }
}

fn run_sync(ctx: &egui::Context, shared: &Shared) {
    lock(shared).sync_library();
    ctx.request_repaint();
}

fn run_random(ctx: &egui::Context, shared: &Shared) {
    let (len, apply_to_lockscreen) = {
        let mut state = lock(shared);
        if state.manager.count() == 0 {
            state.status = Status::Error("No wallpapers available".to_owned());
            drop(state);
            ctx.request_repaint();
            return;
        }
        state.status = Status::Info("Applying...".to_owned());
        (state.manager.count(), state.manager.apply_to_lockscreen())
    };
    ctx.request_repaint();

    let mut last_error = None;
    for _ in 0..len {
        let Some(path) = lock(shared).manager.next_random_candidate() else {
            break;
        };

        // The actual Windows call happens without holding the state lock, so
        // the UI continues painting and hotkeys remain responsive.
        match apply_to_desktop(&path, apply_to_lockscreen) {
            Ok(()) => {
                tracing::info!("Applied {}", path.display());
                let mut state = lock(shared);
                state.manager.mark_applied(path);
                state.status = Status::None;
                state.persist();
                drop(state);
                ctx.request_repaint();
                return;
            }
            Err(e) => {
                tracing::warn!("Skipping {}: {e:#}", path.display());
                last_error = Some(e);
            }
        }
    }

    let mut state = lock(shared);
    state.status = Status::Error(match last_error {
        Some(e) => format!("{e:#}"),
        None => "No wallpapers could be applied".to_owned(),
    });
    drop(state);
    ctx.request_repaint();
}
