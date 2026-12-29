//! Reads the list formats Pi-hole and uBlock Origin users subscribe to and keeps what works for DNS:
//! whole names. Hosts files (`0.0.0.0 ads.example.com`), plain name lists and wildcards (`*.example.com`) are
//! read as they are. From Adblock-syntax lists only the plain `||name^` rules are used: a rule with options
//! such as "only when third-party" blocks the name for one kind of request, which a name lookup cannot tell
//! apart, so using it would block the whole name (EasyList does this to youtube.com and google.com).

use std::collections::HashSet;

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Parsed {
    pub block: HashSet<String>,
    /// Names the list itself makes exceptions for, with everything under them (`@@||name^`).
    pub allow: HashSet<String>,
    /// Exceptions for exactly one name (`@@|name^`).
    pub allow_exact: HashSet<String>,
}

/// A usable website name: letters, digits, `-` and `_` in dot-separated labels, with a real top-level name.
pub fn valid_name(name: &str) -> bool {
    if name.len() > 253 || !name.contains('.') {
        return false;
    }
    let labels: Vec<&str> = name.split('.').collect();
    let ok_label = |l: &str| !l.is_empty() && l.len() <= 63 && l.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_') && !l.starts_with('-') && !l.ends_with('-');
    labels.iter().all(|l| ok_label(l)) && labels.last().is_some_and(|tld| tld.chars().any(|c| c.is_ascii_alphabetic()))
}

fn name_of(text: &str) -> Option<String> {
    let name = text.trim().trim_start_matches("*.").trim_end_matches('.').to_ascii_lowercase();
    valid_name(&name).then_some(name)
}

/// The name in a `||name^` rule that has no options, path or wildcard in it.
fn adblock_rule(rule: &str) -> Option<String> {
    whole_name(rule.strip_prefix("||")?)
}

/// `name^` or `name^|`: AdGuard's DNS lists end most exceptions with the second form. For a name they mean the same.
fn whole_name(rule: &str) -> Option<String> {
    let name = rule.strip_suffix('|').unwrap_or(rule).strip_suffix('^')?;
    if name.contains(['/', '$', '*', '|', ':', '^']) {
        return None;
    }
    name_of(name)
}

const HOSTS_ADDRESSES: [&str; 4] = ["0.0.0.0", "127.0.0.1", "::", "::1"];

pub fn parse(text: &str) -> Parsed {
    let mut parsed = Parsed::default();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with(['#', '!', '[']) {
            continue;
        }
        if let Some(rule) = line.strip_prefix("@@") {
            match rule.strip_prefix('|').filter(|rest| !rest.starts_with('|')) {
                Some(exact) => parsed.allow_exact.extend(whole_name(exact)),
                None => parsed.allow.extend(adblock_rule(rule)),
            }
        } else if line.starts_with("||") {
            parsed.block.extend(adblock_rule(line));
        } else {
            let words: Vec<&str> = line.split('#').next().unwrap_or("").split_whitespace().collect();
            // A hosts line may list several names after the address: `0.0.0.0 a.com b.com`.
            let names: &[&str] = match words.as_slice() {
                [address, names @ ..] if HOSTS_ADDRESSES.contains(address) => names,
                [_] => &words,
                _ => &[],
            };
            parsed.block.extend(names.iter().filter_map(|n| name_of(n)).filter(|n| n != "localhost.localdomain"));
        }
    }
    parsed
}

/// Whether `name` or any name above it is in `set`.
pub fn covered_by(name: &str, set: &HashSet<String>) -> bool {
    let mut rest = Some(name);
    while let Some(at) = rest {
        if set.contains(at) {
            return true;
        }
        rest = at.split_once('.').map(|(_, parent)| parent);
    }
    false
}

/// Drops names a shorter name in the set already covers, because blocking `example.com` blocks everything under it.
pub fn without_covered(names: HashSet<String>) -> Vec<String> {
    let mut kept: Vec<String> = names
        .iter()
        .filter(|name| !name.split_once('.').is_some_and(|(_, parent)| covered_by(parent, &names)))
        .cloned()
        .collect();
    kept.sort_unstable();
    kept
}
