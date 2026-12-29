mod allowlist;
mod app_config;
mod applog;
#[cfg(target_os = "macos")]
mod app_menu;
mod app_update;
mod appnap;
#[cfg_attr(windows, path = "apps_windows.rs")]
mod apps;
mod backup;
mod clash;
mod commands;
mod config;
mod core;
mod crashlog;
mod deeplink;
mod device;
mod diagnostics;
mod diagnostics_bundle;
mod downloads;
mod error;
mod feedback;
mod features;
mod fsutil;
mod health;
mod logs;
mod net;
mod network_watch;
mod networks;
mod notify;
mod paths;
mod platform;
#[cfg(any(windows, test))]
mod pngenc;
mod profile;
mod reliability;
mod repair;
mod rulesets;
#[cfg_attr(windows, path = "runner_windows/mod.rs")]
mod runner;
mod sampler;
mod session;
mod settings;
mod singbox;
mod speed_icon;
mod state;
mod store;
mod subscriptions;
#[cfg_attr(windows, path = "sysproxy_windows.rs")]
mod sysproxy;
mod tray;
mod traffic;
mod usage;
#[cfg(any(windows, test))]
mod winapps;
#[cfg(any(windows, test))]
mod winservice;
#[cfg(windows)]
mod winnet;
#[cfg(any(windows, test))]
mod wininet;

use tauri::Manager;
use tauri_plugin_deep_link::DeepLinkExt;
use tauri_plugin_autostart::MacosLauncher;

use crate::paths::AppPaths;
use crate::state::AppState;

const HIDDEN_FLAG: &str = "--hidden";

#[cfg_attr(mobile, tauri::mobile_entry_point)]
/// The updater plugin, keyed from `app_config.rs`. Without a key it is left idle.
fn updater_plugin() -> tauri::plugin::TauriPlugin<tauri::Wry, tauri_plugin_updater::Config> {
    let mut builder = tauri_plugin_updater::Builder::new();
    if let Some(key) = app_config::APP_UPDATE_PUBKEY {
        builder = builder.pubkey(key);
    }
    builder.build()
}

/// The Windows helper service, started by the Service Control Manager.
#[cfg(windows)]
pub fn run_service() -> Result<(), String> {
    runner::service::run()
}

pub fn run() {
    #[cfg(windows)]
    if sysproxy::run_guard_if_asked() {
        return;
    }
    let builder = tauri::Builder::default();
    #[cfg(windows)]
    let builder = builder.plugin(tauri_plugin_single_instance::init(|app, argv, _cwd| {
        if !argv.iter().any(|arg| arg.starts_with("waymarkvpn:")) {
            tray::show_main_window(app);
        }
    }));
    #[allow(unused_mut)]
    let mut app = builder
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_deep_link::init())
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, _shortcut, event| {
                    if event.state() == tauri_plugin_global_shortcut::ShortcutState::Pressed {
                        tray::toggle_connection(app);
                    }
                })
                .build(),
        )
        .plugin(updater_plugin())
        .plugin(tauri_plugin_autostart::init(MacosLauncher::LaunchAgent, Some(vec![HIDDEN_FLAG])))
        .setup(|app| {
            let data_dir = app.path().app_data_dir()?;
            if let Some(parent) = data_dir.parent() {
                let legacy: Vec<_> = app_config::LEGACY_IDENTIFIERS.iter().map(|id| parent.join(id)).collect();
                let _ = paths::adopt_legacy_dir(&data_dir, &legacy);
            }
            let paths = AppPaths::new(data_dir)?;
            applog::init(&paths.data_dir());
            sampler::raise_fd_limit();
            app.manage(AppState::new(paths));
            core::migrate_layout(&app.state::<AppState>().paths, &app_config::SING_BOX);
            notify::setup(app.handle());
            warn_if_data_was_recovered(app.handle());
            logs::spawn_tailer(app.handle().clone());
            tray::setup(app.handle())?;
            #[cfg(target_os = "macos")]
            app_menu::setup(app.handle())?;
            sysproxy::restore_at_launch(&app.state::<AppState>().paths);
            auto_connect(app.handle());
            core::commands::spawn_background_check(app.handle().clone());
            app_update::spawn_background_check(app.handle().clone());
            usage::collector::spawn_maintenance(app.handle().clone());
            usage::caps::rollover_all(app.handle());
            subscriptions::spawn_scheduler(app.handle().clone());
            reliability::apply_hotkey(app.handle());
            network_watch::spawn(app.handle().clone());
            reliability::spawn_block_watch(app.handle().clone());
            sampler::spawn(app.handle().clone());
            features::spawn_saver(app.handle().clone());
            register_deep_links(app.handle());

            if !std::env::args().any(|arg| arg == HIDDEN_FLAG) {
                tray::show_main_window(app.handle());
            }
            Ok(())
        })
        .on_window_event(|window, event| {
            tray::handle_window_event(window, event);
            match event {
                tauri::WindowEvent::CloseRequested { .. } => applog::info(format!("window '{}' close requested", window.label())),
                tauri::WindowEvent::Destroyed => applog::info(format!("window '{}' destroyed", window.label())),
                _ => {}
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::app_info,
            features::adblock::commands::adblock_get,
            features::adblock::commands::adblock_set,
            features::adblock::commands::adblock_update_lists,
            features::adblock::commands::adblock_suggestions,
            features::adblock::commands::adblock_stats,
            features::adblock::commands::adblock_clear_stats,
            features::warp::commands::warp_get,
            features::warp::commands::warp_set_enabled,
            features::warp::commands::warp_register,
            features::warp::commands::warp_forget,
            features::gateway::commands::gateway_get,
            features::gateway::commands::gateway_set,
            features::gateway::commands::gateway_new_password,
            features::gateway::commands::gateway_set_transparent,
            features::multiwan::commands::multiwan_get,
            features::multiwan::commands::multiwan_set,
            platform::platform,
            app_update::app_update_check,
            app_update::app_update_install,
            app_update::app_update_settings,
            app_update::set_app_update_policy,
            app_update::app_restart,
            feedback::feedback_preview,
            feedback::feedback_send,
            commands::snapshot,
            commands::import_text,
            commands::new_profile,
            commands::save_profile,
            commands::duplicate_profile,
            commands::set_favorite,
            commands::set_group,
            commands::profile_link,
            commands::profile_qr,
            commands::set_auto,
            commands::test_all,
            commands::set_routing,
            commands::set_reliability,
            commands::repair_system_proxy,
            networks::set_network_settings,
            networks::current_network,
            commands::restore_network,
            commands::unblock_internet,
            commands::rule_providers,
            commands::rule_sets_status,
            commands::download_rule_sets,
            commands::delete_rule_sets,
            commands::root_service_installed,
            commands::install_root_service,
            commands::uninstall_root_service,
            commands::add_subscription,
            commands::edit_subscription,
            commands::refresh_subscription,
            commands::installed_apps,
            commands::app_icon,
            commands::delete_profiles,
            backup::export_backup,
            backup::restore_backup,
            commands::remove_subscription,
            commands::run_diagnostics,
            commands::run_speed_test,
            commands::cancel_speed_test,
            commands::connections_list,
            commands::close_connection,
            commands::close_all_connections,
            usage::commands::usage_report,
            usage::commands::usage_top,
            usage::commands::usage_export,
            usage::commands::usage_get_settings,
            usage::commands::usage_set_settings,
            usage::commands::usage_quota,
            usage::commands::usage_reset,
            usage::commands::usage_clear_details,
            usage::caps::caps_list,
            usage::caps::cap_set,
            usage::caps::cap_remove,
            usage::caps::cap_block,
            usage::caps::cap_not_now,
            usage::caps::cap_unblock,
            usage::commands::latency_history,
            commands::delete_profile,
            commands::select_profile,
            commands::set_mode,
            commands::trust_key,
            commands::clear_logs,
            commands::crash_log,
            commands::clear_crash_log,
            commands::connect,
            commands::disconnect,
            commands::ping_profile,
            commands::preview_import,
            commands::probe_server,
            commands::test_connection,
            commands::exit_ip,
            commands::rename_profile,
            commands::update_settings,
            commands::set_launch_at_login,
            commands::open_main_window,
            commands::hide_tray,
            commands::notify_os,
            commands::quit_app,
            core::commands::core_status,
            core::commands::core_check,
            core::commands::core_use,
            core::commands::core_remove,
            repair::repair_service,
            diagnostics_bundle::diagnostics_export,
            core::commands::core_rollback,
            core::commands::core_remove_old,
            core::commands::set_core_channel,
            core::commands::core_set_active,
            core::commands::set_core_update_policy,
            core::commands::core_install_background,
            downloads::download_cancel,
            core::commands::core_brew_upgrade,
        ])
        .build(tauri::generate_context!())
        .expect("error while building tauri application");

    #[cfg(target_os = "macos")]
    app.set_activation_policy(tauri::ActivationPolicy::Accessory);

    app.run(|app, event| match event {
        tauri::RunEvent::ExitRequested { api, code: None, .. } => api.prevent_exit(),
        tauri::RunEvent::ExitRequested { code, .. } => applog::info(format!("exit requested (code {code:?})")),
        tauri::RunEvent::Exit => {
            appnap::release();
            if let Some(state) = app.try_state::<AppState>() {
                applog::clean_exit(&state.paths.data_dir());
            }
        }
        _ => {}
    });
}

fn auto_connect(app: &tauri::AppHandle) {
    let state = app.state::<AppState>();
    let wanted = {
        let store = state.store.lock().unwrap();
        store.settings().auto_connect && store.active_profile().is_some()
    };
    if wanted {
        let app = app.clone();
        tauri::async_runtime::spawn(async move {
            if let Err(error) = session::connect(&app).await {
                if !error.is_cancelled() {
                    notify::send(&app, "Connection failed", &error.to_string());
                }
            }
        });
    }
}

fn register_deep_links(app: &tauri::AppHandle) {
    #[cfg(all(windows, debug_assertions))]
    let _ = app.deep_link().register_all();
    let handle = app.clone();
    app.deep_link().on_open_url(move |event| {
        for url in event.urls() {
            deeplink::handle(&handle, url.as_str());
        }
    });
}

/// Tells the user when the saved servers could not be read and were set aside.
fn warn_if_data_was_recovered(app: &tauri::AppHandle) {
    let state = app.state::<AppState>();
    let (recovered, unreadable) = {
        let mut store = state.store.lock().unwrap();
        (store.take_recovery(), store.unreadable_count())
    };
    if unreadable > 0 {
        applog::warn(format!("{unreadable} saved server(s) use something this version does not know and are kept untouched"));
        notify::send(
            app,
            "Some servers are hidden",
            &format!("{unreadable} saved server{} use something this version does not understand. They are kept safe and return when you update.", if unreadable == 1 { "" } else { "s" }),
        );
    }
    if let Some(path) = recovered {
        notify::send(
            app,
            "Saved servers could not be read",
            &format!("The file was kept as {} so it can be recovered.", path.display()),
        );
    }
}
