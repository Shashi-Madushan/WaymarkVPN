//! Sends this Mac's name lookups into the tunnel, so the first blocking layer sees them.
//!
//! A Mac that uses its router for DNS reaches the router directly, so the tunnel never sees those lookups
//! and the blocker never gets to answer them. While this is on, the root helper (`runner/helper.sh`) sets
//! every network service's DNS to the tunnel's own address and puts the old settings back when the run
//! ends. This module only writes or removes the request file; the helper decides what is safe to do.

use std::path::PathBuf;

use super::settings::AdblockSettings;

pub const REQUEST: &str = "tunnel\n";

pub struct Capture {
    file: PathBuf,
}

impl Capture {
    pub fn new(file: PathBuf) -> Self {
        Self { file }
    }

    pub fn set(&self, on: bool) {
        if on {
            let _ = crate::fsutil::write_private_atomic(&self.file, REQUEST.as_bytes());
        } else {
            let _ = std::fs::remove_file(&self.file);
        }
    }
}

/// Only a full-system (TUN) run on macOS has a tunnel address to point at, and only the blocker's name layer needs it.
pub fn wanted(settings: &AdblockSettings, tun: bool) -> bool {
    cfg!(target_os = "macos") && tun && settings.enabled && settings.dns_layer && settings.capture_dns
}

/// The IPv4 DNS servers named in `scutil --dns` output, in order, once each. The tunnel's own addresses and loopback
/// are skipped: after an earlier run that did not end cleanly they could be all that is left.
pub fn parse_resolvers(text: &str) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    for line in text.lines() {
        let Some((key, value)) = line.split_once(" : ") else { continue };
        if !key.trim().starts_with("nameserver[") {
            continue;
        }
        let address = value.trim();
        let Ok(ip) = address.parse::<std::net::Ipv4Addr>() else { continue };
        if ip.is_loopback() || ip.is_unspecified() || ip.octets()[..2] == [172, 19] || found.iter().any(|f| f == address) {
            continue;
        }
        found.push(address.to_string());
    }
    found
}

/// The DNS server this Mac uses right now, before the helper changes anything.
pub fn system_resolver() -> Option<String> {
    let output = std::process::Command::new("/usr/sbin/scutil").arg("--dns").output().ok()?;
    parse_resolvers(&String::from_utf8_lossy(&output.stdout)).into_iter().next()
}

/// Makes the engine's own lookups (its server's name, rule lists' hosts) ask `resolver` directly. Without this they
/// would use the system's DNS, which is about to be the tunnel itself, and the tunnel could never find its server.
pub fn pin_local(config: &mut serde_json::Value, resolver: &str) -> bool {
    let Some(servers) = config.pointer_mut("/dns/servers").and_then(|v| v.as_array_mut()) else { return false };
    let Some(local) = servers.iter_mut().find(|server| server["tag"] == "local") else { return false };
    *local = serde_json::json!({ "type": "udp", "tag": "local", "server": resolver });
    true
}
