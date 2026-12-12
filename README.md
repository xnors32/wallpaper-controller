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
- Providing quick controls through the Windows System Tray.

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

### 3. System Tray

The application supports Windows System Tray integration.

Tray quick controls:

- Next Wallpaper
- Random Wallpaper
- Update Library
- Open Window
- Exit

Additional behavior:
- Left-click tray icon opens a compact control popup.
- Right-click tray icon opens the context menu.
- Closing or minimizing the main window can optionally minimize to tray.
- Exiting the application terminates its process.

### 4. Windows Startup

Optional startup integration.

- Enable or disable Start with Windows.
- Launch minimized to tray.
- Restore the previous configuration.

### 5. Configuration Persistence

Automatically save:
- Wallpaper directory.
- Subdirectory scanning preference.
- Last applied wallpaper.
- Wallpaper selection position.
- Startup preference.
- Minimize-to-tray preference.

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
│ [ ] Start with Windows                   │
│ [x] Minimize to System Tray              │
│                                          │
└──────────────────────────────────────────┘
```

### System Tray Popup

```text
┌──────────────────────────┐
│   Wallpaper Controller   │
├──────────────────────────┤
│                          │
│  [ Random ]  [ Next ]     │
│                          │
├──────────────────────────┤
│  Open Main Window        │
│  Update Library          │
│  Exit                    │
└──────────────────────────┘
```

The tray popup should be compact and provide immediate access to frequently used actions.

## Technology Stack

| Component | Technology |
|---|---|
| Programming Language | Rust |
| GUI Framework | egui |
| Application Framework | eframe |
| Windows Integration | windows-rs |
| System Tray | tray-icon |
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
    ├── app/
    │   ├── mod.rs
    │   ├── state.rs
    │   └── actions.rs
    │
    ├── ui/
    │   ├── mod.rs
    │   ├── main_window.rs
    │   ├── controls.rs
    │   └── tray_popup.rs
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
    │       ├── tray.rs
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

1. Load application configuration.
2. Restore the last selected wallpaper directory.
3. Scan the wallpaper directory.
4. Restore the last applied wallpaper position when possible.
5. Initialize the GUI and System Tray.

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
start_with_windows = false
minimize_to_tray = true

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
- Tray actions must work without opening the main window.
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
- [ ] Initialize Rust project.
- [ ] Implement egui main window.
- [ ] Select wallpaper directory.
- [ ] Scan supported image formats.
- [ ] Implement Next wallpaper.
- [ ] Implement Random wallpaper.
- [ ] Apply wallpaper using Windows API.

### v0.2 — System Tray
- [ ] Implement System Tray icon.
- [ ] Add Next Wallpaper tray action.
- [ ] Add Random Wallpaper tray action.
- [ ] Add Update Library tray action.
- [ ] Add Open Window and Exit actions.
- [ ] Implement minimize-to-tray behavior.

### v0.3 — Configuration
- [ ] Save configuration using TOML.
- [ ] Restore previous directory.
- [ ] Restore last wallpaper selection.
- [ ] Implement automatic settings persistence.
- [ ] Handle unavailable directories.

### v0.4 — Windows Integration
- [ ] Start with Windows option.
- [ ] Launch minimized to tray.
- [ ] Improve window and tray lifecycle.
- [ ] Test wallpaper persistence after application exit.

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
