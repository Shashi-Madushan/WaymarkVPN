use serde::Serialize;
use tauri::{AppHandle, State};

use super::lists::{self, ListInfo};
use super::settings::{self, AdblockSettings};
use super::stats::Summary;
use crate::error::Result;
use crate::state::AppState;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct View {
    pub settings: AdblockSettings,
    pub lists: Vec<ListInfo>,
    /// The tunnel that is running right now has the blocker in it.
    pub active: bool,
}

fn view(state: &AppState) -> View {
    let adblock = &state.features.adblock;
    let settings = adblock.settings();
    View { lists: lists::status(&state.paths.rule_sets_dir(), &settings), active: adblock.active(), settings }
}

#[tauri::command]
pub fn adblock_get(state: State<AppState>) -> View {
    view(&state)
}

#[tauri::command]
pub fn adblock_set(app: AppHandle, state: State<AppState>, settings: AdblockSettings) -> Result<View> {
    let settings = settings::validate(settings)?;
    let adblock = &state.features.adblock;
    adblock.set_settings(settings.clone())?;
    if settings.enabled {
        let dir = state.paths.rule_sets_dir();
        let proxy = crate::session::tunnel_proxy(&app);
        tauri::async_runtime::spawn(async move {
            lists::ensure(&dir, &settings, proxy, false).await;
        });
    }
    Ok(view(&state))
}

#[tauri::command]
pub async fn adblock_update_lists(app: AppHandle, state: State<'_, AppState>) -> Result<View> {
    let settings = state.features.adblock.settings();
    let failed = lists::ensure(&state.paths.rule_sets_dir(), &settings, crate::session::tunnel_proxy(&app), true).await;
    if !failed.is_empty() {
        return Err(crate::error::AppError::Invalid(format!("could not download: {}. Check your connection and try again.", failed.join(", "))));
    }
    Ok(view(&state))
}

#[tauri::command]
pub fn adblock_stats(state: State<AppState>) -> Summary {
    state.features.adblock.summary()
}

#[tauri::command]
pub fn adblock_clear_stats(state: State<AppState>) {
    state.features.adblock.clear_stats();
}
