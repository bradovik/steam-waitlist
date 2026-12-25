#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod api;
mod models;
mod storage;
mod system;
mod text_input;
mod ui;

use anyhow::Result;
use gpui::{
    actions, px, size, App, AppContext, Application, AssetSource, Bounds, Entity, Global,
    KeyBinding, SharedString, TitlebarOptions, WindowBounds, WindowOptions,
};
#[cfg(target_os = "macos")]
use gpui::{Menu, MenuItem};
use std::borrow::Cow;
use storage::Storage;
use ui::WishlistApp;

actions!(waitlist, [Quit]);

struct EmbeddedAssets;

impl AssetSource for EmbeddedAssets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        let bytes: Option<&'static [u8]> = match path {
            "icons/logo_w.svg" => Some(include_bytes!("../assets/icons/logo_w.svg")),
            "icons/logo_arrow.svg" => Some(include_bytes!("../assets/icons/logo_arrow.svg")),
            "icons/import.svg" => Some(include_bytes!("../assets/icons/import.svg")),
            "icons/export.svg" => Some(include_bytes!("../assets/icons/export.svg")),
            "icons/settings.svg" => Some(include_bytes!("../assets/icons/settings.svg")),
            "icons/flame.svg" => Some(include_bytes!("../assets/icons/flame.svg")),
            "icons/dollar.svg" => Some(include_bytes!("../assets/icons/dollar.svg")),
            "icons/cart.svg" => Some(include_bytes!("../assets/icons/cart.svg")),
            "icons/steam.svg" => Some(include_bytes!("../assets/icons/steam.svg")),
            "icons/search.svg" => Some(include_bytes!("../assets/icons/search.svg")),
            _ => None,
        };
        Ok(bytes.map(Cow::Borrowed))
    }

    fn list(&self, _path: &str) -> Result<Vec<SharedString>> {
        Ok(Vec::new())
    }
}

/// Holds the long-lived `WishlistApp` entity at the Application level so auto-refresh
/// and price-drop notifications keep running silently even when the window is closed!
struct WaitlistGlobal {
    entity: Entity<WishlistApp>,
}

impl Global for WaitlistGlobal {}

fn open_or_focus_window(cx: &mut App) {
    system::set_dock_icon_visible(true);

    if let Some(existing) = cx.windows().into_iter().next() {
        let _ = existing.update(cx, |_, window, _| {
            window.activate_window();
        });
        cx.activate(true);
        return;
    }

    let entity = cx.global::<WaitlistGlobal>().entity.clone();
    let bounds = Bounds::centered(None, size(px(1160.0), px(780.0)), cx);

    let _ = cx.open_window(
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            window_min_size: Some(size(px(900.0), px(620.0))),
            titlebar: Some(TitlebarOptions {
                title: Some("Waitlist".into()),
                ..Default::default()
            }),
            ..Default::default()
        },
        move |window, cx| {
            window.on_window_should_close(cx, |_window, cx| {
                let hide_dock = cx
                    .global::<WaitlistGlobal>()
                    .entity
                    .read(cx)
                    .hide_dock_icon_on_close();
                if hide_dock {
                    system::set_dock_icon_visible(false);
                }
                true
            });
            entity.clone()
        },
    );

    cx.activate(true);
}

#[cfg(any(target_os = "macos", target_os = "windows"))]
mod tray {
    use super::{open_or_focus_window, WaitlistGlobal};
    use gpui::App;
    use std::time::Duration;
    use tray_icon::menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem};
    use tray_icon::{Icon, TrayIcon, TrayIconBuilder, TrayIconEvent};

    /// Draws a crisp 22x22 RGBA Waitlist "W + lime arrow" icon for the macOS Menu Bar
    /// and Windows System Tray (zero external image-decoding dependencies).
    fn build_tray_rgba_icon() -> Option<Icon> {
        let size: usize = 22;
        let mut rgba = vec![0u8; size * size * 4];

        let mut draw_line = |x0: f32, y0: f32, x1: f32, y1: f32, radius: f32, color: [u8; 4]| {
            let dx = x1 - x0;
            let dy = y1 - y0;
            let len_sq = dx * dx + dy * dy;
            for py in 0..size {
                for px in 0..size {
                    let fx = px as f32 + 0.5;
                    let fy = py as f32 + 0.5;
                    let t = if len_sq > 0.0 {
                        (((fx - x0) * dx + (fy - y0) * dy) / len_sq).clamp(0.0, 1.0)
                    } else {
                        0.0
                    };
                    let cx = x0 + t * dx;
                    let cy = y0 + t * dy;
                    let dist = ((fx - cx).powi(2) + (fy - cy).powi(2)).sqrt();
                    if dist <= radius + 0.7 {
                        let alpha_factor = ((radius + 0.7 - dist) / 0.9).clamp(0.0, 1.0);
                        let idx = (py * size + px) * 4;
                        let new_a = (color[3] as f32 * alpha_factor) as u8;
                        if new_a > rgba[idx + 3] {
                            rgba[idx] = color[0];
                            rgba[idx + 1] = color[1];
                            rgba[idx + 2] = color[2];
                            rgba[idx + 3] = new_a;
                        }
                    }
                }
            }
        };

        let white = [245, 248, 255, 255];
        let lime = [190, 238, 17, 255];

        // Stylized W strokes
        draw_line(3.0, 5.5, 6.2, 16.0, 1.15, white);
        draw_line(6.2, 16.0, 10.5, 9.0, 1.15, white);
        draw_line(10.5, 9.0, 14.0, 14.5, 1.15, white);
        // Price-drop lime arrow
        draw_line(13.2, 12.8, 18.2, 17.6, 1.15, lime);
        draw_line(14.5, 17.8, 18.4, 17.8, 1.0, lime);
        draw_line(18.4, 14.0, 18.4, 17.8, 1.0, lime);

        Icon::from_rgba(rgba, size as u32, size as u32).ok()
    }

    pub fn init_system_tray(cx: &mut App) {
        let open_item = MenuItem::new("Abrir Waitlist", true, None);
        let refresh_item = MenuItem::new("Atualizar preços", true, None);
        let quit_item = MenuItem::new("Sair do Waitlist", true, None);

        let open_id = open_item.id().clone();
        let refresh_id = refresh_item.id().clone();
        let quit_id = quit_item.id().clone();

        let menu = Menu::new();
        let _ = menu.append(&open_item);
        let _ = menu.append(&refresh_item);
        let _ = menu.append(&PredefinedMenuItem::separator());
        let _ = menu.append(&quit_item);

        let mut builder = TrayIconBuilder::new()
            .with_menu(Box::new(menu))
            .with_tooltip("Waitlist — Steam Wishlist & Price Tracker");

        if let Some(icon) = build_tray_rgba_icon() {
            builder = builder.with_icon(icon);
        }

        let Ok(tray_icon): Result<TrayIcon, _> = builder.build() else {
            return;
        };

        // Keep `tray_icon` alive for the entire app lifetime and poll tray/menu events
        cx.spawn(async move |cx| {
            let _keep_alive = tray_icon;
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(120))
                    .await;

                let mut should_open = false;
                let mut should_refresh = false;
                let mut should_quit = false;

                while let Ok(ev) = MenuEvent::receiver().try_recv() {
                    if ev.id == open_id {
                        should_open = true;
                    } else if ev.id == refresh_id {
                        should_refresh = true;
                    } else if ev.id == quit_id {
                        should_quit = true;
                    }
                }

                // On Windows, left-clicking the tray icon opens the window immediately
                while let Ok(ev) = TrayIconEvent::receiver().try_recv() {
                    #[cfg(target_os = "windows")]
                    if matches!(ev, TrayIconEvent::Click { .. } | TrayIconEvent::DoubleClick { .. })
                    {
                        should_open = true;
                    }
                    #[cfg(not(target_os = "windows"))]
                    let _ = ev;
                }

                if should_quit {
                    let _ = cx.update(|cx| cx.quit());
                    break;
                }
                if should_open {
                    let _ = cx.update(|cx| open_or_focus_window(cx));
                }
                if should_refresh {
                    let _ = cx.update(|cx| {
                        let entity = cx.global::<WaitlistGlobal>().entity.clone();
                        entity.update(cx, |app, cx| app.trigger_background_refresh(cx));
                    });
                }
            }
        })
        .detach();
    }
}

fn main() {
    let storage = Storage::new().expect("Falha ao inicializar diretório de dados local");

    let app = Application::new().with_assets(EmbeddedAssets);

    // Clicking the Dock icon on macOS after closing the window reopens Waitlist cleanly (like Safari!)
    app.on_reopen(|cx| {
        open_or_focus_window(cx);
    });

    app.run(move |cx: &mut App| {
        cx.on_action(|_: &Quit, cx| cx.quit());

        #[cfg(target_os = "macos")]
        {
            cx.bind_keys([KeyBinding::new("cmd-q", Quit, None)]);
            cx.set_menus(vec![Menu {
                name: "Waitlist".into(),
                items: vec![MenuItem::action("Quit Waitlist", Quit)],
            }]);
        }

        #[cfg(not(target_os = "macos"))]
        {
            cx.bind_keys([KeyBinding::new("ctrl-q", Quit, None)]);
        }

        let launched_at_login = system::was_launched_at_login();
        let entity = cx.new(|cx| WishlistApp::new(storage.clone(), cx));
        let hide_dock = entity.read(cx).hide_dock_icon_on_close();
        cx.set_global(WaitlistGlobal { entity });

        #[cfg(any(target_os = "macos", target_os = "windows"))]
        tray::init_system_tray(cx);

        if launched_at_login {
            // Stay minimized/hidden in background (Menu Bar / System Tray) on OS login
            if hide_dock {
                system::set_dock_icon_visible(false);
            }
        } else {
            open_or_focus_window(cx);
        }
    });
}
