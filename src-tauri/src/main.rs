// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use tauri::menu::{Menu, MenuItem};
use tauri::tray::TrayIconBuilder;
use tauri::{Builder, Manager};


fn main() {
    Builder::default()
        .setup(|app| {
            let window = app.get_webview_window("main").unwrap();

            if let Some(monitor) = window.primary_monitor().ok().flatten() {
                let monitor_size = monitor.size();
                let window_size = window.outer_size().unwrap_or_default();

                let offset = 20;
                let x = monitor_size.width as i32 - window_size.width as i32 - offset;
                let y = monitor_size.height as i32 - window_size.height as i32 - 4 * offset;

                let _ = window.set_position(tauri::PhysicalPosition::new(x, y));
            }

            let _ = window.show();
            let _ = window.set_focus();

            #[cfg(any(windows, target_os = "macos"))]
            window.set_ignore_cursor_events(true).unwrap();

            let toggle_i = MenuItem::with_id(app, "toggle", "Basculer", true, None::<&str>)?;
            let reload_i = MenuItem::with_id(app, "reload", "Recharger", true, None::<&str>)?;
            let quit_i = MenuItem::with_id(app, "quit", "Quitter", true, None::<&str>)?;

            let menu = Menu::with_items(app, &[&toggle_i, &reload_i, &quit_i])?;

            let _ = TrayIconBuilder::new()
                .icon(app.default_window_icon().unwrap().clone())
                .menu(&menu)
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "toggle" => {
                        let window = app.get_webview_window("main").unwrap();
                        if window.is_visible().unwrap_or(false) {
                            window.hide().unwrap();
                        } else {
                            window.show().unwrap();
                        }
                    }
                    "reload" => {
                        let window = app.get_webview_window("main").unwrap();
                        window.reload().unwrap();
                    }
                    "quit" => {
                        app.exit(0);
                    }
                    _ => {
                        println!("menu item {:?} not handled", event.id);
                    }
                })
                .show_menu_on_left_click(false)
                .build(app)?;

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running the application");
    app_lib::run()
}
