//! Optional network features. Each one keeps its own settings file and adds itself to the sing-box config
//! after the main builder has run, so none of them touches `config.rs`.

pub mod adblock;
pub mod gateway;
mod jsonfile;
pub mod multiwan;
pub mod warp;
#[cfg(test)]
mod tests;

use std::sync::atomic::{AtomicBool, Ordering};

use serde_json::Value;

use crate::paths::AppPaths;

pub struct Features {
    pub adblock: adblock::Adblock,
    pub warp: warp::Warp,
    pub gateway: gateway::Gateway,
    pub multiwan: multiwan::MultiWan,
    /// Which features are in the tunnel that is running now.
    warp_on: AtomicBool,
    gateway_on: AtomicBool,
    multiwan_on: AtomicBool,
}

impl Features {
    pub fn open(paths: &AppPaths) -> Self {
        Self {
            adblock: adblock::Adblock::open(paths),
            warp: warp::Warp::open(paths),
            gateway: gateway::Gateway::open(paths),
            multiwan: multiwan::MultiWan::open(paths),
            warp_on: AtomicBool::new(false),
            gateway_on: AtomicBool::new(false),
            multiwan_on: AtomicBool::new(false),
        }
    }

    pub fn warp_active(&self) -> bool {
        self.warp_on.load(Ordering::SeqCst)
    }

    pub fn gateway_active(&self) -> bool {
        self.gateway_on.load(Ordering::SeqCst)
    }

    pub fn multiwan_active(&self) -> bool {
        self.multiwan_on.load(Ordering::SeqCst)
    }

    /// Adds every enabled feature to a config that is about to be written.
    /// The links come first (they rebuild the `proxy` group), then WARP (which dials through it).
    pub async fn apply(&self, paths: &AppPaths, config: &mut Value, mode: crate::config::Mode, binary: &std::path::Path) {
        self.multiwan_on.store(self.multiwan.apply(config), Ordering::SeqCst);
        self.warp_on.store(self.warp.apply(config), Ordering::SeqCst);
        self.gateway_on.store(self.gateway.apply(config), Ordering::SeqCst);
        self.gateway.sync_hotspot(mode == crate::config::Mode::Tun);
        let tun = mode == crate::config::Mode::Tun;
        self.adblock.apply(paths, config, binary, None, tun).await;
        self.adblock.sync_dns(tun);
    }

    /// Called when the tunnel goes down.
    pub fn stop(&self) {
        self.adblock.stop();
        self.gateway.sync_hotspot(false);
        self.adblock.sync_dns(false);
        for flag in [&self.warp_on, &self.gateway_on, &self.multiwan_on] {
            flag.store(false, Ordering::SeqCst);
        }
    }
}

const SAVE_EVERY: std::time::Duration = std::time::Duration::from_secs(20);

/// Writes counters to disk now and then, so a crash loses little.
pub fn spawn_saver(app: tauri::AppHandle) {
    use tauri::Manager;
    tauri::async_runtime::spawn(async move {
        loop {
            tokio::time::sleep(SAVE_EVERY).await;
            app.state::<crate::state::AppState>().features.adblock.save_stats();
        }
    });
}
