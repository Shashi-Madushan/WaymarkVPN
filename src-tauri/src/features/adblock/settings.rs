use serde::{Deserialize, Serialize};

use crate::error::{AppError, Result};

const MAX_ENTRIES: usize = 2000;
const MAX_SOURCES: usize = 40;

/// What a blocked name lookup is answered with.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum BlockMode {
    /// The empty address (0.0.0.0). Apps give up at once. Pi-hole's default.
    #[default]
    Null,
    /// "That name does not exist."
    Nxdomain,
}

/// One list of names to block, from an address the user can change.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ListSource {
    pub name: String,
    pub url: String,
    pub enabled: bool,
}

impl Default for ListSource {
    fn default() -> Self {
        Self { name: String::new(), url: String::new(), enabled: true }
    }
}

/// What a new install starts with. These are ordinary entries: edit or remove them like any other.
fn starter_sources() -> Vec<ListSource> {
    [
        ("StevenBlack Unified Hosts", "https://raw.githubusercontent.com/StevenBlack/hosts/master/hosts"),
        ("Peter Lowe's Ad Servers", "https://pgl.yoyo.org/adservers/serverlist.php?hostformat=hosts&showintro=0&mimetype=plaintext"),
        ("AdGuard DNS filter", "https://adguardteam.github.io/AdGuardSDNSFilter/Filters/filter.txt"),
    ]
    .into_iter()
    .map(|(name, url)| ListSource { name: name.into(), url: url.into(), enabled: true })
    .collect()
}

const DEFAULT_SUGGESTIONS: &str = "https://v.firebog.net/hosts/lists.php?type=tick";

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct AdblockSettings {
    pub enabled: bool,
    pub block_mode: BlockMode,
    /// The lists to download and merge. Start with a few, then add, edit, switch off or remove any of them.
    pub sources: Vec<ListSource>,
    /// Where "Find lists" looks: a plain text page with one list address per line.
    pub suggestions_url: String,
    /// How many days a downloaded list is used before it is fetched again.
    pub refresh_days: u32,
    /// Patterns for names to block, for example `^ads[0-9]*\.`.
    pub regex: Vec<String>,
    /// Point this Mac's DNS at the tunnel while connected (Full System mode on macOS), so the lookups reach layer 1.
    pub capture_dns: bool,
    /// Tell browsers and the system not to send their lookups around the blocker (Firefox's secure DNS, iCloud Private Relay).
    pub block_bypass: bool,
    /// Layer 1: answer lookups of blocked names with an empty address.
    pub dns_layer: bool,
    /// Layer 2: cut connections to blocked names that skipped the lookup (own DNS, cached or fixed addresses).
    pub connection_layer: bool,
    /// Names the user added to the block list.
    pub custom_block: Vec<String>,
    /// Names that are never blocked.
    pub allow: Vec<String>,
    /// Which starter entries these settings have already been given. Missing (0) in files from before it existed.
    #[serde(default)]
    pub starter: u32,
}

const STARTER: u32 = 1;

/// Names the starter lists block that people need: `t.co` is in Peter Lowe's list, and every link on X goes through it.
/// Ordinary entries of "Never block", so they can be removed.
const STARTER_ALLOW: [&str; 1] = ["t.co"];

impl AdblockSettings {
    /// Adds starter entries that appeared after these settings were saved. Each is added once, so one the user removed stays removed.
    pub fn with_starters(mut self) -> Self {
        if self.starter < STARTER {
            for name in STARTER_ALLOW {
                if !self.allow.iter().any(|a| a == name) && !self.custom_block.iter().any(|b| b == name) {
                    self.allow.push(name.into());
                }
            }
            self.starter = STARTER;
        }
        self
    }
}

impl Default for AdblockSettings {
    fn default() -> Self {
        Self {
            enabled: false,
            block_mode: BlockMode::Null,
            sources: starter_sources(),
            suggestions_url: DEFAULT_SUGGESTIONS.into(),
            refresh_days: 3,
            regex: Vec::new(),
            capture_dns: true,
            block_bypass: true,
            dns_layer: true,
            connection_layer: true,
            custom_block: Vec::new(),
            allow: STARTER_ALLOW.iter().map(|n| n.to_string()).collect(),
            starter: STARTER,
        }
    }
}

/// `https://Ads.Example.com/path` and `*.ads.example.com` both become `ads.example.com`.
pub fn normalize_domain(text: &str) -> Option<String> {
    let mut name = text.trim().to_lowercase();
    if let Some((_, rest)) = name.split_once("://") {
        name = rest.to_string();
    }
    let name = name.split(['/', '?', '#']).next().unwrap_or("").trim_start_matches("*.").trim_matches('.');
    let name = name.split(':').next().unwrap_or("");
    let valid = !name.is_empty()
        && name.len() <= 253
        && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '.' || c == '_')
        && !name.contains("..");
    valid.then(|| name.to_string())
}

fn clean(entries: &[String], what: &str) -> Result<Vec<String>> {
    if entries.len() > MAX_ENTRIES {
        return Err(AppError::Invalid(format!("the {what} list has too many entries; remove some")));
    }
    let mut out: Vec<String> = Vec::new();
    for entry in entries.iter().filter(|e| !e.trim().is_empty()) {
        let name = normalize_domain(entry).ok_or_else(|| AppError::Invalid(format!("\"{}\" is not a website name. Use a name such as ads.example.com", entry.trim())))?;
        if !out.contains(&name) {
            out.push(name);
        }
    }
    Ok(out)
}

fn clean_regex(patterns: &[String]) -> Result<Vec<String>> {
    if patterns.len() > MAX_ENTRIES {
        return Err(AppError::Invalid("there are too many patterns; remove some".into()));
    }
    let mut out: Vec<String> = Vec::new();
    for pattern in patterns.iter().map(|p| p.trim()).filter(|p| !p.is_empty()) {
        // The engine reads Go's regular expressions, which accept the same syntax as this crate.
        regex::Regex::new(pattern).map_err(|_| AppError::Invalid(format!("\"{pattern}\" is not a valid pattern. Example: ^ads[0-9]*\\.example\\.com$")))?;
        if !out.iter().any(|p| p == pattern) {
            out.push(pattern.to_string());
        }
    }
    Ok(out)
}

/// A short name for a list address when the user gave none: `host/file`.
pub fn name_from_url(url: &str) -> String {
    let rest = url.trim_start_matches("https://");
    let (host, path) = rest.split_once('/').unwrap_or((rest, ""));
    let file = path.split(['?', '#']).next().unwrap_or("").rsplit('/').find(|part| !part.is_empty()).unwrap_or("");
    let host = host.trim_start_matches("www.");
    if file.is_empty() { host.to_string() } else { format!("{host}/{file}") }
}

fn clean_sources(settings: &mut AdblockSettings) -> Result<()> {
    if settings.sources.len() > MAX_SOURCES {
        return Err(AppError::Invalid("there are too many lists; remove some".into()));
    }
    let mut seen = std::collections::HashSet::new();
    for source in settings.sources.iter_mut() {
        source.url = source.url.trim().to_string();
        if !super::gravity::valid_url(&source.url) {
            return Err(AppError::Invalid(format!("\"{}\" is not a list address. Use a link that starts with https://", source.url)));
        }
        let name = source.name.trim();
        source.name = if name.is_empty() { name_from_url(&source.url) } else { name.chars().take(80).collect() };
    }
    settings.sources.retain(|source| seen.insert(source.url.clone()));
    Ok(())
}

/// Checks and tidies what the UI sent.
pub fn validate(mut settings: AdblockSettings) -> Result<AdblockSettings> {
    settings.custom_block = clean(&settings.custom_block, "block")?;
    settings.allow = clean(&settings.allow, "allow")?;
    settings.regex = clean_regex(&settings.regex)?;
    clean_sources(&mut settings)?;
    settings.suggestions_url = settings.suggestions_url.trim().to_string();
    if !settings.suggestions_url.is_empty() && !super::gravity::valid_url(&settings.suggestions_url) {
        return Err(AppError::Invalid("the address to find lists at must start with https://".into()));
    }
    settings.refresh_days = settings.refresh_days.clamp(1, 30);
    settings.starter = STARTER;
    Ok(settings)
}
