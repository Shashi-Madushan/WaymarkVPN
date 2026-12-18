//! "Gravity": downloads the chosen lists, merges them, and compiles one rule-set the engine reads.
//! The same idea as Pi-hole's gravity database, with sing-box's compiled format in place of a database.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use super::parse::{self, parse, without_covered};
use super::settings::AdblockSettings;
use crate::error::{AppError, Result};

const MAX_LIST_BYTES: usize = 40 * 1024 * 1024;
const MAX_NAMES: usize = 2_000_000;
const TIMEOUT: Duration = Duration::from_secs(60);
pub const TAG: &str = "adblock-gravity";

/// What the last build made, for the page.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Built {
    /// A fingerprint of what went in, so an unchanged set is not compiled again.
    pub key: String,
    pub names: u64,
    pub built_at: u64,
    /// How many names each list gave, by list address.
    pub per_list: HashMap<String, u64>,
    /// Lists that could not be downloaded or read the last time, by address.
    pub failed: Vec<String>,
}

pub struct Layout {
    pub cache: PathBuf,
    pub rule_sets: PathBuf,
}

impl Layout {
    pub fn list_file(&self, url: &str) -> PathBuf {
        self.cache.join(format!("{}.txt", short_hash(url)))
    }
    /// When a list was last downloaded, in seconds since 1970.
    pub fn updated(&self, url: &str) -> Option<u64> {
        let modified = std::fs::metadata(self.list_file(url)).ok()?.modified().ok()?;
        modified.duration_since(SystemTime::UNIX_EPOCH).ok().map(|d| d.as_secs())
    }
    pub fn compiled(&self) -> PathBuf {
        self.rule_sets.join(format!("{TAG}.srs"))
    }
    fn meta(&self) -> PathBuf {
        self.cache.join("gravity.json")
    }
    pub fn built(&self) -> Built {
        std::fs::read(self.meta()).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
    }
}

fn short_hash(text: &str) -> String {
    Sha256::digest(text.as_bytes()).iter().take(8).map(|b| format!("{b:02x}")).collect()
}

/// A fingerprint of every name, so any change to the merged set is compiled again.
pub(super) fn names_key(names: &[String]) -> String {
    let mut hasher = Sha256::new();
    for name in names {
        hasher.update(name.as_bytes());
        hasher.update(b"\n");
    }
    hasher.finalize().iter().take(8).map(|b| format!("{b:02x}")).collect()
}

/// The addresses of the lists that are switched on.
pub fn selected(settings: &AdblockSettings) -> Vec<String> {
    settings.sources.iter().filter(|s| s.enabled).map(|s| s.url.clone()).collect()
}

fn fresh(path: &Path, days: u32) -> bool {
    let age = std::fs::metadata(path).ok().and_then(|m| m.modified().ok()).and_then(|t| SystemTime::now().duration_since(t).ok());
    age.is_some_and(|age| age < Duration::from_secs(u64::from(days) * 24 * 3600))
}

async fn download(url: &str, proxy: Option<&str>) -> Result<String> {
    let mut client = reqwest::Client::builder().user_agent(crate::app_config::user_agent()).timeout(TIMEOUT).redirect(crate::downloads::https_only_redirects());
    if let Some(proxy) = proxy {
        client = client.proxy(reqwest::Proxy::all(proxy)?);
    }
    let response = client.build()?.get(url).send().await?.error_for_status()?;
    let bytes = crate::downloads::read_limited(response, MAX_LIST_BYTES).await?;
    String::from_utf8(bytes).map_err(|_| AppError::Invalid("that list is not text".into()))
}

/// How `build` gets each list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fetch {
    /// Saved copies only, however old: never waits on the network (used while connecting).
    Saved,
    /// Saved copies that are recent, a new download for the rest.
    Due,
    /// A new download for every list.
    All,
}

/// The text of one list: the saved copy if it is recent, otherwise a new download (an old copy is kept if that fails).
async fn text_of(layout: &Layout, url: &str, days: u32, proxy: Option<&str>, fetch: Fetch) -> Result<String> {
    let file = layout.list_file(url);
    if fetch == Fetch::Saved {
        return std::fs::read_to_string(&file).map_err(|_| AppError::Invalid("not downloaded yet".into()));
    }
    if fetch == Fetch::Due && fresh(&file, days) {
        if let Ok(text) = std::fs::read_to_string(&file) {
            return Ok(text);
        }
    }
    match download(url, proxy).await {
        Ok(text) => {
            std::fs::create_dir_all(&layout.cache)?;
            crate::fsutil::write_private_atomic(&file, text.as_bytes())?;
            Ok(text)
        }
        Err(error) => std::fs::read_to_string(&file).map_err(|_| error),
    }
}

fn compile(binary: &Path, names: &[String], out: &Path) -> Result<()> {
    let source = out.with_extension("json");
    let json = serde_json::json!({ "version": 3, "rules": [{ "domain_suffix": names }] });
    crate::fsutil::write_private_atomic(&source, &serde_json::to_vec(&json)?)?;
    let output = std::process::Command::new(binary).args(["rule-set", "compile"]).arg(&source).arg("-o").arg(out).output()?;
    let _ = std::fs::remove_file(&source);
    if output.status.success() {
        return Ok(());
    }
    Err(AppError::Invalid(format!("the engine could not compile the block list: {}", String::from_utf8_lossy(&output.stderr).trim())))
}

/// Gathers the chosen lists and makes the compiled rule-set. Returns what it made, or `None` when no list is chosen.
/// Lists that fail to download are skipped (and named in the second part), so one bad address does not stop the rest.
pub async fn build(layout: &Layout, binary: &Path, settings: &AdblockSettings, proxy: Option<&str>, fetch: Fetch) -> Result<(Option<Built>, Vec<String>)> {
    let lists = selected(settings);
    if lists.is_empty() {
        let _ = std::fs::remove_file(layout.compiled());
        return Ok((None, Vec::new()));
    }
    let (mut block, mut allow, mut per_list, mut failed) = (HashSet::new(), HashSet::new(), HashMap::new(), Vec::new());
    for url in &lists {
        match text_of(layout, url, settings.refresh_days, proxy, fetch).await {
            Ok(text) => {
                let parsed = parse(&text);
                per_list.insert(url.clone(), parsed.block.len() as u64);
                block.extend(parsed.block);
                allow.extend(parsed.allow);
            }
            Err(_) => failed.push(url.clone()),
        }
    }
    if block.is_empty() {
        return Err(AppError::Invalid("none of the block lists could be downloaded. Check your connection and try again.".into()));
    }
    allow.extend(settings.allow.iter().cloned());
    block.retain(|name| !allow.contains(name));
    let names = without_covered(block);
    if names.len() > MAX_NAMES {
        return Err(AppError::Invalid("the chosen lists are too large together; remove one".into()));
    }
    let key = names_key(&names);
    let mut built = layout.built();
    if built.key == key && layout.compiled().is_file() {
        built.per_list = per_list;
        built.failed = failed.clone();
        return Ok((Some(built), failed));
    }
    std::fs::create_dir_all(&layout.rule_sets)?;
    let binary = binary.to_path_buf();
    let out = layout.compiled();
    let to_compile = names.clone();
    tauri::async_runtime::spawn_blocking(move || compile(&binary, &to_compile, &out)).await.map_err(|e| AppError::Invalid(e.to_string()))??;
    let built_at = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let built = Built { key, names: names.len() as u64, built_at, per_list, failed: failed.clone() };
    std::fs::create_dir_all(&layout.cache)?;
    crate::fsutil::write_private_atomic(&layout.meta(), &serde_json::to_vec(&built)?)?;
    Ok((Some(built), failed))
}

/// A list someone recommends, from the "find lists" page.
#[derive(Clone, Debug, Serialize)]
pub struct Suggestion {
    pub name: String,
    pub url: String,
}

/// Reads the page at `address`: every line that is an https link is a list worth offering.
pub async fn suggestions(address: &str, proxy: Option<&str>) -> Result<Vec<Suggestion>> {
    if !valid_url(address) {
        return Err(AppError::Invalid("set an address to find lists at first (it must start with https://)".into()));
    }
    let found = parse_suggestions(&download(address, proxy).await?);
    if found.is_empty() {
        return Err(AppError::Invalid("that page has no list addresses in it. It should have one https link per line.".into()));
    }
    Ok(found)
}

/// Every line that is an https link, once each.
pub fn parse_suggestions(text: &str) -> Vec<Suggestion> {
    let mut seen = HashSet::new();
    text.lines()
        .map(str::trim)
        .filter(|line| valid_url(line) && seen.insert(line.to_string()))
        .take(200)
        .map(|url| Suggestion { name: super::settings::name_from_url(url), url: url.to_string() })
        .collect()
}

/// Whether a custom list address is acceptable: a plain https link.
pub fn valid_url(url: &str) -> bool {
    url.starts_with("https://") && url.len() < 500 && !url.contains(char::is_whitespace) && parse::valid_name(url.trim_start_matches("https://").split(['/', ':', '?']).next().unwrap_or(""))
}
