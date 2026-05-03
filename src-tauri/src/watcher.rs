//! Watches the profiles directory for external edits (e.g. the user opens
//! the TOML in their editor and saves) and hot-reloads the active profile
//! into [`DaemonState`]. Also notifies the frontend so the dropdown stays
//! in sync when profiles are added, removed, or renamed.

use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use notify::RecursiveMode;
use notify_debouncer_mini::{DebouncedEvent, new_debouncer};
use tauri::{AppHandle, Emitter, Manager};
use tracing::{info, warn};

use crate::ble::DaemonState;
use crate::profile;

const PROFILES_CHANGED_EVENT: &str = "profiles-changed";
const PROFILES_DIR: &str = "profiles";
// Editors often save via tmp-file + atomic rename, which surfaces as a
// burst of events. A short debounce coalesces them into one reload.
const DEBOUNCE: Duration = Duration::from_millis(250);

pub fn spawn(app: AppHandle, state: Arc<DaemonState>) {
    let app_data_dir = match app.path().app_data_dir() {
        Ok(d) => d,
        Err(e) => {
            warn!("watcher: cannot resolve app data dir ({e})");
            return;
        }
    };
    let profiles_dir = app_data_dir.join(PROFILES_DIR);
    if let Err(e) = std::fs::create_dir_all(&profiles_dir) {
        warn!("watcher: cannot create profiles dir ({e})");
        return;
    }

    std::thread::spawn(move || {
        let (tx, rx) = std::sync::mpsc::channel();
        let mut debouncer = match new_debouncer(DEBOUNCE, tx) {
            Ok(d) => d,
            Err(e) => {
                warn!("watcher: failed to create debouncer ({e})");
                return;
            }
        };
        if let Err(e) = debouncer
            .watcher()
            .watch(&profiles_dir, RecursiveMode::NonRecursive)
        {
            warn!("watcher: failed to watch {} ({e})", profiles_dir.display());
            return;
        }

        info!("watcher: watching {}", profiles_dir.display());
        for res in rx {
            match res {
                Ok(events) => handle_events(&app, &state, &app_data_dir, &events),
                Err(e) => warn!("watcher: error ({e:?})"),
            }
        }
    });
}

fn handle_events(
    app: &AppHandle,
    state: &Arc<DaemonState>,
    app_data_dir: &Path,
    events: &[DebouncedEvent],
) {
    // Editors create swap/backup files (.swp, 4913, ~, etc.) in the watched
    // dir; ignore everything that isn't an actual profile TOML.
    let toml_events: Vec<&DebouncedEvent> = events
        .iter()
        .filter(|e| {
            e.path
                .extension()
                .and_then(|x| x.to_str())
                .is_some_and(|ext| ext.eq_ignore_ascii_case("toml"))
        })
        .collect();
    if toml_events.is_empty() {
        return;
    }

    let active = profile::load_settings(app_data_dir)
        .ok()
        .and_then(|s| s.active_profile);

    if let Some(active_id) = active.as_deref() {
        let expected = profile::profile_path(app_data_dir, active_id);
        let expected_canon = std::fs::canonicalize(&expected).unwrap_or(expected);

        let active_changed = toml_events.iter().any(|e| {
            let p = std::fs::canonicalize(&e.path).unwrap_or_else(|_| e.path.clone());
            p == expected_canon
        });

        if active_changed {
            match profile::load_profile(app_data_dir, active_id) {
                Ok(p) => {
                    if let Ok(mut guard) = state.profile.lock() {
                        *guard = p;
                    }
                    if let Ok(mut t) = state.toggle_states.lock() {
                        t.clear();
                    }
                    info!("watcher: reloaded active profile {active_id}");
                }
                Err(e) => warn!(
                    "watcher: failed to reload active profile {active_id} ({e})"
                ),
            }
        }
    }

    let _ = app.emit(PROFILES_CHANGED_EVENT, ());
}
