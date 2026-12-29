//! The transparent hotspot in the root helper, against stand-ins for `pfctl`, `ifconfig` and `sysctl`.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::thread::sleep;
use std::time::{Duration, Instant};

const ANCHOR: &str = "com.apple/251.WaymarkHotspot";

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("waymark-hotspot-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn executable(path: &Path, text: &str) {
    fs::write(path, text).unwrap();
    Command::new("chmod").args(["+x", path.to_str().unwrap()]).status().unwrap();
}

/// Stand-ins that log what the helper asks and describe a Mac that shares over `bridge100` and tunnels over `utun9`.
fn stubs(dir: &Path, with_bridge: bool) -> (PathBuf, PathBuf) {
    let bin = dir.join("stub-bin");
    fs::create_dir_all(&bin).unwrap();
    let log = dir.join("calls.log");
    let log_path = log.display();
    executable(
        &bin.join("pfctl"),
        &format!("#!/bin/sh\necho \"pfctl $*\" >> '{log_path}'\ncase \"$1\" in -E) echo 'Token : 42';; esac\n[ \"$1\" = \"-a\" ] && [ \"$3\" = \"-f\" ] && sed 's/^/  rule: /' >> '{log_path}'\nexit 0\n"),
    );
    let bridge = if with_bridge { "bridge100" } else { "" };
    executable(
        &bin.join("ifconfig"),
        &format!(
            "#!/bin/sh\ncase \"$1\" in\n  -l) echo 'lo0 en0 {bridge} utun9';;\n  bridge100) {show_bridge};;\n  '') printf 'utun9: flags=8051<UP>\\n\\tinet 172.19.0.1 --> 172.19.0.1 netmask 0xfffffffc\\n';;\nesac\nexit 0\n",
            show_bridge = if with_bridge { "printf 'bridge100: flags=8863<UP>\\n\\tinet 192.168.2.1 netmask 0xffffff00\\n'" } else { "exit 1" },
        ),
    );
    executable(&bin.join("sysctl"), &format!("#!/bin/sh\n[ \"$1\" = \"-n\" ] && echo 0\n[ \"$1\" = \"-w\" ] && echo \"sysctl $*\" >> '{log_path}'\nexit 0\n"));
    (bin, log)
}

fn start_helper(dir: &Path, bin: &Path) -> Child {
    start_helper_for(dir, bin, "none")
}

/// `kill_switch` is the server address the kill switch lets through, or `none` when it is off.
fn start_helper_for(dir: &Path, bin: &Path, kill_switch: &str) -> Child {
    let core = dir.join("fake-core");
    executable(&core, "#!/bin/sh\nexec sleep 300\n");
    let script = dir.join("helper.sh");
    fs::write(&script, super::HELPER).unwrap();
    let helper = Command::new("/bin/sh")
        .args([script.to_str().unwrap(), core.to_str().unwrap(), "unused.json", dir.to_str().unwrap(), &std::process::id().to_string()])
        .env("PATH", format!("{}:/usr/bin:/bin:/usr/sbin:/sbin", bin.display()))
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    fs::write(dir.join("helper.start"), kill_switch).unwrap();
    wait_for("a run", || dir.join("child.pid").exists());
    helper
}

fn wait_for(what: &str, mut condition: impl FnMut() -> bool) {
    let deadline = Instant::now() + Duration::from_secs(12);
    while !condition() {
        assert!(Instant::now() < deadline, "timed out waiting for {what}");
        sleep(Duration::from_millis(100));
    }
}

fn calls(log: &Path) -> String {
    fs::read_to_string(log).unwrap_or_default()
}

fn finish(dir: &Path, mut helper: Child) {
    fs::write(dir.join("helper.quit"), "").unwrap();
    wait_for("the helper to exit", || helper.try_wait().unwrap().is_some());
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn a_phone_network_is_nated_out_through_the_tunnel_and_taken_down_with_the_file() {
    let dir = scratch("on-off");
    let (bin, log) = stubs(&dir, true);
    let helper = start_helper(&dir, &bin);

    fs::write(dir.join("hotspot"), "auto\n").unwrap();
    wait_for("the NAT rule", || calls(&log).contains("nat on utun9 inet from bridge100:network to any -> (utun9)"));
    wait_for("forwarding", || calls(&log).contains("sysctl -w net.inet.ip.forwarding=1"));
    let text = calls(&log);
    assert!(text.contains(&format!("pfctl -a {ANCHOR} -f -")), "its own anchor: {text}");
    assert!(!text.contains("250.WaymarkVPN"), "the kill switch's rules are not touched");
    assert!(text.contains("sysctl -w net.inet.ip.forwarding=1"), "forwarding is turned on: {text}");
    assert!(text.contains("pfctl -E"));

    fs::remove_file(dir.join("hotspot")).unwrap();
    wait_for("the release", || calls(&log).contains(&format!("pfctl -a {ANCHOR} -F all")));
    wait_for("forwarding restored", || calls(&log).contains("sysctl -w net.inet.ip.forwarding=0"));
    assert!(calls(&log).contains("pfctl -X 42"));
    finish(&dir, helper);
}

#[test]
fn the_hotspot_ends_with_the_run() {
    let dir = scratch("run-end");
    let (bin, log) = stubs(&dir, true);
    let helper = start_helper(&dir, &bin);
    fs::write(dir.join("hotspot"), "bridge100\n").unwrap();
    wait_for("the NAT rule", || calls(&log).contains("nat on utun9"));
    fs::write(dir.join("stop"), "").unwrap();
    wait_for("the release", || calls(&log).contains(&format!("pfctl -a {ANCHOR} -F all")));
    finish(&dir, helper);
}

#[test]
fn without_a_sharing_network_nothing_is_changed() {
    let dir = scratch("no-bridge");
    let (bin, log) = stubs(&dir, false);
    let helper = start_helper(&dir, &bin);
    fs::write(dir.join("hotspot"), "auto\n").unwrap();
    sleep(Duration::from_millis(4500));
    assert!(!calls(&log).contains("nat on"), "no bridge means no rule: {}", calls(&log));
    assert!(!calls(&log).contains("sysctl"));
    finish(&dir, helper);
}

#[test]
fn only_a_bridge_name_is_ever_used() {
    let dir = scratch("junk");
    let (bin, log) = stubs(&dir, true);
    let helper = start_helper(&dir, &bin);
    for junk in ["bridge100; touch /tmp/pwned", "en0", "$(id)", "bridge1000000"] {
        fs::write(dir.join("hotspot"), format!("{junk}\n")).unwrap();
        sleep(Duration::from_millis(3500));
    }
    assert!(!calls(&log).contains("nat on"), "junk is ignored: {}", calls(&log));
    finish(&dir, helper);
}


/// Stand-ins for `networksetup` and `dscacheutil`: two services, one with its own DNS and one with none. A file holds each
/// service's current servers, so a change and a restore can be seen.
fn dns_stubs(dir: &Path, bin: &Path, log: &Path) {
    let log_path = log.display();
    let state = dir.join("dns-state");
    fs::create_dir_all(&state).unwrap();
    fs::write(state.join("Wi-Fi"), "Empty").unwrap();
    fs::write(state.join("USB LAN"), "192.168.8.1 1.1.1.1").unwrap();
    executable(
        &bin.join("networksetup"),
        &format!(
            "#!/bin/sh\ncase \"$1\" in\n  -listallnetworkservices) echo 'An asterisk (*) denotes that a network service is disabled.'; echo 'Wi-Fi'; echo 'USB LAN'; echo '*Disabled One';;\n  -getdnsservers) v=$(cat '{s}'/\"$2\"); if [ \"$v\" = Empty ]; then echo \"There aren't any DNS Servers set on $2.\"; else echo \"$v\" | tr ' ' '\\n'; fi;;\n  -setdnsservers) shift; svc=\"$1\"; shift; echo \"set $svc $*\" >> '{log_path}'; echo \"$*\" > '{s}'/\"$svc\";;\nesac\nexit 0\n",
            s = state.display()
        ),
    );
    executable(&bin.join("dscacheutil"), "#!/bin/sh\nexit 0\n");
    // The tunnel answers unless a file named `deaf` exists.
    executable(&bin.join("nslookup"), &format!("#!/bin/sh\n[ -e '{}' ] && exit 1\nexit 0\n", dir.join("deaf").display()));
}

fn dns_state(dir: &Path, service: &str) -> String {
    fs::read_to_string(dir.join("dns-state").join(service)).unwrap_or_default().trim().to_string()
}

#[test]
fn lookups_are_pointed_at_the_tunnel_and_put_back_with_the_file() {
    let dir = scratch("dns-on-off");
    let (bin, log) = stubs(&dir, false);
    dns_stubs(&dir, &bin, &log);
    let helper = start_helper(&dir, &bin);

    fs::write(dir.join("dns"), "tunnel\n").unwrap();
    wait_for("both services pointed at the tunnel", || dns_state(&dir, "Wi-Fi") == "172.19.0.2" && dns_state(&dir, "USB LAN") == "172.19.0.2");
    assert!(!calls(&log).contains("Disabled One"), "a disabled service is left alone: {}", calls(&log));

    fs::remove_file(dir.join("dns")).unwrap();
    wait_for("the old settings back", || dns_state(&dir, "Wi-Fi") == "Empty" && dns_state(&dir, "USB LAN") == "192.168.8.1 1.1.1.1");
    finish(&dir, helper);
}

#[test]
fn lookups_come_back_when_the_run_ends() {
    let dir = scratch("dns-run-end");
    let (bin, log) = stubs(&dir, false);
    dns_stubs(&dir, &bin, &log);
    let helper = start_helper(&dir, &bin);
    fs::write(dir.join("dns"), "tunnel\n").unwrap();
    wait_for("the change", || dns_state(&dir, "Wi-Fi") == "172.19.0.2");
    fs::write(dir.join("stop"), "").unwrap();
    wait_for("the old settings back", || dns_state(&dir, "USB LAN") == "192.168.8.1 1.1.1.1" && dns_state(&dir, "Wi-Fi") == "Empty");
    finish(&dir, helper);
}

#[test]
fn a_kill_switch_hold_gives_the_lookups_back_before_the_next_run() {
    let dir = scratch("dns-hold");
    let (bin, log) = stubs(&dir, false);
    dns_stubs(&dir, &bin, &log);
    let helper = start_helper_for(&dir, &bin, "203.0.113.1");
    fs::write(dir.join("dns"), "tunnel\n").unwrap();
    wait_for("the change", || dns_state(&dir, "Wi-Fi") == "172.19.0.2");
    let engine = fs::read_to_string(dir.join("child.pid")).unwrap();
    Command::new("kill").arg(engine.trim()).status().unwrap();
    wait_for("the hold", || calls(&log).contains("block drop out all"));
    wait_for("the old settings during the hold", || dns_state(&dir, "USB LAN") == "192.168.8.1 1.1.1.1");
    finish(&dir, helper);
}

#[test]
fn a_helper_that_died_leaves_a_backup_that_the_next_one_restores() {
    let dir = scratch("dns-crash");
    let (bin, log) = stubs(&dir, false);
    dns_stubs(&dir, &bin, &log);
    // What a crashed helper leaves behind: the lookups still point at the tunnel, and the real settings are in the backup.
    fs::write(dir.join("dns-state").join("USB LAN"), "172.19.0.2").unwrap();
    fs::write(dir.join("dns-state").join("Wi-Fi"), "172.19.0.2").unwrap();
    fs::write(dir.join("dns-backup"), "Wi-Fi\tEmpty\nUSB LAN\t192.168.8.1 1.1.1.1\n").unwrap();
    let helper = start_helper(&dir, &bin);
    wait_for("the restore", || dns_state(&dir, "Wi-Fi") == "Empty" && dns_state(&dir, "USB LAN") == "192.168.8.1 1.1.1.1");
    assert!(!dir.join("dns-backup").exists());
    finish(&dir, helper);
}

#[test]
fn without_a_tunnel_nothing_is_changed() {
    let dir = scratch("dns-no-tun");
    let (bin, log) = stubs(&dir, false);
    dns_stubs(&dir, &bin, &log);
    // No interface holds the tunnel's address, so pointing lookups at it would cut them off.
    executable(&bin.join("ifconfig"), "#!/bin/sh\ncase \"$1\" in -l) echo 'lo0 en0';; esac\nexit 0\n");
    let helper = start_helper(&dir, &bin);
    fs::write(dir.join("dns"), "tunnel\n").unwrap();
    sleep(Duration::from_millis(4500));
    assert_eq!(dns_state(&dir, "USB LAN"), "192.168.8.1 1.1.1.1");
    assert!(!calls(&log).contains("set "), "{}", calls(&log));
    finish(&dir, helper);
}

#[test]
fn anything_but_the_one_word_is_ignored() {
    let dir = scratch("dns-junk");
    let (bin, log) = stubs(&dir, false);
    dns_stubs(&dir, &bin, &log);
    let helper = start_helper(&dir, &bin);
    for junk in ["tunnel; touch /tmp/pwned", "8.8.8.8", "$(id)"] {
        fs::write(dir.join("dns"), format!("{junk}\n")).unwrap();
        sleep(Duration::from_millis(3500));
    }
    assert_eq!(dns_state(&dir, "USB LAN"), "192.168.8.1 1.1.1.1");
    finish(&dir, helper);
}

#[test]
fn a_tunnel_that_does_not_answer_is_left_alone_and_tried_again() {
    let dir = scratch("dns-deaf");
    let (bin, log) = stubs(&dir, false);
    dns_stubs(&dir, &bin, &log);
    fs::write(dir.join("deaf"), "").unwrap();
    let helper = start_helper(&dir, &bin);
    fs::write(dir.join("dns"), "tunnel\n").unwrap();
    sleep(Duration::from_millis(5000));
    assert!(!calls(&log).contains("set "), "DNS must not change while the tunnel is silent: {}", calls(&log));
    fs::remove_file(dir.join("deaf")).unwrap();
    wait_for("the change once the tunnel answers", || dns_state(&dir, "USB LAN") == "172.19.0.2");
    finish(&dir, helper);
}
