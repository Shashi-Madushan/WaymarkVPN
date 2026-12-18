use serde::Serialize;
use tauri::State;

use super::addresses::{self, Address};
use super::settings::{self, GatewaySettings, USER};
use crate::error::{AppError, Result};
use crate::state::AppState;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct View {
    pub enabled: bool,
    pub port: u16,
    pub username: &'static str,
    pub password: String,
    pub addresses: Vec<Address>,
    /// The tunnel that is running now has the gateway in it.
    pub active: bool,
}

fn view(state: &AppState) -> View {
    let s = state.features.gateway.settings();
    View { enabled: s.enabled, port: s.port, username: USER, password: s.password, addresses: addresses::list(), active: state.features.gateway_active() }
}

#[tauri::command]
pub fn gateway_get(state: State<AppState>) -> View {
    view(&state)
}

#[tauri::command]
pub fn gateway_set(state: State<AppState>, enabled: bool, port: u16) -> Result<View> {
    if port < 1024 {
        return Err(AppError::Invalid("choose a port from 1024 to 65535".into()));
    }
    let mut s: GatewaySettings = state.features.gateway.settings();
    s.enabled = enabled;
    s.port = port;
    if s.password.is_empty() {
        s.password = settings::new_password();
    }
    state.features.gateway.save(s)?;
    Ok(view(&state))
}

/// Makes a new login, so phones that had the old one stop working.
#[tauri::command]
pub fn gateway_new_password(state: State<AppState>) -> Result<View> {
    let mut s = state.features.gateway.settings();
    s.password = settings::new_password();
    state.features.gateway.save(s)?;
    Ok(view(&state))
}
