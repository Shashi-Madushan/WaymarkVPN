//! Puts WARP behind the proxy: the WireGuard link to Cloudflare travels through the VPN server, and
//! websites then see a Cloudflare address instead of the server's.

use serde_json::{json, Value};

use super::settings::{Account, WarpSettings};

pub const TAG: &str = "warp";

fn endpoint(account: &Account) -> Value {
    let mut addresses = vec![format!("{}/32", account.address_v4)];
    if !account.address_v6.is_empty() {
        addresses.push(format!("{}/128", account.address_v6));
    }
    json!({
        "type": "wireguard",
        "tag": TAG,
        "system": false,
        "mtu": 1280,
        "address": addresses,
        "private_key": account.private_key,
        "detour": "proxy",
        "peers": [{
            "address": account.endpoint,
            "port": account.port,
            "public_key": account.peer_public_key,
            "allowed_ips": ["0.0.0.0/0", "::/0"],
            "reserved": account.reserved,
        }],
    })
}

/// Sends everything that would leave through `proxy` through WARP instead.
fn redirect(route: &mut Value) {
    if route["final"] == "proxy" {
        route["final"] = json!(TAG);
    }
    for rule in route["rules"].as_array_mut().into_iter().flatten() {
        if rule["outbound"] == "proxy" {
            rule["outbound"] = json!(TAG);
        }
    }
}

/// Adds WARP when it is on and set up. Returns whether it did.
pub fn apply(config: &mut Value, settings: &WarpSettings) -> bool {
    let Some(account) = settings.account.as_ref().filter(|_| settings.enabled) else { return false };
    if config["endpoints"].is_null() {
        config["endpoints"] = json!([]);
    }
    if let Some(endpoints) = config["endpoints"].as_array_mut() {
        endpoints.push(endpoint(account));
    }
    redirect(&mut config["route"]);
    true
}
