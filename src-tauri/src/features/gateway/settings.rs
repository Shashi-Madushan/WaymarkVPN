use serde::{Deserialize, Serialize};

pub const USER: &str = "phone";
pub const DEFAULT_PORT: u16 = 2088;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct GatewaySettings {
    pub enabled: bool,
    pub port: u16,
    /// The login phones use. Made once, so a phone does not need setting up again.
    pub password: String,
    /// macOS: phones on the Mac's Internet Sharing network use the tunnel with no proxy settings.
    pub transparent: bool,
}

impl Default for GatewaySettings {
    fn default() -> Self {
        Self { enabled: false, port: DEFAULT_PORT, password: String::new(), transparent: false }
    }
}

pub fn new_password() -> String {
    uuid::Uuid::new_v4().simple().to_string()[..12].to_string()
}
