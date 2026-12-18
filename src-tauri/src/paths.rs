use std::fs;
use std::io;
use std::path::{Path, PathBuf};

pub fn adopt_legacy_dir(new_dir: &Path, legacy_dirs: &[PathBuf]) -> io::Result<bool> {
    let in_use = fs::read_dir(new_dir).map(|mut entries| entries.next().is_some()).unwrap_or(false);
    if in_use {
        return Ok(false);
    }
    let Some(legacy) = legacy_dirs.iter().find(|dir| dir.is_dir() && dir.as_path() != new_dir) else {
        return Ok(false);
    };
    if let Some(parent) = new_dir.parent() {
        fs::create_dir_all(parent)?;
    }
    let _ = fs::remove_dir(new_dir); // an empty folder would block the move
    fs::rename(legacy, new_dir)?;
    Ok(true)
}

/// Where the root helper keeps what only root may change; created by the helper itself.
#[cfg(not(windows))]
pub const ROOT_RUN_DIR: &str = "/var/run/com.apzur.waymark";
const STDERR_LOG: &str = "sing-box.stderr.log";

#[derive(Clone)]
pub struct AppPaths {
    data_dir: PathBuf,
}

impl AppPaths {
    pub fn new(data_dir: PathBuf) -> io::Result<Self> {
        fs::create_dir_all(&data_dir)?;
        crate::fsutil::restrict_dir(&data_dir);
        Ok(Self { data_dir })
    }

    pub fn data_dir(&self) -> PathBuf {
        self.data_dir.clone()
    }

    pub fn store_file(&self) -> PathBuf {
        self.data_dir.join("data.json")
    }

    pub fn core_dir(&self) -> PathBuf {
        self.data_dir.join("core")
    }

    /// Where one core's downloaded versions live: `core/<id>/<version>/`.
    pub fn core_dir_for(&self, core_id: &str) -> PathBuf {
        self.core_dir().join(core_id)
    }

    pub fn usage_db(&self) -> PathBuf {
        self.data_dir.join("usage.db")
    }

    /// Small PNG copies of installed apps' icons, for the Apps tab.
    pub fn app_icons_dir(&self) -> PathBuf {
        self.data_dir.join("app-icons")
    }

    /// Where the country and category lists live, one `.srs` file per list.
    pub fn rule_sets_dir(&self) -> PathBuf {
        self.data_dir.join("rule-sets")
    }

    pub fn config_file(&self) -> PathBuf {
        self.data_dir.join("config.json")
    }

    pub fn log_file(&self) -> PathBuf {
        self.data_dir.join("sing-box.log")
    }

    pub fn active_log_file(&self) -> PathBuf {
        let own = self.log_file();
        #[cfg(windows)]
        {
            let service = crate::runner::service::logs_dir().join("sing-box.log");
            let modified = |path: &Path| fs::metadata(path).and_then(|m| m.modified()).ok();
            match (modified(&own), modified(&service)) {
                (Some(own_time), Some(service_time)) if service_time > own_time => return service,
                (None, Some(_)) => return service,
                _ => {}
            }
        }
        own
    }

    pub fn stderr_log(&self) -> PathBuf {
        let own = self.data_dir.join(STDERR_LOG);
        #[cfg(windows)]
        let root = crate::runner::service::logs_dir().join(STDERR_LOG);
        #[cfg(not(windows))]
        let root = Path::new(ROOT_RUN_DIR).join(STDERR_LOG);
        let modified = |path: &Path| fs::metadata(path).and_then(|m| m.modified()).ok();
        match (modified(&own), modified(&root)) {
            (Some(own_time), Some(root_time)) if root_time > own_time => root,
            (None, Some(_)) => root,
            _ => own,
        }
    }

    pub fn stop_file(&self) -> PathBuf {
        self.data_dir.join("stop")
    }

    /// Like `stop_file`, but the root helper keeps the kill-switch block up; see `runner/helper.sh`.
    pub fn down_file(&self) -> PathBuf {
        self.data_dir.join("down")
    }

    /// The server addresses the kill switch lets through, refreshed by the app; see `allowlist`.
    pub fn allow_file(&self) -> PathBuf {
        self.data_dir.join("allow")
    }

    /// Written by the app once a run is verified: the root helper then takes the kill-switch block down.
    pub fn ready_file(&self) -> PathBuf {
        self.data_dir.join("ready")
    }

    /// Written by the app when the tunnel stops carrying traffic: the helper puts the block up.
    pub fn block_file(&self) -> PathBuf {
        self.data_dir.join("block")
    }

    /// Exists while the root helper holds a kill-switch block; read by the app to tell the user.
    pub fn blocked_file(&self) -> PathBuf {
        self.data_dir.join("blocked")
    }

    /// Written by the app to ask the root helper for a run; see `runner/helper.sh`.
    pub fn helper_start_file(&self) -> PathBuf {
        self.data_dir.join("helper.start")
    }

    /// Written by the app to ask the root helper for the transparent hotspot; see `features::gateway`.
    pub fn hotspot_file(&self) -> PathBuf {
        self.data_dir.join("hotspot")
    }

    /// Written by the app to ask the root helper to point this Mac's DNS at the tunnel; see `features::adblock`.
    pub fn dns_file(&self) -> PathBuf {
        self.data_dir.join("dns")
    }

    pub fn helper_quit_file(&self) -> PathBuf {
        self.data_dir.join("helper.quit")
    }

    /// Written by the root helper with the pid of the sing-box it started.
    pub fn child_pid_file(&self) -> PathBuf {
        self.data_dir.join("child.pid")
    }

    /// The proxy settings Waymark saved before setting the system proxy; see `sysproxy`.
    pub fn system_proxy_snapshot(&self) -> PathBuf {
        self.data_dir.join("system-proxy-saved.json")
    }

    /// Puts the saved proxy settings back; the supervisor runs it if the app dies.
    #[cfg_attr(windows, allow(dead_code))]
    pub fn system_proxy_script(&self) -> PathBuf {
        self.data_dir.join("system-proxy-restore.sh")
    }

    #[cfg_attr(windows, allow(dead_code))]
    pub fn supervisor_script(&self) -> PathBuf {
        self.data_dir.join("supervisor.sh")
    }

    pub fn reset_runtime_files(&self) -> io::Result<()> {
        let log = self.log_file();
        if fs::metadata(&log).map(|m| m.len() > 0).unwrap_or(false) {
            let _ = fs::rename(&log, log.with_extension("log.prev"));
        }
        crate::fsutil::create_private(&log)?;
        match fs::remove_file(self.stop_file()) {
            Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e),
            _ => Ok(()),
        }
    }
}

#[cfg(test)]
#[path = "tests/paths.rs"]
mod tests;
