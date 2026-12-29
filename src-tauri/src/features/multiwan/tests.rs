use serde_json::json;

use super::adapters::{parse_ports, parse_status};
use super::inject;
use super::settings::{valid_interface, Link, MultiWanSettings};

fn config() -> serde_json::Value {
    json!({ "outbounds": [
        { "type": "vless", "tag": "node-1", "server": "a.example.com" },
        { "type": "selector", "tag": "proxy", "outbounds": ["node-1"], "default": "node-1" },
        { "type": "direct", "tag": "direct" },
    ] })
}

fn links(names: &[&str]) -> MultiWanSettings {
    MultiWanSettings { enabled: true, links: names.iter().map(|n| Link { interface: (*n).into(), enabled: true }).collect() }
}

#[test]
fn proxy_group_dials_through_each_link() {
    let mut config = config();
    assert!(inject::apply(&mut config, &links(&["en0", "en5"])));
    let outbounds = config["outbounds"].as_array().unwrap();
    let copy = outbounds.iter().find(|o| o["tag"] == "node-1@en5").unwrap();
    assert_eq!(copy["bind_interface"], "en5");
    assert_eq!(copy["server"], "a.example.com");
    // The server's own name now leads to a group over its copies; the `proxy` group is untouched.
    let group = outbounds.iter().find(|o| o["tag"] == "node-1").unwrap();
    assert_eq!(group["type"], "urltest");
    assert_eq!(group["outbounds"], json!(["node-1@en0", "node-1@en5"]));
    let proxy = outbounds.iter().find(|o| o["tag"] == "proxy").unwrap();
    assert_eq!(proxy["type"], "selector");
    assert_eq!(proxy["outbounds"], json!(["node-1"]));
    assert_eq!(outbounds.iter().filter(|o| o["tag"] == "node-1").count(), 1);
}

#[test]
fn unsafe_names_and_empty_choices_do_nothing() {
    let before = config();
    for settings in [links(&[]), links(&["en0; rm"]), MultiWanSettings { enabled: false, ..links(&["en0"]) }] {
        let mut config = before.clone();
        assert!(!inject::apply(&mut config, &settings));
        assert_eq!(config, before);
    }
    assert!(valid_interface("bridge100") && !valid_interface("") && !valid_interface("en 0"));
}

#[test]
fn reads_ports_and_status() {
    let ports = parse_ports("Hardware Port: Wi-Fi\nDevice: en0\nEthernet Address: aa\n\nHardware Port: iPhone USB\nDevice: en7\n");
    assert_eq!(ports, [("Wi-Fi".to_string(), "en0".to_string()), ("iPhone USB".to_string(), "en7".to_string())]);
    let (address, up) = parse_status("en0: flags=1\n\tinet 192.168.1.5 netmask 0xff\n\tstatus: active\n");
    assert_eq!((address.as_deref(), up), (Some("192.168.1.5"), true));
    assert_eq!(parse_status("en1: flags=1\n\tstatus: inactive\n"), (None, false));
}
