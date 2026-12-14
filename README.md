# Wallpaper Controller

A lightweight Windows desktop application for managing and switching desktop wallpapers from a local directory.

Built with Rust and egui, Wallpaper Controller provides a simple and practical way to change Windows desktop wallpapers without unnecessary background services, complex interfaces, or wallpaper engines.

## Overview

Wallpaper Controller is designed as a small desktop utility that delegates wallpaper rendering and management to Windows itself.

The application only handles:
- Selecting a wallpaper directory.
- Scanning and updating the wallpaper list.
- Switching to the next wallpaper.
- Applying a random wallpaper.
- Providing quick controls through global Windows hotkeys.

Windows remains responsible for displaying and maintaining the applied wallpaper.

## Core Principles

- **Lightweight:** Minimal dependencies and resource usage.
- **Simple UX:** Focus on frequently used actions.
- **Windows Integration:** Use native Windows APIs wherever possible.
- **No Wallpaper Service:** No custom wallpaper background service.
- **No Animation:** Apply wallpapers directly without custom transitions.
- **No Database:** Store configuration using a simple TOML file.

## Features

### 1. Wallpaper Directory

- Select a local wallpaper directory.
- Display the currently selected directory.
- Scan images from the selected directory.
- Optionally include subdirectories.
- Support common image formats:
  - JPG
  - JPEG
  - PNG
  - BMP
  - GIF (static first frame only)
  - WEBP

### 2. Wallpaper Controls

**Next Wallpaper**
- Apply the next image in the scanned list.
- Continue from the last selected wallpaper.
- Return to the beginning when reaching the end.

**Random Wallpaper**
- Select a random image.
- Avoid selecting the same image consecutively when alternatives exist.

**Update**
- Rescan the selected directory.
- Detect newly added images.
- Detect deleted or moved images.
- Refresh the wallpaper list.

**Lock Screen**
- Optionally apply the same image to the Windows lock screen.
- Enabled by default; toggle it with **Apply to lock screen too**.

### 3. Global Hotkeys

The application runs without a tray icon and exposes its quick actions through global hotkeys registered with Windows:

- `Ctrl+Alt+W` — show or hide the main window.
- `Alt+Shift+Q` — apply the next wallpaper (one-handed).
- `Alt+Shift+W` — apply a random wallpaper (one-handed).
- `Ctrl+Alt+U` — rescan the wallpaper library.

`Alt+Shift+Q` (next) and `Alt+Shift+W` (random) are used so they can be pressed
with one hand. They do not conflict with Windows system shortcuts, but
`Alt+Shift` is also the legacy keyboard-layout switch; change that to
`Win+Space` if the combination feels awkward.

Additional behavior:
- Closing or minimizing the main window keeps the process running in the background when **Keep running in background** is enabled.
- Only one instance runs. Launching the app again reveals the hidden window instead of starting a duplicate.
- The **Exit** button in the main window terminates the process.
- If another application already owns a hotkey, the app reports it on the main window; `Ctrl+Alt+W` is required for background mode.

### 4. Windows Startup

Startup integration is enabled automatically on first launch so the global
hotkeys keep working after a restart without opening the app.

- Enable or disable Start with Windows (background) in the main window.
- Launch hidden in the background at sign-in.
- Restore the previous configuration.

### 5. Configuration Persistence

Automatically save:
- Wallpaper directory.
- Subdirectory scanning preference.
- Last applied wallpaper.
- Wallpaper selection position.
- Lock screen preference.
- Startup preference.
- Keep-running-in-background preference.

## User Interface

The interface prioritizes usability over visual complexity.

### Main Window

```text
┌──────────────────────────────────────────┐
│ Wallpaper Controller                  ×  │
├──────────────────────────────────────────┤
│                                          │
│ Wallpaper Directory                      │
│ ┌──────────────────────────────┐ ┌─────┐  │
│ │ D:\Pictures\Wallpapers       │ │ ... │  │
│ └──────────────────────────────┘ └─────┘  │
│                                          │
│ 245 wallpapers found                     │
│                                          │
│ ┌────────────────┐  ┌────────────────┐   │
│ │     Update     │  │      Next      │   │
│ └────────────────┘  └────────────────┘   │
│                                          │
│           ┌────────────────┐             │
│           │     Random     │             │
│           └────────────────┘             │
│                                          │
│ Current Wallpaper                        │
│ wallpaper-023.jpg                        │
│                                          │
│ Preferences                              │
│ [ ] Include subdirectories               │
│ [x] Apply to lock screen too             │
│ [x] Start with Windows (background)      │
│ [x] Keep running in background           │
│                                          │
│ Global Hotkeys                           │
│ Ctrl+Alt+W    Show / hide window         │
│ Alt+Shift+Q   Next wallpaper             │
│ Alt+Shift+W   Random wallpaper           │
│ Ctrl+Alt+U    Update library             │
│                                          │
│                [ Exit ]                  │
│                                          │
└──────────────────────────────────────────┘
```

## Technology Stack

| Component | Technology |
|---|---|
| Programming Language | Rust |
| GUI Framework | egui |
| Application Framework | eframe |
| Windows Integration | windows-rs |
| Global Hotkeys | windows-rs (`RegisterHotKey`) |
| Folder Picker | rfd |
| Directory Scanning | walkdir |
| Configuration | serde + toml |
| Random Selection | rand |
| Error Handling | anyhow / thiserror |
| Logging | tracing |

## Architecture

The application uses a simple modular architecture.

```text
wallpaper-controller/
│
├── Cargo.toml
├── README.md
│
├── assets/
│   └── icons/
│
├── config/
│
└── src/
    │
    ├── main.rs
    │
    ├── icon.rs
    │
    ├── app/
    │   ├── mod.rs
    │   ├── state.rs
    │   └── actions.rs
    │
    ├── ui/
    │   ├── mod.rs
    │   ├── main_window.rs
    │   └── controls.rs
    │
    ├── wallpaper/
    │   ├── mod.rs
    │   ├── scanner.rs
    │   ├── selector.rs
    │   └── manager.rs
    │
    ├── platform/
    │   └── windows/
    │       ├── mod.rs
    │       ├── wallpaper.rs
    │       ├── lockscreen.rs
    │       ├── hotkeys.rs
    │       ├── instance.rs
    │       └── startup.rs
    │
    ├── config/
    │   ├── mod.rs
    │   └── settings.rs
    │
    └── utils/
        ├── mod.rs
        └── paths.rs
```

## Application Workflow

### Initialization

1. Acquire the single-instance mutex, or reveal the existing background window and exit.
2. Load application configuration.
3. Restore the last selected wallpaper directory.
4. Scan the wallpaper directory.
5. Restore the last applied wallpaper position when possible.
6. Initialize the GUI and global hotkeys (hidden when started with `--background`).

### Next Wallpaper

1. Get the next image from the wallpaper list.
2. Validate that the image still exists.
3. Call the Windows wallpaper API.
4. Update the current wallpaper state.
5. Save the latest selection.

### Random Wallpaper

1. Get the available wallpaper list.
2. Exclude the current wallpaper if alternatives exist.
3. Select a random image.
4. Apply it through Windows API.
5. Save the latest selection.

### Update Library

1. Scan the selected directory again.
2. Filter supported image extensions.
3. Remove missing files from the current list.
4. Add newly discovered images.
5. Refresh the wallpaper count.

## Windows Integration

Use Windows System Parameters API through the Rust `windows` crate.

Primary API:

`SystemParametersInfoW`

Relevant action:

`SPI_SETDESKWALLPAPER`

The application should use the appropriate Windows flags to apply the wallpaper and persist the setting.

Windows handles wallpaper rendering and desktop display.

### Wallpaper Position

Windows wallpaper positioning is controlled separately through its desktop configuration.

Supported modes to consider:

- Fill
- Fit
- Stretch
- Tile
- Center
- Span

This is an optional extension and should not complicate the initial release.

## Configuration

Example `config.toml`:

```toml
[general]
wallpaper_directory = "D:\\Pictures\\Wallpapers"
include_subdirectories = false
apply_to_lockscreen = true
start_with_windows = true
run_in_background = true

[wallpaper]
last_applied = "D:\\Pictures\\Wallpapers\\wallpaper-023.jpg"
last_index = 22
```

Configuration location should follow Windows application data conventions, preferably under `%APPDATA%` or `%LOCALAPPDATA%`.

## UX Requirements

- No onboarding wizard.
- No unnecessary dialogs.
- No mandatory account or internet connection.
- No unnecessary confirmation when applying wallpapers.
- Clear feedback when a directory is empty or unavailable.
- Disable Next and Random when no wallpapers are available.
- Update should not reset the current wallpaper unnecessarily.
- Hotkey actions must work without opening the main window.
- The application should remember its previous settings.
- Avoid unnecessary animations and visual effects.

## Non-Goals

The following features are intentionally excluded:

- Custom wallpaper rendering engine.
- Windows background service.
- Animated wallpaper.
- Video wallpaper.
- Slideshow scheduler.
- Wallpaper download integrations.
- Online wallpaper search.
- Wallpaper editing.
- Cloud synchronization.
- SQLite database.
- Complex dashboard or navigation system.

## Roadmap

### v0.1 — Core Application
- [x] Initialize Rust project.
- [x] Implement egui main window.
- [x] Select wallpaper directory.
- [x] Scan supported image formats.
- [x] Implement Next wallpaper.
- [x] Implement Random wallpaper.
- [x] Apply wallpaper using Windows API.

### v0.2 — Global Hotkeys
- [x] Register `Ctrl+Alt+W` to show/hide the window.
- [x] Add `Alt+Shift+Q` for Next Wallpaper.
- [x] Add `Alt+Shift+W` for Random Wallpaper.
- [x] Add `Ctrl+Alt+U` for Update Library.
- [x] Add an Exit action in the main window.
- [x] Implement keep-running-in-background behavior.

### v0.3 — Configuration
- [x] Save configuration using TOML.
- [x] Restore previous directory.
- [x] Restore last wallpaper selection.
- [x] Implement automatic settings persistence.
- [x] Handle unavailable directories.

### v0.4 — Windows Integration
- [x] Start with Windows option (enabled on first launch).
- [x] Launch minimized to the background.
- [x] Enforce a single background instance.
- [x] Improve window and hotkey lifecycle.
- [x] Apply the current wallpaper to the Windows lock screen.
- [x] Add an opt-out preference for lock screen changes.
- [x] Test wallpaper persistence after application exit.

### v1.0 — Stable Release
- [ ] Improve error handling.
- [ ] Optimize directory scanning.
- [ ] Test on Windows 10 and Windows 11.
- [ ] Build release executable.
- [ ] Prepare application icon and release documentation.

## Platform Support

Initial target:

- Windows 10
- Windows 11

The application is designed specifically for Windows desktop environments.

## Development

Requirements:

- Rust toolchain
- Cargo
- Windows 10/11 development environment

Run:

```bash
cargo run
```

Start hidden in the background (same mode used by the Windows startup entry):

```bash
cargo run -- --background
```

`--minimized` is accepted as an alias. A second launch reveals the existing
background window and then exits.

Build release:

```bash
cargo build --release
```

The executable will be generated in:

```text
target/release/wallpaper-controller.exe
```

### Installer

Installers are built with [cargo-packager](https://crates.io/crates/cargo-packager), which produces both a standalone `.exe` and an `.msi` from one command.

Install the packager once:

```powershell
cargo install cargo-packager --locked
```

Build the release binary and both installers:

```powershell
cargo packager --release
```

Output in `dist/`:

```text
dist/wallpaper-controller_<version>_x64-setup.exe       (NSIS installer)
dist/wallpaper-controller_<version>_x64_en-US.msi       (WiX/MSI installer)
```

Notes:

- The packager downloads its NSIS and WiX toolchains automatically on first run.
- The NSIS `.exe` installs per user (`%LOCALAPPDATA%\Programs\Wallpaper Controller`) and does not require an administrator prompt.
- The MSI installs per machine (`Program Files`) and therefore requires administrator rights.
- Both create Start Menu/desktop shortcuts and use `assets/icons/app.ico`.
- The NSIS uninstaller offers to remove `%APPDATA%\WallpaperController` and `%LOCALAPPDATA%\WallpaperController`; keeping them preserves your settings.
- Installers are unsigned; Windows SmartScreen may warn until you add a code-signing certificate.
- Packaging configuration lives in `[package.metadata.packager]` in `Cargo.toml`. A standalone `packager.toml` is not used because cargo-packager 0.11.8 fails to auto-detect it on Windows.

## License

MIT License
