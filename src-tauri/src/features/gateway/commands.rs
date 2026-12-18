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
    /// Phones on the Internet Sharing network can use the tunnel with no proxy settings.
    pub transparent: bool,
    /// Whether this system can do that, and whether Internet Sharing is on right now.
    pub transparent_supported: bool,
    pub sharing_network: Option<String>,
    /// The tunnel that is running now has the gateway in it.
    pub active: bool,
}

fn view(state: &AppState) -> View {
    let s = state.features.gateway.settings();
    let found = addresses::list();
    let sharing_network = found.iter().find(|a| addresses::is_sharing(a)).map(|a| a.ip.clone());
    View {
        enabled: s.enabled,
        port: s.port,
        username: USER,
        password: s.password,
        addresses: found,
        transparent: s.transparent,
        transparent_supported: cfg!(target_os = "macos"),
        sharing_network,
        active: state.features.gateway_active(),
    }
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

/// Turns the transparent hotspot on or off. It works at once when a full-system run is up, with no reconnect.
#[tauri::command]
pub fn gateway_set_transparent(state: State<AppState>, enabled: bool) -> Result<View> {
    if enabled && !cfg!(target_os = "macos") {
        return Err(AppError::Invalid("the transparent hotspot is only available on macOS".into()));
    }
    let mut s = state.features.gateway.settings();
    s.transparent = enabled;
    state.features.gateway.save(s)?;
    let tun_run = state.pid.lock().unwrap().is_some() && state.status.lock().unwrap().mode == crate::config::Mode::Tun;
    state.features.gateway.sync_hotspot(tun_run);
    Ok(view(&state))
}
