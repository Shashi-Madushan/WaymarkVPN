use serde::Serialize;
use tauri::{AppHandle, Manager, State};

use super::register;
use crate::error::{AppError, Result};
use crate::state::AppState;

/// What the page shows. The private key never leaves the Rust side.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct View {
    pub enabled: bool,
    pub registered: bool,
    pub address: Option<String>,
    /// The tunnel that is running now has WARP in it.
    pub active: bool,
}

fn view(state: &AppState) -> View {
    let settings = state.features.warp.settings();
    View { enabled: settings.enabled, registered: settings.account.is_some(), address: settings.account.map(|a| a.address_v4), active: state.features.warp_active() }
}

#[tauri::command]
pub fn warp_get(state: State<AppState>) -> View {
    view(&state)
}

#[tauri::command]
pub fn warp_set_enabled(state: State<AppState>, enabled: bool) -> Result<View> {
    let mut settings = state.features.warp.settings();
    if enabled && settings.account.is_none() {
        return Err(AppError::Invalid("set up WARP first".into()));
    }
    settings.enabled = enabled;
    state.features.warp.save(settings)?;
    Ok(view(&state))
}

/// Registers a new WARP identity with Cloudflare, replacing any earlier one.
#[tauri::command]
pub async fn warp_register(app: AppHandle) -> Result<View> {
    let state = app.state::<AppState>();
    let (spec, core_settings) = {
        let store = state.store.lock().unwrap();
        (store.active_core(), store.core_settings())
    };
    let (binary, _) = crate::core::resolve(&state.paths, spec, &core_settings)?;
    let account = register::register(&binary, crate::session::tunnel_proxy(&app).as_deref()).await?;
    let mut settings = state.features.warp.settings();
    settings.account = Some(account);
    settings.enabled = true;
    state.features.warp.save(settings)?;
    Ok(view(&state))
}

#[tauri::command]
pub fn warp_forget(state: State<AppState>) -> Result<View> {
    state.features.warp.save(super::WarpSettings::default())?;
    Ok(view(&state))
}
