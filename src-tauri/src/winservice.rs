#![cfg_attr(not(windows), allow(dead_code))]

use serde::{Deserialize, Serialize};
use serde_json::Value;

pub const SERVICE_NAME: &str = "WaymarkHelper";
pub const PIPE_NAME: &str = r"\\.\pipe\com.apzur.waymark.helper";
/// The service's configuration may not be larger than this.
pub const MAX_CONFIG_BYTES: usize = 4 * 1024 * 1024;

/// What the app asks of the service. One JSON object per line.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum Request {
    Start { config: Value },
    Status,
    Stop,
}

/// What the service answers. One JSON object per line.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Reply {
    pub ok: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pid: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

impl Reply {
    pub fn fail(message: impl Into<String>) -> Self {
        Reply { ok: false, error: Some(message.into()), ..Reply::default() }
    }
    pub fn ok() -> Self {
        Reply { ok: true, ..Reply::default() }
    }
}

pub fn parse_request(line: &str) -> Result<Request, String> {
    serde_json::from_str(line.trim()).map_err(|error| format!("unreadable request: {error}"))
}

const FORBIDDEN_KEYS: [&str; 14] = [
    "external_ui",
    "external_ui_download_url",
    "external_ui_download_detour",
    "cache_file",
    "v2ray_api",
    "certificate_path",
    "certificate_directory_path",
    "key_path",
    "private_key_path",
    "config_path",
    "state_directory",
    "plugin",
    "plugin_opts",
    "ntp",
];

pub fn validate_config(config: &Value) -> Result<(), String> {
    let object = config.as_object().ok_or("the configuration is not a JSON object")?;
    if config.to_string().len() > MAX_CONFIG_BYTES {
        return Err("the configuration is too large".into());
    }
    let has_tun = object.get("inbounds").and_then(Value::as_array).is_some_and(|list| list.iter().any(|i| i.get("type").and_then(Value::as_str) == Some("tun")));
    if !has_tun {
        return Err("the configuration has no tun inbound".into());
    }
    if let Some(key) = find_forbidden_key(config) {
        return Err(format!("the configuration uses \"{key}\", which the helper does not allow"));
    }
    if let Some(sets) = object.get("route").and_then(|r| r.get("rule_set")).and_then(Value::as_array) {
        for set in sets {
            match set.get("type").and_then(Value::as_str) {
                Some("local") => {
                    let path = set.get("path").and_then(Value::as_str).unwrap_or_default();
                    if !is_absolute_windows_path(path) || !path.to_ascii_lowercase().ends_with(".srs") || path.contains("..") {
                        return Err(format!("a rule set path is not allowed: {path}"));
                    }
                }
                _ => return Err("only local rule sets are allowed".into()),
            }
        }
    }
    Ok(())
}

fn find_forbidden_key(value: &Value) -> Option<&'static str> {
    match value {
        Value::Object(map) => {
            for (key, inner) in map {
                if let Some(bad) = FORBIDDEN_KEYS.iter().find(|bad| *bad == key) {
                    return Some(bad);
                }
                if let Some(bad) = find_forbidden_key(inner) {
                    return Some(bad);
                }
            }
            None
        }
        Value::Array(list) => list.iter().find_map(find_forbidden_key),
        _ => None,
    }
}

fn is_absolute_windows_path(path: &str) -> bool {
    let bytes = path.as_bytes();
    bytes.len() > 3 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' && (bytes[2] == b'\\' || bytes[2] == b'/')
}

/// The configuration with `log.output` pointing at the service's own log, which is what runs.
pub fn with_service_log(mut config: Value, log_path: &str) -> Value {
    if let Some(root) = config.as_object_mut() {
        let log = root.entry("log").or_insert_with(|| serde_json::json!({}));
        if !log.is_object() {
            *log = serde_json::json!({});
        }
        log["output"] = Value::String(log_path.to_string());
    }
    config
}

/// Whether `sid` is shaped like a Windows SID, so it can go into a descriptor without surprises.
pub fn is_sid(sid: &str) -> bool {
    let mut parts = sid.split('-');
    parts.next() == Some("S")
        && parts.next() == Some("1")
        && {
            let rest: Vec<&str> = parts.collect();
            rest.len() >= 2 && rest.len() <= 16 && rest.iter().all(|p| !p.is_empty() && p.len() <= 12 && p.bytes().all(|b| b.is_ascii_digit()))
        }
}

/// The SID in the output of `whoami /user /fo csv /nh`: `"DOMAIN\user","S-1-5-21-..."`.
pub fn parse_whoami_sid(output: &str) -> Option<String> {
    let sid = output.trim().rsplit(',').next()?.trim().trim_matches('"').to_string();
    is_sid(&sid).then_some(sid)
}

/// The pipe's access list: SYSTEM and Administrators fully, the installing user read and write.
pub fn pipe_sddl(user_sid: &str) -> Option<String> {
    is_sid(user_sid).then(|| format!("D:(A;;GA;;;SY)(A;;GA;;;BA)(A;;GRGW;;;{user_sid})"))
}

pub fn service_sddl(user_sid: &str) -> Option<String> {
    is_sid(user_sid).then(|| {
        format!("D:(A;;CCLCSWRPWPDTLOCRRC;;;SY)(A;;CCDCLCSWRPWPDTLOCRSDRCWDWO;;;BA)(A;;CCLCSWLOCRRC;;;IU)(A;;CCLCSWLOCRRC;;;SU)(A;;RPLCRC;;;{user_sid})")
    })
}

fn ps_quote(text: &str) -> String {
    format!("'{}'", text.replace('\'', "''"))
}

pub fn install_script(app_exe: &str, engine_exe: &str, engine_sha256: &str, user_sid: &str) -> Result<String, String> {
    if !is_sid(user_sid) {
        return Err("the user account could not be identified".into());
    }
    let service_sddl = service_sddl(user_sid).ok_or("bad SID")?;
    Ok(format!(
        r#"$ErrorActionPreference = 'Stop'
$d = Join-Path $env:ProgramData 'Waymark'
$name = '{name}'
if (Get-Service -Name $name -ErrorAction SilentlyContinue) {{
  & sc.exe stop $name | Out-Null
  for ($i = 0; $i -lt 40; $i++) {{ if ((Get-Service -Name $name).Status -eq 'Stopped') {{ break }}; Start-Sleep -Milliseconds 250 }}
  & sc.exe delete $name | Out-Null
  Start-Sleep -Milliseconds 500
}}
New-Item -ItemType Directory -Force -Path $d, (Join-Path $d 'engine'), (Join-Path $d 'run'), (Join-Path $d 'logs') | Out-Null
& icacls.exe $d /inheritance:r /grant:r '*S-1-5-18:(OI)(CI)F' '*S-1-5-32-544:(OI)(CI)F' '*{sid}:(OI)(CI)RX' | Out-Null
if ($LASTEXITCODE -ne 0) {{ throw "icacls failed on $d (exit $LASTEXITCODE)" }}
& icacls.exe (Join-Path $d 'run') /inheritance:r /grant:r '*S-1-5-18:(OI)(CI)F' '*S-1-5-32-544:(OI)(CI)F' | Out-Null
if ($LASTEXITCODE -ne 0) {{ throw "icacls failed on run folder (exit $LASTEXITCODE)" }}
& icacls.exe (Join-Path $d 'logs') /inheritance:r /grant:r '*S-1-5-18:(OI)(CI)F' '*S-1-5-32-544:(OI)(CI)F' '*{sid}:(OI)(CI)M' | Out-Null
if ($LASTEXITCODE -ne 0) {{ throw "icacls failed on logs folder (exit $LASTEXITCODE)" }}
Copy-Item -LiteralPath {app} -Destination (Join-Path $d 'waymark-vpn.exe') -Force
$loader = Join-Path (Split-Path -Parent {app}) 'WebView2Loader.dll'
if (Test-Path -LiteralPath $loader) {{ Copy-Item -LiteralPath $loader -Destination $d -Force }}
Copy-Item -LiteralPath {engine} -Destination (Join-Path $d 'engine\sing-box.exe') -Force
$hash = (Get-FileHash -Algorithm SHA256 -LiteralPath (Join-Path $d 'engine\sing-box.exe')).Hash.ToLower()
if ($hash -ne {sha}) {{ throw 'the engine changed while it was being copied' }}
Set-Content -LiteralPath (Join-Path $d 'engine\sing-box.sha256') -Value $hash -NoNewline
$bin = '"' + (Join-Path $d 'waymark-vpn.exe') + '" --service --user-sid {sid}'
New-Service -Name $name -BinaryPathName $bin -DisplayName 'Waymark Helper' -StartupType Manual | Out-Null
& sc.exe description $name 'Runs the Waymark VPN tunnel for the Waymark app.' | Out-Null
& sc.exe sdset $name {sddl} | Out-Null
if ($LASTEXITCODE -ne 0) {{ throw "sc.exe sdset failed (exit $LASTEXITCODE)" }}
"#,
        name = SERVICE_NAME,
        app = ps_quote(app_exe),
        engine = ps_quote(engine_exe),
        sha = ps_quote(&engine_sha256.to_ascii_lowercase()),
        sid = user_sid,
        sddl = ps_quote(&service_sddl),
    ))
}

/// The script that removes the service and its folder.
pub fn uninstall_script() -> String {
    format!(
        r#"$ErrorActionPreference = 'SilentlyContinue'
$d = Join-Path $env:ProgramData 'Waymark'
$name = '{name}'
& sc.exe stop $name | Out-Null
for ($i = 0; $i -lt 40; $i++) {{ if ((Get-Service -Name $name).Status -eq 'Stopped') {{ break }}; Start-Sleep -Milliseconds 250 }}
& sc.exe delete $name | Out-Null
Start-Sleep -Milliseconds 500
Remove-Item -LiteralPath $d -Recurse -Force
"#,
        name = SERVICE_NAME
    )
}

pub fn encode_script(script: &str) -> String {
    use base64::Engine;
    let bytes: Vec<u8> = script.encode_utf16().flat_map(u16::to_le_bytes).collect();
    base64::engine::general_purpose::STANDARD.encode(bytes)
}

#[cfg(test)]
#[path = "tests/winservice.rs"]
mod tests;
