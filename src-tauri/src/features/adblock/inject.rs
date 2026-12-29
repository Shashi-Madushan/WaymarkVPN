//! Adds the blocker to a finished sing-box config: two DNS/route rule layers and the sinks they point at.

use std::path::PathBuf;

use serde_json::{json, Value};

use super::settings::AdblockSettings;

const DNS_TAG: &str = "adblock-dns";
const SINK_TAG: &str = "adblock-sink";

/// Everything the blocker needs to write into a config.
pub struct Plan {
    pub settings: AdblockSettings,
    /// Lists that are on disk, as `(tag, file)`.
    pub lists: Vec<(String, PathBuf)>,
    pub dns_port: u16,
    pub connection_port: u16,
}

/// One rule that matches when all `parts` do.
fn all_of(mut parts: Vec<Value>) -> Value {
    if parts.len() == 1 {
        return parts.remove(0);
    }
    json!({ "type": "logical", "mode": "and", "rules": parts })
}

/// What to block, as one or two matchers, each skipping the names that are allowed.
fn matchers(plan: &Plan) -> Vec<Value> {
    let mut found = Vec::new();
    if !plan.lists.is_empty() {
        found.push(json!({ "rule_set": plan.lists.iter().map(|(tag, _)| tag).collect::<Vec<_>>() }));
    }
    if !plan.settings.custom_block.is_empty() {
        found.push(json!({ "domain_suffix": plan.settings.custom_block }));
    }
    if !plan.settings.regex.is_empty() {
        found.push(json!({ "domain_regex": plan.settings.regex }));
    }
    found
}

fn with_exceptions(matcher: Value, extra: Option<Value>, allow: &[String]) -> Value {
    let mut parts = vec![matcher];
    parts.extend(extra);
    if !allow.is_empty() {
        parts.push(json!({ "domain_suffix": allow, "invert": true }));
    }
    all_of(parts)
}

fn with_action(mut rule: Value, fields: Value) -> Value {
    if let (Some(rule), Some(fields)) = (rule.as_object_mut(), fields.as_object()) {
        rule.extend(fields.clone());
    }
    rule
}

/// Names that systems ask for to find out whether they may send lookups around the network's own DNS. Saying no
/// keeps them with the blocker; Pi-hole does the same. They are Firefox's check before it turns on its own
/// secure DNS, iCloud Private Relay's entry points, and the upgrade of this connection's DNS to an encrypted one.
const BYPASS_NAMES: [&str; 3] = ["use-application-dns.net", "mask.icloud.com", "mask-h2.icloud.com"];
const BYPASS_UPGRADE: &str = "resolver.arpa";

fn bypass_rules(plan: &Plan) -> Vec<Value> {
    if !plan.settings.block_bypass {
        return Vec::new();
    }
    [(json!({ "domain": BYPASS_NAMES }), "NXDOMAIN"), (json!({ "domain_suffix": [BYPASS_UPGRADE] }), "NOERROR")]
        .into_iter()
        .map(|(names, answer)| with_action(with_exceptions(names, None, &plan.settings.allow), json!({ "action": "predefined", "rcode": answer })))
        .collect()
}

pub fn dns_rules(plan: &Plan) -> Vec<Value> {
    let blocked = matchers(plan)
        .into_iter()
        .map(|m| with_action(with_exceptions(m, None, &plan.settings.allow), json!({ "action": "route", "server": DNS_TAG })));
    bypass_rules(plan).into_iter().chain(blocked).collect()
}

pub fn route_rules(plan: &Plan) -> Vec<Value> {
    let tcp = json!({ "network": ["tcp"] });
    let mut rules = Vec::new();
    for m in matchers(plan) {
        rules.push(with_action(with_exceptions(m.clone(), Some(tcp.clone()), &plan.settings.allow), json!({ "action": "route", "outbound": SINK_TAG })));
        rules.push(with_action(with_exceptions(m, None, &plan.settings.allow), json!({ "action": "reject" })));
    }
    rules
}

fn array<'a>(config: &'a mut Value, path: &[&str]) -> Option<&'a mut Vec<Value>> {
    let mut at = config;
    for (i, name) in path.iter().enumerate() {
        if at.get(*name).is_none() {
            at[*name] = if i + 1 == path.len() { json!([]) } else { json!({}) };
        }
        at = at.get_mut(*name)?;
    }
    at.as_array_mut()
}

/// Writes the blocker into `config`. Does nothing when no list is on disk and the user added no names.
pub fn apply(config: &mut Value, plan: &Plan) {
    if !plan.settings.enabled || matchers(plan).is_empty() || (!plan.settings.dns_layer && !plan.settings.connection_layer) {
        return;
    }
    if let Some(sets) = array(config, &["route", "rule_set"]) {
        sets.extend(plan.lists.iter().map(|(tag, path)| json!({ "type": "local", "tag": tag, "format": "binary", "path": path })));
    }
    if plan.settings.dns_layer {
        if let Some(servers) = array(config, &["dns", "servers"]) {
            servers.push(json!({ "type": "udp", "tag": DNS_TAG, "server": "127.0.0.1", "server_port": plan.dns_port }));
        }
        if let Some(rules) = array(config, &["dns", "rules"]) {
            rules.splice(0..0, dns_rules(plan));
        }
    }
    if plan.settings.connection_layer {
        if let Some(outbounds) = array(config, &["outbounds"]) {
            outbounds.push(json!({ "type": "socks", "tag": SINK_TAG, "server": "127.0.0.1", "server_port": plan.connection_port, "version": "5" }));
        }
        if let Some(rules) = array(config, &["route", "rules"]) {
            let at = rules.iter().position(|r| r["action"] == "hijack-dns").map_or(0, |i| i + 1);
            rules.splice(at..at, route_rules(plan));
        }
    }
}
