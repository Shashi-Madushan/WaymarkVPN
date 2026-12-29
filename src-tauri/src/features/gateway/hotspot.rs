//! The transparent hotspot: the root helper (`runner/helper.sh`) watches a one-line file and, while it
//! exists during a TUN run, sends the phones' traffic from the Internet Sharing network into the tunnel.
//! This module only writes or removes that file; the helper decides what is safe to do with it.

use std::path::PathBuf;

pub const REQUEST: &str = "auto\n";

pub struct Hotspot {
    file: PathBuf,
}

impl Hotspot {
    pub fn new(file: PathBuf) -> Self {
        Self { file }
    }

    /// Asks for the hotspot (`on`) or withdraws the request.
    pub fn set(&self, on: bool) {
        if on {
            let _ = crate::fsutil::write_private_atomic(&self.file, REQUEST.as_bytes());
        } else {
            let _ = std::fs::remove_file(&self.file);
        }
    }
}

/// Only a full-system (TUN) run on macOS can carry the phones' traffic.
pub fn wanted(transparent: bool, tun: bool) -> bool {
    cfg!(target_os = "macos") && transparent && tun
}
