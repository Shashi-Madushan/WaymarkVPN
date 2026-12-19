//! Ad blocker: two layers of blocking (DNS answers and connections) with counts of what was stopped.
//!
//! The blocker adds rules to the sing-box config at connect time (`inject`), and two small local
//! servers (`sink`) receive what the rules block, so `stats` can count every block.

mod capture;
pub mod commands;
mod gravity;
mod inject;
mod parse;
mod settings;
mod sink;
mod sniff;
mod stats;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_blocking;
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
    capture: capture::Capture,
    /// The engine's own lookups were pinned to the Mac's real DNS in the running config, so pointing the Mac at the tunnel is safe.
    pinned: std::sync::atomic::AtomicBool,
}

impl Adblock {
    pub fn open(paths: &AppPaths) -> Self {
        let dir = paths.data_dir();
        Self {
            settings: JsonFile::open(dir.join("adblock.json")),
            stats: Arc::new(Stats::open(dir.join("adblock-stats.json"))),
            sinks: Mutex::new(None),
            capture: capture::Capture::new(paths.dns_file()),
            pinned: std::sync::atomic::AtomicBool::new(false),
        }
    }

    pub fn settings(&self) -> AdblockSettings {
        self.settings.get().with_starters()
    }

    /// Whether the running tunnel has the blocker in it.
    pub fn active(&self) -> bool {
        self.sinks.lock().unwrap_or_else(|p| p.into_inner()).is_some()
    }

    /// Compiles the lists already saved (it never waits on the network), starts the sinks and writes the blocker into `config`. Failures leave the config as it was.
    pub async fn apply(&self, paths: &AppPaths, config: &mut Value, binary: &std::path::Path, proxy: Option<String>, tun: bool) {
        self.stop();
        let settings = self.settings();
        if !settings.enabled {
            return;
        }
        let layout = Self::layout(paths);
        let mut available = Vec::new();
        match gravity::build(&layout, binary, &settings, proxy.as_deref(), gravity::Fetch::Saved).await {
            Ok((Some(_), failed)) => {
                if !failed.is_empty() {
                    crate::applog::info(format!("ad blocker: no saved copy yet of {}", failed.join(", ")));
                }
                available.push((gravity::TAG.to_string(), layout.compiled()));
            }
            Ok((None, _)) => {}
            // Not downloaded yet: an earlier build (or an empty list) stands in, and the refresh after connecting replaces it.
            Err(_) => match gravity::ensure_compiled(&layout, binary) {
                Ok(()) => available.push((gravity::TAG.to_string(), layout.compiled())),
                Err(error) => crate::applog::warn(format!("ad blocker: block lists skipped ({error})")),
            },
        }
        let sinks = match Sinks::start(self.stats.clone(), settings.block_mode).await {
            Ok(sinks) => sinks,
            Err(error) => return crate::applog::warn(format!("ad blocker: could not start ({error})")),
        };
        let plan = inject::Plan { settings, lists: available, dns_port: sinks.dns_port, connection_port: sinks.connection_port };
        inject::apply(config, &plan);
        if capture::wanted(&plan.settings, tun) {
            match capture::system_resolver() {
                Some(resolver) if capture::pin_local(config, &resolver) => self.pinned.store(true, std::sync::atomic::Ordering::SeqCst),
                _ => crate::applog::warn("ad blocker: could not find this Mac's DNS server, so lookups are not sent through the tunnel"),
            }
        }
        *self.sinks.lock().unwrap_or_else(|p| p.into_inner()) = Some(sinks);
    }

    /// Asks the root helper to point this Mac's lookups at the tunnel (or to put them back).
    /// Only when the engine's own lookups were pinned first: otherwise the tunnel would wait on itself.
    pub fn sync_dns(&self, tun_run: bool) {
        let pinned = self.pinned.load(std::sync::atomic::Ordering::SeqCst);
        self.capture.set(pinned && capture::wanted(&self.settings(), tun_run));
    }

    pub fn layout(paths: &AppPaths) -> gravity::Layout {
        gravity::Layout { cache: paths.data_dir().join("adblock-lists"), rule_sets: paths.rule_sets_dir() }
    }

    pub fn stop(&self) {
        self.pinned.store(false, std::sync::atomic::Ordering::SeqCst);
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
