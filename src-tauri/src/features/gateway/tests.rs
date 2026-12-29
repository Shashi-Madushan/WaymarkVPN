use serde_json::json;

use super::addresses::parse_ifconfig;
use super::inject;
use super::settings::{new_password, GatewaySettings};

#[test]
fn adds_a_protected_lan_inbound() {
    let mut config = json!({ "inbounds": [{ "tag": "mixed-in" }] });
    let settings = GatewaySettings { enabled: true, port: 2088, password: "secret".into(), ..Default::default() };
    assert!(inject::apply(&mut config, &settings));
    assert_eq!(config["inbounds"][1]["listen"], "0.0.0.0");
    assert_eq!(config["inbounds"][1]["users"][0]["password"], "secret");
}

#[test]
fn never_opens_without_a_password() {
    let mut config = json!({ "inbounds": [] });
    assert!(!inject::apply(&mut config, &GatewaySettings { enabled: true, ..Default::default() }));
    assert!(!inject::apply(&mut config, &GatewaySettings { password: "x".into(), ..Default::default() }));
    assert_eq!(config["inbounds"].as_array().unwrap().len(), 0);
    assert_eq!(new_password().len(), 12);
}

#[test]
fn finds_lan_and_hotspot_addresses() {
    let text = "lo0: flags=8049<UP>\n\tinet 127.0.0.1 netmask 0xff000000\nen0: flags=8863<UP>\n\tinet 192.168.1.20 netmask 0xffffff00 broadcast 192.168.1.255\nbridge100: flags=8863<UP>\n\tinet 192.168.2.1 netmask 0xffffff00\nutun4: flags=8051<UP>\n\tinet 172.19.0.1 --> 172.19.0.1 netmask 0xfffffffc\nen5: flags=8863<UP>\n\tinet 8.8.8.8 netmask 0xff\n";
    let found = parse_ifconfig(text);
    let ips: Vec<&str> = found.iter().map(|a| a.ip.as_str()).collect();
    assert_eq!(ips, ["192.168.1.20", "192.168.2.1"]);
    assert_eq!(found[1].label, "Hotspot (Internet Sharing)");
}

#[test]
fn the_hotspot_needs_macos_tun_and_the_setting() {
    use super::hotspot::wanted;
    assert!(!wanted(false, true));
    assert!(!wanted(true, false), "a proxy-only run cannot carry the phones' traffic");
    assert_eq!(wanted(true, true), cfg!(target_os = "macos"));
}

#[test]
fn the_sharing_network_is_the_bridge() {
    let found = parse_ifconfig("bridge100: flags=1\n\tinet 192.168.2.1 netmask 0xff\nen0: flags=1\n\tinet 192.168.1.5 netmask 0xff\n");
    assert!(super::addresses::is_sharing(&found[0]));
    assert!(!super::addresses::is_sharing(&found[1]));
}
