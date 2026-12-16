use eframe::egui::{self, RichText};

use super::controls;
use crate::app::{AppState, UiCommand};

pub fn show(ui: &mut egui::Ui, state: &mut AppState) -> Option<UiCommand> {
    let mut command = None;

    ui.add_space(4.0);
    ui.heading("Wallpaper Controller");
    ui.add_space(10.0);

    // Wallpaper directory.
    ui.label(RichText::new("Wallpaper Directory").strong());
    ui.horizontal(|ui| {
        let mut shown = state
            .manager
            .directory()
            .map(|p| p.display().to_string())
            .unwrap_or_default();
        ui.add(
            egui::TextEdit::singleline(&mut shown)
                .desired_width((ui.available_width() - 48.0).max(80.0))
                .hint_text("Select a folder…")
                .interactive(false),
        );
        if ui.button("...").clicked() {
            let mut dialog = rfd::FileDialog::new();
            if let Some(dir) = state.manager.directory() {
                dialog = dialog.set_directory(dir);
            }
            if let Some(dir) = dialog.pick_folder() {
                state.choose_directory(dir);
            }
        }
    });

    ui.add_space(8.0);
    ui.label(controls::library_summary(state));
    controls::status_line(ui, state);
    ui.add_space(8.0);

    // Controls.
    let has_wallpapers = state.manager.count() > 0;
    let has_directory = state.manager.directory().is_some();
    ui.columns(2, |cols| {
        if controls::wide_button(&mut cols[0], "Update", has_directory) {
            state.update_library();
        }
        if controls::wide_button(&mut cols[1], "Next", has_wallpapers) {
            if state.next_wallpaper() {
                state.persist();
            }
        }
    });
    ui.add_space(6.0);
    ui.vertical_centered(|ui| {
        let button = egui::Button::new("Random").min_size(egui::vec2(200.0, 32.0));
        if ui.add_enabled(has_wallpapers, button).clicked() {
            if state.random_wallpaper() {
                state.persist();
            }
        }
    });

    ui.add_space(12.0);
    ui.label(RichText::new("Current Wallpaper").strong());
    ui.label(controls::current_name(state));

    ui.add_space(12.0);
    ui.label(RichText::new("Preferences").strong());

    let mut include_sub = state.settings.general.include_subdirectories;
    if ui
        .checkbox(&mut include_sub, "Include subdirectories")
        .changed()
    {
        state.set_include_subdirectories(include_sub);
    }

    let mut lockscreen = state.settings.general.apply_to_lockscreen;
    if ui
        .checkbox(&mut lockscreen, "Apply to lock screen too")
        .on_hover_text("Changes the Windows lock screen whenever the wallpaper changes.")
        .changed()
    {
        state.set_apply_to_lockscreen(lockscreen);
    }

    let mut startup = state.settings.general.start_with_windows;
    if ui
        .checkbox(&mut startup, "Start with Windows (background)")
        .on_hover_text(
            "Starts hidden at sign-in so the global hotkeys work without opening the app.",
        )
        .changed()
    {
        state.set_start_with_windows(startup);
    }

    let mut background = state.settings.general.run_in_background;
    if ui
        .checkbox(&mut background, "Keep running in background")
        .on_hover_text("Closing the window hides it; Ctrl+Alt+W opens it again.")
        .changed()
    {
        state.set_run_in_background(background);
    }

    ui.add_space(10.0);
    ui.label(RichText::new("Global Hotkeys").strong());
    ui.label(
        RichText::new(
            "Ctrl+Alt+W    Show / hide window\n\
             Alt+Shift+Q    Next wallpaper\n\
             Alt+Shift+W    Random wallpaper\n\
             Ctrl+Alt+U    Update library",
        )
        .small(),
    );

    ui.add_space(12.0);
    ui.vertical_centered(|ui| {
        let exit = egui::Button::new("Exit").min_size(egui::vec2(120.0, 28.0));
        if ui.add(exit).clicked() {
            command = Some(UiCommand::Exit);
        }
    });

    command
}
