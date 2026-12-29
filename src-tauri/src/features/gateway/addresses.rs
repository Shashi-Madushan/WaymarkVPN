//! The addresses phones can reach this computer on.

use serde::Serialize;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Address {
    pub label: String,
    pub interface: String,
    pub ip: String,
}

/// Whether this is the network Internet Sharing makes for the phones it serves.
pub fn is_sharing(address: &Address) -> bool {
    address.interface.starts_with("bridge")
}

fn is_private(ip: &str) -> bool {
    ip.parse::<std::net::Ipv4Addr>().is_ok_and(|v4| v4.is_private())
}

/// Reads `ifconfig` output: every private IPv4 address and the interface it belongs to.
pub fn parse_ifconfig(text: &str) -> Vec<Address> {
    let mut found = Vec::new();
    let mut interface = "";
    for line in text.lines() {
        if !line.starts_with([' ', '\t']) {
            interface = line.split(':').next().unwrap_or("");
        } else if let Some(rest) = line.trim().strip_prefix("inet ") {
            let ip = rest.split_whitespace().next().unwrap_or("");
            if is_private(ip) && !interface.starts_with("utun") {
                // A computer that shares its connection gives it a "bridge" network of its own.
                let label = if interface.starts_with("bridge") { "Hotspot (Internet Sharing)" } else { "Local network" };
                found.push(Address { label: label.into(), interface: interface.into(), ip: ip.into() });
            }
        }
    }
    found
}

#[cfg(unix)]
pub fn list() -> Vec<Address> {
    let output = std::process::Command::new("/sbin/ifconfig").output();
    output.map(|o| parse_ifconfig(&String::from_utf8_lossy(&o.stdout))).unwrap_or_default()
}

/// The address the PC uses to reach the internet. Nothing is sent: connecting a UDP socket only picks a route.
#[cfg(windows)]
pub fn list() -> Vec<Address> {
    let local = std::net::UdpSocket::bind("0.0.0.0:0").and_then(|s| s.connect("192.0.2.1:9").map(|_| s)).and_then(|s| s.local_addr());
    local.ok().map(|a| a.ip().to_string()).filter(|ip| is_private(ip)).map(|ip| vec![Address { label: "Local network".into(), interface: String::new(), ip }]).unwrap_or_default()
}
