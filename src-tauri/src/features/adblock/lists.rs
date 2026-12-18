//! The block lists on disk. They are the same `.srs` files the routing lists use, from the same source.

use std::path::Path;
use std::time::{Duration, SystemTime};

use serde::Serialize;

use super::inject::list_tag;
use super::settings::AdblockSettings;
use crate::rulesets::{self, Fetch, Wanted};
use crate::settings::RuleSetKind;

/// Lists older than this are fetched again.
const MAX_AGE: Duration = Duration::from_secs(3 * 24 * 3600);

pub fn wanted(settings: &AdblockSettings) -> Vec<Wanted> {
    settings.lists().iter().map(|name| Wanted { tag: format!("geosite-{name}"), kind: RuleSetKind::Geosite, name: (*name).into() }).collect()
}

fn label(name: &str) -> &'static str {
    match name {
        "category-ads-all" => "Advertising",
        "category-telemetry" => "Telemetry and analytics",
        "trackernetwork" => "Tracker networks",
        _ => "Block list",
    }
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ListInfo {
    pub name: String,
    pub label: String,
    pub present: bool,
    pub bytes: u64,
    pub modified: Option<u64>,
}

pub fn status(dir: &Path, settings: &AdblockSettings) -> Vec<ListInfo> {
    wanted(settings)
        .into_iter()
        .map(|item| {
            let meta = std::fs::metadata(item.path(dir)).ok().filter(|m| m.is_file() && m.len() > 0);
            ListInfo {
                label: label(&item.name).into(),
                present: meta.is_some(),
                bytes: meta.as_ref().map_or(0, |m| m.len()),
                modified: meta.and_then(|m| m.modified().ok()).and_then(|t| t.duration_since(SystemTime::UNIX_EPOCH).ok()).map(|d| d.as_secs()),
                name: item.name,
            }
        })
        .collect()
}

/// The lists that are on disk, ready for a config.
pub fn available(dir: &Path, settings: &AdblockSettings) -> Vec<(String, std::path::PathBuf)> {
    wanted(settings).into_iter().filter(|w| w.path(dir).is_file()).map(|w| (list_tag(&w.name), w.path(dir))).collect()
}

/// Downloads the lists that are missing or old (all of them with `force`), and returns the names that failed.
pub async fn ensure(dir: &Path, settings: &AdblockSettings, proxy: Option<String>, force: bool) -> Vec<String> {
    let items = wanted(settings);
    let (missing, stale) = rulesets::plan(dir, &items, if force { Duration::ZERO } else { MAX_AGE });
    let todo: Vec<Wanted> = missing.into_iter().chain(stale).collect();
    if todo.is_empty() {
        return Vec::new();
    }
    let Some(provider) = rulesets::builtin_providers().into_iter().next() else { return Vec::new() };
    rulesets::fetch_all(dir, todo, &Fetch { provider, proxy }).await.into_iter().map(|(item, _)| item.name).collect()
}
