/**
 * Waymark VPN Documentation — User Guide Pages
 */
window.DOCS_PAGES = window.DOCS_PAGES || {};

window.DOCS_PAGES["user-guide/connection-modes"] = {
  category: "User Guide",
  title: "TUN vs Proxy Only Modes",
  featureBadge: "Networking",
  lead: "Understand the differences between Full System Virtual TUN (utun) mode and local Proxy Only mode, and determine the optimal setup for your workflow.",
  heroImage: {
    src: "assets/images/home.png",
    alt: "Waymark Connection Mode Selection",
    title: "Connection Mode Configuration"
  },
  toc: [
    { id: "modes-comparison", label: "Mode Comparison" },
    { id: "tun-mode-deep-dive", label: "Full System TUN Mode", os: "macos" },
    { id: "proxy-only-mode", label: "Proxy Only Mode" },
    { id: "system-proxy", label: "Set system proxy" },
    { id: "dns-handling", label: "DNS Hijacking & Resolution" }
  ],
  contentHtml: `
    <div class="callout-banner warn os-win">
      <div><strong>Windows preview.</strong> Both Proxy Only mode (with the Windows system proxy) and Full System (TUN) mode (via the helper service installed once with UAC) are available on Windows. The WFP kill switch comes in phase 3.</div>
    </div>
    <div class="docs-prose">
      <h2 id="modes-comparison">Mode Comparison</h2>
      <p>
        Waymark VPN supports two primary operation modes depending on whether you require transparent system-wide tunneling or application-specific proxy redirection:
      </p>

      <div class="docs-table-wrapper">
        <table class="docs-table">
          <thead>
            <tr>
              <th>Dimension</th>
              <th>Full System (TUN Mode)</th>
              <th>Proxy Only Mode</th>
            </tr>
          </thead>
          <tbody>
            <tr>
              <td><strong>Scope</strong></td>
              <td>100% of all apps (browsers, Terminal, background daemons, games)</td>
              <td>Apps respecting <span class="os-mac">macOS</span><span class="os-win">Windows</span> system proxy settings (browsers, curl)</td>
            </tr>
            <tr>
              <td><strong>Virtual Adapter</strong></td>
              <td>Allocates <span class="os-mac"><code>utunX</code> interface via macOS kernel</span><span class="os-win">a Wintun virtual adapter via the helper service</span></td>
              <td>None (binds local SOCKS5 / HTTP loopback ports)</td>
            </tr>
            <tr>
              <td><strong>Privileges</strong></td>
              <td><span class="os-mac">Requires root permission once via helper daemon</span><span class="os-win">Installs the helper service once with UAC</span></td>
              <td>Runs entirely in user-space without admin rights</td>
            </tr>
            <tr>
              <td><strong>UDP / DNS Traffic</strong></td>
              <td>Intercepts all UDP, ICMP ping, and DNS queries</td>
              <td>Only TCP proxied; UDP depends on client SOCKS5 support</td>
            </tr>
            <tr>
              <td><strong>Kill Switch Support</strong></td>
              <td>Fully protected via <code>pfctl</code> packet filter</td>
              <td>Application-dependent; packets can bypass proxy</td>
            </tr>
          </tbody>
        </table>
      </div>

      <div class="os-mac">
      <h2 id="tun-mode-deep-dive">Full System TUN Mode</h2>
      <p>
        In TUN mode, Waymark instructs sing-box to spin up a virtual point-to-point network adapter (e.g. <code>utun3</code>). It modifies the macOS kernel routing table to route <code>0.0.0.0/1</code> and <code>128.0.0.0/1</code> through the virtual adapter, overriding your default gateway without altering the underlying physical Wi-Fi or Ethernet routing tables.
      </p>
      <p>
        This ensures zero configuration is needed across terminal commands, Git pushes, Docker daemons, or non-proxy aware desktop software.
      </p>

      </div>
      <h2 id="proxy-only-mode">Proxy Only Mode</h2>
      <p>
        If you are on a restricted machine without administrator privileges or only need a browser to browse through an encrypted server:
      </p>
      <ul>
        <li>Waymark launches sing-box with a mixed SOCKS5/HTTP inbound listener on <code>127.0.0.1:2080</code>. If another program already uses that port, Waymark picks the next free one and shows the address on the Home page.</li>
        <li>By default Waymark does not change the <span class="os-mac">proxy settings in System Settings</span><span class="os-win">Windows proxy settings</span>: point each app (a browser, a terminal tool) at the address yourself, as a SOCKS5 or HTTP proxy.</li>
        <li>With <strong>Set system proxy</strong> on (Settings), Waymark points the <span class="os-mac">macOS</span><span class="os-win">Windows</span> proxy settings at the VPN while you are connected, so apps that follow them (<span class="os-mac">Safari, most browsers, many other apps</span><span class="os-win">Edge, Chrome, most other browsers and many apps</span>) use it without any setup. Details below.</li>
        <li>With <strong>Password for the local proxy</strong> on (Settings), apps must log in as <code>waymark</code> with the password shown there. The system proxy option is unavailable then, because apps that follow the system proxy usually ignore the login.</li>
      </ul>

      <h3 id="system-proxy">Set system proxy</h3>
      <p>When you connect in Proxy Only mode with this option on, Waymark:</p>
      <ul class="os-mac">
        <li>saves the current proxy settings of every network service (Wi-Fi, Ethernet and so on), including an automatic proxy (PAC) file if you use one;</li>
        <li>sets the Web, Secure Web and SOCKS proxies to the local address, and turns off automatic proxy configuration while connected (it would take precedence);</li>
        <li>skips the proxy for localhost, <code>*.local</code> and private address ranges, plus any hosts you add under the option (one per line, such as <code>*.corp.example</code> or <code>10.20.0.0/16</code>).</li>
      </ul>
      <ul class="os-win">
        <li>saves your current Windows proxy settings (the ones under <em>Settings &rarr; Network &amp; internet &rarr; Proxy</em>), including a setup script address if you use one;</li>
        <li>turns on <em>Use a proxy server</em> with the local address, and removes the setup script while connected (it would take precedence);</li>
        <li>skips the proxy for local names (<code>&lt;local&gt;</code>), localhost and private address ranges, plus any hosts you add under the option. Windows writes ranges as patterns, so <code>10.20.0.0/16</code> becomes <code>10.20.*</code>; IPv6 ranges cannot be written that way and are left out.</li>
      </ul>
      <p>Your saved settings come back when you disconnect or quit, when you turn the option off, and when a reconnect gives up. A reconnect keeps the proxy set. If the app quits unexpectedly, <span class="os-mac">the background process that runs sing-box puts them back</span><span class="os-win">a small guard process puts them back within a second or two</span>; if even that is stopped (a power cut), Waymark puts them back the next time it opens. Waymark only puts back a service that still points at it, so a change you made yourself while connected is kept.</p>
      <p>Home shows <em>System proxy on</em> while it is set. If setting or restoring fails, Home shows a warning with a <strong>Repair</strong> button, which puts back the settings Waymark saved. <span class="os-mac">A network service whose proxy needs a login is left alone (macOS keeps that password where Waymark cannot put it back). No administrator password is needed: macOS allows its own <code>networksetup</code> tool to change these settings.</span><span class="os-win">These are your own account's settings, so no administrator rights are needed; running apps are told about the change straight away.</span></p>

      <h2 id="dns-handling">DNS Hijacking & Resolution</h2>
      <p>
        In TUN mode, sing-box captures DNS lookups (port 53) from every app and answers them with the provider chosen under <strong>Routing, Network</strong> (Cloudflare by default, over HTTPS), asked through the VPN so your internet provider cannot see or tamper with them. While routing is set to <em>VPN idle</em>, the same provider is asked over your normal connection. With <em>System resolver</em> chosen, lookups use your Mac's own resolver. In Proxy Only mode apps hand site names to the server, which looks them up, so the provider choice is not used. See <a href="#/user-guide/routing-rules">Network Settings</a> for FakeIP and IPv6.
      </p>
    </div>
  `
};

window.DOCS_PAGES["user-guide/servers-subscriptions"] = {
  category: "User Guide",
  title: "Servers & Subscriptions Management",
  featureBadge: "Node Fleet",
  lead: "Import, test, organize, and automate updates for multi-protocol node fleets and subscription links.",
  heroImage: {
    src: "assets/images/servers.png",
    alt: "Server List with Latency and Protocol Badges",
    title: "Server & Node Manager"
  },
  toc: [
    { id: "adding-servers", label: "Adding Servers" },
    { id: "subscriptions", label: "Managing Subscriptions" },
    { id: "latency-testing", label: "Latency & Ping Testing" },
    { id: "server-tagging", label: "Favorites & Node Renaming" }
  ],
  contentHtml: `
    <div class="docs-prose">
      <h2 id="adding-servers">Adding Servers</h2>
      <p>Waymark VPN provides flexible import mechanisms to accommodate various configurations:</p>
    </div>

    <div class="step-sequence">
      <div class="step-item">
        <div class="step-number-badge">1</div>
        <div class="step-head">
          <div class="step-title">Paste Raw Share Links</div>
          <span class="step-badge-tag">Clipboard</span>
        </div>
        <div class="step-body">
          <p>Copy any standard proxy link to your clipboard and hit <strong>Import</strong> or press <kbd><span class="os-mac">⌘V</span><span class="os-win">Ctrl+V</span></kbd> inside the Servers tab. Waymark supports:</p>
          <ul>
            <li><code>vless://...#ServerName</code> (including Reality, Vision, and Flow parameters)</li>
            <li><code>vmess://...</code> (standard Base64 JSON configurations)</li>
            <li><code>trojan://...#ServerName</code></li>
            <li><code>ss://...#ServerName</code> (SIP002 and 2022 AEAD ciphers)</li>
            <li><code>hysteria2://...#ServerName</code> (including Salamander obfuscation)</li>
            <li><code>tuic://uuid:password@host:port?...#ServerName</code> (TUIC v5; v4 links are refused)</li>
            <li><code>hysteria://host:port?auth=...&amp;upmbps=...&amp;downmbps=...#ServerName</code> (Hysteria v1; a link without speeds gets 10 Mbps up and 50 Mbps down, and the import says so)</li>
            <li><code>ssh://user:password@host:port#ServerName</code> (SSH; a private key and host key can be added in the server editor)</li>
            <li><code>wireguard://privatekey@host:port?publickey=...&amp;address=...#ServerName</code> or a WireGuard <code>.conf</code> file, pasted or dropped (the server is named after the file)</li>
          </ul>
        </div>
      </div>

      <div class="step-item">
        <div class="step-number-badge">2</div>
        <div class="step-head">
          <div class="step-title">Batch Import via File</div>
          <span class="step-badge-tag">Drag & Drop</span>
        </div>
        <div class="step-body">
          <p>Drag any <code>.txt</code> file of links onto the <strong>Add server</strong> box to import many servers at once. Clash and Clash Meta configuration files (<code>.yaml</code>, the <code>proxies</code> list) and sing-box configuration files (<code>.json</code>, the <code>outbounds</code> list) work too: every server Waymark can run is added, and the ones it cannot (such as TUIC v4, multi-peer WireGuard, or servers chained through another server) are listed with the reason.</p>
          <p><strong>QR codes:</strong> drop a screenshot or photo of a QR code on the box, pick one with <strong>Choose file…</strong>, paste an image into the box, or copy the image and click <strong>QR from clipboard</strong>. The code's text appears in the box so you can check it before adding. If the code holds a web address, it is most likely a subscription: <strong>Add as subscription</strong> opens the subscription form with the address filled in.</p>
        </div>
      </div>
    </div>

    <div class="docs-prose">
      <h2 id="subscriptions">Managing Subscriptions</h2>
      <p>
        If your provider supplies a subscription URL, click <strong>Add subscription</strong>. Waymark reads plain or Base64 lists of share links, Clash YAML and sing-box JSON. Servers keep the names, groups and favorites you gave them across refreshes, and servers the provider dropped are removed.
      </p>
      <ul>
        <li><strong>Refresh:</strong> subscriptions refresh every 12 hours on their own; <strong>Refresh</strong> does it now. A subscription that keeps failing is retried less and less often.</li>
        <li><strong>Your plan:</strong> when the provider reports it, the subscription shows how much data is used and when it ends, and the <span class="os-mac">menu bar</span><span class="os-win">tray</span> popover shows what is left for the server you use. You get one notification at 90% of the data and one when it runs out. For the end date there are notifications 7 days, 3 days and 1 day before it, and one when the plan ends; each is sent once, and the end date is checked every half hour even if the subscription itself cannot be refreshed. The plan line in the popover turns to the warning colour at 10% of the data or 7 days left.</li>
        <li><strong>Edit:</strong> change the name or the link (for example after your provider gives you a new one), and the options below. Saving refreshes the subscription.</li>
        <li><strong>Ask as:</strong> some providers send a different list, or none, depending on the app asking. If a subscription comes back empty, try <em>v2rayN</em>, <em>sing-box</em> or <em>Clash Meta</em>, or type the client name your provider expects.</li>
        <li><strong>Send device ID:</strong> some providers limit how many devices may use one subscription and refuse apps that do not identify the device. Turn this on for them. Waymark sends a random ID made for this <span class="os-mac">Mac</span><span class="os-win">PC</span> (not a hardware serial), the <span class="os-mac">macOS</span><span class="os-win">Windows</span> version and the <span class="os-mac">Mac</span><span class="os-win">PC</span> model, and only to that subscription's address. If the provider says its device limit is reached, remove a device you no longer use in the provider's panel.</li>
      </ul>

      <h2 id="latency-testing">Latency & Ping Testing</h2>
      <p>
        Click <strong>Test All Pings</strong> to initiate concurrent TCP handshake and TLS handshake tests across all servers. Nodes are annotated with color-coded response times:
      </p>
      <ul>
        <li><strong style="color: #10b981;">&lt; 100ms (Green):</strong> High-performance nodes suitable for gaming and live calls.</li>
        <li><strong style="color: #f59e0b;">100ms - 250ms (Yellow):</strong> Standard international routes for video and streaming.</li>
        <li><strong style="color: #ef4444;">Timeout / Error (Red):</strong> Unreachable node or blocked port.</li>
      </ul>
      <p>
        After a test, <strong>Remove unreachable</strong> deletes every server that did not answer, after asking. The server you are connected through is never included. Servers that came from a subscription return at its next refresh if the provider still lists them. A network that blocks your servers makes them all look dead, so run the test on your usual network first.
      </p>

      <h2 id="server-tagging">Favorites & Node Renaming</h2>
      <p>
        Star your favorite nodes to keep them pinned to the top of the <span class="os-mac">menu bar</span><span class="os-win">tray</span> popover for instant single-click connection switching.
      </p>
    </div>
  `
};

window.DOCS_PAGES["user-guide/routing-rules"] = {
  category: "User Guide",
  title: "Routing & Rules Engine",
  featureBadge: "Traffic Engine",
  lead: "Harness the power of intelligent traffic splitting. Direct domestic sites without latency penalties while tunneling blocked or international destinations.",
  heroImage: {
    src: "assets/images/routing.png",
    alt: "Routing Rules Configuration Screen",
    title: "Traffic Splitting & Routing Rules"
  },
  toc: [
    { id: "routing-philosophy", label: "Smart Routing Overview" },
    { id: "routing-modes", label: "Choosing a Mode" },
    { id: "built-in-rules", label: "Ready-made Lists" },
    { id: "list-sources", label: "List Sources & Downloads" },
    { id: "custom-rules", label: "Your Own Rules" },
    { id: "network-settings", label: "Network Settings" },
    { id: "dns-resolution-rules", label: "Route Precedence" }
  ],
  contentHtml: `
    <div class="docs-prose">
      <h2 id="routing-philosophy">Smart Routing Overview</h2>
      <p>
        Running all network traffic through an encrypted proxy introduces unnecessary latency for domestic services (banking apps, local streaming, local LAN printers). Waymark VPN solves this through sing-box's declarative route rule engine.
      </p>

      <h2 id="routing-modes">Choosing a Mode</h2>
      <p>
        <strong>Routing</strong> opens with three cards: <strong>Everything through the VPN</strong> (the simplest choice), <strong>Choose by rules</strong>, and <strong>VPN idle</strong> (the VPN stays on but nothing uses it, which is handy for testing). In rules mode, an <strong>Everything else</strong> card decides what happens to traffic that no rule or list matches: <em>Use the VPN</em> or <em>Go direct</em>. Below it, three tabs hold <strong>Your rules</strong>, <strong>Ready-made lists</strong> and <strong>Try a website</strong>. Choices for whole apps and data caps are on their own <strong>App controls</strong> page in the sidebar. <strong>Network</strong>, at the bottom, has the local-network and DNS settings that apply in every mode. Changes apply when you press <strong>Save changes</strong> and connect again.
      </p>

      <h2 id="built-in-rules">Ready-made Lists</h2>
      <p>
        Instead of typing addresses, switch on lists that are kept up to date for you. Open <strong>Ready-made lists</strong> and press <strong>Add a list</strong>:
      </p>
      <ul>
        <li><strong>Countries:</strong> every network address registered in a country (for example Sri Lanka, China or Russia). <em>Go direct</em> is the usual choice for your own country.</li>
        <li><strong>Websites &amp; services:</strong> advertising and trackers, local and private networks, Google, YouTube, Apple, Microsoft, GitHub, OpenAI, Anthropic, Netflix, Disney+, Spotify, Telegram, WhatsApp, Discord, X, Facebook, TikTok, Steam, PayPal, Amazon and more. Each one suggests a sensible action, such as <em>Block</em> for advertising.</li>
        <li><strong>Other&hellip;</strong> accepts any list name the chosen source publishes.</li>
      </ul>
      <figure class="shot"><img src="assets/images/routing-lists.png" alt="The Ready-made lists tab with three lists and their download state" decoding="async"></figure>
      <p>
        Each list shows whether it is <strong>Ready</strong> or <strong>Not downloaded</strong>. A list that could not be downloaded is left out and the connection still starts, so a blocked download never stops you from connecting.
      </p>

      <h2 id="list-sources">List Sources & Downloads</h2>
      <p>
        Lists are downloaded by the app and refreshed weekly. Open <strong>Downloads and sources</strong> under the lists to manage them:
      </p>
      <ul>
        <li><strong>Where lists come from:</strong> choose <em>SagerNet</em> (the default, the sing-box authors' own lists), <em>MetaCubeX</em>, <em>v2rayN</em>, <em>Loyalsoldier (IP lists)</em> or <em>runetfreedom (Russia)</em>. If one is slow or blocked where you are, pick another. Choosing a different source and saving downloads your lists again from it.</li>
        <li><strong>Add your own source:</strong> give a name and an address that contains <code>{name}</code> where the list name goes, for example <code>https://example.com/geoip-{name}.srs</code>. Site lists are optional. The files must be sing-box rule lists (<code>.srs</code>); V2Ray <code>.dat</code> files cannot be used by sing-box.</li>
        <li><strong>Downloaded lists:</strong> see each list's size and age, and download, update or delete one list or all of them. These buttons use your saved settings, so save first.</li>
      </ul>
      <p>
        <strong>Blocked networks.</strong> Waymark tries GitHub, then a jsDelivr copy of the same file. Once you are connected, downloads go through the VPN first, then directly, so a network that blocks GitHub no longer matters. A list that could not be fetched before connecting is fetched through the tunnel as soon as it is verified, and you get a notification to reconnect to apply it.
      </p>

      <h2 id="custom-rules">Your Own Rules</h2>
      <p>
        Open <strong>Your rules</strong> and use <strong>Add a rule</strong>: choose what to match, type the address, and choose <em>Use the VPN</em>, <em>Go direct</em> or <em>Block</em>. Rules are numbered and can be moved up or down. New users also see ready-made sets (streaming direct, AI through the VPN, block ads). <strong>Try a website</strong> tells you what your rules would do with an address. The options are:
      </p>
      <ul>
        <li><strong>Domain Suffix:</strong> Match <code>.company.internal</code> &rarr; <code>direct</code>.</li>
        <li><strong>Domain Keyword:</strong> Match any domain containing <code>netflix</code> &rarr; <code>proxy</code>.</li>
        <li><strong>IP CIDR:</strong> Route specific subnet <code>1.2.3.0/24</code> &rarr; <code>direct</code>.</li>
        <li><strong>App:</strong> pick an installed app, such as Zoom &rarr; <code>direct</code> or a game launcher &rarr; <code>proxy</code>. The rule covers every process inside the app, including the helper processes most browsers and chat apps send their traffic from. <span class="os-mac">Safari and apps built on its engine send traffic from a shared system process, so they cannot be routed by app; use domain rules for them.</span><span class="os-win">On Windows an app is the folder its program is installed in (for example <code>C:\\Program Files\\Slack</code>), so helpers in that folder count too. In TUN mode app rules cover every app; in Proxy Only mode they only see apps that use the proxy (the system proxy or one set by hand).</span></li>
        <li><strong>Process name:</strong> an executable outside an app, such as <code>curl</code> or <code>ssh</code>.</li>
      </ul>
      <p>
        You can also add an app rule from <strong>Connections &rarr; Apps</strong>: click an app and choose <strong>Through VPN</strong>, <strong>Direct</strong> or <strong>Block</strong>. If routing was in Global or Direct mode, it switches to Rules mode with the same default for everything else, so only that app changes. The VPN reconnects to apply it.
      </p>

      <p>
        Choices for whole apps (VPN, Direct or Block) and their data caps have their own page: see <a href="#/user-guide/app-controls">App Controls &amp; Data Caps</a>.
      </p>

      <h2 id="network-settings">Network Settings</h2>
      <p>
        <strong>Network</strong>, at the bottom of Routing, applies in every routing mode:
      </p>
      <ul>
        <li><strong>Keep my local network reachable:</strong> printers, routers and other devices on your home or office network are reached directly, not through the VPN.</li>
        <li><strong>Allow IPv6</strong> (off for new installs): turn it on only if your server has IPv6. While it is off the tunnel carries IPv4 only and IPv6 connections are refused at once, so browsers fall back to IPv4 straight away and sites do not half-load. On a network with its own IPv6, that IPv6 traffic goes outside the VPN while the switch is off.</li>
        <li><strong>DNS provider:</strong> Cloudflare, Google, Quad9, a custom server, or the system resolver. A custom server can be a host (<code>dns.example.com</code>, asked over HTTPS) or a link such as <code>https://dns.nextdns.io/your-id</code>, <code>tls://</code>, <code>quic://</code>, <code>udp://</code> or <code>tcp://</code>; an entry that cannot work is refused when you save. Lookups go through the VPN, except while the VPN is idle, when they go to the same provider over your normal connection. In Proxy Only mode the choice is not used: apps hand site names to the server, which looks them up.</li>
        <li><strong>Route by site name (FakeIP):</strong> Full System mode only. Apps get made-up addresses that the tunnel maps back to the site name, so domain rules stay exact and your local resolver's answers do not matter. The made-up addresses expire after a second, so nothing breaks after you disconnect. Turn it off if an app that remembers addresses misbehaves.</li>
      </ul>

      <h2 id="dns-resolution-rules">Route Precedence</h2>
      <p>
        Your rules are evaluated from top to bottom and the first one that matches decides. Ready-made lists come after your rules. Anything still unmatched follows <strong>Everything else</strong>.
      </p>
    </div>
  `
};

window.DOCS_PAGES["user-guide/app-controls"] = {
  category: "User Guide",
  title: "App Controls & Data Caps",
  featureBadge: "Apps",
  lead: "Choose for each installed app whether it uses the VPN, goes direct or is blocked, and give any app its own daily, weekly or monthly data limit.",
  heroImage: {
    src: "assets/images/apps.png",
    alt: "The App controls page listing installed apps with VPN, Direct and Block buttons and data cap bars",
    title: "App Controls"
  },
  toc: [
    { id: "app-rules", label: "Choosing by App" },
    { id: "app-caps", label: "Data Caps for Apps" },
    { id: "from-connections", label: "From the Connections Page" },
    { id: "rules-mode", label: "How It Fits with Routing" }
  ],
  contentHtml: `
    <div class="docs-prose">
      <h2 id="app-rules">Choosing by App</h2>
      <p>
        The <strong>App controls</strong> page (in the sidebar's <strong>Apps</strong> section, with Connections) lists the apps installed on your <span class="os-mac">Mac</span><span class="os-win">PC (from the list Windows keeps in <em>Settings &rarr; Apps &rarr; Installed apps</em>; Microsoft Store apps are not included, so use a process-name rule for them)</span>. Next to each one, choose <em>VPN</em>, <em>Direct</em> or <em>Block</em>, or press the reset arrow to follow the default again. A bright button is a rule you made; a quiet outline is what the app does by default, because it has no rule. A bar under the app's name shows its data cap when it has one. An app you have not chosen for follows the default set under <strong>Routing</strong>, <strong>Everything else</strong>. Blocked apps are listed above the search box with an <em>Unblock</em> button, and each row shows how much data the app used through the VPN this billing period when app tracking is on. Programs without an app icon, and rules for apps you have since removed, appear at the bottom and are edited under <strong>Your rules</strong>. This app and its engine cannot be blocked, because the VPN itself needs the network. Changes apply when you press <strong>Save changes</strong>.
      </p>

      <figure class="shot"><img src="assets/images/app-cap-editor.png" alt="The data cap editor open under Slack, with limit, period and what happens at the limit" decoding="async"></figure>

      <h2 id="app-caps">Data Caps for Apps</h2>
      <p>
        Open <strong>App controls</strong> in the sidebar and press <strong>Set cap</strong> next to an app (or click anywhere on its row) to give it its own data limit. To change or remove a cap later, press <strong>Edit cap</strong> (or click the bar under the app's name): the editor has <strong>Save cap</strong> and <strong>Remove cap</strong>. Choose the size (in MB or GB), how often it starts over (<em>Day</em>, <em>Week</em> or <em>Month</em>, always from midnight, from Monday for weeks and the 1st for months) and what happens at the limit: <em>Tell me</em> or <em>Offer to block</em>. You get a notification at 80% and again at 100%.
      </p>
      <figure class="shot"><img src="assets/images/home-cap-offer.png" alt="Home with a card saying Discord reached its monthly data cap, with Block now and Not now" decoding="async"></figure>
      <p>
        With <em>Offer to block</em>, a card on Home and the app's row show <strong>Block now</strong> and <strong>Not now</strong> at 100%. Block now stops the app using the network until the period ends and reconnects the VPN once; it is lifted by itself when the period starts over (with a notification), or any time with <strong>Unblock</strong>. Nothing is blocked unless you press Block now.
      </p>
      <p>
        Caps count only what the app sends through the VPN, taken from the connection list every few seconds, so figures are approximate: very short connections can be missed. Counting needs <em>app usage</em> to be on (Settings, Usage); the cap editor offers to turn it on. Clearing your usage history does not change a cap. Waymark and its engine cannot be capped.
      </p>

      <h2 id="from-connections">From the Connections Page</h2>
      <p>
        <strong>Connections</strong>, in the same sidebar section, opens on its <strong>Apps</strong> view: every app sending or receiving data right now, with live upload and download speeds, what it moved since you opened the page, and a bar showing how busy it is. The <strong>Route</strong> button on each row shows the app's current choice and sets it to <em>Through VPN</em>, <em>Direct</em> or <em>Block</em> in one click; the VPN reconnects to apply it. The <strong>Connections</strong> view lists every open connection with its destination, rule and traffic.
      </p>
      <figure class="shot"><img src="assets/images/connections-apps.png" alt="The Connections page Apps view with live speeds and a Route button on each app" decoding="async"></figure>

      <h2 id="rules-mode">How It Fits with Routing</h2>
      <p>
        A choice for one app is a routing rule, placed at the top of <strong>Your rules</strong> so it wins over broader ones. Per-app choices only work in <strong>Choose by rules</strong> mode, so choosing one while routing is set to <em>Everything through the VPN</em> or <em>VPN idle</em> switches to rules mode with the same default for everything else: only that app changes. If you had saved rules or lists earlier that the other mode ignored, they start applying too, and a notice says how many so you can check them under Routing.
      </p>
    </div>
  `
};

window.DOCS_PAGES["user-guide/kill-switch"] = {
  category: "User Guide",
  title: "Kill Switch & Connection Health",
  featureBadge: "Fail-Safe",
  lead: "Prevent accidental IP leaks when a server disconnects or your Wi-Fi renegotiates<span class='os-mac'> using macOS packet filter (pfctl) locks</span>, and keep the connection healthy.",
  heroImage: {
    src: "assets/images/settings.png",
    alt: "Kill Switch Configuration in Settings",
    title: "Kill Switch & Security Controls"
  },
  toc: [
    { id: "threat-model", label: "The Leak Threat Model", os: "macos" },
    { id: "pfctl-anchor-mechanism", label: "macOS pfctl Anchor Mechanism" , os: "macos" },
    { id: "reconnect-block", label: "While Reconnecting" , os: "macos" },
    { id: "unblock", label: "Unblock Internet" , os: "macos" },
    { id: "watchdog-monitoring", label: "Process Watchdog Loop" },
    { id: "connection-health", label: "Connection Health Monitor" },
    { id: "crash-log", label: "When the VPN Stops Unexpectedly" },
    { id: "by-network", label: "Connect or Disconnect by Network" },
    { id: "manual-recovery", label: "Emergency Network Recovery" , os: "macos" }
  ],
  contentHtml: `
    <div class="callout-banner warn os-win">
      <div><strong>Windows preview.</strong> The kill switch is not available on Windows yet (planned for phase 3 using WFP). Full System (TUN) mode, the health monitor, the watchdog, reconnecting and connect-by-network all work on Windows.</div>
    </div>
    <div class="callout-banner danger os-mac" id="threat-model">
      <div class="callout-icon">
        <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.5"><circle cx="12" cy="12" r="10"/><line x1="12" y1="8" x2="12" y2="12"/><line x1="12" y1="16" x2="12.01" y2="16"/></svg>
      </div>
      <div>
        <strong>Why Standard Kill Switches Fail:</strong> When a VPN process crashes, macOS naturally falls back to the default physical network interface (en0). Sensitive applications can broadcast raw requests revealing your real residential IP before you realize the VPN stopped.
      </div>
    </div>

    <div class="docs-prose">
      <div class="os-mac">
      <h2 id="pfctl-anchor-mechanism">macOS pfctl Anchor Mechanism</h2>
      <p>
        Waymark VPN uses macOS's built-in packet filter (<code>pfctl</code>) through a dedicated anchor, <code>com.apple/250.WaymarkVPN</code>. The kill switch is <strong>experimental</strong>, works in TUN mode only, and is off by default. The firewall rules are managed by the root helper that runs sing-box, so they stay in place even if the app itself crashes. While a block is up, the helper allows only:
      </p>
      <ul>
        <li>Loopback traffic and local-network ranges (<code>10.0.0.0/8</code>, <code>172.16.0.0/12</code>, <code>192.168.0.0/16</code>, link-local and multicast).</li>
        <li>IPv6 router and neighbour discovery and link-local traffic, so IPv6 networks keep working.</li>
        <li>The addresses of your server. Waymark looks the server name up again on every connect and every five minutes while connected, and remembers the last three answers, so a server whose name starts resolving elsewhere is already allowed.</li>
      </ul>
      <p>
        Everything else is dropped. The block goes up when sing-box exits unexpectedly and when the tunnel is up but has stopped carrying traffic.
      </p>

      <h2 id="reconnect-block">While Reconnecting</h2>
      <p>
        The block is not released between reconnect attempts. A failed attempt, or a restart of a dead tunnel, keeps it up until the new tunnel has been verified (a real request went through it). A failed <em>first</em> connect, for example a wrong password or a bad server, does not block anything.
      </p>
      <ul>
        <li><strong>DNS:</strong> for up to 20 seconds while a reconnect starts, DNS lookups (port 53) are allowed so sing-box can find your server's name. During those seconds any app's domain-name lookups can reach a resolver; traffic itself stays blocked.</li>
        <li><strong>Safety valve:</strong> a block that the app never releases is dropped after 10 minutes.</li>
        <li><strong>Offline:</strong> while blocked, Waymark does not try to download lists or look up names. It checks your server using its remembered addresses and resumes the reconnect when the server answers.</li>
      </ul>

      <h2 id="unblock">Unblock Internet</h2>
      <p>
        While a block is up, Home shows <strong>Internet blocked by the kill switch</strong> with an <strong>Unblock internet</strong> button. It needs no password: it stops the reconnect in progress and lets traffic out. If the app crashed and your internet stays blocked, use <strong>Settings &rarr; Restore internet access</strong> (asks for your password) or the command under Emergency Network Recovery.
      </p>

      </div>

      <h2 id="watchdog-monitoring">Process Watchdog Loop</h2>
      <p>
        The Rust backend polls the sing-box child PID. If the core terminates unexpectedly, the app flags it in the <span class="os-mac">menu bar</span><span class="os-win">tray</span> and starts the usual reconnect attempts.
      </p>
      <p>
        Separately, a health monitor checks that traffic really flows through the tunnel: once right after connecting, then with one small request every 15 seconds. When checks fail, the app shows "Connected, but no internet" with the reason, and backs off to at most one check a minute. Turn on <strong>Restart a dead tunnel</strong> in Settings to have it restart automatically. It also re-checks right away when your Mac wakes or changes network.
      </p>

      <h2 id="connection-health">Connection Health Monitor</h2>
      <p>
        "Connected" does not always mean "working": sing-box opens its local port even when the server is down. Waymark therefore only shows <strong>You're protected</strong> after a real request has gone through the tunnel. While it checks, you see <strong>Checking your connection…</strong>.
      </p>
      <ul>
        <li><strong>Protected (green):</strong> traffic flows. The latency pill shows the measured round trip.</li>
        <li><strong>Connected, but no internet (red):</strong> the tunnel is up but traffic does not pass. The reason is one of <em>server not answering</em> (offline, blocked, wrong address or port), <em>server rejected the connection</em> (credentials, TLS or protocol settings) or <em>no traffic passes</em> (the server answers but DNS or routing is broken).</li>
      </ul>
      <p>
        A red state offers <strong>Try another server</strong>, <strong>Reconnect</strong>, <strong>Diagnostics</strong> and <strong>Disconnect</strong>. The <span class="os-mac">menu bar</span><span class="os-win">tray</span> icon switches to a warning icon and the menu shows the status on its first line. When traffic returns, the status turns green on its own.
      </p>
      <p>
        Before connecting, Waymark also checks that the server name resolves and (for TCP protocols) accepts a connection, so an unusable server fails in seconds with a clear message. Hysteria, Hysteria2, TUIC and WireGuard use UDP and skip the TCP check.
      </p>

      <h2 id="crash-log">When the VPN Stops Unexpectedly</h2>
      <p>
        If sing-box exits on its own, or the tunnel stops answering while sing-box is still running, Waymark shows a notification with the reason (for example the exit status and the last error), a red banner on the home screen, and writes an entry to <code>crashes.log</code> in the data folder. Open it in the app from the banner's <strong>View crash log</strong> button or the <strong>Crash log</strong> button on the Logs page. It has Copy and Clear buttons.
      </p>

      <h2 id="by-network">Connect or Disconnect by Network</h2>
      <p>
        <strong>Settings, Networks</strong> can connect or disconnect the VPN by itself when your <span class="os-mac">Mac</span><span class="os-win">PC</span> joins a network you know, for example connect on café Wi-Fi and do nothing at home. Each network is recognised by its router's hardware address, so no location permission is needed. The first time you join a network the app asks once<span class="os-win"> in a small Windows message box</span>; afterwards choose <em>Connect</em>, <em>Disconnect</em> or <em>Do nothing</em> for it, rename it or forget it. Connecting or disconnecting by hand wins until the network changes.
      </p>

      <h2 id="manual-recovery" class="os-mac">Emergency Network Recovery</h2>
      <p class="os-mac">
        If the app is force-killed or uninstalled while the Kill Switch anchor is active, you can restore full internet access with a single command:
      </p>
    </div>

    <div class="code-block-container os-mac">
      <div class="code-header">
        <span class="code-lang-label">bash</span>
        <button class="btn-copy-code" data-code="sudo pfctl -a &quot;com.apple/250.WaymarkVPN&quot; -F all">Copy Command</button>
      </div>
      <pre><code>sudo pfctl -a "com.apple/250.WaymarkVPN" -F all</code></pre>
    </div>

    <div class="docs-prose">
      <p class="os-mac">Alternatively, launch Waymark VPN and click <strong>Settings &rarr; Restore Internet Access</strong>.</p>
    </div>
  `
};

window.DOCS_PAGES["user-guide/diagnostics-speedtest"] = {
  category: "User Guide",
  title: "Leak Diagnostics & Speed Testing",
  featureBadge: "Audit Tools",
  lead: "See what the internet sees through the tunnel and through your <span class='os-mac'>Mac</span><span class='os-win'>PC</span>'s normal route, which DNS resolver answers, and how fast the tunnel is.",
  heroImage: {
    src: "assets/images/diagnostics.png",
    alt: "Diagnostics Screen Showing Leak Test Results",
    title: "Diagnostics & Privacy Auditing"
  },
  toc: [
    { id: "leak-tests", label: "Automated Privacy Audits" },
    { id: "dns-leak-prevention", label: "DNS Leak Testing" },
    { id: "ipv6-webrtc-shield", label: "IPv6 and WebRTC" },
    { id: "speed-benchmarks", label: "Speed & Throughput Benchmarks" }
  ],
  contentHtml: `
    <div class="docs-prose">
      <h2 id="leak-tests">Automated Privacy Audits</h2>
      <p>
        The Diagnostics tab runs a one-click check that shows three things side by side while you are connected:
      </p>
      <ul>
        <li><strong>Tunnel:</strong> the IP address, place and network the internet sees for traffic sent through the VPN.</li>
        <li><strong>System route:</strong> the same, for a request made the way any other app on your <span class="os-mac">Mac</span><span class="os-win">PC</span> makes it. In Full System (TUN) mode both should match; if they differ, the page says <em>Possible leak</em>.</li>
        <li><strong>DNS resolver:</strong> the address and place of the DNS resolver that answered.</li>
      </ul>

      <h2 id="dns-leak-prevention">DNS Leak Testing</h2>
      <p>
        Waymark asks a public service (<code>edns.ip-api.com</code>) which DNS resolver reached it and shows the answer. The page does not mark it as passed or failed, so compare it with what you expect: with a DNS server chosen in Routing it should be that provider or the VPN server's network, and not your ISP.
      </p>

      <h2 id="ipv6-webrtc-shield">IPv6 and WebRTC</h2>
      <p>
        In Full System (TUN) mode the tunnel carries both IPv4 and IPv6, so traffic to IPv6 addresses goes through the VPN too instead of leaving through your <span class="os-mac">Mac</span><span class="os-win">PC</span>’s normal connection. If your VPN server has no IPv6, apps fall back to IPv4 by themselves.
      </p>
      <p>
        Waymark does not test for WebRTC leaks. Because the tunnel carries all traffic, the public address a browser's WebRTC reports is the tunnel's, but to be sure, open a WebRTC test page in your browser while connected.
      </p>

      <h2 id="speed-benchmarks">Speed & Throughput Benchmarks</h2>
      <p>
        Measure realtime downstream and upstream bandwidth through the active tunnel. Waymark performs multi-stream chunk downloads to test server link capacity without exposing your real IP.
      </p>
    </div>
  `
};

window.DOCS_PAGES["user-guide/data-usage"] = {
  category: "User Guide",
  title: "Data Usage & Limits",
  featureBadge: "Telemetry",
  lead: "See in plain words how much data you used, which apps and servers used it, and stay under your monthly limit. Everything is stored locally on your <span class='os-mac'>Mac</span><span class='os-win'>PC</span>.",
  heroImage: {
    src: "assets/images/usage.png",
    alt: "Data Usage page",
    title: "Data Usage"
  },
  toc: [
    { id: "reading-the-page", label: "Reading the Page" },
    { id: "where-did-it-go", label: "Where Did It Go?" },
    { id: "limits-privacy", label: "Limits & Privacy (Settings)" },
    { id: "usage-tracking", label: "Local Telemetry Engine" },
    { id: "sqlite-wal", label: "SQLite WAL Performance" }
  ],
  contentHtml: `
    <div class="docs-prose">
      <h2 id="reading-the-page">Reading the Page</h2>
      <p>
        The page opens on <strong>This month</strong>. Use the buttons in the header to switch to <strong>Today</strong>, <strong>7 days</strong> or <strong>Last month</strong>; <strong>More</strong> adds Yesterday, Last 30 days, your billing cycle and custom dates.
      </p>
      <ul>
        <li><strong>You used…</strong> shows the total, how it compares with the previous period, and the split between downloaded and uploaded data.</li>
        <li><strong>Per day, busiest day and time connected</strong> give you the shape of your usage at a glance.</li>
        <li><strong>Monthly limit</strong> appears when you set one, with a bar showing how much is left.</li>
        <li><strong>Day by day</strong> is a bar chart. Hover a bar for its total; click it to zoom in (a "Back to this month" link brings you back). <em>Chart options</em> lets you group by hour, day, week or month and compare with the previous period.</li>
      </ul>

      <h2 id="where-did-it-go">Where Did It Go?</h2>
      <p>
        Switch between <strong>Apps</strong>, <strong>Websites</strong> and <strong>Servers</strong> to see what used the data, with each one's share and its download and upload split. Click a row to show only that item; a "Showing only…" bar appears with a <strong>Show everything</strong> link. A <em>Filter by server or connection type</em> section at the bottom narrows the whole page further.
      </p>

      <h2 id="limits-privacy">Limits & Privacy (Settings)</h2>
      <p>
        The data limit and tracking options live in <strong>Settings</strong>, under <em>Data usage</em> and <em>Usage privacy</em>:
      </p>
      <figure class="shot"><img src="assets/images/settings-usage.png" alt="Settings with the monthly data limit and usage privacy options" decoding="async"></figure>
      <ul>
        <li><strong>Monthly data limit</strong>, the day the month starts, and what happens when the limit is reached (notify, or notify and disconnect).</li>
        <li><strong>Track apps</strong> and <strong>Track websites</strong> (off by default), <strong>Pause counting</strong>, and how long app and website history is kept.</li>
        <li><strong>Clear app and website history</strong> and <strong>Reset all usage</strong> (asks you to confirm).</li>
      </ul>
      <p>
        You are alerted as you approach the limit. Per-app and per-website figures are estimates.
      </p>

      <h2 id="usage-tracking">Local Telemetry Engine</h2>
      <p>
        Waymark VPN periodically samples upload and download byte counters from sing-box's Clash API memory buffer. Unlike applications that clear statistics upon exit, Waymark writes counters to an embedded local SQLite database located at:
      </p>
      <code class="os-mac">~/Library/Application Support/com.apzur.waymark/usage.db</code>
      <code class="os-win">%APPDATA%\\com.apzur.waymark\\usage.db</code>

      <h2 id="sqlite-wal">SQLite Write-Ahead Logging (WAL)</h2>
      <p>
        To prevent battery drain and disk thrashing on laptops, the SQLite engine is configured with:
      </p>
      <ul>
        <li><code>PRAGMA journal_mode = WAL;</code> — Allows concurrent read operations while writes happen asynchronously.</li>
        <li><code>PRAGMA synchronous = NORMAL;</code> — Minimizes disk sync operations while guaranteeing atomic consistency.</li>
        <li><code>PRAGMA cache_size = -2000;</code> — Constrains memory footprint to just 2 MB RAM.</li>
      </ul>
    </div>
  `
};

window.DOCS_PAGES["user-guide/shortcuts-automation"] = {
  category: "User Guide",
  title: "Shortcuts & Automation",
  featureBadge: "Automation",
  lead: "Turn the VPN on or off from the macOS Shortcuts app, Control Center, Raycast, a script or a web page, using <code>waymarkvpn://</code> links.",
  toc: [
    { id: "links", label: "The Links" },
    { id: "safety", label: "What Asks First" },
    { id: "shortcuts-app", label: "Shortcuts App", os: "macos" },
    { id: "control-center", label: "Control Center", os: "macos" },
    { id: "raycast-terminal", label: "Raycast & Terminal" },
    { id: "windows-links", label: "On Windows", os: "windows" },
    { id: "limits", label: "Limits" }
  ],
  contentHtml: `
    <div class="docs-prose">
      <h2 id="links">The Links</h2>
      <p>Waymark answers four links. They work whether the app is open or only running in the menu bar.</p>
      <div class="docs-table-wrapper">
      <table class="docs-table">
        <thead><tr><th>Link</th><th>What it does</th></tr></thead>
        <tbody>
          <tr><td><code>waymarkvpn://connect</code></td><td>Connects to the selected server, in the mode you last used.</td></tr>
          <tr><td><code>waymarkvpn://disconnect</code></td><td>Turns the VPN off, after you confirm.</td></tr>
          <tr><td><code>waymarkvpn://toggle</code></td><td>Connects when off; turns off, after you confirm, when on.</td></tr>
          <tr><td><code>waymarkvpn://import?url=&hellip;</code></td><td>Opens Waymark with the Add server box filled in, so you can check it first. Nothing is added until you press Add. The value must be URL-encoded.</td></tr>
        </tbody>
      </table>
      </div>

      <h2 id="safety">What Asks First</h2>
      <p>
        Links can come from a web page or a script, so turning protection <em>off</em> is never silent. <strong>Disconnect</strong> and <strong>Toggle</strong> show a dialog (&ldquo;A link asked Waymark to turn the VPN off&rdquo;) whose default answer is <em>Keep VPN on</em>; if you do not answer within 30 seconds it counts as no. Connecting does not ask, because it only adds protection.
      </p>
      <p>The same kind of link is ignored for 5 seconds after it last ran, so a loop or a double tap cannot flip the VPN back and forth.</p>

      <h2 id="shortcuts-app">Shortcuts App</h2>
      <ol>
        <li>Open <strong>Shortcuts</strong> and press <strong>+</strong> to make a new shortcut.</li>
        <li>Add the action <strong>Open URLs</strong> and type <code>waymarkvpn://connect</code> as the address.</li>
        <li>Name it <em>VPN On</em>. Make a second one with <code>waymarkvpn://toggle</code> named <em>VPN Toggle</em>.</li>
        <li>Run it from the Shortcuts menu-bar item, Spotlight, Siri (&ldquo;Hey Siri, VPN On&rdquo;) or a keyboard shortcut set in the shortcut's details.</li>
      </ol>
      <p>Shortcuts can also run them for you: use <strong>Automation</strong> to run <em>VPN On</em> when you open a certain app, arrive somewhere or join a Wi-Fi network. For the Wi-Fi case, Waymark's own <strong>Connect or disconnect by network</strong> setting does not need Location permission, so prefer it.</p>

      <h2 id="control-center">Control Center</h2>
      <p>
        On macOS 15 (Sequoia) and later, Control Center can hold a Shortcuts control. Choose <strong>Edit Controls</strong> at the bottom of Control Center, press <strong>Add a Control</strong>, pick <strong>Shortcuts</strong> and choose your <em>VPN Toggle</em> shortcut. It becomes a button there.
      </p>
      <p>This is a button that runs a link, not a live switch: it does not show whether the VPN is on. Check the menu-bar icon or the Waymark popover for the state.</p>

      <h2 id="raycast-terminal">Raycast &amp; Terminal</h2>
      <p>Any tool that can open a URL works. In Terminal:</p>
      <pre><code>open "waymarkvpn://connect"
open "waymarkvpn://toggle"</code></pre>
      <p>In Raycast, make a <strong>Quicklink</strong> whose link is <code>waymarkvpn://toggle</code> and give it a hotkey or alias. Alfred's <em>Open URL</em> action works the same way.</p>

      <h2 id="windows-links">On Windows</h2>
      <p>The same links work on Windows. Press <kbd>Win</kbd>+<kbd>R</kbd> and enter the link, or use <code>start waymarkvpn://connect</code> in a terminal or a shortcut.</p>

      <h2 id="limits">Limits</h2>
      <ul>
        <li>There is no widget and no live Control Center switch. Those need a signed app with an Apple Developer ID.</li>
        <li>Links choose nothing about the server or mode; they use what is selected in the app. To change them, use the popover.</li>
        <li>There is no status link: scripts cannot ask whether the VPN is on.</li>
      </ul>
    </div>
  `
};

window.DOCS_PAGES["user-guide/ad-blocker"] = {
  category: "User Guide",
  title: "Ad Blocker",
  featureBadge: "Protection",
  lead: "Block ads and trackers for every app on your Mac, see how many were stopped, and choose the lists it uses.",
  heroImage: {
    src: "assets/images/adblock.png",
    alt: "The Ad blocker page with totals, a per-day chart, the most blocked names and the block lists",
    title: "Ad Blocker"
  },
  toc: [
    { id: "how-it-works", label: "How It Blocks" },
    { id: "counts", label: "The Numbers" },
    { id: "lists", label: "Block Lists" },
    { id: "your-rules", label: "Your Own Rules" },
    { id: "limits", label: "What It Cannot Do" },
    { id: "credits", label: "What It Builds On" }
  ],
  contentHtml: `
    <div class="docs-prose">
      <h2 id="how-it-works">How It Blocks</h2>
      <p>
        Turn on <strong>Ad blocker</strong> (sidebar, <strong>Protection</strong>) and connect. The blocker works in two layers, and you can switch either off under <strong>How it blocks</strong>:
      </p>
      <ul>
        <li><strong>Layer 1, name lookups.</strong> Before an app can reach an ad server it must look up the server's address. The blocker answers a blocked name with the empty address (<code>0.0.0.0</code>), or "does not exist" if you choose that, so the app never finds the server. This is how a Pi-hole works.</li>
        <li><strong>Layer 2, connections.</strong> Some apps skip the lookup (their own DNS, a saved address). The blocker cuts those connections too when the name is known from the connection itself.</li>
      </ul>
      <p>
        <strong>Send this Mac's lookups through the tunnel</strong> (macOS, Full System mode) is on by default. A Mac that uses its router for DNS reaches the router directly, so the tunnel never sees those lookups and layer 1 has nothing to block. While connected, the app points your network services' DNS at the tunnel and puts your own settings back when you disconnect or quit, and after a crash the next start restores them. It needs the background service, which asks for your administrator password once after an update. The engine's own lookups (such as your server's name) keep using your Mac's original DNS so the tunnel never waits on itself, and the helper asks the tunnel's DNS a question before switching: if it does not answer yet, your settings are left alone and it tries again every few seconds. Turn it off if you use your own local DNS tool.
      </p>
      <p>
        It works for every app, because it sits in the tunnel rather than in a browser. It adds its own rules each time you connect, so a change to your own rules or switches applies at your next connect. Downloaded lists are the exception: when one is updated while you are connected, it takes effect within seconds.
      </p>
      <p>
        <strong>Keep browsers from going around it</strong> (on by default) answers "does not exist" to the name Firefox checks before it turns on its own secure DNS and to the names iCloud Private Relay starts from, as Pi-hole does. While you are connected, Private Relay therefore shows as unavailable. Turn this off if you want Private Relay. It does not override a secure-DNS provider you chose yourself in a browser; layer 2 still acts on those connections.
      </p>

      <h2 id="counts">The Numbers</h2>
      <p>
        The page shows what was stopped today, in the last 7 and 30 days and in total, split into name lookups and connections, with a chart per day, the names blocked most, and a live list of what was just blocked. <strong>Clear counts</strong> starts them again from zero. Counts are kept on your Mac only.
      </p>

      <h2 id="lists">Block Lists</h2>
      <p>
        Nothing is built in. The blocker downloads the lists in the <strong>Block lists</strong> card, merges them, removes duplicates and compiles them into one rule file. A new install starts with three well-known lists, and each one is an ordinary entry you can switch off or remove.
      </p>
      <ul>
        <li><strong>Add your own:</strong> type a name (optional) and an <code>https://</code> address, then press <strong>Add list</strong>. It can be a hosts file, a plain list of names, or an AdGuard or uBlock Origin list.</li>
        <li><strong>Find lists:</strong> reads a page of recommended lists and shows them with an <strong>Add</strong> button each. The page it reads is <strong>Where to find lists</strong>, and you can change it to any page with one list address per line.</li>
        <li><strong>Refresh lists every:</strong> 1, 3 or 7 days. <strong>Update now</strong> downloads them all again right away. Downloads go through the VPN when it is connected, and an old copy is kept if a download fails. A list that cannot be downloaded is marked in red.</li>
        <li><strong>When a name is blocked:</strong> answer with the empty address (apps give up at once) or "does not exist".</li>
      </ul>
      <figure class="shot"><img src="assets/images/adblock-lists.png" alt="The block lists card with three lists, the Find lists results and the refresh setting" decoding="async"></figure>
      <p>
        <strong>Which lists are worth adding?</strong> Bigger is not always better. In our own check, the three starter lists together blocked 18 of 18 test ad and tracker names with no popular site blocked by mistake. EasyList read as names only blocked <code>google.com</code> and <code>github.com</code>, which is why only simple rules are used from browser lists (see below). If a site breaks, add it to <strong>Never block</strong>.
      </p>

      <h2 id="your-rules">Your Own Rules</h2>
      <ul>
        <li><strong>Blocked by you:</strong> a site and everything under it, for example <code>ads.example.com</code>.</li>
        <li><strong>Patterns:</strong> block every name that matches a regular expression, like Pi-hole's regex filters. Example: <code>^ads[0-9]*\.example\.com$</code>. A pattern that is not valid is refused when you add it.</li>
        <li><strong>Never block:</strong> sites that always load, even if a list blocks them. This wins over every list and pattern. It starts with <code>t.co</code>, which one of the starter lists blocks: every link on X goes through it.</li>
      </ul>

      <h2 id="limits">What It Cannot Do</h2>
      <p>
        uBlock Origin lives inside the browser, where it sees each page's full address and can hide parts of a page. A VPN sees only the name of a secure site. So this blocker stops ad and tracker <em>servers</em> but cannot hide a banner that comes from the same server as the page (YouTube ads, for example), and it ignores browser-list rules that say "only third-party" or "only on this page", because applying them to a whole name would break sites. Use it together with a browser blocker for the best result. A browser's own secure-DNS setting sends lookups over its own encrypted connection that layer 1 cannot read; only layer 2 can act on those.
      </p>

      <h2 id="credits">What It Builds On</h2>
      <p>
        The design follows <a href="https://pi-hole.net" target="_blank" rel="noopener">Pi-hole</a> (subscribe to lists, merge them, answer blocked names with an empty address, keep your own allow and regex lists) and reads the list syntax used by <a href="https://github.com/gorhill/uBlock" target="_blank" rel="noopener">uBlock Origin</a> and <a href="https://adguard.com" target="_blank" rel="noopener">AdGuard</a>. The starter lists are <a href="https://github.com/StevenBlack/hosts" target="_blank" rel="noopener">StevenBlack/hosts</a>, <a href="https://pgl.yoyo.org/adservers/" target="_blank" rel="noopener">Peter Lowe's Ad Servers</a> and the <a href="https://github.com/AdguardTeam/AdGuardSDNSFilter" target="_blank" rel="noopener">AdGuard DNS filter</a>, and <strong>Find lists</strong> reads <a href="https://firebog.net" target="_blank" rel="noopener">The Firebog</a> by default. The lists belong to their maintainers; Waymark does not bundle them and downloads them from the addresses you see. The blocking itself is done by <a href="https://sing-box.sagernet.org" target="_blank" rel="noopener">sing-box</a>.
      </p>
    </div>
  `
};

window.DOCS_PAGES["user-guide/network-sharing"] = {
  category: "User Guide",
  title: "WARP, Phone Gateway & Multiple Links",
  featureBadge: "Network",
  lead: "Hide your server's address behind Cloudflare, share the VPN with phones, and use several network connections at once.",
  heroImage: {
    src: "assets/images/network.png",
    alt: "The Network page with the Cloudflare WARP chain, the phone gateway and multiple network links",
    title: "Network"
  },
  toc: [
    { id: "warp", label: "Cloudflare WARP Chain" },
    { id: "gateway", label: "Phone Gateway" },
    { id: "hotspot", label: "Transparent Hotspot", os: "macos" },
    { id: "multi-link", label: "Multiple Network Links", os: "macos" },
    { id: "safety", label: "Safety" }
  ],
  contentHtml: `
    <div class="docs-prose">
      <h2 id="warp">Cloudflare WARP Chain</h2>
      <p>
        With <strong>Cloudflare WARP chain</strong> on, your traffic goes to your VPN server and then out through Cloudflare WARP, so websites see a Cloudflare address instead of your server's. The first time, the app registers a WARP identity for you (press the toggle; the key is made on your Mac by sing-box and never shown). <strong>Get a new WARP identity</strong> replaces it and <strong>Remove WARP</strong> deletes it. It applies at your next connect, and the WARP link travels through your VPN server, so your provider still sees that you use WARP.
      </p>
      <p>
        Registration uses Cloudflare's public client interface, which is not an official product for third-party apps, so it can change or be limited by Cloudflare.
      </p>

      <h2 id="gateway">Phone Gateway</h2>
      <p>
        Turn on <strong>Phone gateway</strong> to let phones and other computers on your network use this VPN through a proxy on port 2088 (you can change the port). The page lists the address for each network you are on and the login (<code>phone</code> and a password made for you; <strong>New password</strong> makes another). On an iPhone: <em>Settings &rsaquo; Wi-Fi &rsaquo; your network &rsaquo; Configure Proxy &rsaquo; Manual</em>, enter the address and port, turn on Authentication and enter the login. On Android, set the proxy the same way; the Wi-Fi setting does not ask for a login, so use an app that supports one. It opens only with a password, and only while the VPN is connected.
      </p>

      <h2 id="hotspot">Transparent Hotspot</h2>
      <p>
        <strong>Experimental.</strong> Phones that join your Mac's <em>Internet Sharing</em> hotspot can use the VPN with no proxy settings at all. Turn on Internet Sharing in macOS, connect in <strong>Full System</strong> mode, and switch on <strong>Transparent hotspot</strong>; the page tells you when phones on the hotspot are going through the VPN. The first time it asks for your administrator password once, because the background service has to be updated. It uses a firewall rule of its own and restores the Mac's forwarding setting when you disconnect. It has been tested with a stand-in firewall, not yet with a real phone, so check it with an IP-check site on the phone.
      </p>

      <h2 id="multi-link">Multiple Network Links</h2>
      <p>
        <strong>Multiple network links</strong> connects the VPN over each link you tick (Wi-Fi, Ethernet, a phone shared by USB or hotspot). Each new connection uses whichever link is fastest at that moment, and traffic moves to the others when one drops. This is failover and load sharing across connections, <strong>not</strong> bonding: one big download still uses one link. It applies at your next connect.
      </p>

      <h2 id="safety">Safety</h2>
      <ul>
        <li>The gateway never opens without a password, and its settings are saved only on your Mac.</li>
        <li>Anyone who knows the gateway login and is on your network can use your VPN, so use a network you trust.</li>
        <li>Turning a feature off restores what it changed when you next disconnect.</li>
      </ul>
    </div>
  `
};
