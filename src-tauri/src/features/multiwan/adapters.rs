//! The network links this computer has: Wi-Fi, Ethernet, a phone shared by USB and so on.

use serde::Serialize;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Adapter {
    pub interface: String,
    /// What the system calls it, such as "Wi-Fi" or "iPhone USB".
    pub name: String,
    pub address: Option<String>,
    pub active: bool,
}

/// `networksetup -listallhardwareports`: a name and a device for each port.
pub fn parse_ports(text: &str) -> Vec<(String, String)> {
    let mut ports = Vec::new();
    let mut name = None;
    for line in text.lines() {
        if let Some(value) = line.strip_prefix("Hardware Port:") {
            name = Some(value.trim().to_string());
        } else if let (Some(device), Some(name)) = (line.strip_prefix("Device:"), name.take()) {
            ports.push((name, device.trim().to_string()));
        }
    }
    ports
}

/// The IPv4 address and whether the link is up, from `ifconfig <device>`.
pub fn parse_status(text: &str) -> (Option<String>, bool) {
    let address = text.lines().find_map(|l| l.trim().strip_prefix("inet ")).and_then(|r| r.split_whitespace().next()).map(str::to_string);
    let up = text.lines().any(|l| l.trim() == "status: active") && address.is_some();
    (address, up)
}

#[cfg(unix)]
pub fn list() -> Vec<Adapter> {
    let run = |program: &str, args: &[&str]| std::process::Command::new(program).args(args).output().map(|o| String::from_utf8_lossy(&o.stdout).to_string()).unwrap_or_default();
    parse_ports(&run("/usr/sbin/networksetup", &["-listallhardwareports"]))
        .into_iter()
        .filter(|(_, device)| super::settings::valid_interface(device))
        .map(|(name, interface)| {
            let (address, active) = parse_status(&run("/sbin/ifconfig", &[&interface]));
            Adapter { interface, name, address, active }
        })
        .filter(|a| a.address.is_some() || a.active)
        .collect()
}

/// Windows names interfaces differently; the manager is not offered there yet.
#[cfg(windows)]
pub fn list() -> Vec<Adapter> {
    Vec::new()
}
