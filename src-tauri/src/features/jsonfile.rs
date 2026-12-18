//! A small settings file of its own, so a feature does not have to touch the main store.

use std::path::PathBuf;
use std::sync::Mutex;

use serde::de::DeserializeOwned;
use serde::Serialize;

use crate::error::Result;

pub struct JsonFile<T> {
    path: PathBuf,
    value: Mutex<T>,
}

impl<T: Serialize + DeserializeOwned + Default + Clone> JsonFile<T> {
    /// Reads `path`; a missing or unreadable file gives the defaults.
    pub fn open(path: PathBuf) -> Self {
        let value = std::fs::read(&path).ok().and_then(|bytes| serde_json::from_slice(&bytes).ok()).unwrap_or_default();
        Self { path, value: Mutex::new(value) }
    }

    pub fn get(&self) -> T {
        self.value.lock().unwrap_or_else(|poisoned| poisoned.into_inner()).clone()
    }

    pub fn set(&self, value: T) -> Result<()> {
        let mut guard = self.value.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        crate::fsutil::write_private_atomic(&self.path, &serde_json::to_vec_pretty(&value)?)?;
        *guard = value;
        Ok(())
    }
}
