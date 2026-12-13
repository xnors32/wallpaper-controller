#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[cfg(not(windows))]
compile_error!("Wallpaper Controller targets Windows 10/11 only.");

mod app;
mod config;
mod icon;
mod platform;
mod ui;
mod utils;
mod wallpaper;

fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_max_level(tracing::Level::INFO)
        .init();

    // The Windows startup entry launches the app with `--background`.
    let start_minimized = std::env::args().any(|a| a == "--minimized" || a == "--background");

    // A second launch only reveals the window of the instance already running
    // in the background instead of starting a duplicate process.
    let Some(instance) = platform::windows::instance::PrimaryInstance::acquire()? else {
        return Ok(());
    };

    app::run(start_minimized, instance)
}
