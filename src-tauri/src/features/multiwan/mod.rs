//! Multi-link: use more than one network link (Wi-Fi, Ethernet, a phone shared by USB) for the VPN connection.
//!
//! The engine picks the fastest link for each new connection and moves to another when one goes down.
//! It does not combine the speed of several links into one connection.

mod adapters;
pub mod commands;
mod inject;
mod settings;
#[cfg(test)]
mod tests;

use serde_json::Value;

use crate::features::jsonfile::JsonFile;
use crate::paths::AppPaths;
pub use settings::MultiWanSettings;

pub struct MultiWan {
    settings: JsonFile<MultiWanSettings>,
}

impl MultiWan {
    pub fn open(paths: &AppPaths) -> Self {
        Self { settings: JsonFile::open(paths.data_dir().join("multiwan.json")) }
    }

    pub fn settings(&self) -> MultiWanSettings {
        self.settings.get()
    }

    pub fn save(&self, settings: MultiWanSettings) -> crate::error::Result<()> {
        self.settings.set(settings)
    }

    pub fn apply(&self, config: &mut Value) -> bool {
        inject::apply(config, &self.settings())
    }
}

#[cfg(test)]
pub use settings::Link;

#[cfg(test)]
pub fn apply_with(config: &mut Value, settings: &MultiWanSettings) -> bool {
    inject::apply(config, settings)
}
