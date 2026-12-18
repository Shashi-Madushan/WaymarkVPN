use serde::{Deserialize, Serialize};

use crate::error::{AppError, Result};

const MAX_ENTRIES: usize = 2000;

/// How much the blocker covers.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Level {
    /// Advertising domains.
    #[default]
    Standard,
    /// Advertising plus trackers and telemetry.
    Strict,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct AdblockSettings {
    pub enabled: bool,
    pub level: Level,
    /// Layer 1: answer lookups of blocked names with an empty address.
    pub dns_layer: bool,
    /// Layer 2: cut connections to blocked names that skipped the lookup (own DNS, cached or fixed addresses).
    pub connection_layer: bool,
    /// Names the user added to the block list.
    pub custom_block: Vec<String>,
    /// Names that are never blocked.
    pub allow: Vec<String>,
}

impl Default for AdblockSettings {
    fn default() -> Self {
        Self { enabled: false, level: Level::Standard, dns_layer: true, connection_layer: true, custom_block: Vec::new(), allow: Vec::new() }
    }
}

impl AdblockSettings {
    /// The geosite lists this level uses.
    pub fn lists(&self) -> &'static [&'static str] {
        match self.level {
            Level::Standard => &["category-ads-all"],
            Level::Strict => &["category-ads-all", "category-telemetry", "trackernetwork"],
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

/// Checks and tidies what the UI sent.
pub fn validate(mut settings: AdblockSettings) -> Result<AdblockSettings> {
    settings.custom_block = clean(&settings.custom_block, "block")?;
    settings.allow = clean(&settings.allow, "allow")?;
    Ok(settings)
}
