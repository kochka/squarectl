//! Tauri commands exposed to the frontend.
//!
//! v1 actually uses `list_profiles` and `set_active_profile`. The other
//! three (`load_profile`, `save_profile`, `delete_profile`) are required
//! by the spec to be present in the v1 backend so the v2 mapping editor
//! is a pure-frontend addition.
//!
//! All profile-targeting commands take an `id` (the file stem), not the
//! display name — see `profile.rs` for the rationale.

use std::sync::Arc;

use tauri::{AppHandle, Manager, State};
use tauri_plugin_opener::OpenerExt;

use crate::ble::{BleSnapshot, DaemonState};
use crate::profile::{self, Profile, ProfileSummary, Settings};

fn err<E: std::fmt::Display>(e: E) -> String {
    e.to_string()
}

#[tauri::command]
pub fn list_profiles(app: AppHandle) -> Result<Vec<ProfileSummary>, String> {
    let dir = app.path().app_data_dir().map_err(err)?;
    profile::list_profiles(&dir).map_err(err)
}

#[tauri::command]
pub fn get_active_profile(app: AppHandle) -> Result<Option<String>, String> {
    let dir = app.path().app_data_dir().map_err(err)?;
    Ok(profile::load_settings(&dir).ok().and_then(|s| s.active_profile))
}

#[tauri::command]
pub fn get_ble_status(state: State<'_, Arc<DaemonState>>) -> BleSnapshot {
    state.snapshot()
}

#[tauri::command]
pub fn load_profile(app: AppHandle, id: String) -> Result<Profile, String> {
    let dir = app.path().app_data_dir().map_err(err)?;
    profile::load_profile(&dir, &id).map_err(err)
}

#[tauri::command]
pub fn save_profile(
    app: AppHandle,
    state: State<'_, Arc<DaemonState>>,
    id: String,
    data: Profile,
) -> Result<(), String> {
    let dir = app.path().app_data_dir().map_err(err)?;
    profile::save_profile(&dir, &id, &data).map_err(err)?;

    let active = profile::load_settings(&dir)
        .ok()
        .and_then(|s| s.active_profile);
    if active.as_deref() == Some(&id) {
        *state.profile.lock().unwrap() = data;
        state.toggle_states.lock().unwrap().clear();
    }
    Ok(())
}

#[tauri::command]
pub fn delete_profile(app: AppHandle, id: String) -> Result<(), String> {
    let dir = app.path().app_data_dir().map_err(err)?;
    profile::delete_profile(&dir, &id).map_err(err)
}

#[tauri::command]
pub fn open_profile_file(app: AppHandle, id: String) -> Result<(), String> {
    let dir = app.path().app_data_dir().map_err(err)?;
    let path = profile::profile_path(&dir, &id);
    if !path.exists() {
        return Err(format!("profile file not found: {}", path.display()));
    }
    app.opener()
        .open_path(path.to_string_lossy(), None::<&str>)
        .map_err(err)
}

#[tauri::command]
pub fn set_active_profile(
    app: AppHandle,
    state: State<'_, Arc<DaemonState>>,
    id: String,
) -> Result<(), String> {
    let dir = app.path().app_data_dir().map_err(err)?;
    let new_profile = profile::load_profile(&dir, &id).map_err(err)?;
    profile::save_settings(
        &dir,
        &Settings {
            active_profile: Some(id),
        },
    )
    .map_err(err)?;
    *state.profile.lock().unwrap() = new_profile;
    state.toggle_states.lock().unwrap().clear();
    Ok(())
}
