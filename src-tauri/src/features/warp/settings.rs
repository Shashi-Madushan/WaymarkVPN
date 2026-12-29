use serde::{Deserialize, Serialize};

/// A Cloudflare WARP identity made by the one-click setup.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Account {
    pub private_key: String,
    pub peer_public_key: String,
    pub address_v4: String,
    pub address_v6: String,
    /// The three bytes Cloudflare uses to recognise the device.
    pub reserved: [u8; 3],
    pub endpoint: String,
    pub port: u16,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct WarpSettings {
    pub enabled: bool,
    pub account: Option<Account>,
}
