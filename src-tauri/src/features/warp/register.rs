//! One-click WARP setup: make a key pair with the engine and register it with Cloudflare.

use std::path::Path;
use std::time::Duration;

use base64::Engine;
use serde::Deserialize;

use super::settings::Account;
use crate::error::{AppError, Result};

const API: &str = "https://api.cloudflareclient.com/v0a2158/reg";
const CLIENT_VERSION: &str = "a-6.10-2158";
const FALLBACK_ENDPOINT: &str = "162.159.192.1";
const DEFAULT_PORT: u16 = 2408;

/// The key pair as the engine prints it: `PrivateKey: …` and `PublicKey: …`.
pub fn parse_keypair(text: &str) -> Option<(String, String)> {
    let field = |name: &str| text.lines().find_map(|line| line.trim().strip_prefix(name)).map(|v| v.trim().to_string()).filter(|v| !v.is_empty());
    Some((field("PrivateKey:")?, field("PublicKey:")?))
}

fn generate_keypair(binary: &Path) -> Result<(String, String)> {
    let output = std::process::Command::new(binary).args(["generate", "wg-keypair"]).output()?;
    parse_keypair(&String::from_utf8_lossy(&output.stdout)).ok_or_else(|| AppError::Invalid("the engine could not make a key pair".into()))
}

#[derive(Deserialize)]
struct Reply {
    config: ReplyConfig,
}

#[derive(Deserialize)]
struct ReplyConfig {
    client_id: String,
    peers: Vec<Peer>,
    interface: Interface,
}

#[derive(Deserialize)]
struct Peer {
    public_key: String,
    endpoint: PeerEndpoint,
}

#[derive(Deserialize)]
struct PeerEndpoint {
    #[serde(default)]
    v4: String,
    #[serde(default)]
    host: String,
}

#[derive(Deserialize)]
struct Interface {
    addresses: Addresses,
}

#[derive(Deserialize)]
struct Addresses {
    v4: String,
    #[serde(default)]
    v6: String,
}

/// Turns Cloudflare's answer into an account, or says what was missing.
pub fn account_from_reply(body: &[u8], private_key: &str) -> Result<Account> {
    let broken = |what: &str| AppError::Invalid(format!("Cloudflare's answer was not understood ({what}). Try again later."));
    let reply: Reply = serde_json::from_slice(body).map_err(|_| broken("format"))?;
    let peer = reply.config.peers.into_iter().next().ok_or_else(|| broken("no server"))?;
    let reserved: [u8; 3] = base64::engine::general_purpose::STANDARD
        .decode(reply.config.client_id.trim())
        .ok()
        .and_then(|bytes| bytes.try_into().ok())
        .ok_or_else(|| broken("device id"))?;
    let port = peer.endpoint.host.rsplit_once(':').and_then(|(_, port)| port.parse().ok()).filter(|p| *p != 0).unwrap_or(DEFAULT_PORT);
    let endpoint = peer.endpoint.v4.rsplit_once(':').map_or(peer.endpoint.v4.as_str(), |(host, _)| host);
    Ok(Account {
        private_key: private_key.to_string(),
        peer_public_key: peer.public_key,
        address_v4: reply.config.interface.addresses.v4,
        address_v6: reply.config.interface.addresses.v6,
        reserved,
        endpoint: if endpoint.is_empty() { FALLBACK_ENDPOINT.into() } else { endpoint.into() },
        port,
    })
}

pub async fn register(binary: &Path, proxy: Option<&str>) -> Result<Account> {
    let (private_key, public_key) = generate_keypair(binary)?;
    let mut client = reqwest::Client::builder().user_agent(crate::app_config::user_agent()).timeout(Duration::from_secs(15));
    if let Some(proxy) = proxy {
        client = client.proxy(reqwest::Proxy::all(proxy)?);
    }
    let body = serde_json::json!({
        "key": public_key, "install_id": "", "fcm_token": "", "type": "Android", "model": "PC", "locale": "en_US",
        "tos": chrono::Utc::now().format("%Y-%m-%dT%H:%M:%S%.3fZ").to_string(),
    });
    let response = client.build()?.post(API).header("CF-Client-Version", CLIENT_VERSION).json(&body).send().await?;
    if !response.status().is_success() {
        return Err(AppError::Invalid(format!("Cloudflare refused the request ({}). Try again later.", response.status())));
    }
    account_from_reply(&response.bytes().await?, &private_key)
}
