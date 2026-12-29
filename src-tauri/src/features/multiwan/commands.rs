use serde::Serialize;
use tauri::State;

use super::adapters::{self, Adapter};
use super::settings::{valid_interface, MultiWanSettings};
use crate::error::{AppError, Result};
use crate::state::AppState;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct View {
    pub supported: bool,
    pub settings: MultiWanSettings,
    pub adapters: Vec<Adapter>,
    /// The tunnel that is running now uses these links.
    pub active: bool,
}

fn view(state: &AppState) -> View {
    View { supported: cfg!(unix), settings: state.features.multiwan.settings(), adapters: adapters::list(), active: state.features.multiwan_active() }
}

#[tauri::command]
pub fn multiwan_get(state: State<AppState>) -> View {
    view(&state)
}

#[tauri::command]
pub fn multiwan_set(state: State<AppState>, settings: MultiWanSettings) -> Result<View> {
    if let Some(bad) = settings.links.iter().find(|l| !valid_interface(&l.interface)) {
        return Err(AppError::Invalid(format!("\"{}\" is not a network link name", bad.interface)));
    }
    state.features.multiwan.save(settings)?;
    Ok(view(&state))
}
