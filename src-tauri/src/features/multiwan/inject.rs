//! Makes the proxy dial through several network links and use whichever is fastest.

use serde_json::{json, Value};

use super::settings::{valid_interface, MultiWanSettings};
use crate::app_config::urls::CONNECTION_PROBE;

fn find_outbound<'a>(config: &'a Value, tag: &str) -> Option<&'a Value> {
    config["outbounds"].as_array()?.iter().find(|o| o["tag"] == tag)
}

const GROUP_TYPES: [&str; 5] = ["selector", "urltest", "direct", "block", "wireguard"];

/// Gives each server in the `proxy` group one copy per chosen link, and puts a group named like the server
/// in its place that uses whichever copy is fastest. The `proxy` group itself is left alone, so choosing a
/// server and the automatic fastest-server mode work as before. Returns whether it changed anything.
pub fn apply(config: &mut Value, settings: &MultiWanSettings) -> bool {
    let links: Vec<&str> = settings.chosen().into_iter().filter(|l| valid_interface(l)).collect();
    if !settings.enabled || links.is_empty() {
        return false;
    }
    let members: Vec<String> = find_outbound(config, "proxy")
        .and_then(|g| g["outbounds"].as_array())
        .map(|a| a.iter().filter_map(|t| t.as_str().map(str::to_string)).collect())
        .unwrap_or_default();
    let mut replaced = false;
    for tag in members {
        let Some(server) = find_outbound(config, &tag).filter(|o| !GROUP_TYPES.contains(&o["type"].as_str().unwrap_or(""))).cloned() else { continue };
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
        let Some(outbounds) = config["outbounds"].as_array_mut() else { return replaced };
        outbounds.retain(|o| o["tag"] != tag.as_str());
        outbounds.extend(copies);
        outbounds.push(json!({ "type": "urltest", "tag": tag, "outbounds": tags, "url": CONNECTION_PROBE, "interval": "1m", "tolerance": 50 }));
        replaced = true;
    }
    replaced
}
