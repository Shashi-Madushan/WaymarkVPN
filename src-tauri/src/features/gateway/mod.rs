//! Phone gateway: lets phones and other devices on the same network use this computer's VPN.

mod addresses;
pub mod commands;
mod hotspot;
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
    hotspot: hotspot::Hotspot,
}

impl Gateway {
    pub fn open(paths: &AppPaths) -> Self {
        Self { settings: JsonFile::open(paths.data_dir().join("gateway.json")), hotspot: hotspot::Hotspot::new(paths.hotspot_file()) }
    }

    pub fn settings(&self) -> GatewaySettings {
        self.settings.get()
    }

    pub fn save(&self, settings: GatewaySettings) -> crate::error::Result<()> {
        self.settings.set(settings)
    }

    /// Starts or stops the transparent hotspot to match the settings and whether a TUN run is up.
    pub fn sync_hotspot(&self, tun_run: bool) {
        self.hotspot.set(hotspot::wanted(self.settings().transparent, tun_run));
    }

    pub fn apply(&self, config: &mut Value) -> bool {
        inject::apply(config, &self.settings())
    }
}

#[cfg(test)]
pub fn apply_with(config: &mut Value, settings: &GatewaySettings) -> bool {
    inject::apply(config, settings)
}
