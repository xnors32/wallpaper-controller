use eframe::egui::{self, RichText};

use super::controls;
use crate::app::{AppState, UiCommand};

/// Compact popup shown on tray left-click.
pub fn show(ui: &mut egui::Ui, state: &mut AppState) -> Option<UiCommand> {
    let mut command = None;

    ui.vertical_centered(|ui| {
        ui.label(RichText::new("Wallpaper Controller").strong());
    });
    ui.separator();

    controls::random_and_next(ui, state);
    controls::status_line(ui, state);
    ui.separator();

    let has_directory = state.manager.directory().is_some();
    if controls::wide_button(ui, "Open Main Window", true) {
        command = Some(UiCommand::OpenMainWindow);
    }
    if controls::wide_button(ui, "Update Library", has_directory) {
        state.update_library();
    }
    if controls::wide_button(ui, "Exit", true) {
        command = Some(UiCommand::Exit);
    }

    command
}
