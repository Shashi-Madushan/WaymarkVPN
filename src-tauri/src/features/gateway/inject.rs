use serde_json::{json, Value};

use super::settings::{GatewaySettings, USER};

/// Adds a login-protected proxy that other devices on the network can use.
pub fn apply(config: &mut Value, settings: &GatewaySettings) -> bool {
    if !settings.enabled || settings.password.is_empty() {
        return false;
    }
    let inbound = json!({
        "type": "mixed", "tag": "gateway-in", "listen": "0.0.0.0", "listen_port": settings.port,
        "users": [{ "username": USER, "password": settings.password }],
    });
    match config["inbounds"].as_array_mut() {
        Some(inbounds) => inbounds.push(inbound),
        None => config["inbounds"] = json!([inbound]),
    }
    true
}
