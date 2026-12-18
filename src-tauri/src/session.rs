use std::sync::atomic::Ordering;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager};
use tokio::time::sleep;

use crate::config::{self, ConfigInput, Mode};
use crate::error::{AppError, Result};
use crate::profile::Profile;
use crate::state::AppState;
use crate::usage::collector::spawn_connection_poll;
use crate::error::ErrorInfo;
use crate::health::{self, Health, Reason};
use crate::{applog, clash, core, crashlog, net, notify, reliability, runner, traffic};

const READY_ATTEMPTS: u32 = 60;
const STOP_ATTEMPTS: u32 = 40;
const PORT_WAIT_WINDOW: Duration = Duration::from_secs(60);
const POLL_INTERVAL: Duration = Duration::from_millis(250);
const DROP_GRACE: Duration = Duration::from_millis(1500);
const CANCEL_POLL: Duration = Duration::from_millis(100);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum State {
    Disconnected,
    Connecting,
    Connected,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Status {
    pub state: State,
    pub mode: Mode,
    pub since: Option<u64>,
    pub error: Option<String>,
    /// Whether the tunnel carries traffic; only meaningful while connected.
    #[serde(default)]
    pub health: Health,
    #[serde(default)]
    pub reason: Option<Reason>,
    #[serde(default)]
    pub latency_ms: Option<u64>,
    /// Why the last attempt to connect failed, described for people.
    #[serde(default)]
    pub failure: Option<ErrorInfo>,
    /// The port of the local proxy while connected; people point apps at it in Proxy Only mode.
    #[serde(default)]
    pub proxy_port: Option<u16>,
    #[serde(default)]
    pub blocked: bool,
    #[serde(default)]
    pub disconnecting: bool,
    #[serde(default)]
    pub system_proxy: crate::sysproxy::SystemProxyState,
}

impl Status {
    pub fn disconnected(mode: Mode) -> Self {
        Self { state: State::Disconnected, mode, since: None, error: None, health: Health::Idle, reason: None, latency_ms: None, failure: None, proxy_port: None, blocked: false, disconnecting: false, system_proxy: Default::default() }
    }
}

pub async fn connect(app: &AppHandle) -> Result<()> {
    let state = app.state::<AppState>();
    let mode = {
        let store = state.store.lock().unwrap();
        if store.profiles().is_empty() {
            return Err(AppError::Invalid("add a profile first".into()));
        }
        store.mode()
    };

    begin(app, mode)?;
    crate::usage::caps::rollover_all(app);
    applog::info(format!("connect: starting ({mode:?})"));
    let secret = uuid::Uuid::new_v4().to_string();
    *state.clash_secret.lock().unwrap() = Some(secret.clone());

    match launch(app, mode, &secret).await {
        Ok(pid) => {
            *state.pid.lock().unwrap() = Some(pid);
            update(app, |s| {
                s.state = State::Connected;
                s.since = Some(now_secs());
                s.health = Health::Verifying;
                s.proxy_port = Some(config::mixed_port());
            });
            applog::info(format!("connect: up, supervisor pid {pid}"));
            crate::sysproxy::spawn_sync(app.clone());
            watch(app.clone(), pid);
            traffic::spawn(app.clone(), pid, secret);
            spawn_connection_poll(app.clone(), pid);
            health::spawn_monitor(app.clone(), pid);
            if mode == Mode::Tun && state.store.lock().unwrap().reliability().kill_switch {
                spawn_allow_list_refresh(app.clone(), pid);
            }
            if state.cancel_connect.swap(false, Ordering::SeqCst) {
                let _ = disconnect(app).await;
                return Err(AppError::Cancelled);
            }
            Ok(())
        }
        Err(error) if error.is_cancelled() => {
            applog::info("connect: cancelled by the user");
            *state.clash_secret.lock().unwrap() = None;
            note_stop(&state);
            let _ = runner::request_stop(&state.paths);
            update(app, |s| *s = Status::disconnected(mode));
            Err(error)
        }
        Err(error) => {
            applog::warn(format!("connect: failed: {error}"));
            *state.clash_secret.lock().unwrap() = None;
            note_stop(&state);
            let _ = end_run(app, mode, Ending::Failed);
            if !state.reconnecting.load(Ordering::SeqCst) {
                crate::sysproxy::restore_now(app).await;
            }
            update(app, |s| *s = Status { error: Some(error.to_string()), failure: Some(error.info()), ..Status::disconnected(mode) });
            Err(error)
        }
    }
}

/// What a request to disconnect should do right now.
#[derive(Debug, PartialEq, Eq)]
enum Plan {
    /// The connection is still starting: tell it to stop at its next step.
    Cancel,
    /// Stop the running connection.
    Stop(u32),
    /// A stop is already under way: wait for it instead of starting a second one.
    WaitForStop,
    Nothing,
}

fn disconnect_plan(state: State, pid: Option<u32>, disconnecting: bool) -> Plan {
    match (state, pid) {
        (State::Connecting, _) => Plan::Cancel,
        (State::Connected, Some(_)) if disconnecting => Plan::WaitForStop,
        (_, Some(pid)) => Plan::Stop(pid),
        (_, None) => Plan::Nothing,
    }
}

async fn until_cancelled<T>(cancel: &std::sync::atomic::AtomicBool, work: impl std::future::Future<Output = T>) -> Result<T> {
    tokio::select! {
        value = work => Ok(value),
        () = async { while !cancel.load(Ordering::SeqCst) { sleep(CANCEL_POLL).await } } => Err(AppError::Cancelled),
    }
}

/// Notes that sing-box was just asked to stop, so the next connect can wait for its port.
fn note_stop(state: &AppState) {
    *state.stop_requested_at.lock().unwrap() = Some(Instant::now());
}

/// Ends the connection if the user cancelled it; called between the steps of starting one.
fn check_cancelled(app: &AppHandle) -> Result<()> {
    if app.state::<AppState>().cancel_connect.load(Ordering::SeqCst) {
        return Err(AppError::Cancelled);
    }
    Ok(())
}

pub fn signal_tunnel(app: &AppHandle, healthy: bool) {
    let state = app.state::<AppState>();
    let kill_switch = state.store.lock().unwrap().reliability().kill_switch;
    let mode = state.status.lock().unwrap().mode;
    if !kill_switch || mode != Mode::Tun {
        return;
    }
    let _ = if healthy { runner::signal_ready(&state.paths) } else { runner::signal_block(&state.paths) };
}

fn spawn_allow_list_refresh(app: AppHandle, pid: u32) {
    tauri::async_runtime::spawn(async move {
        loop {
            sleep(crate::allowlist::REFRESH_EVERY).await;
            let state = app.state::<AppState>();
            if *state.pid.lock().unwrap() != Some(pid) {
                return;
            }
            crate::allowlist::refresh(&state.paths, None, !state.blocked.load(Ordering::SeqCst)).await;
        }
    });
}

/// Why a run is being ended, which decides whether the kill-switch block stays up.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ending {
    /// The user disconnected, cancelled or quit: traffic is released.
    UserStop,
    /// A connect attempt failed.
    Failed,
    /// The tunnel is being restarted because it died or stopped carrying traffic.
    Restart,
}

pub fn holds_block(ending: Ending, kill_switch: bool, mode: Mode, reconnecting: bool) -> bool {
    kill_switch
        && mode == Mode::Tun
        && match ending {
            Ending::UserStop => false,
            Ending::Failed => reconnecting,
            Ending::Restart => true,
        }
}

fn end_run(app: &AppHandle, mode: Mode, ending: Ending) -> Result<()> {
    let state = app.state::<AppState>();
    let kill_switch = state.store.lock().unwrap().reliability().kill_switch;
    if holds_block(ending, kill_switch, mode, state.reconnecting.load(Ordering::SeqCst)) {
        runner::request_down(&state.paths)
    } else {
        runner::request_stop(&state.paths)
    }
}

pub async fn disconnect(app: &AppHandle) -> Result<()> {
    stop_with(app, Ending::UserStop).await
}

/// Ends the connection for a restart: the kill-switch block, if on, stays up until the next run.
pub async fn disconnect_for_restart(app: &AppHandle) -> Result<()> {
    stop_with(app, Ending::Restart).await
}

async fn stop_with(app: &AppHandle, ending: Ending) -> Result<()> {
    let state = app.state::<AppState>();
    let (connection, disconnecting) = {
        let status = state.status.lock().unwrap();
        (status.state, status.disconnecting)
    };
    let running = *state.pid.lock().unwrap();
    let pid = match disconnect_plan(connection, running, disconnecting) {
        Plan::Nothing => return Ok(()),
        Plan::Cancel => {
            applog::info("disconnect: cancelling a connection that is still starting");
            state.cancel_connect.store(true, Ordering::SeqCst);
            return Ok(());
        }
        Plan::WaitForStop => {
            for _ in 0..STOP_ATTEMPTS {
                if state.status.lock().unwrap().state == State::Disconnected {
                    break;
                }
                sleep(POLL_INTERVAL).await;
            }
            return Ok(());
        }
        Plan::Stop(pid) => pid,
    };

    applog::info(format!("disconnect: stopping supervisor pid {pid}"));
    state.stopping.store(true, Ordering::SeqCst);
    note_stop(&state);
    let mode = state.status.lock().unwrap().mode;
    end_run(app, mode, ending)?;
    update(app, |s| s.disconnecting = true);
    for _ in 0..STOP_ATTEMPTS {
        if !runner::is_alive(pid) {
            break;
        }
        sleep(POLL_INTERVAL).await;
    }
    finish(app, pid);
    if ending != Ending::Restart {
        crate::sysproxy::restore_now(app).await;
    }
    Ok(())
}

/// Called when sing-box stopped answering while its supervisor is still alive.
pub async fn tunnel_lost(app: &AppHandle, pid: u32) {
    sleep(DROP_GRACE).await;
    let state = app.state::<AppState>();
    if *state.pid.lock().unwrap() != Some(pid) || state.stopping.load(Ordering::SeqCst) {
        return;
    }
    let reconnect = state.store.lock().unwrap().reliability().auto_reconnect;
    applog::warn(format!("tunnel lost (pid {pid}): disconnecting, auto-reconnect {reconnect}"));
    let reason = "The tunnel stopped answering while sing-box was still running.";
    crashlog::record(&state.paths.data_dir(), "tunnel lost", reason, &format!("auto-reconnect: {reconnect}\nlast error: {}", state.logs.last_error().unwrap_or_default()));
    notify::send(app, "VPN tunnel dropped", &format!("{reason} {}", if reconnect { "Reconnecting…" } else { "It was disconnected." }));
    let _ = if reconnect { disconnect_for_restart(app).await } else { disconnect(app).await };
    if reconnect {
        reliability::spawn_reconnect(app.clone());
    }
}

fn begin(app: &AppHandle, mode: Mode) -> Result<()> {
    let state = app.state::<AppState>();
    let mut status = state.status.lock().unwrap();
    if status.state != State::Disconnected {
        return Err(AppError::Busy);
    }
    state.stopping.store(false, Ordering::SeqCst);
    state.cancel_connect.store(false, Ordering::SeqCst);
    *status = Status { state: State::Connecting, system_proxy: crate::sysproxy::current(&state), ..Status::disconnected(mode) };
    let _ = app.emit("status", status.clone());
    Ok(())
}

async fn launch(app: &AppHandle, mode: Mode, secret: &str) -> Result<u32> {
    let state = app.state::<AppState>();
    let paths = &state.paths;

    let (spec, core_settings) = {
        let mut store = state.store.lock().unwrap();
        let spec = store.active_core();
        let mut settings = store.core_settings();
        if core::apply_pending(&mut settings, paths, spec) {
            let _ = store.set_core_settings(settings.clone());
        }
        (spec, settings)
    };
    let (binary, source) = core::resolve(paths, spec, &core_settings)?;
    let engine_tags = core::inspect(spec, &binary, source).ok().map(|info| info.tags);
    if let Some(chosen) = state.store.lock().unwrap().active_profile() {
        if let Some(feature) = crate::profile::missing_feature(chosen, engine_tags.as_deref()) {
            return Err(AppError::Invalid(crate::profile::missing_feature_message(chosen, feature)));
        }
    }
    check_cancelled(app)?;
    let just_stopped = state.stop_requested_at.lock().unwrap().is_some_and(|at| at.elapsed() < PORT_WAIT_WINDOW);
    let ports = until_cancelled(&state.cancel_connect, net::choose_ports(just_stopped)).await??;
    if !ports.is_default() {
        applog::warn(format!("default ports are busy: using proxy port {} and controller port {}", ports.mixed, ports.clash));
        notify::send(app, "Using another local port", &format!("Port {} was busy, so the local proxy listens on {}.", config::DEFAULT_MIXED_PORT, ports.mixed));
    }
    config::set_ports(ports.mixed, ports.clash);
    let behind_block = state.blocked.load(Ordering::SeqCst);
    if !state.store.lock().unwrap().auto().enabled {
        let active = state.store.lock().unwrap().active_profile().cloned();
        if let Some(profile) = active {
            until_cancelled(&state.cancel_connect, health::preflight(&profile, behind_block)).await??;
        }
    }
    check_cancelled(app)?;
    state.logs.clear();
    paths.reset_runtime_files()?;

    let (profiles, active_id, auto_group, auto, routing, reliability, log_level) = {
        let store = state.store.lock().unwrap();
        let auto = store.auto();
        (
            store.profiles().to_vec(),
            store.active_id().map(str::to_string),
            auto.group.clone(),
            auto.enabled,
            store.routing(),
            store.reliability(),
            store.settings().log_level,
        )
    };
    let proxy_password = Some(reliability.proxy_password.clone()).filter(|p| reliability.proxy_auth && !p.is_empty());
    config::set_proxy_password(proxy_password.clone());
    if behind_block {
        applog::info("connect: the kill switch is blocking, so rule lists are not downloaded now");
    } else {
        until_cancelled(&state.cancel_connect, prepare_rule_sets(app, &routing)).await?;
    }
    check_cancelled(app)?;

    let candidates: Vec<Profile> = match (&auto_group, auto) {
        (Some(group), true) => profiles.iter().filter(|p| p.group.as_deref() == Some(group.as_str())).cloned().collect(),
        _ => profiles.clone(),
    };
    let nodes = if candidates.is_empty() { &profiles } else { &candidates };
    let (nodes, left_out) = crate::profile::usable_nodes(nodes, engine_tags.as_deref());
    if let Some(first) = left_out.first() {
        applog::warn(format!("connect: {} servers left out because this sing-box lacks a build feature they need", left_out.len()));
        if nodes.is_empty() {
            let feature = crate::profile::missing_feature(first, engine_tags.as_deref()).unwrap_or_default();
            return Err(AppError::Invalid(crate::profile::missing_feature_message(first, feature)));
        }
    }
    let nodes = &nodes;

    let mut config = config::build(&ConfigInput {
        profiles: nodes,
        active_id: active_id.as_deref(),
        auto,
        mode,
        routing: &routing,
        log_path: &paths.log_file(),
        log_level,
        mixed_port: ports.mixed,
        clash_port: ports.clash,
        rule_sets_dir: &paths.rule_sets_dir(),
        secret,
        proxy_password: proxy_password.as_deref(),
    })?;
    state.features.apply(paths, &mut config, mode, &binary).await;
    crate::fsutil::write_private_atomic(&paths.config_file(), &serde_json::to_vec_pretty(&config)?)?;
    crate::singbox::check(&binary, &paths.config_file())?;

    let kill_switch_ips = if reliability.kill_switch && mode == Mode::Tun {
        let targets = nodes.iter().map(|p| (p.server.clone(), p.port)).collect();
        Some(until_cancelled(&state.cancel_connect, crate::allowlist::refresh(paths, Some(targets), !behind_block)).await?)
    } else {
        None
    };
    check_cancelled(app)?;
    let pid = runner::start(paths, &binary, mode, kill_switch_ips, &state.cancel_connect).await?;
    wait_until_ready(app, pid).await?;

    if !auto {
        if let Some(id) = &active_id {
            let _ = clash::select_profile(app, id).await;
        }
    }
    check_cancelled(app)?;
    Ok(pid)
}

async fn prepare_rule_sets(app: &AppHandle, routing: &crate::settings::RoutingSettings) {
    let dir = app.state::<AppState>().paths.rule_sets_dir();
    let (missing, _) = crate::rulesets::plan(&dir, &crate::rulesets::wanted(routing), crate::rulesets::MAX_AGE);
    let missing = crate::rulesets::skip_recent_failures(missing);
    if missing.is_empty() {
        return;
    }
    applog::info(format!("downloading {} rule list(s) before connecting", missing.len()));
    let fetch = crate::rulesets::Fetch { provider: crate::rulesets::provider_of(routing), proxy: None };
    let failed = crate::rulesets::fetch_all(&dir, missing, &fetch).await;
    for (item, error) in &failed {
        applog::warn(format!("rule list {} left out: {error}", item.tag));
    }
    if !failed.is_empty() {
        let tags: Vec<String> = failed.into_iter().map(|(item, _)| item.tag).collect();
        notify::send(app, "Some lists were left out", &crate::rulesets::skipped_message(&tags));
    }
}

pub fn tunnel_proxy(app: &AppHandle) -> Option<String> {
    let connected = app.state::<AppState>().status.lock().unwrap().state == State::Connected;
    connected.then(config::proxy_url)
}

pub fn spawn_rule_set_refresh(app: AppHandle, pid: u32) {
    tauri::async_runtime::spawn(async move {
        let state = app.state::<AppState>();
        if *state.pid.lock().unwrap() != Some(pid) {
            return;
        }
        let routing = state.store.lock().unwrap().routing();
        let dir = state.paths.rule_sets_dir();
        let (missing, stale) = crate::rulesets::plan(&dir, &crate::rulesets::wanted(&routing), crate::rulesets::MAX_AGE);
        if missing.is_empty() && stale.is_empty() {
            return;
        }
        let Some(proxy) = tunnel_proxy(&app) else { return };
        let fetch = crate::rulesets::Fetch { provider: crate::rulesets::provider_of(&routing), proxy: Some(proxy) };
        let mut items = missing.clone();
        items.extend(stale);
        applog::info(format!("rule lists: fetching {} through the tunnel", items.len()));
        let failed = crate::rulesets::fetch_all(&dir, items, &fetch).await;
        let arrived: Vec<String> = missing.iter().filter(|m| failed.iter().all(|(f, _)| f.tag != m.tag)).map(|m| m.tag.clone()).collect();
        if !arrived.is_empty() {
            notify::send(&app, "Rule lists downloaded", &format!("{} downloaded through the tunnel. Reconnect to apply {}.", arrived.join(", "), if arrived.len() == 1 { "it" } else { "them" }));
        }
    });
}

async fn wait_until_ready(app: &AppHandle, pid: u32) -> Result<()> {
    let state = app.state::<AppState>();
    for _ in 0..READY_ATTEMPTS {
        check_cancelled(app)?;
        if !runner::is_alive(pid) {
            let reason = state.logs.last_error().unwrap_or_else(|| "sing-box exited unexpectedly".into());
            return Err(AppError::Launch(reason));
        }
        if net::proxy_port_open().await {
            return Ok(());
        }
        sleep(POLL_INTERVAL).await;
    }
    Err(AppError::Launch("sing-box did not start in time".into()))
}

fn watch(app: AppHandle, pid: u32) {
    tauri::async_runtime::spawn(async move {
        while runner::is_alive(pid) {
            sleep(Duration::from_secs(1)).await;
        }
        finish(&app, pid);
    });
}

fn finish(app: &AppHandle, pid: u32) {
    let state = app.state::<AppState>();
    {
        let mut current = state.pid.lock().unwrap();
        if *current != Some(pid) {
            return;
        }
        *current = None;
    }
    *state.clash_secret.lock().unwrap() = None;
    state.features.stop();

    let stopped_by_user = state.stopping.load(Ordering::SeqCst);
    let mut error = if stopped_by_user { None } else { state.logs.last_error() };
    let mut failure = None;
    applog::info(format!(
        "supervisor pid {pid} gone ({}){}",
        if stopped_by_user { "stopped by app" } else { "UNEXPECTED" },
        error.as_deref().map(|e| format!("; last sing-box error: {e}")).unwrap_or_default()
    ));
    let mut reason = String::new();
    if !stopped_by_user {
        let stderr = tail_of(&state.paths.stderr_log(), 15);
        applog::warn(format!("sing-box stderr tail:\n{stderr}"));
        reason = crashlog::summary(crashlog::exit_status(&stderr).as_deref(), error.as_deref());
        let recent: Vec<String> = state.logs.snapshot().iter().rev().filter(|l| l.level == crate::logs::Level::Error).take(5).map(|l| l.text.clone()).collect();
        crashlog::record(&state.paths.data_dir(), "sing-box stopped", &reason, &format!(
                "Last errors:\n{}\n\nstderr:\n{stderr}\n\nLast sing-box log lines:\n{}",
                recent.join("\n"),
                tail_of(&state.paths.active_log_file(), 40)
            ),
        );
        error = Some(reason.clone());
        failure = Some(ErrorInfo {
            code: "engineStopped".into(),
            title: "sing-box stopped unexpectedly".into(),
            detail: format!("{reason}. Details were saved to crashes.log."),
            action: Some("retry".into()),
        });
    }
    let mode = state.store.lock().unwrap().mode();
    update(app, |s| *s = Status { error, failure, ..Status::disconnected(mode) });
    traffic::reset(app);
    if state.store.lock().unwrap().settings().clear_logs {
        state.logs.clear();
        let active_log = state.paths.active_log_file();
        crate::logs::erase_files(&state.paths.log_file());
        if active_log != state.paths.log_file() {
            crate::logs::erase_files(&active_log);
        }
        applog::info("clear logs on disconnect: sing-box log files emptied");
    }

    if !stopped_by_user {
        notify::send(app, "VPN stopped unexpectedly", &reason);
        reliability::on_unexpected_exit(app);
    }
}

fn tail_of(path: &std::path::Path, count: usize) -> String {
    use std::io::{Read, Seek, SeekFrom};
    const WINDOW: u64 = 256 * 1024;
    let read = || -> std::io::Result<String> {
        let mut file = std::fs::File::open(path)?;
        let len = file.metadata()?.len();
        file.seek(SeekFrom::Start(len.saturating_sub(WINDOW)))?;
        let mut bytes = Vec::new();
        file.take(WINDOW).read_to_end(&mut bytes)?;
        Ok(String::from_utf8_lossy(&bytes).into_owned())
    };
    match read() {
        Ok(text) => {
            let lines: Vec<&str> = text.lines().collect();
            lines[lines.len().saturating_sub(count)..].join("\n")
        }
        Err(_) => "(no stderr log)".into(),
    }
}

pub(crate) fn update(app: &AppHandle, change: impl FnOnce(&mut Status)) {
    let state = app.state::<AppState>();
    let mut status = state.status.lock().unwrap();
    change(&mut status);
    status.blocked = state.blocked.load(Ordering::SeqCst);
    status.system_proxy = crate::sysproxy::current(&state);
    if status.state == State::Connected {
        crate::appnap::hold();
    } else {
        crate::appnap::release();
    }
    let _ = app.emit("status", status.clone());
}

fn now_secs() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

#[cfg(test)]
#[path = "tests/session.rs"]
mod tests;
