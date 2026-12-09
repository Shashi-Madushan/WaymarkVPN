pub const APP_NAME: &str = "Waymark";
pub const APP_SLUG: &str = "waymark-vpn";
/// The company shown in "Waymark by …". The logo is drawn in `src/lib/components/ApzurLogo.svelte`.
pub const BRAND_NAME: &str = "Apzur";

pub const LEGACY_IDENTIFIERS: &[&str] = &["com.apzur.kage", "com.apzur.vpn", "com.shashi.apzurvpn", "com.shashi.ospreyvpn", "com.shashi.singboxgui"];
pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

pub fn user_agent() -> String {
    format!("{APP_SLUG}/{APP_VERSION}")
}

pub const APP_UPDATE_FEED: Option<&str> = Some("https://github.com/Shashi-Madushan/WaymarkVPN/releases/latest/download/latest.json");
pub const APP_UPDATE_PUBKEY: Option<&str> = Some("dW50cnVzdGVkIGNvbW1lbnQ6IG1pbmlzaWduIHB1YmxpYyBrZXk6IDEwOEQzQTc1Q0VGQzM0QjIKUldTeU5Qek9kVHFORUppZS9qVklzUmd6OGtOR1VreVRGNURRdXE1N253WlJHczVBS0N0czJYWjYK");

/// Backend that receives feedback reports. `None` hides the feedback form.
pub const FEEDBACK_ENDPOINT: Option<&str> = None;
pub const FEEDBACK_TOKEN: Option<&str> = None;

pub struct CoreSpec {
    /// Stable key used in saved settings, folder names and events.
    pub id: &'static str,
    pub name: &'static str,
    /// GitHub-style releases API listing the core's versions.
    pub releases_api: &'static str,
    /// Archive file name for a version on a CPU architecture (`arm64` or `amd64`).
    pub asset_name: fn(version: &str, arch: &str) -> String,
    pub binary_name: &'static str,
    /// Arguments that make the binary print its version and build features.
    pub version_args: &'static [&'static str],
    pub min_version: &'static str,
    /// Build features the binary must report, or the app cannot use it.
    pub required_features: &'static [&'static str],
    /// Places outside the app's own folder where the core may already be installed.
    pub system_paths: &'static [&'static str],
    /// Whether the app can start this core for connections (needs a runtime adapter).
    pub runnable: bool,
}

/// The release name sing-box uses for this operating system.
#[cfg(windows)]
const ENGINE_OS: &str = "windows";
#[cfg(not(windows))]
const ENGINE_OS: &str = "darwin";

/// The sing-box archive for an OS (`darwin` or `windows`), version and CPU: Windows builds are zips.
pub fn sing_box_asset(os: &str, version: &str, arch: &str) -> String {
    let extension = if os == "windows" { "zip" } else { "tar.gz" };
    format!("sing-box-{version}-{os}-{arch}.{extension}")
}

pub const SING_BOX: CoreSpec = CoreSpec {
    id: "sing-box",
    name: "sing-box",
    releases_api: "https://api.github.com/repos/SagerNet/sing-box/releases?per_page=15",
    asset_name: |version, arch| sing_box_asset(ENGINE_OS, version, arch),
    binary_name: if cfg!(windows) { "sing-box.exe" } else { "sing-box" },
    version_args: &["version"],
    min_version: "1.12.0",
    required_features: &["with_clash_api", "with_utls"],
    system_paths: if cfg!(windows) { &[] } else { &["/opt/homebrew/bin/sing-box", "/usr/local/bin/sing-box"] },
    runnable: true,
};

/// Every core the app knows about. The first one is the default.
pub const CORES: &[CoreSpec] = &[SING_BOX];

pub fn core_spec(id: &str) -> Option<&'static CoreSpec> {
    CORES.iter().find(|spec| spec.id == id)
}

pub fn default_core() -> &'static CoreSpec {
    &CORES[0]
}

pub mod urls {
    /// Tiny endpoint used to time a connection and confirm it works.
    pub const CONNECTION_PROBE: &str = "http://cp.cloudflare.com/generate_204";
    pub const CONNECTION_PROBE_FALLBACKS: [&str; 2] =
        ["http://captive.apple.com/hotspot-detect.html", "http://www.gstatic.com/generate_204"];
    /// Returns the caller's public IP as plain text.
    pub const EXIT_IP: &str = "https://api.ipify.org";
    /// Returns IP, country and network details as JSON (diagnostics).
    pub const IP_DETAILS: &str = "https://ipwho.is/";
    /// Shows which DNS resolver answered, for leak checks.
    pub const DNS_LEAK: &str = "http://edns.ip-api.com/json";
    pub const SPEED_DOWNLOAD: &str = "https://speed.cloudflare.com/__down?bytes=25000000";
    pub const SPEED_UPLOAD: &str = "https://speed.cloudflare.com/__up";
    pub const GEOIP_RULE_SETS: &str = "https://raw.githubusercontent.com/SagerNet/sing-geoip/rule-set/geoip-";
    pub const GEOSITE_RULE_SETS: &str = "https://raw.githubusercontent.com/SagerNet/sing-geosite/rule-set/geosite-";
}
