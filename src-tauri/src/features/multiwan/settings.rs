use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Link {
    pub interface: String,
    pub enabled: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct MultiWanSettings {
    pub enabled: bool,
    pub links: Vec<Link>,
}

impl MultiWanSettings {
    /// The interfaces the user picked, in their order.
    pub fn chosen(&self) -> Vec<&str> {
        self.links.iter().filter(|l| l.enabled).map(|l| l.interface.as_str()).collect()
    }
}

/// An interface name from the system is letters and digits only (`en0`, `bridge100`); anything else is not passed to the engine.
pub fn valid_interface(name: &str) -> bool {
    !name.is_empty() && name.len() <= 15 && name.chars().all(|c| c.is_ascii_alphanumeric())
}
