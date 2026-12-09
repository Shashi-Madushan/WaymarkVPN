use std::path::PathBuf;

use serde::Serialize;
use serde_json::Value;
use tauri::State;

use crate::error::{AppError, Result};
use crate::feedback::redact;
use crate::profile::Profile;
use crate::state::AppState;

/// How many lines of the sing-box log go into the bundle.
const LOG_TAIL_LINES: usize = 2000;
/// Config keys whose values are credentials, removed before the general redaction runs.
const SECRET_KEYS: [&str; 9] = ["secret", "password", "uuid", "private_key", "public_key", "pre_shared_key", "psk", "username", "auth_str"];

/// What the bundle is built from, gathered once so building is a pure function.
pub struct Material {
    pub app_log: String,
    pub singbox_log: String,
    pub config: Option<String>,
    pub versions: String,
    pub settings: String,
    pub profiles: Vec<Profile>,
    pub subscription_urls: Vec<String>,
    pub home: Option<String>,
}

/// The last `max` lines of `text`.
pub fn tail(text: &str, max: usize) -> String {
    let lines: Vec<&str> = text.lines().collect();
    lines[lines.len().saturating_sub(max)..].join("\n")
}

fn scrub_json(value: &mut Value) {
    match value {
        Value::Object(map) => {
            for (key, entry) in map.iter_mut() {
                if SECRET_KEYS.contains(&key.as_str()) && entry.is_string() {
                    *entry = Value::String("[removed]".into());
                } else {
                    scrub_json(entry);
                }
            }
        }
        Value::Array(items) => items.iter_mut().for_each(scrub_json),
        _ => {}
    }
}

pub fn hide_destinations(log: &str) -> String {
    const MARKERS: [(&str, &str); 3] = [("connection to ", "[destination]"), ("connection from ", "[source]"), ("dns: ", "[hidden]")];
    log.lines()
        .map(|line| {
            MARKERS
                .iter()
                .filter_map(|(marker, label)| line.find(marker).map(|at| (at + marker.len(), *label)))
                .min_by_key(|(end, _)| *end)
                .map_or_else(|| line.to_string(), |(end, label)| format!("{}{label}", &line[..end]))
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn hide_subscriptions(text: &str, urls: &[String]) -> String {
    let mut out = text.to_string();
    for url in urls.iter().filter(|u| u.trim().len() >= 8) {
        out = out.replace(url.trim(), "[subscription]");
    }
    out
}

fn clean(text: &str, material: &Material) -> String {
    redact(&hide_subscriptions(text, &material.subscription_urls), &material.profiles, material.home.as_deref())
}

fn clean_config(config: &str, material: &Material) -> String {
    match serde_json::from_str::<Value>(config) {
        Ok(mut value) => {
            scrub_json(&mut value);
            clean(&serde_json::to_string_pretty(&value).unwrap_or_default(), material)
        }
        Err(_) => "[the configuration could not be read]".into(),
    }
}

/// The short text copied to the clipboard.
pub fn summary(material: &Material) -> String {
    clean(&material.versions, material) + "\n" + &clean(&material.settings, material)
}

/// The zip's bytes: `README.txt`, `summary.txt`, `app.log`, `sing-box.log`, `config.json`.
pub fn build(material: &Material) -> Result<Vec<u8>> {
    let config = material.config.as_deref().map(|c| clean_config(c, material)).unwrap_or_else(|| "[no configuration yet]".into());
    let files: [(&str, String); 5] = [
        ("README.txt", "Waymark diagnostics. Server addresses, passwords, keys, user IDs, subscription links, the sites your connections went to and your home folder are replaced with placeholders. Nothing was sent anywhere; this file only exists on your device.\n".into()),
        ("summary.txt", summary(material)),
        ("app.log", clean(&material.app_log, material)),
        ("sing-box.log", clean(&hide_destinations(&tail(&material.singbox_log, LOG_TAIL_LINES)), material)),
        ("config.json", config),
    ];
    stored_zip(&files.iter().map(|(name, text)| (*name, text.as_bytes())).collect::<Vec<_>>())
}

pub fn stored_zip(files: &[(&str, &[u8])]) -> Result<Vec<u8>> {
    fn put16(out: &mut Vec<u8>, v: u16) {
        out.extend_from_slice(&v.to_le_bytes());
    }
    fn put32(out: &mut Vec<u8>, v: u32) {
        out.extend_from_slice(&v.to_le_bytes());
    }
    let mut out = Vec::new();
    let mut central = Vec::new();
    for (name, data) in files {
        let size = u32::try_from(data.len()).map_err(|_| AppError::Invalid("a diagnostics file is too large".into()))?;
        let mut crc = flate2::Crc::new();
        crc.update(data);
        let offset = u32::try_from(out.len()).map_err(|_| AppError::Invalid("the diagnostics bundle is too large".into()))?;
        for (width, value) in [(32, 0x0403_4b50u32), (16, 20), (16, 0), (16, 0), (16, 0), (16, 0x21)] {
            if width == 32 { put32(&mut out, value) } else { put16(&mut out, value as u16) }
        }
        put32(&mut out, crc.sum());
        put32(&mut out, size);
        put32(&mut out, size);
        put16(&mut out, name.len() as u16);
        put16(&mut out, 0);
        out.extend_from_slice(name.as_bytes());
        out.extend_from_slice(data);

        for (width, value) in [(32, 0x0201_4b50u32), (16, 20), (16, 20), (16, 0), (16, 0), (16, 0), (16, 0x21)] {
            if width == 32 { put32(&mut central, value) } else { put16(&mut central, value as u16) }
        }
        put32(&mut central, crc.sum());
        put32(&mut central, size);
        put32(&mut central, size);
        put16(&mut central, name.len() as u16);
        for _ in 0..4 {
            put16(&mut central, 0); // extra, comment, disk, internal attributes
        }
        put32(&mut central, 0); // external attributes
        put32(&mut central, offset);
        central.extend_from_slice(name.as_bytes());
    }
    let central_offset = out.len() as u32;
    let central_size = central.len() as u32;
    out.extend_from_slice(&central);
    put32(&mut out, 0x0605_4b50);
    put16(&mut out, 0);
    put16(&mut out, 0);
    put16(&mut out, files.len() as u16);
    put16(&mut out, files.len() as u16);
    put32(&mut out, central_size);
    put32(&mut out, central_offset);
    put16(&mut out, 0);
    Ok(out)
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Exported {
    pub path: String,
    pub summary: String,
}

fn read(path: PathBuf) -> String {
    String::from_utf8_lossy(&std::fs::read(path).unwrap_or_default()).into_owned()
}

fn gather(state: &AppState) -> Material {
    let store = state.store.lock().unwrap();
    let spec = store.active_core();
    let core_version = crate::core::resolve(&state.paths, spec, &store.core_settings())
        .ok()
        .and_then(|(path, source)| crate::core::inspect(spec, &path, source).ok())
        .map(|info| info.version)
        .unwrap_or_else(|| "none".into());
    let routing = store.routing();
    let reliability = store.reliability();
    let status = state.status.lock().unwrap().clone();
    let versions = format!(
        "app {} {}\n{} {} ({})\nengine {} {}\nstate {:?}, mode {:?}",
        crate::app_config::APP_NAME,
        crate::app_config::APP_VERSION,
        crate::device::OS_NAME,
        crate::device::os_version(),
        std::env::consts::ARCH,
        spec.id,
        core_version,
        status.state,
        status.mode,
    );
    let settings = format!(
        "servers {}, subscriptions {}\nrouting {:?}, {} rule(s), {} list(s), ipv6 {}, bypass lan {}\nkill switch {}, auto reconnect {}, watchdog {}",
        store.profiles().len(),
        store.subscriptions().len(),
        routing.mode,
        routing.rules.len(),
        routing.rule_sets.len(),
        routing.ipv6,
        routing.bypass_lan,
        reliability.kill_switch,
        reliability.auto_reconnect,
        reliability.watchdog,
    );
    Material {
        app_log: read(state.paths.data_dir().join("app.log")),
        singbox_log: read(state.paths.active_log_file()),
        config: std::fs::read_to_string(state.paths.config_file()).ok(),
        versions,
        settings,
        profiles: store.profiles().to_vec(),
        subscription_urls: store.subscriptions().iter().map(|s| s.url.clone()).collect(),
        home: home_dir(),
    }
}

fn home_dir() -> Option<String> {
    #[cfg(windows)]
    {
        std::env::var("USERPROFILE").or_else(|_| std::env::var("HOME")).ok()
    }
    #[cfg(not(windows))]
    {
        std::env::var("HOME").ok()
    }
}

/// Writes the bundle to the user's Downloads folder as `waymark-diagnostics-<time>.zip`.
#[tauri::command(async)]
pub fn diagnostics_export(app: tauri::AppHandle, state: State<AppState>) -> Result<Exported> {
    use tauri::Manager;
    let material = gather(&state);
    let bytes = build(&material)?;
    let dir = app.path().download_dir().map_err(|e| AppError::Launch(e.to_string()))?;
    std::fs::create_dir_all(&dir)?;
    let stamp = chrono::Local::now().format("%Y%m%d-%H%M%S");
    let path = dir.join(format!("waymark-diagnostics-{stamp}.zip"));
    crate::fsutil::write_private_atomic(&path, &bytes)?;
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let _ = std::process::Command::new("explorer.exe")
            .arg(format!("/select,{}", path.display()))
            .creation_flags(crate::runner::CREATE_NO_WINDOW)
            .spawn();
    }
    #[cfg(not(windows))]
    {
        let _ = std::process::Command::new("/usr/bin/open").arg("-R").arg(&path).spawn();
    }
    Ok(Exported { path: path.display().to_string(), summary: summary(&material) })
}

#[cfg(test)]
#[path = "tests/diagnostics_bundle.rs"]
mod tests;
