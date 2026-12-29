//! The blocker against a running sing-box: the names it records, exceptions, bypass names and live list updates.

use std::collections::HashSet;
use std::net::UdpSocket;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::Arc;
use std::time::{Duration, Instant};

use serde_json::json;

use super::gravity::{self, Fetch, Layout};
use super::inject::{self, Plan};
use super::parse::parse;
use super::settings::{validate, AdblockSettings, ListSource};
use super::sink::Sinks;
use super::sniff;
use super::stats::Stats;

const LIST: &str = "https://lists.example.test/hosts.txt";

fn free_port() -> u16 {
    std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port()
}

fn settings() -> AdblockSettings {
    AdblockSettings { enabled: true, sources: vec![ListSource { name: "Seeded".into(), url: LIST.into(), enabled: true }], ..Default::default() }
}

/// A running engine with the blocker in it. `None` from `start` when this machine has no sing-box.
struct Run {
    engine: Child,
    stats: Arc<Stats>,
    layout: Layout,
    binary: PathBuf,
    dir: PathBuf,
    socks: u16,
    dns: u16,
    _sinks: Sinks,
}

impl Drop for Run {
    fn drop(&mut self) {
        let _ = self.engine.kill();
        let _ = self.engine.wait();
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

fn seed(layout: &Layout, text: &str) {
    std::fs::create_dir_all(&layout.cache).unwrap();
    std::fs::write(layout.list_file(LIST), text).unwrap();
}

fn build(layout: &Layout, binary: &Path) {
    tauri::async_runtime::block_on(gravity::build(layout, binary, &settings(), None, Fetch::Saved)).unwrap();
}

impl Run {
    fn start(name: &str, list: Option<&str>) -> Option<Self> {
        let binary = crate::core::locate(&crate::app_config::SING_BOX).ok()?;
        let dir = std::env::temp_dir().join(format!("adblock-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let layout = Layout { cache: dir.join("cache"), rule_sets: dir.join("rule-sets") };
        std::fs::create_dir_all(&dir).unwrap();
        match list {
            Some(text) => {
                seed(&layout, text);
                build(&layout, &binary);
            }
            None => gravity::ensure_compiled(&layout, &binary).unwrap(),
        }
        let stats = Arc::new(Stats::open(dir.join("stats.json")));
        let sinks = tauri::async_runtime::block_on(Sinks::start(stats.clone(), Default::default())).unwrap();
        let (socks, dns) = (free_port(), free_port());
        let mut config = json!({
            "log": { "level": "error" },
            // Everything that is not blocked gets an empty reply, so nothing leaves this machine.
            "dns": { "servers": [{ "type": "hosts", "tag": "local", "predefined": {} }], "rules": [{ "query_type": ["A"], "action": "predefined", "rcode": "NOERROR" }], "final": "local" },
            "inbounds": [{ "type": "mixed", "tag": "m", "listen": "127.0.0.1", "listen_port": socks }, { "type": "direct", "tag": "d", "listen": "127.0.0.1", "listen_port": dns, "network": "udp" }],
            "outbounds": [{ "type": "direct", "tag": "direct" }],
            "route": { "rules": [{ "action": "sniff" }, { "protocol": "dns", "action": "hijack-dns" }, { "action": "reject" }], "final": "direct", "default_domain_resolver": "local" },
        });
        inject::apply(&mut config, &Plan { settings: settings(), lists: vec![(gravity::TAG.into(), layout.compiled())], dns_port: sinks.dns_port, connection_port: sinks.connection_port });
        let path = dir.join("config.json");
        std::fs::write(&path, serde_json::to_vec(&config).unwrap()).unwrap();
        crate::singbox::check(&binary, &path).unwrap();
        let engine = Command::new(&binary).args(["run", "-c"]).arg(&path).stdout(Stdio::null()).stderr(Stdio::null()).spawn().unwrap();
        let run = Self { engine, stats, layout, binary, dir, socks, dns, _sinks: sinks };
        let deadline = Instant::now() + Duration::from_secs(8);
        while std::net::TcpStream::connect(("127.0.0.1", socks)).is_err() {
            assert!(Instant::now() < deadline, "the engine did not start");
            std::thread::sleep(Duration::from_millis(50));
        }
        Some(run)
    }

    /// The reply code and whether the answer is the empty address.
    fn lookup(&self, name: &str) -> (u8, bool) {
        let mut packet = vec![0x12, 0x34, 0x01, 0x00, 0, 1, 0, 0, 0, 0, 0, 0];
        for label in name.split('.') {
            packet.push(label.len() as u8);
            packet.extend_from_slice(label.as_bytes());
        }
        packet.extend_from_slice(&[0, 0, 1, 0, 1]);
        let socket = UdpSocket::bind("127.0.0.1:0").unwrap();
        socket.set_read_timeout(Some(Duration::from_secs(3))).unwrap();
        socket.send_to(&packet, ("127.0.0.1", self.dns)).unwrap();
        let mut reply = [0u8; 512];
        let len = socket.recv(&mut reply).unwrap_or_else(|e| panic!("no answer for {name}: {e}"));
        (reply[3] & 0x0f, reply[7] > 0 && reply[..len].ends_with(&[0, 0, 0, 0]))
    }

    fn blocked(&self, name: &str) -> bool {
        self.lookup(name).1
    }
}

/// As from the tunnel: the connection goes to an address, and only its first bytes hold the name.
#[test]
fn a_blocked_connection_is_counted_by_name_not_by_address() {
    let Some(run) = Run::start("names", Some("0.0.0.0 ads.listed.test\n")) else { return };
    for (scheme, port) in [("https", 443), ("http", 80)] {
        let _ = Command::new("curl")
            .args(["-sk", "-m", "4", "--socks5", &format!("127.0.0.1:{}", run.socks), "--resolve", &format!("{scheme}.ads.listed.test:{port}:203.0.113.7")])
            .arg(format!("{scheme}://{scheme}.ads.listed.test/"))
            .output()
            .unwrap();
    }
    std::thread::sleep(Duration::from_millis(300));
    let summary = run.stats.summary();
    let names: HashSet<_> = summary.top.iter().map(|t| t.domain.as_str()).collect();
    assert_eq!(names, HashSet::from(["https.ads.listed.test", "http.ads.listed.test"]));
    assert_eq!(summary.today.connection, 2);
}

#[test]
fn a_lists_exceptions_work_under_a_blocked_name() {
    let Some(run) = Run::start("exceptions", Some("||big.test^\n@@||shop.big.test^|\n@@|one.big.test^|\n")) else { return };
    assert!(run.blocked("big.test") && run.blocked("ads.big.test"));
    assert!(!run.blocked("shop.big.test") && !run.blocked("cdn.shop.big.test"), "`||` excepts the name and what is under it");
    assert!(!run.blocked("one.big.test"));
    assert!(run.blocked("ads.one.big.test"), "a single `|` excepts exactly one name");
    assert!(!run.blocked("normal.test"));
}

#[test]
fn browsers_and_the_system_are_told_to_keep_their_lookups_here() {
    let Some(run) = Run::start("bypass", Some("0.0.0.0 ads.listed.test\n")) else { return };
    for name in ["use-application-dns.net", "mask.icloud.com", "mask-h2.icloud.com"] {
        assert_eq!(run.lookup(name).0, 3, "{name} must not exist");
    }
    assert_eq!(run.lookup("_dns.resolver.arpa").0, 0);
    assert_eq!(run.lookup("www.icloud.com").0, 0, "the rest of iCloud is untouched");
    assert_eq!(run.stats.summary().today.dns, 0, "these are not ads, so they are not counted");
}

#[test]
fn the_bypass_answers_follow_the_switch_and_never_block() {
    let plan = |settings| Plan { settings, lists: Vec::new(), dns_port: 1, connection_port: 2 };
    assert_eq!(inject::dns_rules(&plan(settings())).len(), 2);
    assert!(inject::dns_rules(&plan(AdblockSettings { block_bypass: false, ..settings() })).is_empty());
    assert_eq!(inject::dns_rules(&plan(settings()))[0]["type"], "logical", "a name in Never block is excepted here too");
}

/// The first connect after turning the blocker on: nothing is downloaded yet, and the list arrives while connected.
#[test]
fn a_list_that_arrives_while_connected_starts_blocking_without_a_reconnect() {
    let Some(run) = Run::start("live", None) else { return };
    assert!(!run.blocked("ads.listed.test"));
    for (list, name) in [("0.0.0.0 ads.listed.test\n", "ads.listed.test"), ("0.0.0.0 later.listed.test\n", "later.listed.test")] {
        seed(&run.layout, list);
        build(&run.layout, &run.binary);
        let deadline = Instant::now() + Duration::from_secs(8);
        while !run.blocked(name) {
            assert!(Instant::now() < deadline, "{name} was never blocked");
            std::thread::sleep(Duration::from_millis(200));
        }
    }
}

#[test]
fn adguard_exceptions_are_read_in_every_form() {
    let parsed = parse("@@||a.test^\n@@||b.test^|\n@@|c.test^|\n@@|d.test^\n@@||e.test^$third-party\n||f.test^|\n");
    assert_eq!(parsed.allow, HashSet::from(["a.test".into(), "b.test".into()]));
    assert_eq!(parsed.allow_exact, HashSet::from(["c.test".into(), "d.test".into()]));
    assert_eq!(parsed.block, HashSet::from(["f.test".into()]));
}

#[test]
fn greetings_that_are_cut_or_odd_give_no_name_and_no_crash() {
    assert!(sniff::needs_more(b"") && sniff::needs_more(&[0x16, 3, 1]) && sniff::needs_more(b"GET / HTTP/1.1\r\n"));
    assert!(!sniff::needs_more(b"GET / HTTP/1.1\r\n\r\n"));
    assert_eq!(sniff::name(b"GET / HTTP/1.1\r\nHOST: Ads.Example.com:8080\r\n\r\n").as_deref(), Some("ads.example.com"));
    assert_eq!(sniff::name(b"GET / HTTP/1.1\r\nHost: 10.0.0.1\r\n\r\n"), None);
    let mut hello = vec![0x16, 3, 1, 0, 60, 1, 0, 0, 56, 3, 3];
    hello.extend_from_slice(&[0; 32]);
    hello.extend_from_slice(&[0, 0, 2, 0x13, 1, 1, 0, 0, 15, 0, 0, 0, 11, 0, 9, 0, 0, 6]);
    hello.extend_from_slice(b"ad.com");
    assert_eq!(sniff::name(&hello).as_deref(), Some("ad.com"));
    for cut in 0..hello.len() {
        assert_eq!(sniff::name(&hello[..cut]), None, "cut at {cut}");
    }
}

#[test]
fn a_starter_exception_is_given_once_and_stays_removed() {
    let old: AdblockSettings = serde_json::from_str(r#"{"enabled":true,"allow":["mine.test"]}"#).unwrap();
    let given = old.with_starters();
    assert_eq!(given.allow, ["mine.test", "t.co"]);
    let removed = validate(AdblockSettings { allow: vec![], ..given }).unwrap();
    assert!(removed.with_starters().allow.is_empty());
}

#[test]
fn physical_interfaces_are_found_behind_the_tunnel() {
    use super::capture::parse_interfaces;
    assert_eq!(parse_interfaces("IPv4\n     utun4 : flags\n\nNetwork interfaces: utun4 en0 en5\n"), ["en0", "en5"]);
    assert!(parse_interfaces("").is_empty());
}
