//! All features on at once, through the real config builder and the real `sing-box check`.

use std::path::Path;

use serde_json::json;

use crate::config::{build, ConfigInput, Mode, DEFAULT_CLASH_PORT, DEFAULT_MIXED_PORT};
use crate::settings::{LogLevel, RoutingSettings};

use super::adblock::AdblockSettings;
use super::gateway::GatewaySettings;
use super::multiwan::MultiWanSettings;
use super::warp::WarpSettings;

#[test]
fn every_feature_together_passes_singbox_check() {
    let Ok(binary) = crate::core::locate(&crate::app_config::SING_BOX) else { return };
    let link = "vless://11111111-2222-4333-8444-555555555555@example.com:443?security=tls&sni=sni.example.com&fp=chrome&alpn=h2";
    let mut profile = crate::profile::parse_many(link).0.remove(0);
    profile.id = "1".into();
    let profiles = vec![profile];
    let routing = RoutingSettings::default();
    for mode in [Mode::Tun, Mode::Proxy] {
        let mut config = build(&ConfigInput {
            profiles: &profiles, active_id: Some("1"), auto: false, mode, routing: &routing,
            log_path: Path::new("/tmp/log"), log_level: LogLevel::default(), mixed_port: DEFAULT_MIXED_PORT, clash_port: DEFAULT_CLASH_PORT,
            rule_sets_dir: Path::new("/tmp/none"), secret: "s", proxy_password: None,
        })
        .unwrap();
        let key = "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=";
        let warp = WarpSettings {
            enabled: true,
            account: Some(super::warp::Account { private_key: key.into(), peer_public_key: key.into(), address_v4: "172.16.0.2".into(), address_v6: "2606:4700:110::2".into(), reserved: [1, 2, 3], endpoint: "162.159.192.1".into(), port: 2408 }),
        };
        let wan = MultiWanSettings { enabled: true, links: vec![super::multiwan::Link { interface: "en0".into(), enabled: true }, super::multiwan::Link { interface: "en1".into(), enabled: true }] };
        let gateway = GatewaySettings { enabled: true, port: 2088, password: "pw".into(), ..Default::default() };
        assert!(super::multiwan::apply_with(&mut config, &wan));
        assert!(super::warp::apply_with(&mut config, &warp));
        assert!(super::gateway::apply_with(&mut config, &gateway));
        let blocker = AdblockSettings { enabled: true, custom_block: vec!["ads.example.com".into()], allow: vec!["ok.example.com".into()], ..Default::default() };
        super::adblock::apply_with(&mut config, &blocker, 28053, 28054);
        assert_eq!(config["route"]["final"], "warp");
        let path = std::env::temp_dir().join(format!("waymark-features-{mode:?}-{}.json", std::process::id()));
        std::fs::write(&path, serde_json::to_vec_pretty(&config).unwrap()).unwrap();
        crate::singbox::check(&binary, &path).unwrap_or_else(|e| panic!("{e}\n{}", serde_json::to_string_pretty(&json!(config)).unwrap()));
        let _ = std::fs::remove_file(path);
    }
}
