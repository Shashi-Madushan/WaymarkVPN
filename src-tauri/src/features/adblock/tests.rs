use chrono::NaiveDate;
use serde_json::json;

use super::inject::{self, Plan};
use super::settings::{normalize_domain, validate, AdblockSettings};
use super::sink::{answer, parse_question};
use super::stats::{Layer, Stats};

fn plan(settings: AdblockSettings) -> Plan {
    Plan { settings, lists: Vec::new(), dns_port: 28053, connection_port: 28054 }
}

fn query(name: &str, kind: u16) -> Vec<u8> {
    let mut packet = vec![0x12, 0x34, 0x01, 0x00, 0, 1, 0, 0, 0, 0, 0, 0];
    for label in name.split('.') {
        packet.push(label.len() as u8);
        packet.extend_from_slice(label.as_bytes());
    }
    packet.extend_from_slice(&[0]);
    packet.extend_from_slice(&kind.to_be_bytes());
    packet.extend_from_slice(&[0, 1]);
    packet
}

#[test]
fn names_are_tidied() {
    assert_eq!(normalize_domain("https://Ads.Example.com/x?y=1").as_deref(), Some("ads.example.com"));
    assert_eq!(normalize_domain("*.tracker.net").as_deref(), Some("tracker.net"));
    assert_eq!(normalize_domain("host.com:8080").as_deref(), Some("host.com"));
    assert_eq!(normalize_domain("bad name"), None);
    assert_eq!(normalize_domain("a..b"), None);
    assert_eq!(normalize_domain(""), None);
}

#[test]
fn validation_dedupes_and_rejects() {
    let ok = validate(AdblockSettings { custom_block: vec!["A.com".into(), "a.com".into(), " ".into()], ..Default::default() }).unwrap();
    assert_eq!(ok.custom_block, vec!["a.com"]);
    assert!(validate(AdblockSettings { allow: vec!["not a site".into()], ..Default::default() }).is_err());
}

#[test]
fn dns_sink_answers_empty_address() {
    let packet = query("ads.example.com", 1);
    let question = parse_question(&packet).unwrap();
    assert_eq!(question.name, "ads.example.com");
    let reply = answer(&packet, &question, Default::default());
    assert_eq!(&reply[..2], &[0x12, 0x34]);
    assert_eq!(&reply[6..8], &[0, 1], "one answer");
    assert_eq!(&reply[reply.len() - 4..], &[0, 0, 0, 0]);
    let other = query("ads.example.com", 65);
    let reply = answer(&other, &parse_question(&other).unwrap(), Default::default());
    assert_eq!(&reply[6..8], &[0, 0], "no answer for other kinds");
}

#[test]
fn dns_sink_ignores_junk() {
    assert!(parse_question(&[1, 2, 3]).is_none());
    let mut response = query("a.com", 1);
    response[2] |= 0x80;
    assert!(parse_question(&response).is_none());
    let mut cut = query("a.com", 1);
    cut.truncate(15);
    assert!(parse_question(&cut).is_none());
}

#[test]
fn injects_both_layers_in_the_right_places() {
    let settings = AdblockSettings { enabled: true, custom_block: vec!["ads.example.com".into()], allow: vec!["ok.example.com".into()], ..Default::default() };
    let mut config = json!({
        "dns": { "servers": [{ "type": "local", "tag": "local" }], "final": "local" },
        "outbounds": [{ "type": "direct", "tag": "direct" }],
        "route": { "rules": [{ "action": "sniff" }, { "protocol": "dns", "action": "hijack-dns" }, { "ip_is_private": true, "outbound": "direct" }] },
    });
    inject::apply(&mut config, &plan(settings));
    assert_eq!(config["dns"]["servers"][1]["tag"], "adblock-dns");
    assert_eq!(config["dns"]["rules"][0]["type"], "logical");
    assert_eq!(config["outbounds"][1]["tag"], "adblock-sink");
    let rules = config["route"]["rules"].as_array().unwrap();
    assert_eq!(rules[1]["action"], "hijack-dns");
    assert_eq!(rules[2]["outbound"], "adblock-sink");
    assert_eq!(rules[3]["action"], "reject");
    assert_eq!(rules[4]["ip_is_private"], true, "the other rules keep their order");
}

#[test]
fn disabled_or_empty_changes_nothing() {
    let before = json!({ "route": { "rules": [] } });
    let mut off = before.clone();
    inject::apply(&mut off, &plan(AdblockSettings { custom_block: vec!["a.com".into()], ..Default::default() }));
    assert_eq!(off, before);
    let mut nothing = before.clone();
    inject::apply(&mut nothing, &plan(AdblockSettings { enabled: true, ..Default::default() }));
    assert_eq!(nothing, before, "no list and no custom names means nothing to block");
}

#[test]
fn counts_by_day_week_and_month() {
    let dir = std::env::temp_dir().join(format!("adblock-stats-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let stats = Stats::open(dir.join("s.json"));
    let day = |d: u32| NaiveDate::from_ymd_opt(2026, 12, d).unwrap();
    stats.record_on(day(18), Layer::Dns, "a.com", 1);
    stats.record_on(day(18), Layer::Connection, "a.com", 2);
    stats.record_on(day(15), Layer::Dns, "b.com", 3);
    stats.record_on(day(1), Layer::Dns, "c.com", 4);
    let summary = stats.summary_on(day(18));
    assert_eq!((summary.today.dns, summary.today.connection), (1, 1));
    assert_eq!(summary.week.dns, 2);
    assert_eq!(summary.month.dns, 3);
    assert_eq!(summary.top[0].domain, "a.com");
    assert_eq!(summary.recent[0].domain, "c.com", "newest first");
    assert_eq!(summary.days.len(), 30);
    stats.save();
    let reopened = Stats::open(dir.join("s.json")).summary_on(day(18));
    assert_eq!(reopened.total.dns, 3);
    assert!(reopened.recent.is_empty(), "recent blocks are not kept on disk");
    let _ = std::fs::remove_dir_all(dir);
}

fn free_port() -> u16 {
    std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port()
}

/// Runs the real sing-box with the blocker injected and checks that both layers block and count.
#[test]
fn real_sing_box_blocks_and_counts() {
    use std::io::Write;
    use std::net::UdpSocket;
    use std::process::{Command, Stdio};
    use std::sync::Arc;

    let Ok(binary) = crate::core::locate(&crate::app_config::SING_BOX) else { return };
    let dir = std::env::temp_dir().join(format!("adblock-e2e-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let stats = Arc::new(Stats::open(dir.join("stats.json")));
    let sinks = tauri::async_runtime::block_on(super::sink::Sinks::start(stats.clone(), Default::default())).unwrap();
    let (mixed, dns_in) = (free_port(), free_port());
    let settings = AdblockSettings { enabled: true, custom_block: vec!["blocked.test".into()], allow: vec!["fine.blocked.test".into()], ..Default::default() };
    let mut config = json!({
        "log": { "level": "warn" },
        "dns": { "servers": [{ "type": "local", "tag": "local" }], "final": "local" },
        "inbounds": [
            { "type": "mixed", "tag": "m", "listen": "127.0.0.1", "listen_port": mixed },
            { "type": "direct", "tag": "d", "listen": "127.0.0.1", "listen_port": dns_in, "network": "udp" },
        ],
        "outbounds": [{ "type": "direct", "tag": "direct" }],
        "route": { "rules": [{ "action": "sniff" }, { "protocol": "dns", "action": "hijack-dns" }], "final": "direct", "default_domain_resolver": "local" },
    });
    inject::apply(&mut config, &Plan { settings, lists: Vec::new(), dns_port: sinks.dns_port, connection_port: sinks.connection_port });
    let path = dir.join("config.json");
    std::fs::File::create(&path).unwrap().write_all(&serde_json::to_vec(&config).unwrap()).unwrap();
    crate::singbox::check(&binary, &path).unwrap();

    let mut engine = Command::new(&binary).args(["run", "-c"]).arg(&path).stdout(Stdio::null()).stderr(Stdio::null()).spawn().unwrap();
    std::thread::sleep(std::time::Duration::from_millis(1500));

    let socket = UdpSocket::bind("127.0.0.1:0").unwrap();
    socket.set_read_timeout(Some(std::time::Duration::from_secs(3))).unwrap();
    socket.send_to(&query("ads.blocked.test", 1), ("127.0.0.1", dns_in)).unwrap();
    let mut reply = [0u8; 512];
    let len = socket.recv(&mut reply).unwrap();
    assert_eq!(&reply[len - 4..len], &[0, 0, 0, 0], "a blocked name resolves to the empty address");

    let proxy = format!("socks5h://127.0.0.1:{mixed}");
    let fetch = |url: &str| Command::new("curl").args(["-s", "-m", "4", "-x", &proxy, url, "-o", "/dev/null", "-w", "%{http_code}"]).output().map(|o| String::from_utf8_lossy(&o.stdout).to_string());
    if let Ok(code) = fetch("http://ads.blocked.test/") {
        assert_eq!(code, "000", "a blocked connection never gets an answer");
    }
    std::thread::sleep(std::time::Duration::from_millis(300));
    let _ = engine.kill();
    let _ = engine.wait();

    let summary = stats.summary();
    assert_eq!(summary.today.dns, 1, "one blocked lookup");
    assert!(summary.today.connection >= 1, "one blocked connection");
    assert_eq!(summary.top[0].domain, "ads.blocked.test");
    let _ = std::fs::remove_dir_all(dir);
}

/// Downloads the real starter lists with the app's own downloader and blocks with them. Needs the internet: run with `--ignored`.
#[test]
#[ignore]
fn real_lists_download_and_block_ads_but_not_normal_sites() {
    use std::io::Write;
    use std::net::UdpSocket;
    use std::process::{Command, Stdio};
    use std::sync::Arc;

    let Ok(binary) = crate::core::locate(&crate::app_config::SING_BOX) else { return };
    let dir = std::env::temp_dir().join(format!("adblock-real-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let settings = AdblockSettings { enabled: true, ..Default::default() };
    let layout = super::gravity::Layout { cache: dir.join("cache"), rule_sets: dir.join("rule-sets") };
    let (built, failed) = tauri::async_runtime::block_on(super::gravity::build(&layout, &binary, &settings, None, super::gravity::Fetch::Due)).unwrap();
    assert!(failed.is_empty(), "downloads failed: {failed:?}");
    assert!(built.unwrap().names > 100_000);

    let stats = Arc::new(Stats::open(dir.join("stats.json")));
    let sinks = tauri::async_runtime::block_on(super::sink::Sinks::start(stats.clone(), Default::default())).unwrap();
    let (mixed, dns_in) = (free_port(), free_port());
    let mut config = json!({
        "log": { "level": "warn" },
        "dns": { "servers": [{ "type": "local", "tag": "local" }], "final": "local" },
        "inbounds": [
            { "type": "mixed", "tag": "m", "listen": "127.0.0.1", "listen_port": mixed },
            { "type": "direct", "tag": "d", "listen": "127.0.0.1", "listen_port": dns_in, "network": "udp" },
        ],
        "outbounds": [{ "type": "direct", "tag": "direct" }],
        "route": { "rules": [{ "action": "sniff" }, { "protocol": "dns", "action": "hijack-dns" }], "final": "direct", "default_domain_resolver": "local" },
    });
    inject::apply(&mut config, &Plan { settings, lists: vec![(super::gravity::TAG.into(), layout.compiled())], dns_port: sinks.dns_port, connection_port: sinks.connection_port });
    let path = dir.join("config.json");
    std::fs::File::create(&path).unwrap().write_all(&serde_json::to_vec(&config).unwrap()).unwrap();
    crate::singbox::check(&binary, &path).unwrap();
    let mut engine = Command::new(&binary).args(["run", "-c"]).arg(&path).stdout(Stdio::null()).stderr(Stdio::null()).spawn().unwrap();
    std::thread::sleep(std::time::Duration::from_millis(2500));

    let socket = UdpSocket::bind("127.0.0.1:0").unwrap();
    socket.set_read_timeout(Some(std::time::Duration::from_secs(5))).unwrap();
    let lookup = |name: &str| -> Vec<u8> {
        socket.send_to(&query(name, 1), ("127.0.0.1", dns_in)).unwrap();
        let mut reply = [0u8; 512];
        let len = socket.recv(&mut reply).unwrap_or(0);
        reply[..len].to_vec()
    };
    let blocked = ["ads.mopub.com", "googleads.g.doubleclick.net", "app-measurement.com", "criteo.com", "taboola.com", "pixel.adsafeprotected.com"];
    let empty = |reply: &[u8]| reply.len() > 4 && reply[reply.len() - 4..] == [0, 0, 0, 0];
    let missed: Vec<_> = blocked.iter().filter(|name| !empty(&lookup(name))).collect();
    let wrongly: Vec<_> = ["example.com", "github.com", "wikipedia.org"].into_iter().filter(|name| empty(&lookup(name))).collect();
    let _ = engine.kill();
    let _ = engine.wait();
    assert!(missed.is_empty(), "ads that got through: {missed:?}");
    assert!(wrongly.is_empty(), "normal sites that were blocked: {wrongly:?}");
    assert_eq!(stats.summary().today.dns, blocked.len() as u64);
    let _ = std::fs::remove_dir_all(dir);
}
