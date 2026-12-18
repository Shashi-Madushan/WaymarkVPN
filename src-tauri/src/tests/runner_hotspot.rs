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
    fs::write(dir.join("helper.start"), "none").unwrap();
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
