/**
 * Waymark VPN Landing Page — editorial layout, synced light/dark theme toggle,
 * interactive screen explorer, scroll reveals, terminal copy, and lightbox.
 */
(function () {
  'use strict';

  // Preserve legacy direct hash links to documentation pages (e.g. /#/getting-started/overview)
  if (location.hash && location.hash.indexOf('#/') === 0) {
    location.replace('docs.html' + location.hash);
    return;
  }

  // Apply saved theme immediately (shared with docs.html via 'waymark-docs-theme')
  try {
    var savedTheme = localStorage.getItem('waymark-docs-theme');
    if (savedTheme === 'light' || savedTheme === 'dark') {
      document.documentElement.setAttribute('data-theme', savedTheme);
    }
  } catch (e) {}

  function isDark() {
    var t = document.documentElement.getAttribute('data-theme');
    return t ? t === 'dark' : window.matchMedia('(prefers-color-scheme: dark)').matches;
  }

  var REPO_URL = 'https://github.com/Shashi-Madushan/WaymarkVPN';
  var RELEASES_URL = REPO_URL + '/releases/latest';
  var ALL_RELEASES_URL = REPO_URL + '/releases';
  var ISSUES_URL = REPO_URL + '/issues';
  var NEW_ISSUE_URL = REPO_URL + '/issues/new';

  var APPLE_SVG = '<svg width="15" height="15" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true"><path d="M18.71 19.5c-.83 1.24-1.71 2.45-3.05 2.47-1.34.03-1.77-.79-3.29-.79-1.53 0-2 .77-3.27.82-1.31.05-2.3-1.32-3.14-2.53C4.25 17 2.94 12.45 4.7 9.39c.87-1.52 2.43-2.48 4.12-2.51 1.28-.02 2.5.87 3.29.87.78 0 2.26-1.07 3.81-.91.65.03 2.47.26 3.64 1.98-.09.06-2.17 1.28-2.15 3.81.03 3.02 2.65 4.03 2.68 4.04-.03.07-.42 1.44-1.38 2.83M15.97 6.33c.68-.83 1.14-1.99 1.01-3.15-.98.04-2.17.65-2.87 1.48-.63.73-1.18 1.91-1.03 3.04 1.1.08 2.21-.55 2.89-1.37"/></svg>';
  var GITHUB_SVG = '<svg width="16" height="16" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true"><path d="M12 .5C5.65.5.5 5.65.5 12c0 5.08 3.29 9.39 7.86 10.91.58.11.79-.25.79-.56 0-.28-.01-1.02-.02-2-3.2.7-3.87-1.54-3.87-1.54-.52-1.33-1.28-1.69-1.28-1.69-1.05-.72.08-.7.08-.7 1.16.08 1.77 1.19 1.77 1.19 1.03 1.77 2.71 1.26 3.37.96.1-.75.4-1.26.73-1.55-2.55-.29-5.24-1.28-5.24-5.68 0-1.25.45-2.28 1.18-3.08-.12-.29-.51-1.46.11-3.04 0 0 .97-.31 3.17 1.18a11.02 11.02 0 0 1 5.76 0c2.2-1.49 3.17-1.18 3.17-1.18.62 1.58.23 2.75.11 3.04.74.8 1.18 1.83 1.18 3.08 0 4.41-2.69 5.39-5.25 5.67.41.36.78 1.06.78 2.14 0 1.54-.01 2.79-.01 3.17 0 .31.21.68.8.56A11.51 11.51 0 0 0 23.5 12C23.5 5.65 18.35.5 12 .5Z"/></svg>';
  var CHECK_SVG = '<svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="3" stroke-linecap="round" stroke-linejoin="round"><polyline points="20 6 9 17 4 12"/></svg>';
  var MENU_SVG = '<svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><line x1="3" y1="6" x2="21" y2="6"/><line x1="3" y1="12" x2="21" y2="12"/><line x1="3" y1="18" x2="21" y2="18"/></svg>';
  var SUN_SVG = '<svg class="i-sun" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><circle cx="12" cy="12" r="5"/><line x1="12" y1="1" x2="12" y2="3"/><line x1="12" y1="21" x2="12" y2="23"/><line x1="4.22" y1="4.22" x2="5.64" y2="5.64"/><line x1="18.36" y1="18.36" x2="19.78" y2="19.78"/><line x1="1" y1="12" x2="3" y2="12"/><line x1="21" y1="12" x2="23" y2="12"/><line x1="4.22" y1="19.78" x2="5.64" y2="18.36"/><line x1="18.36" y1="5.64" x2="19.78" y2="4.22"/></svg>';
  var MOON_SVG = '<svg class="i-moon" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M21 12.79A9 9 0 1 1 11.21 3 7 7 0 0 0 21 12.79z"/></svg>';
  var APZUR_WORDMARK = '<svg class="footer-wordmark" viewBox="0 0 520 132" role="img" aria-label="Apzur" fill="none"><g stroke="currentColor" stroke-width="20" stroke-linecap="round" stroke-linejoin="round"><path d="M14 112 L54 24 L94 112"/><path d="M136 112 V24 H172 Q202 24 202 52 Q202 80 172 80 H136"/><path d="M232 24 H298 L232 112 H300"/><path d="M334 24 V72 Q334 112 372 112 Q410 112 410 72 V24"/><path d="M444 112 V24 H480 Q510 24 510 52 Q510 80 480 80 H444 M478 82 L508 112"/></g><g stroke="none"><circle cx="112" cy="118" r="9" fill="#2F8F4E"/><circle cx="166" cy="52" r="8" fill="#8ABB50"/><circle cx="318" cy="118" r="9" fill="#2F8F4E"/><circle cx="414" cy="14" r="9" fill="#8ABB50"/><circle cx="512" cy="118" r="8" fill="#8ABB50"/></g></svg>';

  var MARQUEE_ITEMS = [
    'Full System (TUN)',
    'Proxy Only',
    '9 Protocols',
    'Per-App Split Tunneling',
    'App Data Caps',
    'Kill Switch',
    'Live Connections',
    'Ready-Made Rule Lists',
    'Leak & Speed Diagnostics',
    'QR Code Import',
    'Menu-Bar Popover',
    'Zero Telemetry'
  ];

  var SCREENS = [
    {
      label: 'Servers',
      src: 'assets/images/servers.png',
      darkSrc: 'assets/images/servers-dark.png',
      w: 2752,
      h: 1792,
      alt: 'Waymark VPN Servers list grouped by region with latency sparklines',
      caption: 'Grouped by region with live latency sparklines, QR & subscription import, and automatic fastest-server failover.'
    },
    {
      label: 'App controls',
      src: 'assets/images/apps.png',
      darkSrc: 'assets/images/apps-dark.png',
      w: 2752,
      h: 1992,
      alt: 'Waymark VPN App controls with VPN, Direct, and Block switches',
      caption: 'Pick VPN, Direct, or Block for every installed Mac app—covering helper processes automatically—with per-app data caps.'
    },
    {
      label: 'Routing',
      src: 'assets/images/routing.png',
      darkSrc: 'assets/images/routing-dark.png',
      w: 2752,
      h: 1992,
      alt: 'Waymark VPN Routing rules in plain words',
      caption: 'Global, Rules, or Idle mode with plain-language domain, IP, and app rules, ready-made country lists, and FakeIP.'
    },
    {
      label: 'Diagnostics',
      src: 'assets/images/diagnostics.png',
      darkSrc: 'assets/images/diagnostics-dark.png',
      w: 2752,
      h: 1992,
      alt: 'Waymark VPN Diagnostics with IP leak check and Cloudflare speed gauge',
      caption: 'Compare tunnel IP, system route, and DNS resolver side by side, then test throughput through the tunnel with a live gauge.'
    },
    {
      label: 'Live apps',
      src: 'assets/images/connections-apps.png',
      darkSrc: 'assets/images/connections-apps-dark.png',
      w: 2752,
      h: 1792,
      alt: 'Waymark VPN live connections grouped by app',
      caption: 'See which apps are sending and receiving right now, with live speeds and a one-click Route button.'
    },
    {
      label: 'Data usage',
      src: 'assets/images/usage.png',
      darkSrc: 'assets/images/usage-dark.png',
      w: 2752,
      h: 2552,
      alt: 'Waymark VPN monthly data usage trend and breakdown',
      caption: 'Plain-language monthly totals, daily trends, and a "Where did it go?" breakdown by app, site, and server.'
    }
  ];

  var PROTOCOLS = [
    ['VLESS', 'TLS, Reality & Vision'],
    ['VMess', 'TCP, WS & gRPC'],
    ['Trojan', 'TLS camouflage'],
    ['Shadowsocks', '2022 AEAD ciphers'],
    ['Hysteria2', 'QUIC + Salamander'],
    ['Hysteria v1', 'Legacy QUIC'],
    ['TUIC v5', 'UDP relay & CC'],
    ['SSH', 'Password or key'],
    ['WireGuard', 'Links & .conf files']
  ];

  var PRIVACY_ITEMS = [
    ['No account', 'Nothing to sign up for, ever'],
    ['No telemetry', 'Zero analytics or tracking calls'],
    ['Stored locally', 'Owner-only files in Application Support'],
    ['Blur addresses', 'Hide IPs & hosts for screen shares'],
    ['Verified tunnels', 'Green only after real traffic flows'],
    ['Checksum verified', 'sing-box downloads verified before run'],
    ['One-file backup', 'Move servers, rules & settings anytime'],
    ['Redacted exports', 'Diagnostics strip keys & tokens first']
  ];

  var MORE_ITEMS = [
    ['Full System & Proxy Only', 'Route your entire Mac via TUN, or run a local proxy on 127.0.0.1:2080 with automatic macOS system proxy restore.'],
    ['Per-network automation', 'Connect or disconnect automatically on each Wi-Fi or wired network—matched by router hardware address, no location permission.'],
    ['Auto-reconnect & watchdog', 'Recovers after sleep or network changes, restarts dead tunnels automatically, and records plain-language crash logs.'],
    ['Engine version manager', 'Download, switch, and roll back sing-box stable or pre-release builds without touching a terminal.'],
    ['Data cap offers', 'Get warned at 80% and 100% of any app’s daily, weekly, or monthly cap—with a one-click Block now card on Home.'],
    ['Kill switch (experimental)', 'Blocks traffic in TUN mode if the tunnel drops and keeps blocking through reconnects until traffic is verified again.'],
    ['Subscription reminders', 'Notifies you at 90% data used and 7, 3, and 1 days before expiry, with custom client headers and device ID options.'],
    ['Global shortcut', 'Optional ⌥⌘V shortcut to connect or disconnect from anywhere, plus launch at login and connect on launch.'],
    ['Light, dark & system', 'Matches macOS appearance or switches from the sidebar, with a responsive rail for narrow windows.']
  ];

  var marqueeHtml = MARQUEE_ITEMS.concat(MARQUEE_ITEMS).map(function (label) {
    return '<span class="marquee-item">' + label + ' <span class="marquee-star">✦</span></span>';
  }).join('');

  var tabsHtml = SCREENS.map(function (sc, idx) {
    return '<button type="button" class="editorial-tab' + (idx === 0 ? ' active' : '') + '" aria-pressed="' + (idx === 0 ? 'true' : 'false') + '" data-index="' + idx + '">' + sc.label + '</button>';
  }).join('');

  var protocolsHtml = PROTOCOLS.map(function (p) {
    return '<div class="protocol-cell"><h4>' + p[0] + '</h4><span>' + p[1] + '</span></div>';
  }).join('');

  var privacyHtml = PRIVACY_ITEMS.map(function (item) {
    return '<div class="check-item"><span class="check-icon" aria-hidden="true">' + CHECK_SVG + '</span><div><h4>' + item[0] + '</h4><p>' + item[1] + '</p></div></div>';
  }).join('');

  var moreHtml = MORE_ITEMS.map(function (item) {
    return '<div class="more-item"><h3>' + item[0] + '</h3><p>' + item[1] + '</p></div>';
  }).join('');

  var darkNow = isDark();
  var heroSrc = darkNow ? 'assets/images/home-dark.png' : 'assets/images/home.png';
  var initialScreenSrc = darkNow ? SCREENS[0].darkSrc : SCREENS[0].src;
  var popoverSrc = darkNow ? 'assets/images/menu-bar-popover-dark.png' : 'assets/images/menu-bar-popover.png';

  var root = document.getElementById('app');
  if (root) {
    root.innerHTML = [
      '<header class="site-nav">',
      '  <div class="container nav-inner">',
      '    <a href="#top" class="nav-brand">',
      '      <img src="assets/app-icon.png" width="26" height="26" alt="Waymark VPN icon">',
      '      <span>Waymark VPN</span>',
      '    </a>',
      '    <nav class="nav-links" id="nav-links" aria-label="Primary">',
      '      <a href="#features">Features</a>',
      '      <a href="#privacy">Privacy</a>',
      '      <a href="docs.html">Docs</a>',
      '      <a href="#faq">FAQ</a>',
      '      <a href="' + REPO_URL + '" target="_blank" rel="noopener noreferrer">' + GITHUB_SVG + ' GitHub</a>',
      '    </nav>',
      '    <div class="nav-actions-right">',
      '      <button type="button" class="theme-toggle" id="theme-btn" aria-label="Toggle dark mode" title="Toggle light/dark theme">' + SUN_SVG + MOON_SVG + '</button>',
      '      <a href="' + RELEASES_URL + '" class="nav-download" target="_blank" rel="noopener noreferrer">' + APPLE_SVG + ' Download</a>',
      '      <button type="button" class="nav-menu-btn" id="nav-menu-btn" aria-label="Toggle menu" aria-expanded="false" aria-controls="nav-links">' + MENU_SVG + '</button>',
      '    </div>',
      '  </div>',
      '</header>',

      '<main id="top">',
      '  <!-- Hero -->',
      '  <section class="surface-navy hero">',
      '    <div class="container">',
      '      <div class="hero-copy">',
      '        <h1 class="hero-title">Traffic in its place.<span class="serif-italic">Clutter out of it.</span></h1>',
      '        <p class="hero-lead">A free, open-source sing-box VPN manager for macOS. Bring your own servers, connect in one click, and see exactly where every connection goes—with nothing to sign up for.</p>',
      '        <div class="hero-actions">',
      '          <a class="btn-pill btn-pill-primary" href="' + RELEASES_URL + '" target="_blank" rel="noopener noreferrer">' + APPLE_SVG + ' Download for Mac</a>',
      '          <a class="btn-pill btn-pill-ghost" href="' + REPO_URL + '" target="_blank" rel="noopener noreferrer">' + GITHUB_SVG + ' View on GitHub</a>',
      '        </div>',
      '        <p class="hero-meta"><a href="docs.html#/changelog/changelog">What’s new in 0.5.0</a> &nbsp;·&nbsp; Universal Mac (Apple Silicon &amp; Intel) &nbsp;·&nbsp; <a href="docs.html#/getting-started/windows-install">Windows preview</a> &nbsp;·&nbsp; MIT</p>',
      '      </div>',
      '    </div>',
      '    <div class="hero-stage-wrap">',
      '      <div class="container">',
      '        <div class="hero-window-shell shot-frame is-loading">',
      '          <div class="shot-skeleton" aria-hidden="true"></div>',
      '          <img id="hero-shot" src="' + heroSrc + '" data-light="assets/images/home.png" data-dark="assets/images/home-dark.png" alt="Waymark VPN Home screen, connected" data-zoomable>',
      '        </div>',
      '      </div>',
      '    </div>',
      '  </section>',

      '  <!-- 4-Column Highlights -->',
      '  <section class="surface-cream highlights-section">',
      '    <div class="container">',
      '      <div class="highlights-grid">',
      '        <div class="highlight-item"><h3>Free and open source</h3><p>MIT licensed, no account needed, no VPN servers sold.</p></div>',
      '        <div class="highlight-item"><h3>Built native &amp; lean</h3><p>Tauri v2 and Svelte 5 on a Rust + sing-box core.</p></div>',
      '        <div class="highlight-item"><h3>Nine protocols</h3><p>VLESS, VMess, Trojan, Shadowsocks, Hysteria, TUIC, SSH &amp; WireGuard.</p></div>',
      '        <div class="highlight-item"><h3>On your machine</h3><p>Zero telemetry; servers, rules and history stay strictly local.</p></div>',
      '      </div>',
      '    </div>',
      '  </section>',

      '  <!-- Wavy Scalloped Marquee -->',
      '  <div class="wave-ribbon" aria-hidden="true">',
      '    <span class="wave-edge top"></span>',
      '    <div class="marquee-band"><div class="marquee-track">' + marqueeHtml + '</div></div>',
      '    <span class="wave-edge bottom"></span>',
      '  </div>',

      '  <!-- Centered Full-Width Interactive Screen Explorer -->',
      '  <section class="surface-cream showcase-section" id="features">',
      '    <div class="container reveal">',
      '      <div class="section-eyebrow">Inside Waymark</div>',
      '      <h2 class="section-heading">One window for <span class="serif-italic">every packet.</span></h2>',
      '      <p class="section-lead">Switch servers, route individual apps, test for leaks, and watch live traffic without ever touching a JSON config file.</p>',
      '      <div class="editorial-tabs" id="screen-tabs" role="tablist" aria-label="Application screens">' + tabsHtml + '</div>',
      '      <div class="showcase-stage shot-frame is-loading" style="aspect-ratio: ' + SCREENS[0].w + ' / ' + SCREENS[0].h + ';">',
      '        <div class="shot-skeleton" aria-hidden="true"></div>',
      '        <img id="screen-stage-img" src="' + initialScreenSrc + '" data-light="' + SCREENS[0].src + '" data-dark="' + SCREENS[0].darkSrc + '" alt="' + SCREENS[0].alt + '" loading="lazy" data-zoomable>',
      '      </div>',
      '      <p class="showcase-caption" id="screen-stage-caption">' + SCREENS[0].caption + '</p>',
      '    </div>',
      '  </section>',

      '  <!-- Menu Bar Popover + Nine Protocols Split -->',
      '  <section class="surface-cream split-section" id="protocols">',
      '    <div class="container reveal">',
      '      <div class="split-grid">',
      '        <div class="popover-card">',
      '          <div class="section-eyebrow">Menu Bar</div>',
      '          <h2 class="section-heading">Always a click <span class="serif-italic">away.</span></h2>',
      '          <p class="section-lead">Live download &amp; upload speed in the menu bar, instant server switching without dropping, and remaining plan balance at a glance.</p>',
      '          <div class="popover-shot-frame shot-frame is-loading">',
      '            <div class="shot-skeleton" aria-hidden="true"></div>',
      '            <img class="popover-shot" src="' + popoverSrc + '" data-light="assets/images/menu-bar-popover.png" data-dark="assets/images/menu-bar-popover-dark.png" alt="Waymark VPN menu-bar popover" loading="lazy" data-zoomable>',
      '          </div>',
      '        </div>',
      '        <div>',
      '          <div class="section-eyebrow">Protocols &amp; Import</div>',
      '          <h2 class="section-heading">Nine protocols, <span class="serif-italic">zero hand-edited JSON.</span></h2>',
      '          <p class="section-lead">Paste share links, drop a QR code image from your clipboard or disk, import Clash or sing-box configs, or add a subscription URL with scheduled refresh.</p>',
      '          <div class="protocol-matrix">' + protocolsHtml + '</div>',
      '        </div>',
      '      </div>',
      '    </div>',
      '  </section>',

      '  <!-- Your Privacy (Deep Textured Navy) -->',
      '  <section class="surface-navy privacy-section" id="privacy">',
      '    <div class="container reveal">',
      '      <div class="privacy-grid">',
      '        <div>',
      '          <div class="section-eyebrow">Your Privacy</div>',
      '          <h2 class="section-heading">Yours before you <span class="serif-italic">connect a thing.</span></h2>',
      '          <p class="section-lead">There’s no account, no analytics, and no telemetry. Waymark VPN only talks to the servers you bring, the official sing-box releases, and the diagnostics you trigger yourself.</p>',
      '          <div class="privacy-checklist">' + privacyHtml + '</div>',
      '        </div>',
      '        <div class="privacy-stage shot-frame is-loading">',
      '          <div class="shot-skeleton" aria-hidden="true"></div>',
      '          <img src="assets/images/home-dark.png" alt="Waymark VPN in dark mode with blurred IP and server addresses" loading="lazy" data-zoomable>',
      '        </div>',
      '      </div>',
      '    </div>',
      '  </section>',

      '  <!-- At a Glance Stats Strip -->',
      '  <section class="surface-cream stats-section">',
      '    <div class="container reveal">',
      '      <div class="section-eyebrow">Built to stay out of your way</div>',
      '      <h2 class="section-heading">Light enough to leave <span class="serif-italic">running all day.</span></h2>',
      '      <div class="stats-grid">',
      '        <div class="stat-card"><div class="stat-value">9</div><div class="stat-label">Protocols built in</div><div class="stat-sub">VLESS, Reality, Hysteria2, WireGuard &amp; more</div></div>',
      '        <div class="stat-card"><div class="stat-value">0</div><div class="stat-label">Telemetry requests</div><div class="stat-sub">No analytics, no tracking, no phone-home</div></div>',
      '        <div class="stat-card"><div class="stat-value">2</div><div class="stat-label">Tunnel modes</div><div class="stat-sub">Full System (TUN) &amp; Proxy Only</div></div>',
      '        <div class="stat-card"><div class="stat-value">0</div><div class="stat-label">Accounts to make</div><div class="stat-sub">Open source under the MIT license</div></div>',
      '      </div>',
      '    </div>',
      '  </section>',

      '  <!-- And The Rest -->',
      '  <section class="surface-cream more-section">',
      '    <div class="container reveal">',
      '      <div class="section-eyebrow">And the rest</div>',
      '      <h2 class="section-heading">Everything you’d expect, <span class="serif-italic">already there.</span></h2>',
      '      <div class="more-grid">' + moreHtml + '</div>',
      '    </div>',
      '  </section>',

      '  <!-- For Developers -->',
      '  <section class="surface-cream dev-section" id="developers">',
      '    <div class="container reveal">',
      '      <div class="dev-grid">',
      '        <div>',
      '          <div class="section-eyebrow">For Developers</div>',
      '          <h2 class="section-heading">Build it in a minute. <span class="serif-italic">Fork it cleanly.</span></h2>',
      '          <p class="section-lead">A Rust core manages sing-box, protocol parsing, health checks, and atomic storage; a Svelte 5 interface draws the window through Tauri v2. Each protocol lives in its own module behind a clean trait registry.</p>',
      '          <a class="dev-link" href="docs.html#/developer-guide/local-setup">Read the developer guide →</a>',
      '        </div>',
      '        <div class="terminal-card">',
      '          <div class="terminal-bar">',
      '            <div class="terminal-dots" aria-hidden="true"><span></span><span></span><span></span></div>',
      '            <span class="terminal-title">Terminal</span>',
      '            <button type="button" class="terminal-copy" id="terminal-copy-btn">Copy</button>',
      '          </div>',
      '          <pre class="terminal-body"><code><span class="t-comment"># Node.js 20+, Rust (stable), and Xcode CLT</span>\n<span class="t-cmd">git clone</span> ' + REPO_URL + '.git\n<span class="t-cmd">cd</span> WaymarkVPN\n<span class="t-cmd">npm install</span>\n<span class="t-cmd">npm run</span> tauri dev\n<span class="t-ok">✓ ready — Waymark VPN running with hot reload</span></code></pre>',
      '        </div>',
      '      </div>',
      '    </div>',
      '  </section>',

      '  <!-- FAQ -->',
      '  <section class="surface-cream faq-section" id="faq">',
      '    <div class="container reveal">',
      '      <div class="faq-layout">',
      '        <div>',
      '          <div class="section-eyebrow">Questions</div>',
      '          <h2 class="section-heading">Good to know.</h2>',
      '          <p class="section-lead">Something else? Browse the <a class="inline-link" href="docs.html">full documentation</a> or <a class="inline-link" href="' + ISSUES_URL + '" target="_blank" rel="noopener noreferrer">ask on GitHub</a>.</p>',
      '        </div>',
      '        <div class="faq-list">',
      '          <details class="faq-item" open><summary>Is it really free?</summary><div class="faq-answer"><p>Yes. Waymark VPN is free and open source under the MIT license, with no paid tier, no ads, and no account required.</p></div></details>',
      '          <details class="faq-item"><summary>Does Waymark VPN include VPN servers?</summary><div class="faq-answer"><p>No. Waymark VPN is a client for people who already have a server or provider subscription (VLESS, VMess, Trojan, Shadowsocks, Hysteria, Hysteria2, TUIC, SSH, or WireGuard) and want a polished desktop app instead of hand-editing JSON configs.</p></div></details>',
      '          <details class="faq-item"><summary>Why does macOS stop it the first time?</summary><div class="faq-answer"><p>Waymark VPN is not notarized with Apple yet. On first launch, click <strong>Done</strong> on the Gatekeeper dialog, open <strong>System Settings → Privacy &amp; Security</strong>, and click <strong>Open Anyway</strong>. See the <a class="inline-link" href="docs.html#/getting-started/gatekeeper">macOS Gatekeeper guide</a> for full steps.</p></div></details>',
      '          <details class="faq-item"><summary>Does it work on Windows?</summary><div class="faq-answer"><p>A Windows preview is available with Proxy Only mode, Full System (TUN) mode via a one-time helper service, Windows system proxy integration, the engine manager, and per-app icons. The WFP kill switch comes next. See the <a class="inline-link" href="docs.html#/getting-started/windows-install">Windows install guide</a>.</p></div></details>',
      '          <details class="faq-item"><summary>Where does my data live?</summary><div class="faq-answer"><p>Everything is stored locally in <code>~/Library/Application Support/com.apzur.waymark</code> (or <code>%APPDATA%\\com.apzur.waymark</code> on Windows) with owner-only permissions and atomic writes. Export a single-file backup anytime from <strong>Settings → Backup</strong>.</p></div></details>',
      '        </div>',
      '      </div>',
      '    </div>',
      '  </section>',

      '  <!-- Bottom CTA & Footer -->',
      '  <section class="surface-navy cta-section">',
      '    <div class="container">',
      '      <h2 class="section-heading">Give your tunnel a <span class="serif-italic">clean home.</span></h2>',
      '      <p class="section-lead">Free, open source, and strictly local. Download the universal Mac app or explore the documentation.</p>',
      '      <div class="hero-actions">',
      '        <a class="btn-pill btn-pill-primary" href="' + RELEASES_URL + '" target="_blank" rel="noopener noreferrer">' + APPLE_SVG + ' Download for Mac</a>',
      '        <a class="btn-pill btn-pill-ghost" href="docs.html">Explore Documentation</a>',
      '      </div>',
      '      <div class="steps-strip">',
      '        <div class="step-card"><span class="step-num">1</span><div><h4>Install</h4><p>Open the DMG and drag Waymark into your Applications folder.</p></div></div>',
      '        <div class="step-card"><span class="step-num">2</span><div><h4>Open it once</h4><p>Allow it in System Settings → Privacy &amp; Security, then let Waymark fetch the verified sing-box engine.</p></div></div>',
      '        <div class="step-card"><span class="step-num">3</span><div><h4>Connect</h4><p>Paste a server link, drop a QR code, or add a subscription—then click the Waymark mascot.</p></div></div>',
      '      </div>',
      '    </div>',
      '    <footer class="landing-footer">',
      '      <div class="container footer-inner">',
      '        <span class="footer-brand">Waymark by ' + APZUR_WORDMARK + ' · Free software under the MIT license</span>',
      '        <div class="footer-links">',
      '          <a href="docs.html">Docs</a>',
      '          <a href="docs.html#/changelog/changelog">Changelog</a>',
      '          <a href="' + REPO_URL + '" target="_blank" rel="noopener noreferrer">GitHub</a>',
      '          <a href="' + ALL_RELEASES_URL + '" target="_blank" rel="noopener noreferrer">Releases</a>',
      '          <a href="' + NEW_ISSUE_URL + '" target="_blank" rel="noopener noreferrer">Report an issue</a>',
      '        </div>',
      '      </div>',
      '    </footer>',
      '  </section>',
      '</main>',
      '<div class="lightbox" id="lightbox" hidden><img alt=""></div>'
    ].join('\n');
  }

  // ---- Image loading skeletons & theme-aware image switching ----
  function setFrameImage(frame, img, nextSrc) {
    if (!img || !nextSrc) return;
    if (img.getAttribute('src') === nextSrc && img.complete && img.naturalWidth > 0) {
      if (frame) frame.classList.remove('is-loading');
      return;
    }
    if (frame) frame.classList.add('is-loading');
    img.src = nextSrc;
    if (img.complete && img.naturalWidth > 0 && frame) {
      frame.classList.remove('is-loading');
    }
  }

  document.querySelectorAll('.shot-frame').forEach(function (frame) {
    var img = frame.querySelector('img');
    if (!img) return;
    var done = function () { frame.classList.remove('is-loading'); };
    img.addEventListener('load', done);
    img.addEventListener('error', done);
    if (img.complete && img.naturalWidth > 0) done();
  });

  // ---- Theme toggle (synced with docs.html via waymark-docs-theme) ----
  function syncThemeImages() {
    var dark = isDark();
    document.querySelectorAll('img[data-dark]').forEach(function (img) {
      var next = dark ? img.getAttribute('data-dark') : img.getAttribute('data-light');
      setFrameImage(img.closest('.shot-frame'), img, next);
    });
  }
  var themeBtn = document.getElementById('theme-btn');
  if (themeBtn) {
    themeBtn.addEventListener('click', function () {
      var next = isDark() ? 'light' : 'dark';
      document.documentElement.setAttribute('data-theme', next);
      try { localStorage.setItem('waymark-docs-theme', next); } catch (e) {}
      syncThemeImages();
    });
  }
  if (window.matchMedia) {
    var darkMq = window.matchMedia('(prefers-color-scheme: dark)');
    if (darkMq.addEventListener) {
      darkMq.addEventListener('change', function () {
        if (!document.documentElement.getAttribute('data-theme')) syncThemeImages();
      });
    }
  }

  // ---- Seamless navbar scroll state ----
  var siteNav = document.querySelector('.site-nav');
  if (siteNav) {
    var syncNav = function () {
      siteNav.classList.toggle('scrolled', window.scrollY > 24);
    };
    syncNav();
    window.addEventListener('scroll', syncNav, { passive: true });
  }

  // ---- Mobile nav menu ----
  var menuBtn = document.getElementById('nav-menu-btn');
  var navLinks = document.getElementById('nav-links');
  if (menuBtn && navLinks) {
    menuBtn.addEventListener('click', function () {
      var open = navLinks.classList.toggle('open');
      menuBtn.setAttribute('aria-expanded', String(open));
    });
    navLinks.addEventListener('click', function (e) {
      if (e.target.closest('a') && navLinks.classList.contains('open')) {
        navLinks.classList.remove('open');
        menuBtn.setAttribute('aria-expanded', 'false');
      }
    });
  }

  // ---- Centered Interactive Screen Explorer ----
  var screenTabs = document.getElementById('screen-tabs');
  var stageImg = document.getElementById('screen-stage-img');
  var stageFrame = stageImg ? stageImg.closest('.shot-frame') : null;
  var stageCaption = document.getElementById('screen-stage-caption');
  if (screenTabs && stageImg && stageCaption) {
    screenTabs.addEventListener('click', function (e) {
      var btn = e.target.closest('button[data-index]');
      if (!btn) return;
      var sc = SCREENS[Number(btn.getAttribute('data-index'))];
      if (!sc) return;
      screenTabs.querySelectorAll('button').forEach(function (b) {
        var active = b === btn;
        b.classList.toggle('active', active);
        b.setAttribute('aria-pressed', String(active));
      });
      if (stageFrame) stageFrame.style.aspectRatio = sc.w + ' / ' + sc.h;
      stageImg.setAttribute('data-light', sc.src);
      stageImg.setAttribute('data-dark', sc.darkSrc);
      stageImg.alt = sc.alt;
      stageCaption.textContent = sc.caption;
      setFrameImage(stageFrame, stageImg, isDark() ? sc.darkSrc : sc.src);
    });
  }

  // ---- Terminal copy button ----
  var copyBtn = document.getElementById('terminal-copy-btn');
  if (copyBtn) {
    var cmdText = [
      'git clone ' + REPO_URL + '.git',
      'cd WaymarkVPN',
      'npm install',
      'npm run tauri dev'
    ].join('\n');

    copyBtn.addEventListener('click', function () {
      var done = function () {
        var prev = copyBtn.textContent;
        copyBtn.textContent = 'Copied';
        copyBtn.classList.add('copied');
        setTimeout(function () {
          copyBtn.textContent = prev;
          copyBtn.classList.remove('copied');
        }, 1600);
      };
      if (navigator.clipboard && window.isSecureContext) {
        navigator.clipboard.writeText(cmdText).then(done);
      } else {
        var ta = document.createElement('textarea');
        ta.value = cmdText;
        ta.style.position = 'fixed';
        ta.style.opacity = '0';
        document.body.appendChild(ta);
        ta.select();
        try { document.execCommand('copy'); done(); } catch (err) {}
        ta.remove();
      }
    });
  }

  // ---- Click-to-zoom screenshot lightbox ----
  var lightbox = document.getElementById('lightbox');
  var lightboxImg = lightbox ? lightbox.querySelector('img') : null;
  if (lightbox && lightboxImg) {
    document.addEventListener('click', function (e) {
      var img = e.target.closest('[data-zoomable]');
      if (!img) return;
      lightboxImg.src = img.currentSrc || img.src;
      lightboxImg.alt = img.alt || '';
      lightbox.hidden = false;
    });
    lightbox.addEventListener('click', function () {
      lightbox.hidden = true;
    });
    document.addEventListener('keydown', function (e) {
      if (e.key === 'Escape' && !lightbox.hidden) {
        lightbox.hidden = true;
      }
    });
  }

  // ---- Subtle scroll reveal ----
  var reveals = document.querySelectorAll('.reveal');
  if ('IntersectionObserver' in window) {
    var io = new IntersectionObserver(function (entries) {
      entries.forEach(function (entry) {
        if (entry.isIntersecting) {
          entry.target.classList.add('in');
          io.unobserve(entry.target);
        }
      });
    }, { rootMargin: '0px 0px -60px 0px', threshold: 0.06 });
    reveals.forEach(function (el) { io.observe(el); });
  } else {
    reveals.forEach(function (el) { el.classList.add('in'); });
  }
})();
