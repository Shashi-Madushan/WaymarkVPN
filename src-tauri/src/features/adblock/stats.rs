//! What the blocker stopped: counts per day, the busiest names and the latest blocks.

use std::collections::{BTreeMap, HashMap, VecDeque};
use std::path::PathBuf;
use std::sync::Mutex;

use chrono::{Duration, Local, NaiveDate};
use serde::{Deserialize, Serialize};

const KEEP_DAYS: i64 = 400;
const MAX_DOMAINS: usize = 300;
const RECENT: usize = 40;
const TOP: usize = 10;
const CHART_DAYS: i64 = 30;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Layer {
    Dns,
    Connection,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Counts {
    pub dns: u64,
    pub connection: u64,
}

impl Counts {
    fn add(&mut self, other: Counts) {
        self.dns += other.dns;
        self.connection += other.connection;
    }
}

#[derive(Default, Serialize, Deserialize)]
struct Saved {
    days: BTreeMap<String, Counts>,
    domains: HashMap<String, u64>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Recent {
    pub at: u64,
    pub domain: String,
    pub layer: Layer,
}

#[derive(Clone, Debug, Serialize)]
pub struct Day {
    pub date: String,
    #[serde(flatten)]
    pub counts: Counts,
}

#[derive(Clone, Debug, Serialize)]
pub struct Top {
    pub domain: String,
    pub count: u64,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Summary {
    pub today: Counts,
    pub week: Counts,
    pub month: Counts,
    pub total: Counts,
    pub days: Vec<Day>,
    pub top: Vec<Top>,
    pub recent: Vec<Recent>,
}

#[derive(Default)]
struct Inner {
    saved: Saved,
    recent: VecDeque<Recent>,
    dirty: bool,
}

pub struct Stats {
    path: PathBuf,
    inner: Mutex<Inner>,
}

fn today() -> NaiveDate {
    Local::now().date_naive()
}

fn key(date: NaiveDate) -> String {
    date.format("%Y-%m-%d").to_string()
}

fn now_secs() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

impl Stats {
    pub fn open(path: PathBuf) -> Self {
        let saved = std::fs::read(&path).ok().and_then(|bytes| serde_json::from_slice(&bytes).ok()).unwrap_or_default();
        Self { path, inner: Mutex::new(Inner { saved, ..Default::default() }) }
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Inner> {
        self.inner.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    pub fn record(&self, layer: Layer, domain: &str) {
        self.record_on(today(), layer, domain, now_secs());
    }

    pub(crate) fn record_on(&self, date: NaiveDate, layer: Layer, domain: &str, at: u64) {
        let mut inner = self.lock();
        let day = inner.saved.days.entry(key(date)).or_default();
        match layer {
            Layer::Dns => day.dns += 1,
            Layer::Connection => day.connection += 1,
        }
        let domains = &mut inner.saved.domains;
        if domains.len() >= MAX_DOMAINS && !domains.contains_key(domain) {
            if let Some(least) = domains.iter().min_by_key(|(_, count)| **count).map(|(name, _)| name.clone()) {
                domains.remove(&least);
            }
        }
        *domains.entry(domain.to_string()).or_default() += 1;
        inner.recent.push_back(Recent { at, domain: domain.to_string(), layer });
        if inner.recent.len() > RECENT {
            inner.recent.pop_front();
        }
        inner.dirty = true;
    }

    pub fn summary(&self) -> Summary {
        self.summary_on(today())
    }

    pub(crate) fn summary_on(&self, today: NaiveDate) -> Summary {
        let inner = self.lock();
        let sum_days = |count: i64| {
            let mut sum = Counts::default();
            (0..count).filter_map(|back| inner.saved.days.get(&key(today - Duration::days(back)))).for_each(|c| sum.add(*c));
            sum
        };
        let mut total = Counts::default();
        inner.saved.days.values().for_each(|c| total.add(*c));
        let days = (0..CHART_DAYS)
            .rev()
            .map(|back| {
                let date = key(today - Duration::days(back));
                Day { counts: inner.saved.days.get(&date).copied().unwrap_or_default(), date }
            })
            .collect();
        let mut top: Vec<Top> = inner.saved.domains.iter().map(|(domain, count)| Top { domain: domain.clone(), count: *count }).collect();
        top.sort_by(|a, b| b.count.cmp(&a.count).then_with(|| a.domain.cmp(&b.domain)));
        top.truncate(TOP);
        Summary { today: sum_days(1), week: sum_days(7), month: sum_days(30), total, days, top, recent: inner.recent.iter().rev().cloned().collect() }
    }

    /// Writes the counts if they changed; old days are dropped.
    pub fn save(&self) {
        let mut inner = self.lock();
        if !inner.dirty {
            return;
        }
        let oldest = key(today() - Duration::days(KEEP_DAYS));
        inner.saved.days.retain(|date, _| *date >= oldest);
        if let Ok(bytes) = serde_json::to_vec(&inner.saved) {
            if crate::fsutil::write_private_atomic(&self.path, &bytes).is_ok() {
                inner.dirty = false;
            }
        }
    }

    pub fn clear(&self) {
        *self.lock() = Inner { dirty: true, ..Default::default() };
        self.save();
    }
}
