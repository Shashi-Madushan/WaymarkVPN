/**
 * Waymark VPN Documentation — Developer Guide Pages
 */
window.DOCS_PAGES = window.DOCS_PAGES || {};

window.DOCS_PAGES["developer-guide/local-setup"] = {
  category: "Developer Guide",
  title: "Local Development Setup",
  featureBadge: "Environment",
  lead: "Set up your <span class='os-mac'>macOS</span><span class='os-win'>Windows</span> development workstation to compile, run, debug, and package Waymark VPN from source code.",
  toc: [
    { id: "prerequisites", label: "Prerequisites & Toolchain" },
    { id: "clone-repo", label: "Cloning & Installing Dependencies" },
    { id: "running-dev", label: "Starting Development Server" },
    { id: "building-dmg", label: "Building Release Artifacts" }
  ],
  contentHtml: `
    <div class="docs-prose">
      <h2 id="prerequisites">Prerequisites & Toolchain</h2>
      <p>
        Building Waymark VPN requires <span class="os-mac">macOS (Intel or Apple Silicon)</span><span class="os-win">Windows 10 or 11 (x64)</span> with the following developer dependencies:
      </p>
      <ul>
        <li class="os-mac"><strong>Xcode Command Line Tools:</strong> <code>xcode-select --install</code></li>
        <li class="os-win"><strong>Visual Studio Build Tools</strong> with the <em>Desktop development with C++</em> workload (MSVC and the Windows SDK), and the <strong>WebView2 Runtime</strong> (built into Windows 11).</li>
        <li><strong>Node.js:</strong> Version 20 LTS or later (with <code>npm</code>)</li>
        <li><strong>Rust:</strong> 1.78 or newer via <code>rustup</code> (<code>curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh</code>)</li>
        <li class="os-mac"><strong>sing-box:</strong> Recommended installed via <code>brew install sing-box</code> for local development testing.</li>
        <li class="os-win"><strong>sing-box:</strong> the app downloads it on first run (Engine page).</li>
      </ul>

      <h2 id="clone-repo">Cloning & Installing Dependencies</h2>
    </div>

    <div class="code-block-container">
      <div class="code-header">
        <span class="code-lang-label">bash</span>
        <button class="btn-copy-code" data-code="git clone https://github.com/Shashi-Madushan/WaymarkVPN.git&#10;cd WaymarkVPN&#10;npm install">Copy</button>
      </div>
      <pre><code># Clone repository
git clone https://github.com/Shashi-Madushan/WaymarkVPN.git
cd WaymarkVPN

# Install frontend JavaScript & Vite dependencies
npm install</code></pre>
    </div>

    <div class="docs-prose">
      <h2 id="running-dev">Starting Development Server</h2>
      <p>
        Launch the live hot-reloading development environment with Tauri 2:
      </p>
    </div>

    <div class="code-block-container">
      <div class="code-header">
        <span class="code-lang-label">bash</span>
        <button class="btn-copy-code" data-code="npm run tauri dev">Copy</button>
      </div>
      <pre><code>npm run tauri dev</code></pre>
    </div>

    <div class="docs-prose">
      <p>
        This boots the Vite local server for Svelte 5 and compiles the Rust backend in debug mode with hot reloading on frontend changes.
      </p>

      <h2 id="building-dmg">Building Release Artifacts</h2>
      <p>
        To produce a standalone unsigned build for your own machine:
      </p>
    </div>

    <div class="code-block-container os-mac">
      <div class="code-header">
        <span class="code-lang-label">bash</span>
        <button class="btn-copy-code" data-code="npm run build:app">Copy</button>
      </div>
      <pre><code>npm run build:app</code></pre>
    </div>

    <div class="code-block-container os-win">
      <div class="code-header">
        <span class="code-lang-label">powershell</span>
        <button class="btn-copy-code" data-code="npm run tauri build -- --bundles nsis --config '{\&quot;bundle\&quot;:{\&quot;createUpdaterArtifacts\&quot;:false}}'">Copy</button>
      </div>
      <pre><code>npm run tauri build -- --bundles nsis --config '{\"bundle\":{\"createUpdaterArtifacts\":false}}'</code></pre>
    </div>

    <div class="docs-prose">
      <p class="os-mac">The app is placed in <code>src-tauri/target/release/bundle/macos/</code>. Releases are built as one universal app (Apple Silicon and Intel) by <code>npm run release</code>; see <a href="#/developer-guide/releasing">Releasing &amp; Signing</a>.</p>
      <p class="os-win">The installer is <code>src-tauri\\target\\release\\bundle\\nsis\\Waymark_&lt;version&gt;_x64-setup.exe</code>. The full test checklist for Windows is in <code>docs/WINDOWS.md</code>.</p>
      <h3>Checking Windows code from a Mac</h3>
      <p>The Windows files compile on a Mac with the GNU toolchain, which catches type and <code>cfg</code> mistakes without a Windows PC (nothing runs): <code>brew install mingw-w64</code>, <code>rustup target add x86_64-pc-windows-gnu</code>, then <code>npm run check:windows</code>.</p>
    </div>
  `
};

window.DOCS_PAGES["developer-guide/svelte-frontend"] = {
  category: "Developer Guide",
  title: "Svelte 5 Frontend Architecture",
  featureBadge: "Svelte 5 Runes",
  lead: "Understand the reactive architecture powering Waymark's GUI, utilizing modern Svelte 5 runes ($state, $derived, $effect) and modular components.",
  toc: [
    { id: "runes-paradigm", label: "Svelte 5 Runes Paradigm" },
    { id: "component-hierarchy", label: "Component Hierarchy" },
    { id: "styling-tokens", label: "Styling & Design Tokens" }
  ],
  contentHtml: `
    <div class="docs-prose">
      <h2 id="runes-paradigm">Svelte 5 Runes Paradigm</h2>
      <p>
        Waymark VPN is built on Svelte 5, taking full advantage of fine-grained signal reactivity via runes:
      </p>
      <ul>
        <li><code>$state()</code>: Manages mutable component state (e.g., active server, connection status, selected tab).</li>
        <li><code>$derived()</code>: Automatically computes derived metrics like active server latency tag and formatted bitrate labels.</li>
        <li><code>$effect()</code>: Synchronizes theme settings and window dimension listeners with Tauri event subscriptions.</li>
      </ul>

      <h2 id="component-hierarchy">Component Hierarchy</h2>
      <div class="docs-table-wrapper">
        <table class="docs-table">
          <thead>
            <tr>
              <th>Component</th>
              <th>Location</th>
              <th>Responsibility</th>
            </tr>
          </thead>
          <tbody>
            <tr>
              <td><code>Sidebar</code></td>
              <td><code>src/lib/components/Sidebar.svelte</code></td>
              <td>Floating sidebar for switching pages: Home, Servers and Data usage, then Protection, Apps and System groups. It becomes an icon rail in narrow windows.</td>
            </tr>
            <tr>
              <td><code>HomePage</code></td>
              <td><code>src/lib/components/HomePage.svelte</code></td>
              <td>Main dashboard with mascot connect control, live traffic graph, usage ring, and connection health.</td>
            </tr>
            <tr>
              <td><code>ProfilesPage</code></td>
              <td><code>src/lib/components/ProfilesPage.svelte</code></td>
              <td>Server list grouped by region, latency sparklines, QR/subscription import, and editor dialogs.</td>
            </tr>
            <tr>
              <td><code>DownloadsMenu</code></td>
              <td><code>src/lib/components/DownloadsMenu.svelte</code></td>
              <td>Toolbar downloads popover tracking engine and app update progress, cancel, and retry.</td>
            </tr>
            <tr>
              <td><code>PrivacyToggle</code></td>
              <td><code>src/lib/components/PrivacyToggle.svelte</code></td>
              <td>Masks/unmasks server addresses and sensitive IPs across Home and the tray popover.</td>
            </tr>
          </tbody>
        </table>
      </div>

      <h2 id="styling-tokens">Styling &amp; Design Tokens</h2>
      <p>
        The UI uses plain CSS with no framework. <code>src/app.css</code> holds the design tokens (CSS variables for colors, type sizes, corner radii and spacing) and the shared controls: buttons, switches, segmented controls, grouped rows, menus and dialogs. Components use those and keep only their own layout in a scoped <code>&lt;style&gt;</code> block.
      </p>
      <ul>
        <li><strong>Light and dark:</strong> the <code>data-theme</code> attribute on the root element picks the token set. On <em>Auto</em> the system's setting decides.</li>
        <li><strong>Accent color:</strong> <code>--accent</code> uses the system accent color where the web view provides it, and blue otherwise.</li>
        <li><strong>Windows:</strong> a few tokens are overridden so the sidebar sits flush with the window instead of floating.</li>
        <li><strong>Accessibility:</strong> blur is used only on bars, menus and popovers, and turns solid when the system asks for reduced transparency.</li>
      </ul>
      <p>
        On macOS, <code>src-tauri/src/app_menu.rs</code> adds Settings and the pages to the menu bar. Its page order must match <code>pageOrder</code> in <code>src/lib/pages.ts</code>.
      </p>
      <p>
        After changing how a screen looks, run <code>npm run screenshots</code> to retake every picture in the README and on this site from demo data. To retake some of them, pass their names: <code>node scripts/screenshots/capture.mjs home.png settings.png</code>.
      </p>
    </div>
  `
};

window.DOCS_PAGES["developer-guide/rust-backend"] = {
  category: "Developer Guide",
  title: "Rust Backend & app_config",
  featureBadge: "Rust Core",
  lead: "Explore the Rust application layer in src-tauri, handling persistent settings, atomic configuration files, and privileged process execution.",
  toc: [
    { id: "backend-structure", label: "Backend Structure" },
    { id: "app-config", label: "The app_config.rs Module" },
    { id: "atomic-file-io", label: "Atomic File I/O Safety" }
  ],
  contentHtml: `
    <div class="docs-prose">
      <h2 id="backend-structure">Backend Structure</h2>
      <p>
        The Rust codebase is located in <code>src-tauri/src/</code>:
      </p>
      <ul>
        <li><code>main.rs</code>: Tauri application builder, plugin registration, and window management.</li>
        <li><code>app_config.rs</code>: Central configuration constants, update public keys, and default paths.</li>
        <li><code>profile/</code>: Pluggable protocol registry and <code>ProtocolDef</code> trait implementations.</li>
        <li><code>core/</code>: Engine download, verification, and version management.</li>
        <li><code>runner/</code> &amp; <code>runner_windows/</code>: macOS root helper / supervisor and Windows Job Object / helper service integration.</li>
        <li><code>health.rs</code>: Tunnel verification, the background health monitor, failure classification and connect preflight.</li>
        <li><code>crashlog.rs</code>: The <code>crashes.log</code> record of unexpected stops, shown in the app by the Crash log dialog.</li>
        <li><code>error.rs</code>: <code>AppError</code> and <code>ErrorInfo</code> (title, detail, suggested action) shown in the UI banner.</li>
      </ul>

      <h2 id="app-config">The app_config.rs Module</h2>
      <p>
        All application-level constants and update configurations are consolidated in <code>app_config.rs</code>:
      </p>
    </div>

    <div class="code-block-container">
      <div class="code-header">
        <span class="code-lang-label">rust</span>
        <button class="btn-copy-code" data-code="pub const APP_NAME: &str = &quot;Waymark&quot;;&#10;pub const APP_SLUG: &str = &quot;waymark-vpn&quot;;&#10;pub const BRAND_NAME: &str = &quot;Apzur&quot;;&#10;pub const APP_UPDATE_PUBKEY: Option<&str> = Some(&quot;...&quot;);">Copy</button>
      </div>
      <pre><code>pub const APP_NAME: &amp;str = "Waymark";
pub const APP_SLUG: &amp;str = "waymark-vpn";
pub const BRAND_NAME: &amp;str = "Apzur";
pub const APP_UPDATE_PUBKEY: Option&lt;&amp;str&gt; = Some("...");</code></pre>
    </div>

    <div class="docs-prose">
      <h2 id="atomic-file-io">Atomic File I/O Safety</h2>
      <p>
        To prevent corrupted configurations if a laptop suddenly runs out of battery, state persistence writes to a temporary sibling file (e.g. <code>config.json.tmp</code>) followed by an atomic filesystem rename (<code>std::fs::rename</code>).
      </p>
    </div>
  `
};

window.DOCS_PAGES["developer-guide/adding-protocols"] = {
  category: "Developer Guide",
  title: "Adding a Protocol (ProtocolDef Trait)",
  featureBadge: "Extending",
  lead: "Step-by-step walkthrough of implementing the ProtocolDef trait to add a brand new proxy protocol without touching the frontend UI.",
  toc: [
    { id: "trait-overview", label: "The ProtocolDef Trait" },
    { id: "step-by-step-impl", label: "Implementation Steps" },
    { id: "registering-protocol", label: "Registering in REGISTRY" },
    { id: "conformance-testing", label: "Conformance Verification" }
  ],
  contentHtml: `
    <div class="docs-prose">
      <h2 id="trait-overview">The ProtocolDef Trait</h2>
      <p>
        Each protocol in Waymark is an isolated module in <code>src-tauri/src/profile/</code> implementing the <code>ProtocolDef</code> trait. The editor UI, subscription parser, validation, duplicate detection, and config generator are all generated dynamically from this trait!
      </p>
    </div>

    <div class="code-block-container">
      <div class="code-header">
        <span class="code-lang-label">rust</span>
        <button class="btn-copy-code" data-code="pub trait ProtocolDef: Send + Sync {&#10;    fn id(&self) -> &'static str;&#10;    fn label(&self) -> &'static str;&#10;    fn schemes(&self) -> &'static [&'static str];&#10;    fn parse(&self, link: &str) -> Result&lt;Profile, ParseError&gt;;&#10;    fn to_link(&self, profile: &Profile) -> Result&lt;String, LinkError&gt;;&#10;    fn validate(&self, profile: &Profile) -> Vec&lt;ValidationError&gt;;&#10;    fn outbound(&self, profile: &Profile) -> serde_json::Value;&#10;    fn secrets(&self, profile: &Profile) -> Vec&lt;String&gt;;&#10;    fn form(&self) -> Vec&lt;Field&gt;;&#10;    fn blank(&self) -> Profile;&#10;}">Copy</button>
      </div>
      <pre><code>pub trait ProtocolDef: Send + Sync {
    fn id(&amp;self) -&gt; &amp;'static str;
    fn label(&amp;self) -&gt; &amp;'static str;
    fn schemes(&amp;self) -&gt; &amp;'static [&amp;'static str];
    fn parse(&amp;self, link: &amp;str) -&gt; Result&lt;Profile, ParseError&gt;;
    fn to_link(&amp;self, profile: &amp;Profile) -&gt; Result&lt;String, LinkError&gt;;
    fn validate(&amp;self, profile: &amp;Profile) -&gt; Vec&lt;ValidationError&gt;;
    fn outbound(&self, profile: &amp;Profile) -&gt; serde_json::Value;
    fn secrets(&amp;self, profile: &amp;Profile) -&gt; Vec&lt;String&gt;;
    fn form(&amp;self) -&gt; Vec&lt;Field&gt;;
    fn blank(&amp;self) -&gt; Profile;
}</code></pre>
    </div>

    <div class="step-sequence">
      <div class="step-item">
        <div class="step-number-badge">1</div>
        <div class="step-head"><div class="step-title">Create profile/&lt;name&gt;.rs</div></div>
        <div class="step-body"><p>Define your settings struct with <code>#[serde(rename_all = "camelCase", default)]</code> and implement the trait.</p></div>
      </div>
      <div class="step-item">
        <div class="step-number-badge">2</div>
        <div class="step-head"><div class="step-title">Register in profile/mod.rs</div></div>
        <div class="step-body"><p>Add your unit struct instance to the global <code>REGISTRY</code> slice.</p></div>
      </div>
      <div class="step-item">
        <div class="step-number-badge">3</div>
        <div class="step-head"><div class="step-title">Add Conformance Sample</div></div>
        <div class="step-body"><p>Provide a valid test link in <code>sample()</code>. The automated test suite immediately covers round-trip parsing, duplicate detection, and sing-box JSON check!</p></div>
      </div>
    </div>
  `
};

window.DOCS_PAGES["developer-guide/releasing"] = {
  category: "Developer Guide",
  title: "Releasing & Minisign Signing",
  featureBadge: "Release Ops",
  lead: "How production releases are compiled, cryptographically signed with Minisign, and staged for GitHub Releases.",
  toc: [
    { id: "signing-keys", label: "Private Signing Key Setup" },
    { id: "release-script", label: "The release.mjs Script" },
    { id: "github-actions", label: "GitHub Releases Automation" }
  ],
  contentHtml: `
    <div class="docs-prose">
      <h2 id="signing-keys">Private Signing Key Setup</h2>
      <p>
        Waymark VPN builds enforce end-to-end cryptographic verification: installed copies refuse any auto-update that is not signed by the designated Minisign private key matching <code>APP_UPDATE_PUBKEY</code> in <code>app_config.rs</code>.
      </p>

      <h2 id="release-script">The release.mjs Script</h2>
      <p>
        A dedicated Node release orchestrator (<code>scripts/release.mjs</code>) manages version bumps and packaging:
      </p>
    </div>

    <div class="code-block-container">
      <div class="code-header">
        <span class="code-lang-label">bash</span>
        <button class="btn-copy-code" data-code="npm run release -- --version 0.4.0 --github Shashi-Madushan/WaymarkVPN --notes &quot;Feature update&quot;">Copy</button>
      </div>
      <pre><code># 1. Build, sign and stage locally
npm run release -- --version 0.4.0 --github Shashi-Madushan/WaymarkVPN --notes "Feature update"

# 2. Inspect release/0.4.0/, then publish
npm run release -- --version 0.4.0 --github Shashi-Madushan/WaymarkVPN --notes "Feature update" --skip-build --publish</code></pre>
    </div>

    <div class="docs-prose">
      <h2 id="github-actions">GitHub Releases Automation</h2>
      <p>
        The script verifies that git working tree is clean, checks public key parity, signs the update file, writes <code>latest.json</code> manifest, and creates the GitHub release via <code>gh release create</code>.
      </p>
      <p class="os-mac">On a Mac it builds one universal app (<code>--target universal-apple-darwin</code>; run <code>rustup target add aarch64-apple-darwin x86_64-apple-darwin</code> once) and lists it in <code>latest.json</code> under both <code>darwin-aarch64</code> and <code>darwin-x86_64</code>.</p>
      <p class="os-win">On Windows it builds the NSIS installer, signs it, stages <code>waymark-vpn_&lt;version&gt;_windows-x86_64.setup.exe</code> and adds a <code>windows-x86_64</code> entry. There is no Keychain, so set <code>TAURI_SIGNING_PRIVATE_KEY_PASSWORD</code> first.</p>
      <p>Whichever OS releases a version second downloads the published <code>latest.json</code> first and keeps the other OS's entries, so one release serves Macs and PCs.</p>
    </div>
  `
};

window.DOCS_PAGES["developer-guide/testing"] = {
  category: "Developer Guide",
  title: "Testing & Conformance Verification",
  featureBadge: "Quality Assurance",
  lead: "Run the comprehensive Rust unit tests, frontend type checks, and protocol conformance verification suites.",
  toc: [
    { id: "rust-tests", label: "Rust Unit & Integration Tests" },
    { id: "frontend-checks", label: "Frontend Type Checks" },
    { id: "conformance-suite", label: "Protocol Conformance Suite" }
  ],
  contentHtml: `
    <div class="docs-prose">
      <h2 id="rust-tests">Rust Unit & Integration Tests</h2>
      <p>Run all backend tests covering configuration serialization and state management:</p>
    </div>

    <div class="code-block-container">
      <div class="code-header">
        <span class="code-lang-label">bash</span>
        <button class="btn-copy-code" data-code="cargo test --manifest-path src-tauri/Cargo.toml">Copy</button>
      </div>
      <pre><code>cargo test --manifest-path src-tauri/Cargo.toml</code></pre>
    </div>

    <div class="docs-prose">
      <h2 id="frontend-checks">Frontend Type Checks</h2>
      <p>Verify Svelte 5 rune types and TypeScript declarations:</p>
    </div>

    <div class="code-block-container">
      <div class="code-header">
        <span class="code-lang-label">bash</span>
        <button class="btn-copy-code" data-code="npm run check">Copy</button>
      </div>
      <pre><code>npm run check</code></pre>
    </div>

    <div class="docs-prose">
      <h2 id="conformance-suite">Protocol Conformance Suite</h2>
      <p>
        The conformance suite in <code>src-tauri/src/tests/profile_conformance.rs</code> validates every registered protocol against <code>sing-box check</code>, ensuring zero syntactical bugs can reach users.
      </p>
    </div>
  `
};
