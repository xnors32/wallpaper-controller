use eframe::egui::{self, Color32, RichText};

use crate::app::{AppState, Status};

/// Full-width button of a consistent height.
pub fn wide_button(ui: &mut egui::Ui, text: &str, enabled: bool) -> bool {
    ui.add_enabled(
        enabled,
        egui::Button::new(text).min_size(egui::vec2(ui.available_width(), 32.0)),
    )
    .clicked()
}

/// "Random" + "Next" row used by the tray popup.
pub fn random_and_next(ui: &mut egui::Ui, state: &mut AppState) {
    let enabled = state.manager.count() > 0;
    ui.columns(2, |cols| {
        if wide_button(&mut cols[0], "Random", enabled) {
            state.random_wallpaper();
        }
        if wide_button(&mut cols[1], "Next", enabled) {
            state.next_wallpaper();
        }
    });
}

/// Human readable library summary ("245 wallpapers found").
pub fn library_summary(state: &AppState) -> String {
    match (state.manager.directory(), state.manager.count()) {
        (None, _) => "No directory selected".to_owned(),
        (Some(_), 0) => "No wallpapers found".to_owned(),
        (Some(_), 1) => "1 wallpaper found".to_owned(),
        (Some(_), n) => format!("{n} wallpapers found"),
    }
}

/// File name of the currently applied wallpaper.
pub fn current_name(state: &AppState) -> String {
    state
        .manager
        .current()
        .and_then(|p| p.file_name())
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| "—".to_owned())
}

/// Shows the latest status / error message, if any.
pub fn status_line(ui: &mut egui::Ui, state: &AppState) {
    match &state.status {
        Status::None => {}
        Status::Info(msg) => {
            ui.label(RichText::new(msg).small());
        }
        Status::Error(msg) => {
            ui.label(RichText::new(msg).small().color(Color32::from_rgb(220, 70, 70)));
        }
    }
}
