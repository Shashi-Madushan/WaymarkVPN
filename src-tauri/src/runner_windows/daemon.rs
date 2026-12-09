use std::os::windows::process::CommandExt;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use windows_service::service::{ServiceAccess, ServiceState};
use windows_service::service_manager::{ServiceManager, ServiceManagerAccess};

use super::service::{install_dir, sha256_file};
use super::CREATE_NO_WINDOW;
use crate::error::{AppError, Result};
use crate::paths::AppPaths;
use crate::winservice::{self, SERVICE_NAME};

pub fn installed() -> bool {
    open_service(ServiceAccess::QUERY_STATUS).is_ok()
}

pub fn binary_current(binary: &Path) -> bool {
    let dir = install_dir();
    let recorded = std::fs::read_to_string(dir.join("engine").join("sing-box.sha256")).unwrap_or_default();
    let same_engine = sha256_file(binary).is_ok_and(|hash| hash == recorded.trim());
    let same_exe = match (
        std::env::current_exe().ok().and_then(|p| sha256_file(&p).ok()),
        sha256_file(&dir.join("waymark-vpn.exe")).ok(),
    ) {
        (Some(ours), Some(installed)) => ours == installed,
        _ => false,
    };
    same_engine && same_exe
}

/// Installs or updates the service, asking Windows for permission once.
pub async fn install(_paths: &AppPaths, binary: &Path, cancel: Option<&AtomicBool>) -> Result<()> {
    let sha = sha256_file(binary).map_err(AppError::Launch)?;
    let exe = std::env::current_exe()?;
    let sid = user_sid()?;
    let script = winservice::install_script(&exe.to_string_lossy(), &binary.to_string_lossy(), &sha, &sid).map_err(AppError::Launch)?;
    run_elevated(&script, cancel).await?;
    if installed() {
        Ok(())
    } else {
        Err(AppError::Launch("the helper service is not there after the install".into()))
    }
}

pub async fn uninstall() -> Result<()> {
    if !installed() {
        return Ok(());
    }
    run_elevated(&winservice::uninstall_script(), None).await
}

/// Starts the service if it is stopped. The install lets the signed-in user do this.
pub fn ensure_running() -> Result<()> {
    let service = open_service(ServiceAccess::QUERY_STATUS | ServiceAccess::START).map_err(|e| AppError::Launch(format!("the Waymark helper service is not available: {}", describe(&e))))?;
    let state = |s: &windows_service::service::Service| s.query_status().map(|status| status.current_state).unwrap_or(ServiceState::Stopped);
    if state(&service) == ServiceState::Stopped {
        service.start::<&str>(&[]).map_err(|e| AppError::Launch(format!("the Waymark helper service did not start: {}", describe(&e))))?;
    }
    let started = Instant::now();
    while state(&service) != ServiceState::Running {
        if started.elapsed() > Duration::from_secs(10) {
            return Err(AppError::Launch("the Waymark helper service did not start; try Repair in Diagnostics".into()));
        }
        std::thread::sleep(Duration::from_millis(200));
    }
    Ok(())
}

fn describe(error: &windows_service::Error) -> String {
    match std::error::Error::source(error) {
        Some(source) => format!("{error}: {source}"),
        None => error.to_string(),
    }
}

fn open_service(access: ServiceAccess) -> windows_service::Result<windows_service::service::Service> {
    ServiceManager::local_computer(None::<&str>, ServiceManagerAccess::CONNECT)?.open_service(SERVICE_NAME, access)
}

/// The signed-in user's SID, which the service lets onto its pipe.
fn user_sid() -> Result<String> {
    let out = Command::new("whoami").args(["/user", "/fo", "csv", "/nh"]).creation_flags(CREATE_NO_WINDOW).output()?;
    winservice::parse_whoami_sid(&String::from_utf8_lossy(&out.stdout)).ok_or_else(|| AppError::Launch("could not tell which Windows account this is".into()))
}

/// Runs `script` as administrator and waits. Declining the Windows prompt is `Cancelled`.
async fn run_elevated(script: &str, cancel: Option<&AtomicBool>) -> Result<()> {
    use std::io::Read;
    let log_path = std::env::temp_dir().join(format!("waymark-install-{}.log", std::process::id()));
    let _ = std::fs::remove_file(&log_path);
    let wrapper = format!(
        "$ErrorActionPreference = 'Continue'; Start-Transcript -Path {} -Force | Out-Null; try {{ {} }} catch {{ Write-Output \"ERROR: $($_.Exception.Message)\"; exit 1 }} finally {{ Stop-Transcript | Out-Null }}",
        ps_quote(&log_path.to_string_lossy()),
        script
    );
    let launcher = format!(
        "$p = Start-Process powershell.exe -Verb RunAs -Wait -PassThru -WindowStyle Hidden -ArgumentList '-NoProfile','-EncodedCommand','{}'; exit $p.ExitCode",
        winservice::encode_script(&wrapper)
    );
    let mut child = Command::new("powershell.exe")
        .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", &launcher])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .creation_flags(CREATE_NO_WINDOW)
        .spawn()?;
    let stderr_handle = child.stderr.take().map(|mut stream| {
        std::thread::spawn(move || {
            let mut text = String::new();
            let _ = stream.read_to_string(&mut text);
            text
        })
    });
    loop {
        if let Some(status) = child.try_wait()? {
            if status.success() {
                let _ = std::fs::remove_file(&log_path);
                return Ok(());
            }
            let outer_stderr = stderr_handle.and_then(|h| h.join().ok()).unwrap_or_default();
            let detail = std::fs::read_to_string(&log_path).unwrap_or_default();
            let _ = std::fs::remove_file(&log_path);
            let combined_lower = format!("{outer_stderr}\n{detail}").to_ascii_lowercase();
            if combined_lower.contains("canceled") || combined_lower.contains("cancelled") || combined_lower.contains("1223") {
                return Err(AppError::Cancelled);
            }
            let last_error = detail
                .lines()
                .rev()
                .find(|line| line.starts_with("ERROR:"))
                .map(|line| line.trim_start_matches("ERROR: ").trim().to_string())
                .or_else(|| {
                    let trimmed = outer_stderr.trim();
                    (!trimmed.is_empty()).then(|| trimmed.to_string())
                })
                .or_else(|| {
                    detail
                        .lines()
                        .rev()
                        .map(str::trim)
                        .find(|line| !line.is_empty() && !line.starts_with("****") && !line.starts_with("Windows PowerShell transcript") && !line.starts_with("End time:"))
                        .map(str::to_string)
                })
                .unwrap_or_else(|| "(no output)".into());
            return Err(AppError::Launch(format!("installing the Waymark helper service failed ({status}): {last_error}")));
        }

        if cancel.is_some_and(|c| c.load(Ordering::SeqCst)) {
            let _ = child.kill();
            let _ = std::fs::remove_file(&log_path);
            return Err(AppError::Cancelled);
        }
        tokio::time::sleep(Duration::from_millis(200)).await;
    }
}

fn ps_quote(value: &str) -> String {
    format!("'{}'", value.replace('\'', "''"))
}
