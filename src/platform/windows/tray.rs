use anyhow::{Context as _, Result};
use eframe::egui;
use tray_icon::{
    menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem},
    Icon, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent,
};

use crate::app::{lock, window, AppState, Shared, UiMode};

/// Owns the tray icon. Dropping it removes the icon from the notification area.
pub struct TrayController {
    _icon: TrayIcon,
}

impl TrayController {
    pub fn new(ctx: egui::Context, shared: Shared) -> Result<Self> {
        let next = MenuItem::new("Next Wallpaper", true, None);
        let random = MenuItem::new("Random Wallpaper", true, None);
        let update = MenuItem::new("Update Library", true, None);
        let open = MenuItem::new("Open Window", true, None);
        let exit = MenuItem::new("Exit", true, None);

        let menu = Menu::new();
        menu.append_items(&[
            &next,
            &random,
            &update,
            &PredefinedMenuItem::separator(),
            &open,
            &PredefinedMenuItem::separator(),
            &exit,
        ])
        .context("Cannot build the tray menu")?;

        let (rgba, w, h) = icon_rgba();
        let icon = Icon::from_rgba(rgba, w, h).context("Cannot create the tray icon")?;

        let tray = TrayIconBuilder::new()
            .with_menu(Box::new(menu))
            .with_menu_on_left_click(false)
            .with_tooltip("Wallpaper Controller")
            .with_icon(icon)
            .build()
            .context("Cannot create the system tray icon")?;

        let (next_id, random_id, update_id, open_id, exit_id) = (
            next.id().clone(),
            random.id().clone(),
            update.id().clone(),
            open.id().clone(),
            exit.id().clone(),
        );

        // Right-click context menu. Actions run on a worker thread and work
        // even while the main window is hidden.
        {
            let (shared, ctx) = (shared.clone(), ctx.clone());
            MenuEvent::set_event_handler(Some(move |event: MenuEvent| {
                if event.id == next_id {
                    spawn_action(&shared, &ctx, AppState::next_wallpaper);
                } else if event.id == random_id {
                    spawn_action(&shared, &ctx, AppState::random_wallpaper);
                } else if event.id == update_id {
                    spawn_action(&shared, &ctx, AppState::update_library);
                } else if event.id == open_id {
                    window::show_main(&ctx, &shared);
                } else if event.id == exit_id {
                    window::request_exit(&ctx, &shared);
                }
            }));
        }

        // Left-click opens the compact popup near the tray icon.
        {
            let (shared, ctx) = (shared, ctx);
            TrayIconEvent::set_event_handler(Some(move |event: TrayIconEvent| {
                if let TrayIconEvent::Click {
                    button: MouseButton::Left,
                    button_state: MouseButtonState::Up,
                    position,
                    ..
                } = event
                {
                    let (visible, mode) = {
                        let s = lock(&shared);
                        (s.window_visible, s.ui_mode)
                    };
                    match (visible, mode) {
                        (true, UiMode::Main) => window::show_main(&ctx, &shared),
                        (true, UiMode::Compact) => window::hide(&ctx, &shared),
                        (false, _) => {
                            window::show_popup(&ctx, &shared, Some((position.x, position.y)))
                        }
                    }
                }
            }));
        }

        Ok(Self { _icon: tray })
    }
}

fn spawn_action(shared: &Shared, ctx: &egui::Context, action: fn(&mut AppState)) {
    let (shared, ctx) = (shared.clone(), ctx.clone());
    std::thread::spawn(move || {
        action(&mut lock(&shared));
        ctx.request_repaint();
    });
}

/// Procedurally drawn 32x32 icon (sun + mountains), shared by the window and the tray.
pub fn icon_rgba() -> (Vec<u8>, u32, u32) {
    const S: u32 = 32;
    let size = S as f32;
    let mut px = vec![0u8; (S * S * 4) as usize];

    for y in 0..S {
        for x in 0..S {
            let (xf, yf) = (x as f32 + 0.5, y as f32 + 0.5);

            // Rounded-square mask.
            let r = 6.0_f32;
            let cx = xf.clamp(r, size - r);
            let cy = yf.clamp(r, size - r);
            if ((xf - cx).powi(2) + (yf - cy).powi(2)).sqrt() > r {
                continue;
            }

            let t = yf / size;
            let mut c = [(40.0 + 30.0 * t) as u8, (110.0 + 40.0 * t) as u8, 220, 255];

            if ((xf - 23.0).powi(2) + (yf - 10.0).powi(2)).sqrt() <= 3.5 {
                c = [255, 255, 255, 255];
            }
            let ridge_back = 13.0 + (xf - 11.0).abs();
            let ridge_front = 18.0 + (xf - 22.0).abs();
            if yf >= ridge_front {
                c = [20, 70, 160, 255];
            } else if yf >= ridge_back {
                c = [235, 240, 250, 255];
            }

            let i = ((y * S + x) * 4) as usize;
            px[i..i + 4].copy_from_slice(&c);
        }
    }

    (px, S, S)
}
