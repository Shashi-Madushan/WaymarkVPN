//! Makes the proxy dial through several network links and use whichever is fastest.

use serde_json::{json, Value};

use super::settings::{valid_interface, MultiWanSettings};
use crate::app_config::urls::CONNECTION_PROBE;

fn find_outbound<'a>(config: &'a Value, tag: &str) -> Option<&'a Value> {
    config["outbounds"].as_array()?.iter().find(|o| o["tag"] == tag)
}

/// The server the proxy group is set to use: its default, or its first member.
fn current_server(config: &Value) -> Option<String> {
    let group = find_outbound(config, "proxy")?;
    let from_default = group["default"].as_str();
    from_default.or_else(|| group["outbounds"].as_array()?.first()?.as_str()).map(str::to_string)
}

/// Replaces the `proxy` group with one copy of the current server per chosen link. Returns whether it did.
pub fn apply(config: &mut Value, settings: &MultiWanSettings) -> bool {
    let links: Vec<&str> = settings.chosen().into_iter().filter(|l| valid_interface(l)).collect();
    if !settings.enabled || links.is_empty() {
        return false;
    }
    let Some(tag) = current_server(config) else { return false };
    let Some(server) = find_outbound(config, &tag).filter(|o| o["type"] != "wireguard").cloned() else { return false };
    let copies: Vec<Value> = links
        .iter()
        .map(|link| {
            let mut copy = server.clone();
            copy["tag"] = json!(format!("{tag}@{link}"));
            copy["bind_interface"] = json!(link);
            copy
        })
        .collect();
    let tags: Vec<Value> = copies.iter().map(|c| c["tag"].clone()).collect();
    let Some(outbounds) = config["outbounds"].as_array_mut() else { return false };
    outbounds.retain(|o| o["tag"] != "proxy");
    outbounds.extend(copies);
    outbounds.push(json!({ "type": "urltest", "tag": "proxy", "outbounds": tags, "url": CONNECTION_PROBE, "interval": "1m", "tolerance": 50 }));
    true
}
