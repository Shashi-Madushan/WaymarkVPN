use std::collections::HashSet;
use std::io::Write;
use std::net::UdpSocket;
use std::process::{Command, Stdio};
use std::sync::Arc;

use serde_json::json;

use super::gravity::{self, Layout};
use super::inject::{self, Plan};
use super::parse::{parse, valid_name, without_covered};
use super::settings::{validate, AdblockSettings, BlockMode};
use super::sink::Sinks;
use super::stats::Stats;

#[test]
fn reads_hosts_plain_wildcard_and_adblock_lists() {
    let text = "# comment\n! comment\n[Adblock Plus 2.0]\n127.0.0.1 localhost\n0.0.0.0 ads.one.com # trailing\n::1 ip6-localhost\n0.0.0.0 TRACK.Two.COM\nthree.com\n*.four.com\n||five.com^\n||six.com^$third-party\n||seven.com/ads/*\n@@||five.com^\n/regex/\n0.0.0.0 0.0.0.0\n";
    let parsed = parse(text);
    let mut block: Vec<_> = parsed.block.iter().cloned().collect();
    block.sort();
    assert_eq!(block, ["ads.one.com", "five.com", "four.com", "three.com", "track.two.com"]);
    assert!(parsed.allow.contains("five.com"));
    assert!(!parsed.block.contains("six.com"), "a rule with options would block the whole name, so it is left out");
}

#[test]
fn names_are_checked() {
    assert!(valid_name("ads.example.com") && valid_name("a_b.example.co.uk"));
    for bad in ["localhost", "1.2.3.4", "-a.com", "a..com", "exa mple.com", "", "a.b.123"] {
        assert!(!valid_name(bad), "{bad}");
    }
}

#[test]
fn a_name_under_a_blocked_name_is_not_kept_twice() {
    let names: HashSet<String> = ["example.com", "ads.example.com", "x.ads.example.com", "other.org"].into_iter().map(String::from).collect();
    assert_eq!(without_covered(names), ["example.com", "other.org"]);
}

fn source(name: &str, url: &str) -> super::settings::ListSource {
    super::settings::ListSource { name: name.into(), url: url.into(), enabled: true }
}

#[test]
fn bad_patterns_and_addresses_are_refused() {
    assert!(validate(AdblockSettings { regex: vec!["(unclosed".into()], ..Default::default() }).is_err());
    assert!(validate(AdblockSettings { sources: vec![source("x", "http://insecure.example/list")], ..Default::default() }).is_err());
    assert!(validate(AdblockSettings { suggestions_url: "ftp://x.example/".into(), ..Default::default() }).is_err());
    assert!(validate(AdblockSettings { sources: vec![source("x", "https://example.com/list.txt")], regex: vec!["^ads[0-9]+\\.".into()], ..Default::default() }).is_ok());
}

#[test]
fn lists_are_the_users_to_edit() {
    let defaults = AdblockSettings::default();
    assert!(defaults.sources.len() >= 3 && defaults.sources.iter().all(|s| s.enabled), "a new install starts with some lists, as plain entries");
    let edited = validate(AdblockSettings {
        sources: vec![source("  ", "https://www.example.org/lists/hosts.txt?x=1 "), source("Same", "https://www.example.org/lists/hosts.txt?x=1"), source("Mine", "https://b.example/list")],
        refresh_days: 0,
        ..Default::default()
    })
    .unwrap();
    assert_eq!(edited.sources.len(), 2, "the same address is kept once");
    assert_eq!(edited.sources[0].name, "example.org/hosts.txt", "a missing name is made from the address");
    assert_eq!(edited.refresh_days, 1);
    let emptied = validate(AdblockSettings { sources: Vec::new(), ..Default::default() }).unwrap();
    assert!(emptied.sources.is_empty(), "removing every list is allowed");
}

#[test]
fn a_page_of_addresses_becomes_suggestions() {
    let found = gravity::parse_suggestions("https://a.example/hosts\nhttp://plain.example/x\nnot a link\nhttps://a.example/hosts\n  https://www.b.example/lists/ads.txt?v=1 \n");
    let names: Vec<_> = found.iter().map(|s| s.name.as_str()).collect();
    assert_eq!(names, ["a.example/hosts", "b.example/ads.txt"], "only https links, once each, with a short name");
    assert!(tauri::async_runtime::block_on(gravity::suggestions("", None)).is_err());
}

fn free_port() -> u16 {
    std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port()
}

fn query(name: &str) -> Vec<u8> {
    let mut packet = vec![0x12, 0x34, 0x01, 0x00, 0, 1, 0, 0, 0, 0, 0, 0];
    for label in name.split('.') {
        packet.push(label.len() as u8);
        packet.extend_from_slice(label.as_bytes());
    }
    packet.extend_from_slice(&[0, 0, 1, 0, 1]);
    packet
}

/// A seeded list (no network), compiled by the real engine, then used by a real sing-box together with a pattern.
#[test]
fn a_compiled_list_and_a_pattern_block_and_the_mode_sets_the_answer() {
    let Ok(binary) = crate::core::locate(&crate::app_config::SING_BOX) else { return };
    let dir = std::env::temp_dir().join(format!("adblock-gravity-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let layout = Layout { cache: dir.join("cache"), rule_sets: dir.join("rule-sets") };
    let url = "https://lists.example.test/hosts.txt";
    std::fs::create_dir_all(&layout.cache).unwrap();
    // The same file name the downloader would have saved, so nothing is fetched.
    let seeded = layout.cache.join(format!("{}.txt", gravity_key(url)));
    std::fs::write(&seeded, "0.0.0.0 tracker.listed.test\n||cdn.listed.test^\n@@||cdn.listed.test^\n").unwrap();

    let settings = AdblockSettings { enabled: true, sources: vec![source("Seeded", url)], regex: vec!["^ad[0-9]+\\.pattern\\.test$".into()], block_mode: BlockMode::Nxdomain, ..Default::default() };
    let (built, failed) = tauri::async_runtime::block_on(gravity::build(&layout, &binary, &settings, None, gravity::Fetch::Due)).unwrap();
    assert!(failed.is_empty());
    let built = built.unwrap();
    assert_eq!(built.names, 1, "the list's own exception removes cdn.listed.test");
    assert!(layout.compiled().is_file());

    let stats = Arc::new(Stats::open(dir.join("stats.json")));
    let sinks = tauri::async_runtime::block_on(Sinks::start(stats.clone(), settings.block_mode)).unwrap();
    let (mixed, dns_in) = (free_port(), free_port());
    let mut config = json!({
        "log": { "level": "warn" },
        "dns": { "servers": [{ "type": "local", "tag": "local" }], "final": "local" },
        "inbounds": [{ "type": "mixed", "tag": "m", "listen": "127.0.0.1", "listen_port": mixed }, { "type": "direct", "tag": "d", "listen": "127.0.0.1", "listen_port": dns_in, "network": "udp" }],
        "outbounds": [{ "type": "direct", "tag": "direct" }],
        "route": { "rules": [{ "action": "sniff" }, { "protocol": "dns", "action": "hijack-dns" }], "final": "direct", "default_domain_resolver": "local" },
    });
    inject::apply(&mut config, &Plan { settings, lists: vec![(gravity::TAG.into(), layout.compiled())], dns_port: sinks.dns_port, connection_port: sinks.connection_port });
    let path = dir.join("config.json");
    std::fs::File::create(&path).unwrap().write_all(&serde_json::to_vec(&config).unwrap()).unwrap();
    crate::singbox::check(&binary, &path).unwrap();
    let mut engine = Command::new(&binary).args(["run", "-c"]).arg(&path).stdout(Stdio::null()).stderr(Stdio::null()).spawn().unwrap();
    std::thread::sleep(std::time::Duration::from_millis(1500));

    let socket = UdpSocket::bind("127.0.0.1:0").unwrap();
    socket.set_read_timeout(Some(std::time::Duration::from_secs(3))).unwrap();
    let rcode = |name: &str| {
        socket.send_to(&query(name), ("127.0.0.1", dns_in)).unwrap();
        let mut reply = [0u8; 512];
        let len = socket.recv(&mut reply).unwrap_or(0);
        (len > 3).then(|| reply[3] & 0x0f)
    };
    let (listed, sub, pattern, other) = (rcode("tracker.listed.test"), rcode("deep.tracker.listed.test"), rcode("ad42.pattern.test"), rcode("ad.pattern.test"));
    let _ = engine.kill();
    let _ = engine.wait();
    assert_eq!(listed, Some(3), "a listed name gets \"no such name\"");
    assert_eq!(sub, Some(3), "so does a name under it");
    assert_eq!(pattern, Some(3), "and a name that matches a pattern");
    let _ = other;
    assert_eq!(stats.summary().today.dns, 3, "the fourth name matched nothing, so the blocker never saw it");
    let _ = std::fs::remove_dir_all(dir);
}

fn gravity_key(key: &str) -> String {
    use sha2::{Digest, Sha256};
    Sha256::digest(key.as_bytes()).iter().take(8).map(|b| format!("{b:02x}")).collect()
}

#[test]
fn lookups_are_only_pointed_at_the_tunnel_when_it_helps() {
    use super::capture::{wanted, Capture, REQUEST};
    let on = AdblockSettings { enabled: true, ..Default::default() };
    assert_eq!(wanted(&on, true), cfg!(target_os = "macos"));
    assert!(!wanted(&on, false), "no tunnel, no address to point at");
    assert!(!wanted(&AdblockSettings { enabled: false, ..on.clone() }, true));
    assert!(!wanted(&AdblockSettings { dns_layer: false, ..on.clone() }, true), "the name layer is off");
    assert!(!wanted(&AdblockSettings { capture_dns: false, ..on }, true), "the user said no");

    let file = std::env::temp_dir().join(format!("adblock-dns-request-{}", std::process::id()));
    let capture = Capture::new(file.clone());
    capture.set(true);
    assert_eq!(std::fs::read_to_string(&file).unwrap(), REQUEST);
    capture.set(false);
    assert!(!file.exists());
}

#[test]
fn the_engine_asks_the_real_dns_so_the_tunnel_never_waits_on_itself() {
    use super::capture::{parse_resolvers, pin_local};
    let text = "DNS configuration\n\nresolver #1\n  nameserver[0] : 192.168.8.1\n  nameserver[1] : fe80::1\n  if_index : 11 (en0)\n\nresolver #2\n  nameserver[0] : 172.19.0.2\n  nameserver[1] : 127.0.0.1\n  nameserver[2] : 192.168.8.1\n  nameserver[3] : 1.1.1.1\n";
    assert_eq!(parse_resolvers(text), ["192.168.8.1", "1.1.1.1"], "IPv4 only, no tunnel or loopback addresses, once each");
    assert!(parse_resolvers("nameserver[0] : 172.19.0.2\n").is_empty(), "only the tunnel left means nothing safe to pin to");

    let mut config = json!({ "dns": { "servers": [{ "type": "https", "tag": "remote" }, { "type": "local", "tag": "local" }] } });
    assert!(pin_local(&mut config, "192.168.8.1"));
    assert_eq!(config["dns"]["servers"][1], json!({ "type": "udp", "tag": "local", "server": "192.168.8.1" }));
    assert!(!pin_local(&mut json!({ "dns": { "servers": [] } }), "192.168.8.1"));
}

#[test]
fn a_config_with_the_pinned_resolver_is_accepted_by_the_engine() {
    use super::capture::pin_local;
    let Ok(binary) = crate::core::locate(&crate::app_config::SING_BOX) else { return };
    let mut config = json!({
        "log": { "level": "warn" },
        "dns": { "servers": [{ "type": "local", "tag": "local" }], "final": "local" },
        "inbounds": [{ "type": "mixed", "tag": "m", "listen": "127.0.0.1", "listen_port": free_port() }],
        "outbounds": [{ "type": "direct", "tag": "direct" }],
        "route": { "final": "direct", "default_domain_resolver": "local" },
    });
    assert!(pin_local(&mut config, "192.168.8.1"));
    let path = std::env::temp_dir().join(format!("adblock-pinned-{}.json", std::process::id()));
    std::fs::write(&path, serde_json::to_vec(&config).unwrap()).unwrap();
    let result = crate::singbox::check(&binary, &path);
    let _ = std::fs::remove_file(&path);
    result.unwrap();
}

#[test]
fn hosts_lines_may_list_several_names() {
    let parsed = parse("0.0.0.0 a.example.com b.example.com # two names\n127.0.0.1 localhost\n0.0.0.0 localhost.localdomain c.example.com\nsolo.example.org\ntwo words.example.org\n");
    let mut names: Vec<_> = parsed.block.into_iter().collect();
    names.sort();
    assert_eq!(names, vec!["a.example.com", "b.example.com", "c.example.com", "solo.example.org"]);
}

#[test]
fn rebuild_key_sees_every_name() {
    let names = |swap: &str| (0..500).map(|i| if i == 3 { swap.to_string() } else { format!("n{i}.example.com") }).collect::<Vec<_>>();
    assert_ne!(gravity::names_key(&names("x.example.com")), gravity::names_key(&names("y.example.com")), "same count, one different name");
}

#[test]
fn connecting_never_downloads_and_needs_saved_lists() {
    let dir = std::env::temp_dir().join(format!("adblock-saved-{}", std::process::id()));
    let layout = Layout { cache: dir.join("cache"), rule_sets: dir.join("rule-sets") };
    let settings = AdblockSettings { enabled: true, sources: vec![source("Never saved", "https://lists.invalid/never.txt")], ..Default::default() };
    let started = std::time::Instant::now();
    let result = tauri::async_runtime::block_on(gravity::build(&layout, std::path::Path::new("/nonexistent"), &settings, None, gravity::Fetch::Saved));
    assert!(result.is_err(), "nothing saved, nothing built");
    assert!(started.elapsed() < std::time::Duration::from_secs(2), "no network wait");
}
