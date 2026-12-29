use serde_json::json;

use super::inject;
use super::register::{account_from_reply, parse_keypair};
use super::settings::{Account, WarpSettings};

const REPLY: &str = r#"{"id":"x","config":{"client_id":"AQID","peers":[{"public_key":"PEERKEY=","endpoint":{"v4":"162.159.192.7:0","v6":"[2606::1]:0","host":"engage.cloudflareclient.com:2408"}}],"interface":{"addresses":{"v4":"172.16.0.2","v6":"2606:4700:110::2"}}}}"#;

#[test]
fn keypair_is_read_from_engine_output() {
    let (private, public) = parse_keypair("PrivateKey: abc=\nPublicKey: def=\n").unwrap();
    assert_eq!((private.as_str(), public.as_str()), ("abc=", "def="));
    assert!(parse_keypair("nothing").is_none());
}

#[test]
fn account_comes_from_cloudflare_answer() {
    let account = account_from_reply(REPLY.as_bytes(), "PRIV=").unwrap();
    assert_eq!(account.reserved, [1, 2, 3]);
    assert_eq!(account.endpoint, "162.159.192.7");
    assert_eq!(account.port, 2408);
    assert_eq!(account.address_v4, "172.16.0.2");
    assert!(account_from_reply(b"{}", "k").is_err());
    assert!(account_from_reply(REPLY.replace("AQID", "AQ==").as_bytes(), "k").is_err(), "the device id must be three bytes");
}

fn account() -> Account {
    account_from_reply(REPLY.as_bytes(), "PRIV=").unwrap()
}

#[test]
fn chains_warp_behind_the_proxy() {
    let mut config = json!({ "route": { "final": "proxy", "rules": [{ "outbound": "proxy" }, { "outbound": "direct" }] } });
    assert!(inject::apply(&mut config, &WarpSettings { enabled: true, account: Some(account()) }));
    assert_eq!(config["endpoints"][0]["detour"], "proxy");
    assert_eq!(config["endpoints"][0]["peers"][0]["reserved"], json!([1, 2, 3]));
    assert_eq!(config["route"]["final"], "warp");
    assert_eq!(config["route"]["rules"][0]["outbound"], "warp");
    assert_eq!(config["route"]["rules"][1]["outbound"], "direct", "direct stays direct");
}

#[test]
fn off_or_unregistered_changes_nothing() {
    let before = json!({ "route": { "final": "proxy" } });
    for settings in [WarpSettings { enabled: false, account: Some(account()) }, WarpSettings { enabled: true, account: None }] {
        let mut config = before.clone();
        assert!(!inject::apply(&mut config, &settings));
        assert_eq!(config, before);
    }
}
