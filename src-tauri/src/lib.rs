pub mod ble;
pub mod commands;
pub mod keyboard;
pub mod mouse;
pub mod parser;
pub mod profile;
pub mod watcher;

use std::sync::Arc;
use std::sync::atomic::Ordering;

use tauri::{Manager, WindowEvent};

#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tracing_subscriber::fmt::init();

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            greet,
            commands::list_profiles,
            commands::get_active_profile,
            commands::get_ble_status,
            commands::load_profile,
            commands::save_profile,
            commands::delete_profile,
            commands::set_active_profile,
            commands::open_profile_file,
        ])
        .setup(|app| {
            let profile = match (app.path().app_data_dir(), app.path().resource_dir()) {
                (Ok(dir), Ok(resources_dir)) => {
                    if let Err(e) = profile::seed_defaults(&dir, &resources_dir) {
                        tracing::warn!("could not seed default profiles ({e})");
                    }
                    profile::load_active(&dir).unwrap_or_else(|| {
                        tracing::warn!("no active profile in {dir:?} — key simulation disabled");
                        profile::Profile::default()
                    })
                }
                (Err(e), _) => {
                    tracing::warn!("could not resolve app data dir ({e}) — key simulation disabled");
                    profile::Profile::default()
                }
                (_, Err(e)) => {
                    tracing::warn!("could not resolve resource dir ({e}) — key simulation disabled");
                    profile::Profile::default()
                }
            };

            let state = Arc::new(ble::DaemonState::new(profile));
            app.manage(state.clone());

            if let Some(window) = app.get_webview_window("main") {
                state
                    .window_focused
                    .store(window.is_focused().unwrap_or(true), Ordering::Relaxed);
                let focus_state = state.clone();
                window.on_window_event(move |event| {
                    if let WindowEvent::Focused(focused) = event {
                        focus_state.window_focused.store(*focused, Ordering::Relaxed);
                    }
                });
            }

            let keyboard = keyboard::KeyboardHandle::spawn();
            let daemon = ble::BleDaemon::new(app.handle().clone(), state.clone(), keyboard);
            tauri::async_runtime::spawn(daemon.run());

            watcher::spawn(app.handle().clone(), state);

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
