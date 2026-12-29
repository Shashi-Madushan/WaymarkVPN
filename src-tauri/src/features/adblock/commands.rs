use serde::Serialize;
use tauri::{AppHandle, Manager, State};

use super::gravity::{self, Built, Suggestion};
use super::settings::{self, AdblockSettings};
use super::stats::Summary;
use crate::error::Result;
use crate::state::AppState;

/// One list with what is known about it.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SourceInfo {
    pub name: String,
    pub url: String,
    pub enabled: bool,
    /// How many names it gave the last time, if it was read.
    pub names: Option<u64>,
    /// When it was last downloaded, in seconds since 1970.
    pub updated: Option<u64>,
    pub failed: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct View {
    pub settings: AdblockSettings,
    pub sources: Vec<SourceInfo>,
    /// What the last build made from the lists that are on.
    pub gravity: Built,
    /// The tunnel that is running right now has the blocker in it.
    pub active: bool,
    /// This system can point its name lookups at the tunnel (macOS).
    pub capture_supported: bool,
}

fn view(state: &AppState) -> View {
    let adblock = &state.features.adblock;
    let settings = adblock.settings();
    let layout = super::Adblock::layout(&state.paths);
    let built = layout.built();
    let sources = settings
        .sources
        .iter()
        .map(|s| SourceInfo {
            name: s.name.clone(),
            url: s.url.clone(),
            enabled: s.enabled,
            names: built.per_list.get(&s.url).copied(),
            updated: layout.updated(&s.url),
            failed: built.failed.contains(&s.url),
        })
        .collect();
    View { sources, gravity: built, active: adblock.active(), capture_supported: cfg!(target_os = "macos"), settings }
}

/// The engine that compiles the lists.
fn engine_binary(state: &AppState) -> Result<std::path::PathBuf> {
    let (spec, core_settings) = {
        let store = state.store.lock().unwrap();
        (store.active_core(), store.core_settings())
    };
    Ok(crate::core::resolve(&state.paths, spec, &core_settings)?.0)
}

/// Once the tunnel is verified: downloads the lists that are due through it and rebuilds the rule-set.
/// The engine reloads a changed local rule-set file by itself, so no reconnect is needed.
pub fn spawn_refresh(app: AppHandle) {
    tauri::async_runtime::spawn(async move {
        let state = app.state::<AppState>();
        let settings = state.features.adblock.settings();
        if !settings.enabled || !state.features.adblock.active() {
            return;
        }
        let (Some(proxy), Ok(binary)) = (crate::session::tunnel_proxy(&app), engine_binary(&state)) else { return };
        let layout = super::Adblock::layout(&state.paths);
        match gravity::build(&layout, &binary, &settings, Some(&proxy), gravity::Fetch::Due).await {
            Ok((_, failed)) if !failed.is_empty() => crate::applog::warn(format!("ad blocker: could not download {}", failed.join(", "))),
            Ok(_) => {}
            Err(error) => crate::applog::warn(format!("ad blocker: list refresh failed ({error})")),
        }
    });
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
        let proxy = crate::session::tunnel_proxy(&app);
        let engine = engine_binary(&state).ok();
        let layout = super::Adblock::layout(&state.paths);
        tauri::async_runtime::spawn(async move {
            if let Some(binary) = engine {
                let _ = gravity::build(&layout, &binary, &settings, proxy.as_deref(), gravity::Fetch::Due).await;
            }
        });
    }
    Ok(view(&state))
}

#[tauri::command]
pub async fn adblock_update_lists(app: AppHandle, state: State<'_, AppState>) -> Result<View> {
    let settings = state.features.adblock.settings();
    let proxy = crate::session::tunnel_proxy(&app);
    let (_, failed) = gravity::build(&super::Adblock::layout(&state.paths), &engine_binary(&state)?, &settings, proxy.as_deref(), gravity::Fetch::All).await?;
    if !failed.is_empty() {
        return Err(crate::error::AppError::Invalid(format!("could not download: {}. Check the address and your connection, then try again.", failed.join(", "))));
    }
    Ok(view(&state))
}

/// Lists other people recommend, read from the address in the settings.
#[tauri::command]
pub async fn adblock_suggestions(app: AppHandle, state: State<'_, AppState>) -> Result<Vec<Suggestion>> {
    let address = state.features.adblock.settings().suggestions_url;
    gravity::suggestions(&address, crate::session::tunnel_proxy(&app).as_deref()).await
}

#[tauri::command]
pub fn adblock_stats(state: State<AppState>) -> Summary {
    state.features.adblock.summary()
}

#[tauri::command]
pub fn adblock_clear_stats(state: State<AppState>) {
    state.features.adblock.clear_stats();
}
