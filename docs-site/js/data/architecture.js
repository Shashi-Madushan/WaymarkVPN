/**
 * Waymark VPN Documentation — Architecture Deep Dive Pages
 */
window.DOCS_PAGES = window.DOCS_PAGES || {};

window.DOCS_PAGES["architecture/system-overview"] = {
  category: "Architecture",
  title: "Subsystem Architecture & Overview",
  featureBadge: "System Design",
  lead: "Examine how Waymark VPN orchestrates its reactive frontend, Tauri 2 Rust supervisor, root helper script, and the sing-box core into a resilient, high-speed macOS application.", 
  toc: [
    { id: "component-topology", label: "Component Topology" },
    { id: "data-control-flow", label: "Data & Control Flow" },
    { id: "process-isolation", label: "Process Isolation & Security" },
    { id: "ipc-boundaries", label: "IPC Boundaries" }
  ],
  contentHtml: `
    <div class="docs-prose">
      <h2 id="component-topology">Component Topology</h2>
      <p>
        Waymark VPN avoids monolithic design by segregating responsibilities into distinct execution domains:
      </p>

      <div class="docs-table-wrapper">
        <table class="docs-table">
          <thead>
            <tr>
              <th>Subsystem</th>
              <th>Tech Stack</th>
              <th>Execution Context</th>
              <th>Primary Role</th>
            </tr>
          </thead>
          <tbody>
            <tr>
              <td><strong>Frontend Shell</strong></td>
              <td>Svelte 5 + Tailwind CSS + Vite</td>
              <td>WKWebView (Userspace)</td>
              <td>Reactive UI, menu bar popover, interactive charts, and settings.</td>
            </tr>
            <tr>
              <td><strong>Application Core</strong></td>
              <td>Tauri 2 + Rust (tokio)</td>
              <td>Standard User Process</td>
              <td>State coordination, SQLite storage, ping testing, config compiler.</td>
            </tr>
            <tr>
              <td><strong>Privileged Helper</strong></td>
              <td>POSIX Shell (<code>helper.sh</code>)</td>
              <td>Elevated Root Daemon</td>
              <td>Kernel <code>utun</code> creation, route injection, and <code>pfctl</code> rules.</td>
            </tr>
            <tr>
              <td><strong>Proxy Engine</strong></td>
              <td>sing-box (Go)</td>
              <td>Managed Child Process</td>
              <td>Encrypted protocol encapsulation, TLS camouflage, packet multiplexing.</td>
            </tr>
          </tbody>
        </table>
      </div>

      <h2 id="data-control-flow">Data & Control Flow</h2>
      <p>The system follows an event-driven flow:</p>
    </div>

    <div class="step-sequence">
      <div class="step-item done">
        <div class="step-number-badge">1</div>
        <div class="step-head">
          <div class="step-title">User Action Dispatched</div>
          <span class="step-badge-tag">Frontend</span>
        </div>
        <div class="step-body">
          <p>User clicks 'Connect' in Svelte 5. An asynchronous Tauri invoke call (<code>invoke("start_engine")</code>) is transmitted across the WebKit IPC bridge.</p>
        </div>
      </div>

      <div class="step-item done">
        <div class="step-number-badge">2</div>
        <div class="step-head">
          <div class="step-title">Configuration Compilation & Validation</div>
          <span class="step-badge-tag">Rust</span>
        </div>
        <div class="step-body">
          <p>Rust merges the selected server model with routing rules and DNS preferences, validating JSON schema before writing the runtime config to a temporary descriptor.</p>
        </div>
      </div>

      <div class="step-item">
        <div class="step-number-badge">3</div>
        <div class="step-head">
          <div class="step-title">Privileged Helper Bootstrap</div>
          <span class="step-badge-tag">Root Helper</span>
        </div>
        <div class="step-body">
          <p>If in TUN mode, Rust launches the privileged helper (<code>src-tauri/src/runner/helper.sh</code> on macOS, or the <code>WaymarkHelper</code> service on Windows), passing config paths and supervisory controls.</p>
        </div>
      </div>

      <div class="step-item">
        <div class="step-number-badge">4</div>
        <div class="step-head">
          <div class="step-title">Telemetry Stream Initialized</div>
          <span class="step-badge-tag">Clash API</span>
        </div>
        <div class="step-body">
          <p>Once sing-box binds to the Clash REST API socket, Rust opens a persistent WebSocket stream, piping realtime bitrates and active connection states directly to Svelte runes.</p>
        </div>
      </div>
    </div>
  `
};

window.DOCS_PAGES["architecture/tauri-ipc"] = {
  category: "Architecture",
  title: "Tauri 2 IPC & State Store",
  featureBadge: "Rust Backend",
  lead: "Discover how Waymark leverages Tauri 2's secure inter-process communication bridge and thread-safe Rust Mutex stores to guarantee responsive UI interactions.",
  toc: [
    { id: "command-dispatch", label: "Command Invocation" },
    { id: "event-streams", label: "Asynchronous Event Streams" },
    { id: "state-locking", label: "State Synchronization & Mutexes" }
  ],
  contentHtml: `
    <div class="docs-prose">
      <h2 id="command-dispatch">Command Invocation</h2>
      <p>
        Tauri 2 provides strongly typed bindings between the frontend TypeScript/JavaScript code and the native Rust backend. Every command is exposed as a rust function decorated with <code>#[tauri::command]</code>:
      </p>
    </div>

    <div class="code-block-container">
      <div class="code-header">
        <span class="code-lang-label">rust</span>
        <button class="btn-copy-code" data-code="#[tauri::command]&#10;pub async fn connect_server(server_id: String, state: State<'_, AppState>) -> Result&lt;ConnectionStatus, String&gt; {&#10;    let mut engine = state.engine.lock().await;&#10;    engine.start(&server_id).await.map_err(|e| e.to_string())&#10;}">Copy</button>
      </div>
      <pre><code>#[tauri::command]
pub async fn connect_server(
    server_id: String, 
    state: State&lt;'_, AppState&gt;
) -&gt; Result&lt;ConnectionStatus, String&gt; {
    let mut engine = state.engine.lock().await;
    engine.start(&amp;server_id).await.map_err(|e| e.to_string())
}</code></pre>
    </div>

    <div class="docs-prose">
      <h2 id="event-streams">Asynchronous Event Streams</h2>
      <p>
        Telemetry such as current upload/download transfer rates and connection socket counts are pushed to the frontend using Tauri events. This eliminates continuous polling and keeps CPU usage under 0.1% while idle:
      </p>
      <ul>
        <li><code>traffic</code> — Payload containing <code>{ up, down, totalUp, totalDown }</code> bytes.</li>
        <li><code>status</code> — Broadcasts <code>disconnected</code>, <code>connecting</code>, or <code>connected</code>, plus health and failure state.</li>
        <li><code>logs</code> — Streamed stdout/stderr lines with secret redaction applied.</li>
      </ul>

      <h2 id="state-locking">State Synchronization & Mutexes</h2>
      <p>
        The shared application state is maintained in memory via <code>tokio::sync::Mutex&lt;AppState&gt;</code>. File persistence is executed asynchronously to ensure that reading UI state never blocks the main rendering thread.
      </p>
    </div>
  `
};

window.DOCS_PAGES["architecture/core-supervision"] = {
  category: "Architecture",
  title: "Core Supervision & Stopfile Protocol",
  featureBadge: "Lifecycle",
  lead: "Deep dive into Waymark's zero-orphan daemon supervisor and the file-based handshake protocol that guarantees clean process termination.",
  toc: [
    { id: "orphan-problem", label: "The Orphan Process Risk" },
    { id: "stopfile-handshake", label: "The .stop Handshake Protocol" },
    { id: "pid-monitoring", label: "PID Reaping & Signal Traps" },
    { id: "health-monitor", label: "Tunnel Health Monitor" },
    { id: "crash-records", label: "Unexpected Stops" }
  ],
  contentHtml: `
    <div class="docs-prose">
      <h2 id="orphan-problem">The Orphan Process Risk</h2>
      <p>
        In applications that launch privileged daemons, if the parent GUI crashes or terminates abruptly, the child daemon can easily continue running in the background. This leaves the virtual TUN interface locked, keeping your internet redirected even after the app is closed.
      </p>

      <h2 id="stopfile-handshake">The .stop Handshake Protocol</h2>
      <p>
        Waymark VPN solves this via a robust, file-based stopfile protocol implemented between Rust and <code>src-tauri/src/runner/helper.sh</code>:
      </p>
    </div>

    <div class="step-sequence">
      <div class="step-item done">
        <div class="step-number-badge">1</div>
        <div class="step-head">
          <div class="step-title">Runtime Directory & PID File Creation</div>
        </div>
        <div class="step-body">
          <p>On startup, the helper script writes the child sing-box PID to <code>singbox.pid</code> inside the designated runtime directory.</p>
        </div>
      </div>

      <div class="step-item">
        <div class="step-number-badge">2</div>
        <div class="step-head">
          <div class="step-title">Stopfile Signal Generation</div>
        </div>
        <div class="step-body">
          <p>When disconnecting or quitting, Waymark touches a sentinel file named <code>singbox.stop</code> in the runtime directory and sends <code>SIGTERM</code>.</p>
        </div>
      </div>

      <div class="step-item">
        <div class="step-number-badge">3</div>
        <div class="step-head">
          <div class="step-title">Graceful Socket Teardown & Clean-up</div>
        </div>
        <div class="step-body">
          <p>The helper script catches the sentinel file or signal, allows sing-box 1.5 seconds to flush TCP buffers, tears down the <code>utun</code> adapter, removes the stopfile, and exits cleanly.</p>
        </div>
      </div>
    </div>

    <div class="docs-prose">
      <h2 id="pid-monitoring">PID Reaping & Signal Traps</h2>
      <p>
        If sing-box does not terminate within the grace period, <code>helper.sh</code> issues a forced <code>SIGKILL</code> (<code>kill -9</code>) and runs a thorough cleanup on all leftover pfctl rules, guaranteeing that the user's internet is restored without manual rebooting.
      </p>

      <h2 id="health-monitor">Tunnel Health Monitor</h2>
      <p>
        The sing-box port opening says nothing about whether the server works, so <code>health.rs</code> verifies the tunnel. After connecting, a staged probe asks sing-box for the delay of the <code>proxy</code> outbound (Clash API) and makes a request through the local proxy; only a passing request sets <code>Status.health</code> to <code>healthy</code>. A pure <code>classify</code> function turns the two results plus the last sing-box error into a cause: <code>serverUnreachable</code>, <code>handshake</code> or <code>noTraffic</code>.
      </p>
      <p>
        One monitor task per connection then sends a single small request every 15 seconds, confirms a failure after 3 seconds, runs the full probe on the second failure, backs off up to 60 seconds while down, and optionally restarts the tunnel after four failures. It shares one cached HTTP client and wakes early on <code>network_watch</code> events. <code>session::connect</code> also runs a DNS and TCP preflight (<code>health::preflight</code>) before starting sing-box. Do not lock <code>AppState.status</code> inside an event listener: <code>session::update</code> emits while holding that lock.
      </p>

      <h2 id="crash-records">Unexpected Stops</h2>
      <p>
        When <code>session::finish</code> sees the supervisor disappear without a stop request, or <code>tunnel_lost</code> fires, <code>crashlog.rs</code> appends an entry (time, reason, sing-box exit status from <code>sing-box.stderr.log</code>, last errors) to <code>crashes.log</code>, which is trimmed to its newest half past 200 KB. The same reason feeds the notification and <code>Status.failure</code>, an <code>ErrorInfo</code> built by <code>AppError::info()</code>.
      </p>
    </div>
  `
};

window.DOCS_PAGES["architecture/tun-pfctl"] = {
  category: "Architecture",
  title: "TUN Interface & macOS pfctl Routing",
  featureBadge: "Kernel Networking",
  lead: "Learn how Waymark creates the virtual utun device, installs system gateway overrides, and enforces packet filter anchors for zero-leak security.",
  toc: [
    { id: "utun-allocation", label: "Virtual utun Allocation" },
    { id: "route-table-manipulation", label: "Default Gateway Overrides" },
    { id: "pfctl-anchor-rules", label: "pfctl Anchor Rules" }
  ],
  contentHtml: `
    <div class="docs-prose">
      <h2 id="utun-allocation">Virtual utun Allocation</h2>
      <p>
        On macOS, point-to-point tunnel devices are created dynamically using the kernel's <code>utun</code> driver. sing-box opens <code>/dev/net/tun</code> or requests a dynamic socket from <code>PF_SYSTEM</code>:
      </p>
      <code>ioctl(fd, CTLS_IOC_G_NETIF_NAME, &name); // yields utun3</code>

      <h2 id="route-table-manipulation">Default Gateway Overrides</h2>
      <p>
        Instead of modifying the primary default gateway (which could break physical link renegotiation when switching Wi-Fi networks), Waymark utilizes a dual subnet mask technique:
      </p>
    </div>

    <div class="code-block-container">
      <div class="code-header">
        <span class="code-lang-label">bash</span>
        <button class="btn-copy-code" data-code="route add -net 0.0.0.0/1 -interface utun3&#10;route add -net 128.0.0.0/1 -interface utun3">Copy</button>
      </div>
      <pre><code>route add -net 0.0.0.0/1 -interface utun3
route add -net 128.0.0.0/1 -interface utun3</code></pre>
    </div>

    <div class="docs-prose">
      <p>
        Because <code>/1</code> is more specific than the default <code>0.0.0.0/0</code> route, the macOS kernel automatically routes all outbound internet packets into the tunnel while keeping the true gateway available for physical adapter handshakes.
      </p>

      <h2 id="pfctl-anchor-rules">pfctl Anchor Rules</h2>
      <p>
        When the Kill Switch puts its block up, the root helper loads these rules into the <code>com.apple/250.WaymarkVPN</code> anchor (server and addresses are examples):
      </p>
    </div>

    <div class="code-block-container">
      <div class="code-header">
        <span class="code-lang-label">pfctl rules</span>
        <button class="btn-copy-code" data-code="pass quick on lo0 all&#10;block drop out all">Copy</button>
      </div>
      <pre><code>pass quick on lo0 all
pass out quick to { 10.0.0.0/8 172.16.0.0/12 192.168.0.0/16 169.254.0.0/16 224.0.0.0/4 255.255.255.255 }
pass out quick inet6 proto icmp6 all icmp6-type { routersol, routeradv, neighbrsol, neighbradv }
pass out quick inet6 from fe80::/10 to fe80::/10
pass out quick to { 198.51.100.25 2001:db8::25 }
# only while a new run comes up behind a block, for 20 seconds:
pass out quick proto { udp tcp } to any port 53
block drop out all</code></pre>
    </div>

    <div class="docs-prose">
      <p>
        The helper is driven by small files in the data folder: <code>stop</code> (end the run and release), <code>down</code> (end the run, keep the block), <code>block</code> (put the block up now), <code>ready</code> (the tunnel is verified, release) and <code>allow</code> (the refreshed server addresses). It writes <code>blocked</code> while a block is up, which the app reads to show the state on Home. Entries in <code>allow</code> are accepted only if they look like IPv4 or IPv6 addresses.
      </p>
    </div>
  `
};

window.DOCS_PAGES["architecture/clash-ring-buffer"] = {
  category: "Architecture",
  title: "Clash API & Ring Buffer Telemetry",
  featureBadge: "Real-time Metrics",
  lead: "Explore how Waymark queries sing-box's built-in Clash REST API and manages an in-memory ring buffer to provide instant connection telemetry without eating CPU.", 
  toc: [
    { id: "clash-api-socket", label: "Clash REST API Socket" },
    { id: "circular-buffer", label: "Traffic Ring Buffer" },
    { id: "connection-tracking", label: "Live Sockets Inspector" }
  ],
  contentHtml: `
    <div class="docs-prose">
      <h2 id="clash-api-socket">Clash REST API Socket</h2>
      <p>
        sing-box integrates Clash API compatibility. When launched by Waymark, it starts a local REST endpoint on <code>127.0.0.1:9090</code> secured with an ephemeral bearer token generated at runtime.
      </p>
      <ul>
        <li><code>GET /traffic</code> — Realtime byte streams (1 Hz broadcast).</li>
        <li><code>GET /connections</code> — Active and closed socket connections list.</li>
        <li><code>DELETE /connections/{id}</code> — Closes specific problematic sockets immediately.</li>
      </ul>

      <h2 id="circular-buffer">Traffic Ring Buffer</h2>
      <p>
        To draw historical 60-second bandwidth charts on the dashboard, the Rust backend maintains a fixed-capacity circular ring buffer (<code>VecDeque&lt;TrafficSample&gt;</code>) with a hard cap of 60 items. New telemetry samples push old ones out, maintaining an exact zero-allocation, bounded memory footprint.
      </p>

      <h2 id="connection-tracking">Live Sockets Inspector</h2>
      <p>
        The Connections tab provides a live breakdown of every open socket: destination domain/IP, protocol rule triggered (direct vs proxy), upload/download byte total, and connection duration.
      </p>
    </div>
  `
};

window.DOCS_PAGES["architecture/config-pipeline"] = {
  category: "Architecture",
  title: "Configuration Generator Pipeline",
  featureBadge: "Compiler",
  lead: "Understand the deterministic JSON configuration pipeline that transforms user interface models into fully compliant sing-box configuration files.",
  toc: [
    { id: "pipeline-phases", label: "Compiler Pipeline Phases" },
    { id: "inbound-generation", label: "Inbound & Outbound Generation" },
    { id: "validation-step", label: "sing-box Check Validation" }
  ],
  contentHtml: `
    <div class="docs-prose">
      <h2 id="pipeline-phases">Compiler Pipeline Phases</h2>
      <p>
        Generating an invalid configuration file can cause sing-box to crash on startup. Waymark uses a three-stage compilation pipeline before any process is executed:
      </p>
    </div>

    <div class="step-sequence">
      <div class="step-item done">
        <div class="step-number-badge">1</div>
        <div class="step-head">
          <div class="step-title">State AST Extraction</div>
        </div>
        <div class="step-body">
          <p>Extract active server configuration, DNS settings, and routing rules from the local SQLite/JSON state store.</p>
        </div>
      </div>

      <div class="step-item done">
        <div class="step-number-badge">2</div>
        <div class="step-head">
          <div class="step-title">JSON Assembly & Inbound Binding</div>
        </div>
        <div class="step-body">
          <p>Merge templates: creates TUN inbounds (with MTU 9000 and stack <code>mixed</code> or <code>system</code>) and outbound protocols.</p>
        </div>
      </div>

      <div class="step-item">
        <div class="step-number-badge">3</div>
        <div class="step-head">
          <div class="step-title">Static Schema Verification</div>
        </div>
        <div class="step-body">
          <p>Executes <code>sing-box check -c /tmp/config.json</code> in dry-run mode. If any schema error occurs, the process halts safely and reports the exact JSON line error to the user.</p>
        </div>
      </div>
    </div>
  `
};

window.DOCS_PAGES["architecture/privacy-redaction"] = {
  category: "Architecture",
  title: "Secret Redaction & Diagnostic Privacy",
  featureBadge: "Security",
  lead: "Explore Waymark's privacy sanitization engine that prevents passwords, secret UUIDs, private keys, and server IPs from ever leaking into diagnostic logs.", 
  toc: [
    { id: "privacy-commitment", label: "Privacy Commitment" },
    { id: "redaction-filters", label: "Redaction Filters & Regex" },
    { id: "privacy-toggles", label: "Interactive Privacy Toggles" }
  ],
  contentHtml: `
    <div class="docs-prose">
      <h2 id="privacy-commitment">Privacy Commitment</h2>
      <p>
        When debugging connection drops, users often need to export diagnostic logs to GitHub issues or community forums. Unsanitized proxy logs frequently contain sensitive metadata: user UUIDs, TLS SNI destinations, server IPs, and authentication passwords.
      </p>

      <h2 id="redaction-filters">Redaction Filters & Regex</h2>
      <p>
        All raw stdout and stderr output from the sing-box process passes through an in-memory redaction pipe before being written to disk:
      </p>
      <ul>
        <li><strong>UUID Masking:</strong> <code>[0-9a-f]{8}-[0-9a-f]{4}...</code> &rarr; <code>[REDACTED_UUID]</code></li>
        <li><strong>Password / Secret Masking:</strong> Reality keys, Trojan passwords, and Hysteria passwords &rarr; <code>[REDACTED_SECRET]</code></li>
        <li><strong>IPv4 / IPv6 Masking:</strong> Server remote addresses are obfuscated to <code>198.51.***.***</code></li>
      </ul>

      <h2 id="privacy-toggles">Interactive Privacy Toggles</h2>
      <p>
        The UI includes individual privacy toggles for both IP addresses and server domains, allowing users to mask or reveal addresses temporarily when copying debug diagnostics.
      </p>
    </div>
  `
};

window.DOCS_PAGES["architecture/windows-platform"] = {
  category: "Architecture",
  title: "Windows Platform Layer",
  featureBadge: "Cross-platform",
  lead: "How one code base runs on macOS and Windows: one module name per area, one file per OS, chosen at compile time, and a platform description the interface reads.",
  toc: [
    { id: "pattern", label: "One Module, One File per OS" },
    { id: "areas", label: "What Differs per OS" },
    { id: "platform-flags", label: "What the Interface Is Told" },
    { id: "system-proxy-win", label: "System Proxy on Windows" },
    { id: "phases", label: "What Comes Next" }
  ],
  contentHtml: `
    <div class="docs-prose">
      <h2 id="pattern">One Module, One File per OS</h2>
      <p>Callers such as <code>session.rs</code> keep calling <code>crate::runner::start</code> or <code>crate::sysproxy::restore_now</code>. In <code>lib.rs</code> each module that differs points at a Windows file with the same public functions:</p>
    </div>
    <div class="code-block-container">
      <div class="code-header"><span class="code-lang-label">rust</span></div>
      <pre><code>#[cfg_attr(windows, path = "runner_windows/mod.rs")]
mod runner;
#[cfg_attr(windows, path = "sysproxy_windows.rs")]
mod sysproxy;
#[cfg_attr(windows, path = "apps_windows.rs")]
mod apps;</code></pre>
    </div>
    <div class="docs-prose">
      <p>Where only a function or two differ (the network watcher, the gateway lookup, process stats, device info) the file has a <code>#[cfg(windows)]</code> and a <code>#[cfg(not(windows))]</code> version side by side. Pure rules that only Windows uses, such as turning the bypass list into WinINet patterns (<code>wininet.rs</code>), reading uninstall entries (<code>winapps.rs</code>) and writing PNG icons (<code>pngenc.rs</code>), are also built in tests on every OS, so a Mac runs their tests too.</p>

      <h2 id="areas">What Differs per OS</h2>
      <div class="docs-table-wrapper">
        <table class="docs-table">
          <thead><tr><th>Area</th><th>macOS</th><th>Windows</th></tr></thead>
          <tbody>
            <tr><td>Running sing-box (Proxy Only)</td><td><code>supervisor.sh</code> watches the app and the stop file</td><td>Hidden child in a Job Object that dies with the app; a watcher thread handles the stop file</td></tr>
            <tr><td>TUN mode</td><td>Root helper or launchd service, <code>utun</code></td><td>Helper service (<code>WaymarkHelper</code>) over a named pipe (<code>\\\\.\\pipe\\com.apzur.waymark.helper</code>), Wintun</td></tr>
            <tr><td>Kill switch</td><td><code>pfctl</code> anchor</td><td>Not yet (phase 3: WFP filters)</td></tr>
            <tr><td>System proxy</td><td><code>networksetup</code> per network service</td><td>Per-user WinINet registry values</td></tr>
            <tr><td>Engine archive</td><td><code>darwin-*.tar.gz</code>, <code>sing-box</code></td><td><code>windows-amd64.zip</code>, <code>sing-box.exe</code></td></tr>
            <tr><td>Network changes, gateway</td><td><code>getifaddrs</code>, <code>netstat</code>, <code>arp</code></td><td><code>GetAdaptersAddresses</code>, <code>ResolveIpNetEntry2</code></td></tr>
            <tr><td>Installed apps</td><td><code>.app</code> bundles, <code>sips</code> icons</td><td>Uninstall registry entries, icons from the <code>.exe</code>; an app is its program's folder</td></tr>
            <tr><td>Window</td><td>Overlay title bar with the traffic lights, vibrancy</td><td>No title bar; the app draws minimize, maximize and close; Mica (<code>tauri.windows.conf.json</code>)</td></tr>
            <tr><td>Tray</td><td>Template icon recoloured by macOS, popover below the menu bar</td><td>Icon tinted for the taskbar theme, popover above the taskbar</td></tr>
            <tr><td>Second launch, links</td><td>Handled by macOS</td><td><code>tauri-plugin-single-instance</code> forwards <code>waymarkvpn://</code> links</td></tr>
          </tbody>
        </table>
      </div>

      <h2 id="platform-flags">What the Interface Is Told</h2>
      <p>The <code>platform()</code> command returns the OS and what works there (<code>tun</code>, <code>killSwitch</code>, <code>rootService</code>, <code>systemProxy</code>, <code>appNap</code>, <code>speedInTray</code>). The front end keeps it in <code>platform.svelte.ts</code>, which also gives the words to use (<em>Mac</em> or <em>PC</em>, <em>menu bar</em> or <em>system tray</em>, <kbd>⌘</kbd> or <kbd>Ctrl</kbd>). Controls for missing features are hidden rather than shown broken, and the backend agrees: <code>Store::mode()</code> answers Proxy Only where there is no TUN mode, so a restored backup set to TUN still connects.</p>

      <h2 id="system-proxy-win">System Proxy on Windows</h2>
      <p>Waymark saves <code>ProxyEnable</code>, <code>ProxyServer</code>, <code>ProxyOverride</code> and <code>AutoConfigURL</code> from <code>HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Internet Settings</code>, writes its own, and tells running programs with <code>InternetSetOptionW</code>. They are put back on disconnect; by the runner's watcher if sing-box dies; by a guard process (the same program started with <code>--restore-proxy-after</code>) if the app itself dies; and at the next launch otherwise. Only values that still point at Waymark are put back.</p>

      <h2 id="phases">What Comes Next</h2>
      <p>Phase 2 (TUN mode through the <code>WaymarkHelper</code> service installed once with UAC) is now built and enabled on Windows. Phase 3 adds a WFP kill switch owned by that service.</p>
    </div>
  `
};
