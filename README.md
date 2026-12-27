# Wallpaper Controller

<p align="center">
  <img src="assets/icons/logo.png" width="128" alt="Wallpaper Controller logo" />
</p>

A lightweight Windows desktop utility for managing and switching desktop wallpapers from a local folder. Built with Rust and egui, it delegates wallpaper rendering to Windows and focuses on a few fast, practical actions: **pick a folder, sync it, and apply a smart random wallpaper**.

No wallpaper service, no animation engine, no database, and no tray icon.

## Quick Start

1. Run `wallpaper-controller.exe` (or build it from source with `cargo run`).
2. Click **`...`** and choose a folder containing wallpapers.
3. Press **Random** (or global hotkey **`Alt+Shift+A`**) to apply a smart random wallpaper.
4. Add or remove files in the folder, then press **Sync** (or **`Ctrl+Alt+S`**) to refresh the library.

Press **Exit** to quit. Enable **Keep running in background** if you want closing/minimizing the window to keep global hotkeys active.

## Features

### Smart Random Wallpaper

- **Shuffle bag:** every wallpaper is applied once per cycle before any image can repeat.
- **Recent history:** recently applied wallpapers are avoided across cycle boundaries and app restarts. The history is saved in `config.toml`.
- **Folder diversity:** consecutive picks avoid coming from the same folder whenever an alternative exists, which helps with libraries organized into subfolders.
- **Automatic skipping:** missing, unreadable, or unsupported files are skipped without interrupting the cycle.
- **Deterministic state recovery:** pending cycle and history are restored after restarting the app.

### Sync Library

- Rescans the selected directory (optionally including subdirectories).
- Detects newly added, deleted, or moved images.
- Keeps the current wallpaper untouched.
- Removes missing files from the random cycle and history.
- Shows a concise report: total wallpapers found, added, and removed.

### Supported Image Formats

| Format | Handling |
|---|---|
| JPG / JPEG / PNG / BMP | Applied directly through Windows |
| GIF | Static first frame converted to PNG in the local cache |
| WEBP | Converted to PNG in the local cache |

Converted cache files are stored under `%LOCALAPPDATA%\WallpaperController\cache`.

### Lock Screen

- Optionally applies the same image to the Windows lock screen.
- **Enabled by default**; toggle with **Apply to lock screen too**.
- Turning the option on applies the current wallpaper to the lock screen immediately.
- Lock screen updates run on one background worker; rapid changes only apply the latest queued image.

### Global Hotkeys

All shortcuts are one-handed-friendly for the left hand:

| Hotkey | Action |
|---|---|
| `Ctrl+Alt+W` | Show or hide the main window |
| `Alt+Shift+A` | Apply a random wallpaper |
| `Ctrl+Alt+S` | Sync the wallpaper library |

> `Alt+Shift` is also Windows' legacy keyboard-layout switch on some systems. If it interferes, change the layout shortcut to `Win+Space` in Windows settings.

Hotkey behavior:

- Hotkeys are registered globally with Windows and work while the window is hidden.
- Only one instance runs; launching the app again reveals the existing window instead of starting a duplicate.
- If another application owns a hotkey, the main window shows which binding failed.
- `Ctrl+Alt+W` must be available for background/hide mode. Without it the window stays visible.

### Startup and Background Behavior

- **Start with Windows (background)** registers the app under `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` and launches it with `--background` so hotkeys are ready after sign-in.
- Enabled automatically on first launch; can be disabled from the main window.
- **Keep running in background** makes closing or minimizing hide the window while the process (and hotkeys) stay alive.
- **Exit** terminates the process completely.
- No system tray icon is created.

### Interface

The UI is intentionally compact: directory picker, library summary, status message, **Sync** and **Random** buttons, current wallpaper name, preferences, hotkey reference, and **Exit**.

## Resource Usage

Wallpaper Controller is designed to stay light:

- **Asynchronous wallpaper worker:** Random/Sync run on one background worker. The blocking Windows wallpaper call happens outside the shared state lock, so the UI keeps painting and hotkeys stay responsive.
- **Coalesced rapid requests:** repeated actions queued while one is running are drained to the latest request, preventing a growing delay after several fast wallpaper changes.
- **Lock screen coalescing:** lock screen updates share one long-lived worker with a 120 ms quiet window and latest-wins queue, so rapid switches do not pile up heavy WinRT work.
- **Conversion cache reuse:** converted GIF/WEBP PNGs are reused when the source file has not changed, avoiding repeated decode/encode on every switch.
- **No broadcast stall:** wallpaper switching skips the synchronous `SPIF_SENDCHANGE` broadcast to all top-level windows.
- **Non-blocking folder picker:** the modal folder dialog does not hold the shared state lock, so hotkeys stay responsive.
- **Lightweight scanning:** directory scans stream with `walkdir` without sorting, using `HashSet` lookups for diffs and random history filtering.
- **Single instance:** a named Windows mutex prevents duplicate background processes.
- **No custom rendering service:** Windows renders and persists the wallpaper itself.
- **Small release binary:** release profile uses size optimization, LTO, stripped symbols, and abort-on-panic.
- **Event-driven GUI:** eframe/egui repaints only when there is input or state change.

## Technology Stack

| Component | Technology |
|---|---|
| Language | Rust 2021 |
| GUI | egui 0.29 / eframe (glow backend) |
| Windows APIs | `windows` crate |
| Global hotkeys | `RegisterHotKey` message loop |
| Folder picker | `rfd` |
| Directory scanning | `walkdir` |
| Configuration | `serde` + `toml` |
| Image conversion | `image` (GIF, WEBP, PNG) |
| Random selection | `rand` |
| Error handling | `anyhow` / `thiserror` |
| Logging | `tracing` |
| Startup entry | `winreg` |
| Single instance | `CreateMutexW` + named show event |

## Configuration

Configuration is stored at:

```text
%APPDATA%\WallpaperController\config.toml
```

Example:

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
# Managed automatically by the smart random picker:
# random_pending = []
# random_history = []
```

Settings are saved atomically (write temp file, then rename) whenever you change preferences or apply a wallpaper. Missing or invalid config files fall back to safe defaults.

## Build from Source

Requirements:

- Rust toolchain (stable)
- Cargo
- Windows 10/11

Development build:

```bash
cargo run
```

Run tests:

```bash
cargo test
```

Build optimized release:

```bash
cargo build --release
```

Output:

```text
target/release/wallpaper-controller.exe
```

Run hidden in the background (same mode used by the Windows startup entry):

```bash
cargo run -- --background
```

`--minimized` is accepted as an alias. A second launch signals the running instance to reveal its window and exits.

### Installer

Installers are built with [cargo-packager](https://crates.io/crates/cargo-packager), producing a standalone `.exe` (NSIS) and an `.msi` (WiX) from one command.

```powershell
cargo install cargo-packager --locked
cargo packager --release
```

Output in `dist/`:

```text
dist/wallpaper-controller_<version>_x64-setup.exe       (NSIS installer)
dist/wallpaper-controller_<version>_x64_en-US.msi       (WiX/MSI installer)
```

Packaging notes:

- NSIS installs per user (`%LOCALAPPDATA%\Programs\Wallpaper Controller`) without an administrator prompt.
- MSI installs per machine (`Program Files`) and requires administrator rights.
- Both create Start Menu/desktop shortcuts using `assets/icons/app.ico`.
- The NSIS uninstaller can optionally remove `%APPDATA%\WallpaperController` and `%LOCALAPPDATA%\WallpaperController`.
- Installers are unsigned, so Windows SmartScreen may warn until a code-signing certificate is added.
- Packaging config lives in `[package.metadata.packager]` in `Cargo.toml` because cargo-packager 0.11.8 fails to auto-detect a standalone `packager.toml` on Windows.

For a convenient development command, run `cargo build --release` first if you only want the executable without installers.

## Project Structure

```text
wallpaper-controller/
├── Cargo.toml
├── README.md
├── assets/
│   └── icons/
│       ├── app.ico          # Multi-resolution Windows icon (installer/exe)
│       ├── logo.svg         # Vector logo source
│       ├── logo.png         # 512px logo
│       └── logo-64.png      # Embedded runtime window icon
├── config/
│   └── config.example.toml
└── src/
    ├── main.rs              # Entry point, single instance, background flag
    ├── icon.rs              # Decodes embedded PNG logo for the window icon
    ├── app/
    │   ├── mod.rs           # eframe app, window lifecycle, UI commands
    │   ├── state.rs         # Shared state, config loading, status
    │   ├── actions.rs       # Sync, preferences, persistence
    │   └── worker.rs        # Background wallpaper/sync worker with coalescing
    ├── ui/
    │   ├── mod.rs
    │   ├── main_window.rs   # Main window layout
    │   └── controls.rs      # Reusable labels/buttons/status line
    ├── wallpaper/
    │   ├── mod.rs           # Errors and module exports
    │   ├── scanner.rs       # Supported extension filtering and scanning
    │   ├── selector.rs      # Smart shuffle bag, history, folder diversity
    │   └── manager.rs       # Library state, apply pipeline, conversion cache
    ├── platform/
    │   └── windows/
    │       ├── mod.rs
    │       ├── wallpaper.rs # SystemParametersInfoW(SPI_SETDESKWALLPAPER)
    │       ├── lockscreen.rs# WinRT lock screen + single worker queue
    │       ├── hotkeys.rs   # RegisterHotKey + WM_HOTKEY loop
    │       ├── instance.rs  # Single instance mutex and show event
    │       └── startup.rs   # HKCU Run registry entry
    ├── config/
    │   ├── mod.rs
    │   └── settings.rs      # TOML schema, defaults, atomic save
    └── utils/
        ├── mod.rs
        └── paths.rs         # %APPDATA% / %LOCALAPPDATA% paths
```

## Application Workflow

### Initialization

1. Acquire the single-instance mutex; if another instance exists, signal it to show its window and exit.
2. Load configuration (first launch enables Start with Windows).
3. Restore the wallpaper directory, last applied wallpaper, and smart-random state.
4. Scan the directory if configured.
5. Refresh the startup registry entry if enabled.
6. Start the GUI and global hotkey thread (window hidden when launched with `--background`).

### Applying a Random Wallpaper

1. UI/hotkey queues a `Random` action to the background worker (no UI or hotkey blocking).
2. Worker pops the next candidate from the smart shuffle bag (refilling while excluding recent history, max 32, and current wallpaper).
3. Prefer a different parent folder than the current wallpaper when possible.
4. Release the state lock, validate the file, reuse or build the GIF/WEBP cache, and apply via `SystemParametersInfoW`.
5. Queue a debounced lock screen update if enabled.
6. Re-acquire the state lock, record history/current wallpaper, persist settings, and request repaint.

### Sync Library

1. Scan the selected directory (with optional recursion).
2. Filter by supported image extensions.
3. Compute added/removed counts.
4. Retain only existing wallpapers in random pending/history.
5. Refresh the count and display a sync report without changing the active wallpaper.

## Windows Integration Details

| Purpose | API / Mechanism |
|---|---|
| Set desktop wallpaper | `SystemParametersInfoW(SPI_SETDESKWALLPAPER, SPIF_UPDATEINIFILE)` (no synchronous broadcast) |
| Set lock screen image | WinRT `Windows.System.UserProfile.LockScreen.SetImageFileAsync` |
| Global hotkeys | `RegisterHotKey` + thread-local `GetMessageW` / `WM_HOTKEY` loop |
| Single instance | `CreateMutexW("Local\\WallpaperController.SingleInstance")` |
| Reveal existing window | `CreateEventW` / `OpenEventW` / `SetEvent` with `FindWindowW` fallback |
| Start with Windows | `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` value `WallpaperController` |
| Window icon | Embedded 64px PNG decoded to RGBA for eframe |

Wallpaper position (Fill/Fit/Stretch/Tile/Center/Span) is left to Windows desktop settings and is intentionally not managed by this app.

## Troubleshooting

- **Hotkey already in use:** another app owns the key. Close that app or pick a different key mapping in code (`src/platform/windows/hotkeys.rs`).
- **Window disappeared:** it is running in the background. Press `Ctrl+Alt+W` or launch the app again to reveal it.
- **Hotkeys stop after closing:** **Keep running in background** is disabled, or the window was exited with **Exit**.
- **Lock screen unchanged:** check **Apply to lock screen too** is enabled; some Windows policies may block lock screen changes.
- **GIF/WEBP slow on first apply:** the image is converted to PNG once into the local cache for that source path.

## Non-Goals

- Custom wallpaper rendering engine
- Windows background service
- Animated or video wallpaper
- Slideshow scheduler
- Wallpaper downloads, online search, or editing
- Cloud sync
- SQLite database
- Complex dashboard or navigation system

## Roadmap

### v0.1 — Core Application
- [x] Initialize Rust project
- [x] Implement egui main window
- [x] Select wallpaper directory
- [x] Scan supported image formats
- [x] Implement smart Random wallpaper (shuffle bag + history + folder diversity)
- [x] Apply wallpaper using Windows API

### v0.2 — Global Hotkeys
- [x] Register `Ctrl+Alt+W` to show/hide the window
- [x] Add `Alt+Shift+A` for random wallpaper (one-handed)
- [x] Add `Ctrl+Alt+S` for sync library (one-handed)
- [x] Add Exit action in the main window
- [x] Implement keep-running-in-background behavior

### v0.3 — Configuration
- [x] Save configuration using TOML
- [x] Restore previous directory
- [x] Restore last wallpaper selection
- [x] Automatic settings persistence
- [x] Handle unavailable directories

### v0.4 — Windows Integration
- [x] Start with Windows option (enabled on first launch)
- [x] Launch minimized/hidden to background
- [x] Enforce single background instance
- [x] Improve window and hotkey lifecycle
- [x] Apply current wallpaper to Windows lock screen
- [x] Opt-out preference for lock screen changes
- [x] Test wallpaper persistence after application exit

### v1.0 — Stable Release
- [x] Improve error handling
- [x] Optimize directory scanning
- [x] Add application logo and multi-resolution icon
- [x] Document build and installer workflow
- [ ] Test on Windows 10 and Windows 11
- [ ] Build and sign production release

## Platform Support

- Windows 10
- Windows 11

The app targets Windows desktop only.

## License

MIT License
