//! Phone gateway: lets phones and other devices on the same network use this computer's VPN.

mod addresses;
pub mod commands;
mod inject;
mod settings;
#[cfg(test)]
mod tests;

use serde_json::Value;

use crate::features::jsonfile::JsonFile;
use crate::paths::AppPaths;
pub use settings::GatewaySettings;

pub struct Gateway {
    settings: JsonFile<GatewaySettings>,
}

impl Gateway {
    pub fn open(paths: &AppPaths) -> Self {
        Self { settings: JsonFile::open(paths.data_dir().join("gateway.json")) }
    }

    pub fn settings(&self) -> GatewaySettings {
        self.settings.get()
    }

    pub fn save(&self, settings: GatewaySettings) -> crate::error::Result<()> {
        self.settings.set(settings)
    }

    pub fn apply(&self, config: &mut Value) -> bool {
        inject::apply(config, &self.settings())
    }
}

#[cfg(test)]
pub fn apply_with(config: &mut Value, settings: &GatewaySettings) -> bool {
    inject::apply(config, settings)
}
