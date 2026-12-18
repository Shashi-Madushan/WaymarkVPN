//! Cloudflare WARP chaining.

pub mod commands;
mod inject;
mod register;
mod settings;
#[cfg(test)]
mod tests;

use serde_json::Value;

use crate::features::jsonfile::JsonFile;
use crate::paths::AppPaths;
pub use settings::WarpSettings;

pub struct Warp {
    settings: JsonFile<WarpSettings>,
}

impl Warp {
    pub fn open(paths: &AppPaths) -> Self {
        Self { settings: JsonFile::open(paths.data_dir().join("warp.json")) }
    }

    pub fn settings(&self) -> WarpSettings {
        self.settings.get()
    }

    pub fn save(&self, settings: WarpSettings) -> crate::error::Result<()> {
        self.settings.set(settings)
    }

    pub fn apply(&self, config: &mut Value) -> bool {
        inject::apply(config, &self.settings())
    }
}

#[cfg(test)]
pub use settings::Account;

/// Used by tests that build a config without the settings files.
#[cfg(test)]
pub fn apply_with(config: &mut Value, settings: &WarpSettings) -> bool {
    inject::apply(config, settings)
}
