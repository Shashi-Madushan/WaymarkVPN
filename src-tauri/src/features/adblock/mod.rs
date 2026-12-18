//! Ad blocker: two layers of blocking (DNS answers and connections) with counts of what was stopped.
//!
//! The blocker adds rules to the sing-box config at connect time (`inject`), and two small local
//! servers (`sink`) receive what the rules block, so `stats` can count every block.

pub mod commands;
mod gravity;
mod inject;
mod parse;
mod settings;
mod sink;
mod stats;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_gravity;

use std::sync::{Arc, Mutex};

use serde_json::Value;

use crate::features::jsonfile::JsonFile;
use crate::paths::AppPaths;
pub use settings::AdblockSettings;
use sink::Sinks;
use stats::Stats;

pub struct Adblock {
    settings: JsonFile<AdblockSettings>,
    stats: Arc<Stats>,
    sinks: Mutex<Option<Sinks>>,
}

impl Adblock {
    pub fn open(paths: &AppPaths) -> Self {
        let dir = paths.data_dir();
        Self {
            settings: JsonFile::open(dir.join("adblock.json")),
            stats: Arc::new(Stats::open(dir.join("adblock-stats.json"))),
            sinks: Mutex::new(None),
        }
    }

    pub fn settings(&self) -> AdblockSettings {
        self.settings.get()
    }

    /// Whether the running tunnel has the blocker in it.
    pub fn active(&self) -> bool {
        self.sinks.lock().unwrap_or_else(|p| p.into_inner()).is_some()
    }

    /// Fetches the lists, starts the sinks and writes the blocker into `config`. Failures leave the config as it was.
    pub async fn apply(&self, paths: &AppPaths, config: &mut Value, binary: &std::path::Path, proxy: Option<String>) {
        self.stop();
        let settings = self.settings();
        if !settings.enabled {
            return;
        }
        let layout = Self::layout(paths);
        let mut available = Vec::new();
        match gravity::build(&layout, binary, &settings, proxy.as_deref(), false).await {
            Ok((Some(_), failed)) => {
                if !failed.is_empty() {
                    crate::applog::warn(format!("ad blocker: could not download {}", failed.join(", ")));
                }
                available.push((gravity::TAG.to_string(), layout.compiled()));
            }
            Ok((None, _)) => {}
            Err(error) => crate::applog::warn(format!("ad blocker: block lists skipped ({error})")),
        }
        let sinks = match Sinks::start(self.stats.clone(), settings.block_mode).await {
            Ok(sinks) => sinks,
            Err(error) => return crate::applog::warn(format!("ad blocker: could not start ({error})")),
        };
        let plan = inject::Plan { settings, lists: available, dns_port: sinks.dns_port, connection_port: sinks.connection_port };
        inject::apply(config, &plan);
        *self.sinks.lock().unwrap_or_else(|p| p.into_inner()) = Some(sinks);
    }

    pub fn layout(paths: &AppPaths) -> gravity::Layout {
        gravity::Layout { cache: paths.data_dir().join("adblock-lists"), rule_sets: paths.rule_sets_dir() }
    }

    pub fn stop(&self) {
        self.sinks.lock().unwrap_or_else(|p| p.into_inner()).take();
        self.stats.save();
    }

    pub fn set_settings(&self, settings: AdblockSettings) -> crate::error::Result<()> {
        self.settings.set(settings)
    }

    pub fn summary(&self) -> stats::Summary {
        self.stats.summary()
    }

    pub fn clear_stats(&self) {
        self.stats.clear();
    }

    pub fn save_stats(&self) {
        self.stats.save();
    }
}

#[cfg(test)]
pub fn apply_with(config: &mut Value, settings: &AdblockSettings, dns_port: u16, connection_port: u16) {
    inject::apply(config, &inject::Plan { settings: settings.clone(), lists: Vec::new(), dns_port, connection_port });
}
