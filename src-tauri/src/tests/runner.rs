use super::*;

#[test]
fn quotes_paths_with_spaces_and_apostrophes() {
    assert_eq!(shell_quote("/a b/it's"), r"'/a b/it'\''s'");
}

#[test]
fn escapes_applescript_specials() {
    assert_eq!(applescript_escape(r#"a"b\c"#), r#"a\"b\\c"#);
}

mod helper {
    use std::fs;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::path::{Path, PathBuf};
    use std::process::{Child, Command, Stdio};
    use std::thread::sleep;
    use std::time::{Duration, Instant};

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("waymark-helper-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// A stand-in for sing-box that just stays alive.
    fn fake_core(dir: &Path) -> PathBuf {
        let path = dir.join("fake-core");
        fs::write(&path, "#!/bin/sh\nexec sleep 300\n").unwrap();
        Command::new("chmod").args(["+x", path.to_str().unwrap()]).status().unwrap();
        path
    }

    fn alive(pid: u32) -> bool {
        Command::new("kill").args(["-0", &pid.to_string()]).stderr(Stdio::null()).status().unwrap().success()
    }

    fn wait_for(what: &str, mut condition: impl FnMut() -> bool) {
        let deadline = Instant::now() + Duration::from_secs(8);
        while !condition() {
            assert!(Instant::now() < deadline, "timed out waiting for {what}");
            sleep(Duration::from_millis(100));
        }
    }

    fn start_helper(dir: &Path, core: &Path, parent: u32) -> Child {
        let script = dir.join("helper.sh");
        fs::write(&script, super::super::HELPER).unwrap();
        Command::new("/bin/sh")
            .args([script.to_str().unwrap(), core.to_str().unwrap(), "unused.json", dir.to_str().unwrap(), &parent.to_string()])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap()
    }

    fn request_run(dir: &Path) {
        let _ = fs::remove_file(dir.join("child.pid"));
        fs::write(dir.join("helper.start"), "none").unwrap();
    }

    fn child_pid(dir: &Path) -> Option<u32> {
        fs::read_to_string(dir.join("child.pid")).ok()?.trim().parse().ok()
    }

    fn paths_in(dir: &Path) -> crate::paths::AppPaths {
        crate::paths::AppPaths::new(dir.to_path_buf()).unwrap()
    }

    fn block_on<T>(future: impl std::future::Future<Output = T>) -> T {
        tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap().block_on(future)
    }

    #[test]
    fn a_helper_that_answers_gives_the_pid_of_the_run_it_started() {
        let dir = scratch("request");
        let core = fake_core(&dir);
        let mut helper = start_helper(&dir, &core, std::process::id());

        let pid = block_on(super::super::request_start(&paths_in(&dir), "none", Duration::from_secs(8), &AtomicBool::new(false))).unwrap().expect("an answer");
        assert!(alive(pid));
        assert_eq!(Some(pid), child_pid(&dir));

        fs::write(dir.join("helper.quit"), "").unwrap();
        wait_for("the helper to exit", || helper.try_wait().unwrap().is_some());
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn cancelling_while_waiting_for_the_helper_ends_the_wait_and_takes_the_request_back() {
        // The user pressed Cancel while nothing answered: the wait must not run its full 15 seconds,
        // and a helper that wakes up later must not find a request to start sing-box from.
        let dir = scratch("cancel-wait");
        let cancel = std::sync::Arc::new(AtomicBool::new(false));
        let flag = cancel.clone();
        std::thread::spawn(move || {
            sleep(Duration::from_millis(300));
            flag.store(true, Ordering::SeqCst);
        });
        let started = Instant::now();
        let result = block_on(super::super::request_start(&paths_in(&dir), "none", Duration::from_secs(30), &cancel));
        assert!(matches!(result, Err(crate::error::AppError::Cancelled)));
        assert!(started.elapsed() < Duration::from_secs(3), "returned promptly, not after the full wait");
        assert!(!dir.join("helper.start").exists(), "the request is withdrawn");
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn a_pending_password_prompt_is_ended_by_cancelling() {
        // Stands in for osascript waiting on the password dialog.
        let child = Command::new("sleep").arg("60").stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
        let pid = child.id();
        let cancel = std::sync::Arc::new(AtomicBool::new(false));
        let flag = cancel.clone();
        std::thread::spawn(move || {
            sleep(Duration::from_millis(300));
            flag.store(true, Ordering::SeqCst);
        });
        let started = Instant::now();
        let result = block_on(super::super::wait_cancellable(child, Some(&cancel)));
        assert!(matches!(result, Err(crate::error::AppError::Cancelled)));
        assert!(started.elapsed() < Duration::from_secs(3));
        assert!(!alive(pid), "the prompt process is gone, so no dialog is left behind");
    }

    #[test]
    fn a_finished_admin_command_gives_back_what_it_printed() {
        let child = Command::new("/bin/sh").args(["-c", "echo out; echo err >&2; exit 3"]).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
        let output = block_on(super::super::wait_cancellable(child, Some(&AtomicBool::new(false)))).unwrap();
        assert_eq!(output.status.code(), Some(3));
        assert_eq!(String::from_utf8_lossy(&output.stdout).trim(), "out");
        assert_eq!(String::from_utf8_lossy(&output.stderr).trim(), "err");
    }

    #[test]
    fn output_larger_than_a_pipe_buffer_does_not_hang_the_wait() {
        let child = Command::new("/bin/sh").args(["-c", "head -c 300000 /dev/zero | tr '\\0' x"]).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
        let output = block_on(super::super::wait_cancellable(child, None)).unwrap();
        assert_eq!(output.stdout.len(), 300_000);
    }

    #[test]
    fn a_helper_that_never_answers_gives_nothing_instead_of_hanging() {
        // What a service that was unloaded looks like: the request is written and nobody reads it.
        let dir = scratch("silent");
        let started = Instant::now();
        let answer = block_on(super::super::request_start(&paths_in(&dir), "none", Duration::from_millis(400), &AtomicBool::new(false))).unwrap();
        assert_eq!(answer, None);
        assert!(started.elapsed() < Duration::from_secs(3));
        assert!(dir.join("helper.start").exists(), "the request is left for a helper that starts later");
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn one_helper_serves_connect_stop_and_reconnect_without_being_started_again() {
        let dir = scratch("reuse");
        let core = fake_core(&dir);
        let mut helper = start_helper(&dir, &core, std::process::id());

        request_run(&dir);
        wait_for("the first run", || child_pid(&dir).is_some());
        let first = child_pid(&dir).unwrap();
        assert!(alive(first));

        fs::write(dir.join("stop"), "").unwrap();
        wait_for("the first run to stop", || !alive(first));
        assert!(helper.try_wait().unwrap().is_none(), "the helper keeps running between connections");

        request_run(&dir);
        wait_for("the second run", || child_pid(&dir).is_some());
        let second = child_pid(&dir).unwrap();
        assert_ne!(first, second);
        assert!(alive(second));

        fs::write(dir.join("helper.quit"), "").unwrap();
        wait_for("the helper to exit", || helper.try_wait().unwrap().is_some());
        wait_for("the core to stop with it", || !alive(second));
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn the_helper_and_its_core_end_when_the_app_does() {
        let dir = scratch("parent");
        let core = fake_core(&dir);
        let mut app = Command::new("sleep").arg("300").spawn().unwrap();
        let mut helper = start_helper(&dir, &core, app.id());

        request_run(&dir);
        wait_for("a run", || child_pid(&dir).is_some());
        let child = child_pid(&dir).unwrap();

        app.kill().unwrap();
        let _ = app.wait();
        wait_for("the helper to follow the app", || helper.try_wait().unwrap().is_some());
        wait_for("the core to follow the app", || !alive(child));
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn the_root_service_outlives_the_app_but_its_core_does_not() {
        let dir = scratch("service");
        let core = fake_core(&dir);
        let mut app = Command::new("sleep").arg("300").spawn().unwrap();
        let script = dir.join("helper.sh");
        fs::write(&script, super::super::HELPER).unwrap();
        // "-" as the parent argument is how launchd starts the service.
        let mut service = Command::new("/bin/sh")
            .args([script.to_str().unwrap(), core.to_str().unwrap(), "unused.json", dir.to_str().unwrap(), "-"])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();

        let _ = fs::remove_file(dir.join("child.pid"));
        fs::write(dir.join("helper.start"), format!("none\n{}\n", app.id())).unwrap();
        wait_for("a run", || child_pid(&dir).is_some());
        let child = child_pid(&dir).unwrap();

        app.kill().unwrap();
        let _ = app.wait();
        wait_for("the core to follow the app", || !alive(child));
        assert!(service.try_wait().unwrap().is_none(), "the service itself keeps running");
        let _ = service.kill();
        let _ = service.wait();
        let _ = fs::remove_dir_all(dir);
    }

    /// A stand-in `pfctl` that records what it is asked, so the kill switch can be exercised
    /// without touching the real firewall. Returns the directory to put on `PATH` and the log.
    fn stub_pfctl(dir: &Path) -> (PathBuf, PathBuf) {
        let bin = dir.join("stub-bin");
        fs::create_dir_all(&bin).unwrap();
        let log = dir.join("pfctl.log");
        let script = format!(
            "#!/bin/sh\necho \"pfctl $*\" >> '{log}'\ncase \"$1\" in -E) echo 'Token : 42';; esac\n[ \"$1\" = \"-a\" ] && [ \"$3\" = \"-f\" ] && sed 's/^/  rule: /' >> '{log}'\nexit 0\n",
            log = log.display()
        );
        let path = bin.join("pfctl");
        fs::write(&path, script).unwrap();
        Command::new("chmod").args(["+x", path.to_str().unwrap()]).status().unwrap();
        (bin, log)
    }

    fn start_helper_with_stub(dir: &Path, core: &Path, stub_bin: &Path) -> Child {
        let script = dir.join("helper.sh");
        fs::write(&script, super::super::HELPER).unwrap();
        Command::new("/bin/sh")
            .args([script.to_str().unwrap(), core.to_str().unwrap(), "unused.json", dir.to_str().unwrap(), &std::process::id().to_string()])
            .env("PATH", format!("{}:/usr/bin:/bin:/usr/sbin:/sbin", stub_bin.display()))
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap()
    }

    fn request_run_with_ips(dir: &Path, ips: &str) {
        let _ = fs::remove_file(dir.join("child.pid"));
        fs::write(dir.join("helper.start"), ips).unwrap();
    }

    fn log_of(log: &Path) -> String {
        fs::read_to_string(log).unwrap_or_default()
    }

    /// How many times the firewall was switched on. A block that is reloaded with a fresher address
    /// list is still one block, so rule loads are counted separately.
    fn engages(log: &Path) -> usize {
        log_of(log).matches("pfctl -E").count()
    }

    fn rule_loads(log: &Path) -> usize {
        log_of(log).matches("-f -").count()
    }

    fn releases(log: &Path) -> usize {
        log_of(log).matches("-X 42").count()
    }

    fn blocked(log: &Path) -> bool {
        engages(log) > releases(log)
    }

    #[test]
    fn a_dead_core_puts_up_the_block_and_stop_releases_it() {
        let dir = scratch("kill-death");
        let core = fake_core(&dir);
        let (bin, log) = stub_pfctl(&dir);
        let mut helper = start_helper_with_stub(&dir, &core, &bin);

        request_run_with_ips(&dir, "192.0.2.1");
        wait_for("a run", || child_pid(&dir).is_some());
        let child = child_pid(&dir).unwrap();
        assert!(!blocked(&log), "no block while the core runs");

        Command::new("kill").args(["-9", &child.to_string()]).status().unwrap();
        wait_for("the block", || blocked(&log));
        let rules = log_of(&log);
        assert!(rules.contains("pass out quick to { 192.0.2.1 }"), "the server stays reachable: {rules}");
        assert!(rules.contains("block drop out all"));

        fs::write(dir.join("stop"), "").unwrap();
        wait_for("the release", || !blocked(&log));

        fs::write(dir.join("helper.quit"), "").unwrap();
        wait_for("the helper to exit", || helper.try_wait().unwrap().is_some());
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn down_ends_the_run_but_keeps_the_block_until_stop() {
        let dir = scratch("kill-down");
        let core = fake_core(&dir);
        let (bin, log) = stub_pfctl(&dir);
        let mut helper = start_helper_with_stub(&dir, &core, &bin);

        request_run_with_ips(&dir, "192.0.2.1");
        wait_for("a run", || child_pid(&dir).is_some());
        let child = child_pid(&dir).unwrap();

        fs::write(dir.join("down"), "").unwrap();
        wait_for("the core to stop", || !alive(child));
        wait_for("the block", || blocked(&log));
        sleep(Duration::from_millis(1500));
        assert!(blocked(&log), "the block stays while nothing asks for a new run");
        assert!(helper.try_wait().unwrap().is_none(), "the helper keeps waiting");

        fs::write(dir.join("stop"), "").unwrap();
        wait_for("the release", || !blocked(&log));
        assert_eq!(engages(&log), 1, "one block, one release");

        fs::write(dir.join("helper.quit"), "").unwrap();
        wait_for("the helper to exit", || helper.try_wait().unwrap().is_some());
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn stop_alone_never_blocks() {
        let dir = scratch("kill-stop");
        let core = fake_core(&dir);
        let (bin, log) = stub_pfctl(&dir);
        let mut helper = start_helper_with_stub(&dir, &core, &bin);

        request_run_with_ips(&dir, "192.0.2.1");
        wait_for("a run", || child_pid(&dir).is_some());
        let child = child_pid(&dir).unwrap();

        fs::write(dir.join("stop"), "").unwrap();
        wait_for("the core to stop", || !alive(child));
        sleep(Duration::from_millis(1500));
        assert_eq!(engages(&log), 0, "a user disconnect must not block traffic: {}", log_of(&log));

        fs::write(dir.join("helper.quit"), "").unwrap();
        wait_for("the helper to exit", || helper.try_wait().unwrap().is_some());
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn down_without_the_kill_switch_just_stops_the_core() {
        let dir = scratch("kill-off");
        let core = fake_core(&dir);
        let (bin, log) = stub_pfctl(&dir);
        let mut helper = start_helper_with_stub(&dir, &core, &bin);

        request_run_with_ips(&dir, "none");
        wait_for("a run", || child_pid(&dir).is_some());
        let child = child_pid(&dir).unwrap();

        fs::write(dir.join("down"), "").unwrap();
        wait_for("the core to stop", || !alive(child));
        sleep(Duration::from_millis(1500));
        assert_eq!(engages(&log), 0, "no kill switch, no block: {}", log_of(&log));

        // The helper is still usable and the old request left nothing behind.
        request_run_with_ips(&dir, "none");
        wait_for("the next run", || child_pid(&dir).is_some_and(|p| p != child));

        fs::write(dir.join("helper.quit"), "").unwrap();
        wait_for("the helper to exit", || helper.try_wait().unwrap().is_some());
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn a_new_run_after_down_keeps_the_block_until_the_tunnel_is_verified() {
        let dir = scratch("kill-rerun");
        let core = fake_core(&dir);
        let (bin, log) = stub_pfctl(&dir);
        let mut helper = start_helper_with_stub(&dir, &core, &bin);

        request_run_with_ips(&dir, "192.0.2.1");
        wait_for("a run", || child_pid(&dir).is_some());
        let first = child_pid(&dir).unwrap();
        fs::write(dir.join("down"), "").unwrap();
        wait_for("the block", || blocked(&log));

        request_run_with_ips(&dir, "192.0.2.1");
        wait_for("the next run", || child_pid(&dir).is_some_and(|p| p != first));
        let second = child_pid(&dir).unwrap();
        sleep(Duration::from_millis(1500));
        assert!(blocked(&log), "the block stays while the new run comes up");
        assert_eq!((engages(&log), rule_loads(&log)), (1, 2), "one block, its rules reloaded for the new run");
        assert!(alive(second), "the old down request must not stop the new run");

        fs::write(dir.join("ready"), "").unwrap();
        wait_for("the release", || !blocked(&log));
        assert!(alive(second), "ready releases the block, not the run");

        fs::write(dir.join("helper.quit"), "").unwrap();
        wait_for("the helper to exit", || helper.try_wait().unwrap().is_some());
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn stop_while_a_new_run_is_coming_up_releases_the_block() {
        let dir = scratch("kill-start-stop");
        let core = fake_core(&dir);
        let (bin, log) = stub_pfctl(&dir);
        let mut helper = start_helper_with_stub(&dir, &core, &bin);

        request_run_with_ips(&dir, "192.0.2.1");
        wait_for("a run", || child_pid(&dir).is_some());
        let first = child_pid(&dir).unwrap();
        fs::write(dir.join("down"), "").unwrap();
        wait_for("the block", || blocked(&log));
        request_run_with_ips(&dir, "192.0.2.1");
        wait_for("the next run", || child_pid(&dir).is_some_and(|p| p != first));
        let second = child_pid(&dir).unwrap();

        fs::write(dir.join("stop"), "").unwrap();
        wait_for("the run to stop", || !alive(second));
        wait_for("the release", || !blocked(&log));

        fs::write(dir.join("helper.quit"), "").unwrap();
        wait_for("the helper to exit", || helper.try_wait().unwrap().is_some());
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn a_new_run_without_the_kill_switch_releases_a_block_left_over() {
        let dir = scratch("kill-switch-turned-off");
        let core = fake_core(&dir);
        let (bin, log) = stub_pfctl(&dir);
        let mut helper = start_helper_with_stub(&dir, &core, &bin);

        request_run_with_ips(&dir, "192.0.2.1");
        wait_for("a run", || child_pid(&dir).is_some());
        let first = child_pid(&dir).unwrap();
        fs::write(dir.join("down"), "").unwrap();
        wait_for("the block", || blocked(&log));

        request_run_with_ips(&dir, "none");
        wait_for("the next run", || child_pid(&dir).is_some_and(|p| p != first));
        wait_for("the release", || !blocked(&log));

        fs::write(dir.join("helper.quit"), "").unwrap();
        wait_for("the helper to exit", || helper.try_wait().unwrap().is_some());
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn a_tunnel_that_stops_carrying_traffic_gets_the_block_while_the_core_runs_and_ready_lifts_it() {
        let dir = scratch("kill-alive-dead-tunnel");
        let core = fake_core(&dir);
        let (bin, log) = stub_pfctl(&dir);
        let mut helper = start_helper_with_stub(&dir, &core, &bin);

        request_run_with_ips(&dir, "192.0.2.1");
        wait_for("a run", || child_pid(&dir).is_some());
        let child = child_pid(&dir).unwrap();
        sleep(Duration::from_millis(800));
        assert!(!blocked(&log));

        fs::write(dir.join("block"), "").unwrap();
        wait_for("the block", || blocked(&log));
        assert!(alive(child), "the core keeps running so the tunnel can recover");
        assert!(!dir.join("block").exists(), "the request is consumed");

        // A second request while the block is up does not switch the firewall on again.
        fs::write(dir.join("block"), "").unwrap();
        wait_for("the request to be consumed", || !dir.join("block").exists());
        assert_eq!(engages(&log), 1);

        fs::write(dir.join("ready"), "").unwrap();
        wait_for("the release", || !blocked(&log));
        assert!(alive(child));

        // And the core dying afterwards still blocks, as before.
        Command::new("kill").args(["-9", &child.to_string()]).status().unwrap();
        wait_for("the block after the core died", || blocked(&log));

        fs::write(dir.join("stop"), "").unwrap();
        fs::write(dir.join("helper.quit"), "").unwrap();
        wait_for("the helper to exit", || helper.try_wait().unwrap().is_some());
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn a_block_the_app_never_releases_is_dropped_after_the_hold_limit() {
        let dir = scratch("kill-hold-limit");
        let core = fake_core(&dir);
        let (bin, log) = stub_pfctl(&dir);
        let script = dir.join("helper.sh");
        fs::write(&script, super::super::HELPER).unwrap();
        let mut helper = Command::new("/bin/sh")
            .args([script.to_str().unwrap(), core.to_str().unwrap(), "unused.json", dir.to_str().unwrap(), &std::process::id().to_string()])
            .env("PATH", format!("{}:/usr/bin:/bin:/usr/sbin:/sbin", bin.display()))
            .env("WAYMARK_HOLD_MAX", "2")
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();

        request_run_with_ips(&dir, "192.0.2.1");
        wait_for("a run", || child_pid(&dir).is_some());
        fs::write(dir.join("block"), "").unwrap();
        wait_for("the block", || blocked(&log));
        wait_for("the limit to release it", || !blocked(&log));

        fs::write(dir.join("helper.quit"), "").unwrap();
        wait_for("the helper to exit", || helper.try_wait().unwrap().is_some());
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn the_block_lets_ipv6_neighbour_discovery_through() {
        let dir = scratch("kill-ndp");
        let core = fake_core(&dir);
        let (bin, log) = stub_pfctl(&dir);
        let mut helper = start_helper_with_stub(&dir, &core, &bin);

        request_run_with_ips(&dir, "192.0.2.1");
        wait_for("a run", || child_pid(&dir).is_some());
        fs::write(dir.join("down"), "").unwrap();
        wait_for("the block", || blocked(&log));

        let rules = log_of(&log);
        assert!(rules.contains("pass out quick inet6 proto icmp6 all icmp6-type { routersol, routeradv, neighbrsol, neighbradv }"), "{rules}");
        assert!(rules.contains("pass out quick inet6 from fe80::/10 to fe80::/10"), "{rules}");
        let pass_ndp = rules.find("icmp6-type").unwrap();
        assert!(pass_ndp < rules.find("block drop out all").unwrap(), "the final block comes after the pass rules");

        fs::write(dir.join("stop"), "").unwrap();
        fs::write(dir.join("helper.quit"), "").unwrap();
        wait_for("the helper to exit", || helper.try_wait().unwrap().is_some());
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn addresses_refreshed_after_the_run_started_are_allowed_and_junk_is_ignored() {
        let dir = scratch("kill-allow");
        let core = fake_core(&dir);
        let (bin, log) = stub_pfctl(&dir);
        let mut helper = start_helper_with_stub(&dir, &core, &bin);

        request_run_with_ips(&dir, "192.0.2.1");
        wait_for("a run", || child_pid(&dir).is_some());
        // The app learns of more addresses while connected; one entry is not an address at all.
        fs::write(dir.join("allow"), "192.0.2.1,198.51.100.5,2001:db8::5,evil }; pass all #,none,-\n").unwrap();
        fs::write(dir.join("down"), "").unwrap();
        wait_for("the block", || blocked(&log));

        let rules = log_of(&log);
        assert!(rules.contains("pass out quick to { 192.0.2.1 198.51.100.5 2001:db8::5 }"), "{rules}");
        assert!(!rules.contains("evil") && !rules.contains("pass all"), "{rules}");

        fs::write(dir.join("stop"), "").unwrap();
        fs::write(dir.join("helper.quit"), "").unwrap();
        wait_for("the helper to exit", || helper.try_wait().unwrap().is_some());
        let _ = fs::remove_dir_all(dir);
    }

    fn start_helper_with_env(dir: &Path, core: &Path, stub_bin: &Path, env: &[(&str, &str)]) -> Child {
        let script = dir.join("helper.sh");
        fs::write(&script, super::super::HELPER).unwrap();
        let mut command = Command::new("/bin/sh");
        command
            .args([script.to_str().unwrap(), core.to_str().unwrap(), "unused.json", dir.to_str().unwrap(), &std::process::id().to_string()])
            .env("PATH", format!("{}:/usr/bin:/bin:/usr/sbin:/sbin", stub_bin.display()))
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        for (key, value) in env {
            command.env(key, value);
        }
        command.spawn().unwrap()
    }

    #[test]
    fn the_blocked_marker_exists_exactly_while_a_block_is_up() {
        let dir = scratch("kill-marker");
        let core = fake_core(&dir);
        let (bin, log) = stub_pfctl(&dir);
        let mut helper = start_helper_with_stub(&dir, &core, &bin);

        request_run_with_ips(&dir, "192.0.2.1");
        wait_for("a run", || child_pid(&dir).is_some());
        assert!(!dir.join("blocked").exists());

        fs::write(dir.join("block"), "").unwrap();
        wait_for("the marker", || dir.join("blocked").exists());
        assert!(blocked(&log));

        fs::write(dir.join("ready"), "").unwrap();
        wait_for("the marker to go", || !dir.join("blocked").exists());
        assert!(!blocked(&log));

        fs::write(dir.join("down"), "").unwrap();
        wait_for("the marker again", || dir.join("blocked").exists());
        fs::write(dir.join("stop"), "").unwrap();
        wait_for("the marker to go with the release", || !dir.join("blocked").exists());

        fs::write(dir.join("helper.quit"), "").unwrap();
        wait_for("the helper to exit", || helper.try_wait().unwrap().is_some());
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn dns_is_let_through_only_briefly_while_a_new_run_comes_up_behind_a_block() {
        let dir = scratch("kill-dns-window");
        let core = fake_core(&dir);
        let (bin, log) = stub_pfctl(&dir);
        let mut helper = start_helper_with_env(&dir, &core, &bin, &[("WAYMARK_DNS_WINDOW", "2")]);

        request_run_with_ips(&dir, "192.0.2.1");
        wait_for("a run", || child_pid(&dir).is_some());
        let first = child_pid(&dir).unwrap();
        fs::write(dir.join("down"), "").unwrap();
        wait_for("the block", || blocked(&log));
        assert_eq!(log_of(&log).matches("port 53").count(), 0, "a plain block lets no DNS through");

        request_run_with_ips(&dir, "192.0.2.1");
        wait_for("the next run", || child_pid(&dir).is_some_and(|p| p != first));
        wait_for("the DNS window", || log_of(&log).matches("port 53").count() == 1);
        wait_for("the window to close and the rules to reload", || rule_loads(&log) == 3);
        assert_eq!(log_of(&log).matches("port 53").count(), 1, "the reloaded rules have no DNS pass");
        assert!(blocked(&log), "the block itself stays");

        fs::write(dir.join("stop"), "").unwrap();
        fs::write(dir.join("helper.quit"), "").unwrap();
        wait_for("the helper to exit", || helper.try_wait().unwrap().is_some());
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn a_connect_without_a_block_never_opens_dns() {
        let dir = scratch("kill-no-dns");
        let core = fake_core(&dir);
        let (bin, log) = stub_pfctl(&dir);
        let mut helper = start_helper_with_stub(&dir, &core, &bin);

        request_run_with_ips(&dir, "192.0.2.1");
        wait_for("a run", || child_pid(&dir).is_some());
        fs::write(dir.join("block"), "").unwrap();
        wait_for("the block", || blocked(&log));
        assert_eq!(log_of(&log).matches("port 53").count(), 0);

        fs::write(dir.join("stop"), "").unwrap();
        fs::write(dir.join("helper.quit"), "").unwrap();
        wait_for("the helper to exit", || helper.try_wait().unwrap().is_some());
        let _ = fs::remove_dir_all(dir);
    }

    // ── What the helper does not trust in the user's folder ─────────────────

    /// Starts the helper the way the root service runs, kept apart from the user's folder: its own
    /// files go to `run_dir`, and the configuration is copied and checked before it is used.
    fn start_isolated(dir: &Path, run_dir: &Path, core: &Path, config: &Path, stub_bin: Option<&Path>) -> Child {
        let script = dir.join("helper.sh");
        fs::write(&script, super::super::HELPER).unwrap();
        let path = match stub_bin {
            Some(bin) => format!("{}:/usr/bin:/bin:/usr/sbin:/sbin", bin.display()),
            None => "/usr/bin:/bin:/usr/sbin:/sbin".to_string(),
        };
        Command::new("/bin/sh")
            .args([script.to_str().unwrap(), core.to_str().unwrap(), config.to_str().unwrap(), dir.to_str().unwrap(), &std::process::id().to_string()])
            .env("PATH", path)
            .env("WAYMARK_ISOLATE", "1")
            .env("WAYMARK_RUN_DIR", run_dir)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap()
    }

    /// A configuration shaped like the app's, logging where the helper expects.
    fn app_config(dir: &Path, extra: &str) -> PathBuf {
        let path = dir.join("config.json");
        let text = format!(
            r#"{{"log":{{"level":"info","output":"{log}"}},"inbounds":[{{"type":"mixed","listen":"127.0.0.1","listen_port":28080}}],"outbounds":[{{"type":"direct","tag":"direct"}}]{extra}}}"#,
            log = dir.join("sing-box.log").display(),
        );
        fs::write(&path, text).unwrap();
        path
    }

    fn stop_helper(dir: &Path, helper: &mut Child) {
        fs::write(dir.join("stop"), "").unwrap();
        fs::write(dir.join("helper.quit"), "").unwrap();
        wait_for("the helper to exit", || helper.try_wait().unwrap().is_some());
    }

    /// A refusal shows up as a line in the helper's own log and no pid.
    fn refused(run_dir: &Path, dir: &Path) -> bool {
        fs::read_to_string(run_dir.join("sing-box.stderr.log")).unwrap_or_default().contains("refused to start") && child_pid(dir).is_none()
    }

    #[test]
    fn a_configuration_the_app_wrote_runs_from_a_copy_only_root_can_change() {
        let dir = scratch("iso-good");
        let run_dir = dir.join("root-owned");
        let core = fake_core(&dir);
        let config = app_config(&dir, "");
        let mut helper = start_isolated(&dir, &run_dir, &core, &config, None);

        request_run(&dir);
        wait_for("a run", || child_pid(&dir).is_some());
        let copy = fs::read_to_string(run_dir.join("config.json")).expect("the checked copy sits in the helper's own folder");
        assert!(copy.contains("28080"));
        // Changing the original now changes nothing about what runs.
        fs::write(&config, "{}").unwrap();
        assert!(fs::read_to_string(run_dir.join("config.json")).unwrap().contains("28080"));

        stop_helper(&dir, &mut helper);
        assert!(!run_dir.join("config.json").exists(), "the copy is removed when the helper ends");
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn a_configuration_that_logs_somewhere_else_is_refused() {
        // The log path is how a program running as the user could make root write a file anywhere.
        let dir = scratch("iso-log");
        let run_dir = dir.join("root-owned");
        let core = fake_core(&dir);
        let config = dir.join("config.json");
        fs::write(&config, r#"{"log":{"output":"/etc/hosts"},"outbounds":[{"type":"direct","tag":"direct"}]}"#).unwrap();
        let mut helper = start_isolated(&dir, &run_dir, &core, &config, None);

        request_run(&dir);
        wait_for("the refusal", || refused(&run_dir, &dir));
        assert!(!run_dir.join("config.json").exists());

        stop_helper(&dir, &mut helper);
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn options_that_read_or_write_other_files_are_refused() {
        for (name, extra) in [
            ("cache", r#","experimental":{"cache_file":{"enabled":true,"path":"/etc/cache.db"}}"#),
            ("ui", r#","experimental":{"clash_api":{"external_ui":"/etc/ui","external_controller":"127.0.0.1:1"}}"#),
            ("cert", r#","dns":{"servers":[{"type":"tls","tag":"t","server":"x","tls":{"certificate_path":"/etc/master.passwd"}}]}"#),
            ("ruleset", r#","route":{"rule_set":[{"type":"local","tag":"x","format":"binary","path":"/etc/master.passwd"}]}"#),
        ] {
            let dir = scratch(&format!("iso-{name}"));
            let run_dir = dir.join("root-owned");
            let core = fake_core(&dir);
            let config = app_config(&dir, extra);
            let mut helper = start_isolated(&dir, &run_dir, &core, &config, None);

            request_run(&dir);
            wait_for(&format!("the refusal of {name}"), || refused(&run_dir, &dir));

            stop_helper(&dir, &mut helper);
            let _ = fs::remove_dir_all(dir);
        }
    }

    #[test]
    fn the_downloaded_lists_in_the_apps_folder_are_allowed() {
        let dir = scratch("iso-lists");
        let run_dir = dir.join("root-owned");
        let core = fake_core(&dir);
        let list = format!(r#","route":{{"rule_set":[{{"type":"local","tag":"geoip-cn","format":"binary","path":"{}"}}]}}"#, dir.join("rule-sets/geoip-cn.srs").display());
        let config = app_config(&dir, &list);
        let mut helper = start_isolated(&dir, &run_dir, &core, &config, None);

        request_run(&dir);
        wait_for("a run", || child_pid(&dir).is_some());

        stop_helper(&dir, &mut helper);
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn a_missing_configuration_is_refused_not_run_from_wherever_it_appears_next() {
        let dir = scratch("iso-missing");
        let run_dir = dir.join("root-owned");
        let core = fake_core(&dir);
        let mut helper = start_isolated(&dir, &run_dir, &core, &dir.join("config.json"), None);

        request_run(&dir);
        wait_for("the refusal", || refused(&run_dir, &dir));

        stop_helper(&dir, &mut helper);
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn a_link_in_the_users_folder_is_not_followed_when_the_helper_writes_its_marker() {
        // `blocked` and `child.pid.tmp` are written by root inside a folder the user controls. A link
        // there must not turn that write into overwriting another file.
        let dir = scratch("iso-links");
        let run_dir = dir.join("root-owned");
        let victim = dir.join("victim.txt");
        fs::write(&victim, "precious").unwrap();
        std::os::unix::fs::symlink(&victim, dir.join("blocked")).unwrap();
        std::os::unix::fs::symlink(&victim, dir.join("child.pid.tmp")).unwrap();
        let core = fake_core(&dir);
        let config = app_config(&dir, "");
        let (bin, log) = stub_pfctl(&dir);
        let mut helper = start_isolated(&dir, &run_dir, &core, &config, Some(&bin));

        request_run_with_ips(&dir, "192.0.2.1");
        wait_for("a run", || child_pid(&dir).is_some());
        fs::write(dir.join("block"), "").unwrap();
        wait_for("the block", || blocked(&log));
        // The helper engages pfctl first and writes the marker a moment later, so the log alone
        // does not mean the marker is there yet. Wait for it to stop being a link.
        wait_for("the marker", || fs::symlink_metadata(dir.join("blocked")).is_ok_and(|m| !m.file_type().is_symlink()));

        assert_eq!(fs::read_to_string(&victim).unwrap(), "precious", "nothing was written through a link");
        assert!(!fs::symlink_metadata(dir.join("blocked")).unwrap().file_type().is_symlink(), "the link was replaced by the marker itself");

        stop_helper(&dir, &mut helper);
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn a_link_where_the_helper_keeps_its_log_is_replaced_not_appended_through() {
        let dir = scratch("iso-errlog");
        let run_dir = dir.join("root-owned");
        fs::create_dir_all(&run_dir).unwrap();
        let victim = dir.join("victim.txt");
        fs::write(&victim, "precious").unwrap();
        std::os::unix::fs::symlink(&victim, run_dir.join("sing-box.stderr.log")).unwrap();
        std::os::unix::fs::symlink(&victim, dir.join("sing-box.log")).unwrap();
        let core = fake_core(&dir);
        let config = app_config(&dir, "");
        let mut helper = start_isolated(&dir, &run_dir, &core, &config, None);

        request_run(&dir);
        wait_for("a run", || child_pid(&dir).is_some());
        let child = child_pid(&dir).unwrap();
        Command::new("kill").args(["-9", &child.to_string()]).status().unwrap();
        wait_for("the exit to be noted", || fs::read_to_string(run_dir.join("sing-box.stderr.log")).unwrap_or_default().contains("exited with status"));

        assert_eq!(fs::read_to_string(&victim).unwrap(), "precious");
        stop_helper(&dir, &mut helper);
        let _ = fs::remove_dir_all(dir);
    }

    // ── Starting the helper and installing the service ──────────────────────

    #[test]
    fn a_verified_copy_keeps_the_engine_only_when_it_matches_what_the_app_saw() {
        let dir = scratch("verified");
        let source = dir.join("engine");
        fs::write(&source, b"engine bytes").unwrap();
        let digest = crate::core::installer::sha256_file(&source).unwrap();
        let staged = dir.join("engine.new");
        let run = |digest: &str| {
            let command = super::super::verified_copy(&source, &staged.display().to_string(), digest);
            Command::new("/bin/sh").args(["-c", &command]).stderr(Stdio::null()).status().unwrap()
        };

        assert!(run(&digest).success());
        assert_eq!(fs::read(&staged).unwrap(), b"engine bytes");
        assert_eq!(fs::metadata(&staged).unwrap().modified().unwrap(), fs::metadata(&source).unwrap().modified().unwrap(), "the modification time is kept");

        let _ = fs::remove_file(&staged);
        // The file was replaced after the app looked at it.
        assert!(!run(&"0".repeat(64)).success());
        assert!(!staged.exists(), "a copy that does not match is removed");
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn the_helper_is_started_from_root_owned_copies_not_from_the_users_folder() {
        let dir = scratch("launch");
        let paths = paths_in(&dir);
        let engine = dir.join("core/sing-box");
        let command = super::super::launch_command(&paths, &engine, &"a".repeat(64), 4242);
        let run_dir = crate::paths::ROOT_RUN_DIR;
        assert!(command.contains(&format!("/bin/sh '{run_dir}/launch.sh' '{run_dir}/sing-box'")), "{command}");
        assert!(!command.contains(&format!("/bin/sh '{}", dir.display())), "root never runs a script from the user's folder");
        let verify = command.find("shasum").expect("the copy is checked");
        let launch = command.find("/bin/sh '/var/run").expect("and then used");
        assert!(verify < launch, "the check comes before anything runs");
        assert!(command.ends_with("echo $!"));
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn the_service_install_checks_the_engine_before_touching_the_running_service() {
        let commands = super::super::daemon::install_commands("<plist/>", Path::new("/Users/x/core/sing-box"), &"b".repeat(64));
        let at = |needle: &str| commands.iter().position(|c| c.contains(needle)).unwrap_or_else(|| panic!("no step with {needle}"));
        assert!(at("shasum") < at("launchctl bootout"), "a failed check must leave the service as it was");
        assert!(at("shasum") < at("mv -f"), "and nothing is moved into place unchecked");
        assert!(at("chown root:wheel") < at("shasum") || commands[at("shasum")].contains("cp "), "the copy is root's own");
        assert_eq!(commands[0], "set -e");
    }
}

mod supervisor_restore {
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::process::{Command, Stdio};
    use std::time::{Duration, Instant};

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("waymark-supervisor-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// Runs the supervisor with a stand-in sing-box that exits at once, and a restore script that
    /// leaves a marker. Returns whether the marker appeared and whether the saved-settings file is gone.
    fn run(dir: &Path, with_stop_file: bool) -> (bool, bool) {
        let core = dir.join("core");
        fs::write(&core, "#!/bin/sh\nexit 1\n").unwrap();
        Command::new("chmod").args(["+x", core.to_str().unwrap()]).status().unwrap();
        let script = dir.join("supervisor.sh");
        fs::write(&script, super::SUPERVISOR).unwrap();
        let marker = dir.join("restored");
        let restore = dir.join("system-proxy-restore.sh");
        fs::write(&restore, format!("#!/bin/sh\ntouch '{}'\n", marker.display())).unwrap();
        let saved = dir.join("system-proxy-saved.json");
        fs::write(&saved, "{}").unwrap();
        let stop = dir.join("stop");
        if with_stop_file {
            fs::write(&stop, "").unwrap();
        }
        // The stand-in sing-box fails, so the supervisor's own exit status says nothing here.
        let _ = Command::new("/bin/sh")
            .arg(&script)
            .args([core.to_str().unwrap(), "/dev/null", stop.to_str().unwrap(), &std::process::id().to_string(), "", restore.to_str().unwrap(), saved.to_str().unwrap()])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap()
            .wait()
            .unwrap();
        let deadline = Instant::now() + Duration::from_secs(5);
        while Instant::now() < deadline && !(marker.exists() || with_stop_file) {
            std::thread::sleep(Duration::from_millis(50));
        }
        (marker.exists(), !saved.exists())
    }

    #[test]
    fn a_run_that_ends_without_a_stop_request_puts_the_proxy_settings_back() {
        let dir = scratch("died");
        assert_eq!(run(&dir, false), (true, true));
        assert!(!dir.join("system-proxy-restore.sh").exists());
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn a_requested_stop_leaves_the_restore_to_the_app() {
        let dir = scratch("stopped");
        assert_eq!(run(&dir, true), (false, false));
        let _ = fs::remove_dir_all(dir);
    }
}
