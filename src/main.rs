#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[cfg(not(windows))]
compile_error!("Wallpaper Controller targets Windows 10/11 only.");

mod app;
mod config;
mod platform;
mod ui;
mod utils;
mod wallpaper;

fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_max_level(tracing::Level::INFO)
        .init();

    // The Windows startup entry launches the app with `--minimized`.
    let start_minimized = std::env::args().any(|a| a == "--minimized");
    app::run(start_minimized)
}
