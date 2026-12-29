/**
 * Waymark VPN Documentation — Changelog
 * Newest first. Keep entries short and user-facing; add a new <h2> block per release or date.
 */
window.DOCS_PAGES = window.DOCS_PAGES || {};

window.DOCS_PAGES["changelog/changelog"] = {
  category: "Changelog",
  title: "Changelog",
  lead: "What changed in Waymark, newest first, grouped by date. A heading names the release a date's changes shipped in; the newest entry may list changes not released yet.",
  toc: [
    { id: "dec-29", label: "29 Dec 2026 (0.6.0)" },
    { id: "dec-18", label: "18 Dec 2026" },
    { id: "dec-17", label: "17 Dec 2026 (0.5.0)" },
    { id: "dec-9", label: "9 Dec 2026" },
    { id: "dec-8", label: "8 Dec 2026 (0.4.0)" },
    { id: "nov-2", label: "2 Nov 2026" },
    { id: "oct-21", label: "25 Oct 2026 (0.3.0)" },
    { id: "oct-20", label: "20 Oct 2026 (0.2.0)" },
    { id: "oct-19", label: "19 Oct 2026" },
    { id: "oct-16", label: "16 Oct 2026" },
    { id: "oct-15", label: "15 Oct 2026" },
    { id: "oct-13", label: "13 Oct 2026" },
    { id: "oct-12", label: "12 Oct 2026" },
    { id: "oct-11", label: "11 Oct 2026" },
    { id: "oct-8", label: "8 Oct 2026" },
    { id: "oct-7", label: "7 Oct 2026" },
    { id: "oct-5", label: "5 Oct 2026" },
    { id: "oct-4", label: "4 Oct 2026" },
    { id: "oct-3", label: "3 Oct 2026" },
    { id: "oct-2", label: "2 Oct 2026" },
    { id: "oct-1", label: "1 Oct 2026" }
  ],
  contentHtml: `
    <div class="docs-prose">
      <h2 id="dec-29">29 December 2026: version 0.6.0</h2>
      <p>Includes the 18 December changes below.</p>
      <ul>
        <li><strong>Improved:</strong> Every page, dialog and menu has a new look that follows macOS: a floating sidebar, a toolbar with the page's title and buttons, grouped settings, and a popover in the style of Control Center. It uses the system accent color where macOS shares it.</li>
        <li class="os-mac"><strong>New:</strong> <strong>Settings&hellip;</strong> (<kbd>&#8984;,</kbd>) in the app menu, and all pages in the <strong>View</strong> menu, with <kbd>&#8984;1</kbd> to <kbd>&#8984;9</kbd> for the first nine.</li>
        <li><strong>Changed:</strong> The light, dark and automatic switch moved from the sidebar to <strong>Settings</strong>, <strong>Appearance</strong>.</li>
        <li><strong>Improved:</strong> All screenshots in the documentation show the new design.</li>
      </ul>

      <h2 id="dec-18">18 December 2026</h2>
      <ul>
        <li><strong>New:</strong> <strong>Ad blocker</strong> with two layers (name lookups and connections), counts by day, week and month, and your own block, pattern and never-block rules. See <a href="#/user-guide/ad-blocker">Ad Blocker</a>.</li>
        <li><strong>Fixed:</strong> the ad blocker's name-lookup layer now sees lookups from Macs that use their router for DNS, by pointing DNS at the tunnel while connected and restoring it afterwards.</li>
        <li><strong>Fixed:</strong> the ad blocker counts blocked connections by website name instead of by address, follows the exceptions in AdGuard lists, no longer blocks links on X (<code>t.co</code>), and starts using a list as soon as it is downloaded.</li>
        <li><strong>New:</strong> block lists you manage: add your own by address, remove or switch off any list, find recommended ones, and choose how often they refresh. Nothing is built in.</li>
        <li><strong>New:</strong> <strong>Cloudflare WARP chain</strong>, <strong>Phone gateway</strong>, an experimental <strong>Transparent hotspot</strong> and <strong>Multiple network links</strong> on the new Network page. See <a href="#/user-guide/network-sharing">WARP, Phone Gateway &amp; Links</a>.</li>
      </ul>

      <h2 id="dec-17">17 December 2026: version 0.5.0</h2>
      <ul>
        <li><strong>New:</strong> <strong>Check servers</strong> in Add server tests each server before you save it and gives a plain reason for any that fail or cannot be read.</li>
        <li><strong>New:</strong> <code>waymarkvpn://</code> links work from Shortcuts, Control Center, Raycast and the terminal (see <a href="#/user-guide/shortcuts-automation">Shortcuts &amp; Automation</a>).</li>
        <li><strong>Improved:</strong> The menu-bar popover loses its blue dotted background, and its loading placeholder matches the real layout.</li>
        <li><strong>Improved:</strong> Diagnostics is redesigned and the popover can run a speed test.</li>
      </ul>

      <h2 id="dec-9">9 December 2026</h2>
      <ul>
        <li><strong>Changed:</strong> The app is now called <strong>Waymark</strong> (Waymark VPN), with updated identifiers (<code>com.apzur.waymark</code>), URL scheme (<code>waymarkvpn://</code>), and repository (<code>Shashi-Madushan/WaymarkVPN</code>). Legacy data folders migrate automatically on launch.</li>
        <li><strong>Improved:</strong> The menu-bar / system-tray popover and title-bar downloads list are redesigned, and restarting after an in-app update works reliably.</li>
        <li><strong>New:</strong> Dark-theme screenshots across the landing page and documentation, automatically matched to the active theme with loading skeletons while images load.</li>
      </ul>

      <h2 id="dec-8">8 December 2026: version 0.4.0</h2>
      <p>The macOS release of everything since 0.3.0, including the 2 November changes below. The Windows build is not released yet.</p>
      <ul>
        <li><strong>Improved:</strong> <strong>Home</strong> and the menu bar popover are redesigned.</li>
        <li><strong>New:</strong> A <strong>What's new</strong> page in the app lists each release's changes.</li>
        <li><strong>Improved:</strong> Security hardening for the background helper, deep links, downloads and file permissions.</li>
        <li><strong>Fixed:</strong> The Connections Apps view fits all its columns in narrow windows.</li>
      </ul>

      <h2 id="nov-2">2 November 2026</h2>
      <ul>
        <li><strong>New:</strong> Add servers from a <strong>QR code image</strong>: drop a screenshot on <strong>Add server</strong>, choose an image file, paste one into the box, or use <strong>QR from clipboard</strong>. A code holding a web address offers <strong>Add as subscription</strong>.</li>
        <li><strong>New:</strong> These docs have a <strong>macOS / Windows</strong> switch at the top. It picks the steps and wording for your computer, adds an <em>Install on Windows</em> page, and remembers your choice.</li>
        <li><strong>New:</strong> A <strong>Windows preview</strong> (not released yet): Proxy Only mode with the Windows system proxy, the engine manager, a Windows title bar and tray, installed apps with icons, and an installer. TUN mode and the kill switch come later. Build and test steps are in <code>docs/WINDOWS.md</code>.</li>
        <li><strong>Improved:</strong> Releases are one <strong>universal</strong> app that runs natively on Apple Silicon and Intel Macs. The update feed serves it to both.</li>
      </ul>
      <h2 id="oct-21">25 October 2026: version 0.3.0</h2>
      <p>Everything since the 0.2.0 release on 20 October.</p>
      <ul>
        <li><strong>New:</strong> <strong>Set system proxy</strong> (Settings) for Proxy Only mode: while connected, the macOS proxy settings point at the VPN, so apps that follow them need no setup. Your previous settings, including a PAC file, are saved first and come back when you disconnect, quit or turn it off, and also if the app quits unexpectedly or at the next launch after a power cut. A change you make yourself while connected is kept. Add hosts that should skip the proxy under the option. Unavailable while the proxy password is on. Home shows when it is set, and offers Repair if restoring fails.</li>
        <li><strong>New:</strong> <strong>TUIC</strong> servers (v5): import <code>tuic://</code> links and TUIC entries in sing-box and Clash subscriptions, or add one by hand. TUIC v4 servers are listed as skipped with the reason.</li>
        <li><strong>New:</strong> <strong>Hysteria (v1)</strong> servers: <code>hysteria://</code> links and Hysteria entries in sing-box and Clash subscriptions. A link without upload and download speeds is imported with 10 and 50 Mbps, the import result says so, and the server list shows the speeds so you can change them.</li>
        <li><strong>New:</strong> <strong>SSH</strong> servers: sign in with a password or a private key pasted into the server editor, and add the server's host key so its identity is checked (without one, the editor and the server list warn you). <code>ssh://</code> links and SSH entries in sing-box and Clash subscriptions are read too; key files on disk are not.</li>
        <li><strong>New:</strong> <strong>WireGuard</strong> servers, including Cloudflare WARP: paste a <code>wireguard://</code> link, or paste or drop a WireGuard <code>.conf</code> file (the server takes the file's name). WireGuard entries in sing-box (old and new form) and Clash subscriptions are read too. <code>DNS</code> and other lines Waymark does not use are listed after the import; configs with several peers and AmneziaWG are refused with the reason.</li>
        <li><strong>Improved:</strong> If your sing-box was built without WireGuard or QUIC support, connecting to a WireGuard, TUIC or Hysteria server says so and points to the Engine page, and servers the engine cannot run are left out of automatic selection.</li>
        <li><strong>Improved:</strong> The server editor picks the protocol from a list instead of a row of buttons, and a new server's port follows the protocol (22 for SSH, 51820 for WireGuard) until you change it.</li>
        <li><strong>New:</strong> A new <strong>Apps</strong> section in the sidebar, with an <strong>App controls</strong> page and the Connections page, lists your installed apps, each with <em>VPN</em>, <em>Direct</em> and <em>Block</em> buttons, app icons, and the data the app used this period. Blocked apps are listed with an <em>Unblock</em> button. This app and its engine cannot be blocked.</li>
        <li><strong>New:</strong> <strong>Data caps for apps.</strong> Give any installed app a daily, weekly or monthly limit. You are told at 80% and 100%, and can choose to have a <em>Block now</em> offered at the limit. Blocking reconnects the VPN once and lifts itself when the period starts over. Counting is approximate and needs app usage turned on.</li>
        <li><strong>Improved:</strong> Subscription expiry warnings now come <strong>7 days, 3 days and 1 day</strong> before the end, then when it ends (each once; a plan first seen close to the end says so once). The date is checked every half hour from the saved figures, so the warning still arrives when the provider cannot be reached. The popover plan line turns to the warning colour at 7 days left.</li>
        <li><strong>Improved:</strong> The <strong>setup guide</strong> has three new steps: routing rules, per-app controls (VPN, Direct or Block for each app) and data limits for apps.</li>
        <li><strong>Improved:</strong> Settings, App updates: when a new version is found, a <strong>Download now</strong> button appears next to <em>Check now</em> (and <em>Restart now</em> once it is installed). The Connections page now shows a <strong>Route</strong> button on every app row, with the app's current choice, to send it through the VPN, direct or block it.</li>
        <li><strong>Improved:</strong> The app is now called <strong>Kage</strong>: the menu bar, the window title and the app itself (<code>Kage.app</code>) use the new name.</li>
        <li><strong>Improved:</strong> <strong>Allow IPv6</strong> is now off for new installs, and while it is off the tunnel carries IPv4 only. If a server has no IPv6, sites no longer half-load. On a network with its own IPv6, that IPv6 traffic now goes outside the VPN while the switch is off (in 0.2.0 it was blocked), so turn it on if your server has IPv6. Existing installs keep their setting.</li>
        <li><strong>Improved:</strong> <strong>Apps:</strong> when a per-app choice or a data-cap block switches routing to Rules mode, a notice names the saved rules and lists that now apply too.</li>
        <li><strong>Improved:</strong> <strong>DNS:</strong> in Proxy Only mode the DNS provider says it is not used there, since the server looks up site names.</li>
        <li><strong>Fixed:</strong> With IPv6 off, some sites (Pinterest, speedtest.net and others that load from CloudFront) half-loaded, because IPv6 connections were cut only after they had started. They are now refused at once, so browsers switch to IPv4 straight away.</li>
        <li><strong>Fixed:</strong> The chosen option of a two- or three-way switch was hard to see in the dark and light themes.</li>
        <li><strong>Fixed:</strong> <strong>Route by site name (FakeIP):</strong> sites no longer fail for up to ten minutes after you disconnect or the VPN reconnects. The made-up addresses now expire after one second instead of ten minutes.</li>
        <li><strong>Fixed:</strong> <strong>VPN idle:</strong> DNS lookups now go to your chosen provider over your normal connection, so a server that is down no longer stops every site from loading.</li>
        <li><strong>Fixed:</strong> <strong>Kill switch:</strong> turning it off while it is blocking lifts the block within a second. Turning it on while connected says it starts protecting you at the next connect.</li>
        <li><strong>Fixed:</strong> <strong>Settings:</strong> a switch that could not be saved (for example a cancelled password prompt for the root service) flips back instead of showing a change that did not happen.</li>
        <li><strong>Fixed:</strong> <strong>Data limit:</strong> changing a usage setting no longer brings back a data warning that was already shown.</li>
        <li><strong>Fixed:</strong> <strong>Apps:</strong> app icons were never shown because the window blocked the pictures; they now appear for every installed app, and retry or show the initial if one cannot be read.</li>
        <li><strong>Fixed:</strong> <strong>Apps:</strong> after you save, the page shows exactly what was stored, including blocks set by a data cap, instead of the copy it sent.</li>
        <li><strong>Docs:</strong> a new <strong>App Controls &amp; Data Caps</strong> page, sections on network settings (IPv6, DNS, FakeIP), connecting by network and the setup guide, and new screenshots of App controls, data caps, the Connections Apps view, ready-made lists and the data settings. Corrected: Proxy Only mode does not change the macOS system proxy settings (the docs said it did), and DNS is described as it really works in each mode.</li>
      </ul>

      <h2 id="oct-20">20 October 2026: version 0.2.0</h2>
      <ul>
        <li><strong>Improved:</strong> <strong>Connections</strong> (the Apps view) is redesigned. Columns are wide enough that numbers no longer get cut off, each app has an initial and a connection count, and a thin bar shows how busy it is compared with the others. Click a column heading to sort.</li>
        <li><strong>Fixed:</strong> Speeds under 1 KB could show as long raw numbers such as <code>896.0519740&hellip;</code>. They are now rounded, and an idle app shows a dash.</li>
        <li><strong>Improved:</strong> Checking for and downloading app updates goes through the VPN while it is connected, so a network that blocks GitHub no longer stops updates. It falls back to a direct request if that fails. When no release has been published yet, the message now says so.</li>
      </ul>

      <h2 id="oct-19">19 October 2026</h2>
      <ul>
        <li><strong>New:</strong> A <strong>setup guide</strong> replaces the welcome tour. It walks through downloading the engine, adding a server or subscription (paste a link right in the guide) and choosing the connection mode, then explains the mascot, the menu-bar popover and the usage pages. Run it again any time from Settings, or from Home when no server has been added yet.</li>
        <li><strong>New:</strong> <strong>Route by site name (FakeIP)</strong> (Routing, DNS), for Full system mode only and off by default. Sites are routed by their name instead of an address looked up on your Mac, which keeps domain rules exact. Local names (<code>.local</code>, <code>.lan</code> and similar) still resolve normally. Turn it off if an app that remembers addresses misbehaves.</li>
        <li><strong>Improved:</strong> Pressing <em>Disconnect</em> now shows <strong>Disconnecting&hellip;</strong> on the mascot, Home, the menu-bar popover and the menu until the engine has actually stopped, and further presses are ignored. Before, the button looked connected for a few seconds and extra clicks could queue more stops.</li>
        <li><strong>Fixed:</strong> <em>Cancel</em> while connecting did nothing until the current step finished. It now closes the administrator password prompt, withdraws the request to the VPN service, and abandons a port wait or list download straight away.</li>
      </ul>

      <h2 id="oct-16">16 October 2026</h2>
      <ul>
        <li><strong>Improved:</strong> The menu-bar popover's server list shows each server's measured latency. While the VPN is connected, macOS no longer slows the app's background timers (App Nap), so the health check and automatic reconnect run on time.</li>
        <li><strong>New:</strong> <strong>Networks</strong> (Settings). Connect or disconnect the VPN automatically on each network. A network is recognised by its router's hardware address, so no location permission is needed. A network you have not used before asks once; the choice is saved and can be changed or forgotten in Settings. A <em>Disconnect</em> action also lifts the kill switch there. Connecting or disconnecting by hand wins until the network changes.</li>
        <li><strong>New:</strong> <strong>Allow IPv6</strong> (Routing, Network). Turn it off if a server has no IPv6 and some apps are slow to connect: IPv6 traffic is then blocked, never sent around the VPN.</li>
        <li><strong>New:</strong> <strong>Export diagnostics</strong> (Diagnostics) saves a zip to your Downloads folder with the logs, the engine configuration and a summary. Server addresses, passwords, keys, user IDs, subscription links and your home folder are replaced with placeholders, and nothing is sent anywhere.</li>
        <li><strong>New:</strong> <strong>Repair VPN service</strong> (Diagnostics) installs the VPN service again and clears the leftovers of an interrupted connection, with one password prompt.</li>
        <li><strong>New:</strong> <strong>Roll back</strong> (Engine) goes back to the engine version that last carried a working connection. <strong>Remove old versions</strong> deletes the other versions kept on disk.</li>
      </ul>

      <h2 id="oct-15">15 October 2026</h2>
      <ul>
        <li><strong>Redesigned:</strong> The <strong>Routing</strong> page is easier to use. Three cards choose how traffic is handled, an <strong>Everything else</strong> card sets the default, and three tabs hold <strong>Your rules</strong>, <strong>Ready-made lists</strong> and <strong>Try a website</strong>. Rules and lists use plain words (<em>Use the VPN</em>, <em>Go direct</em>, <em>Block</em>), and the network settings sit in their own section.</li>
        <li><strong>New:</strong> Ready-made lists are picked by name instead of codes: countries, advertising, Google, Netflix, Telegram and dozens more, each with a sensible default action. The old "country code" box is still there under <em>Other&hellip;</em>.</li>
        <li><strong>New:</strong> Lists can come from other sources. Under <strong>Downloads and sources</strong> choose SagerNet (the default), MetaCubeX, v2rayN, Loyalsoldier (IP lists) or runetfreedom (Russia), or add your own address that contains <code>{name}</code>. Sources must publish sing-box <code>.srs</code> files; V2Ray <code>.dat</code> files cannot be used.</li>
        <li><strong>New:</strong> <em>Downloaded lists</em> shows each list's size and age, with buttons to download, update or delete one or all of them.</li>
        <li><strong>Improved:</strong> Lists are downloaded through the VPN first when you are connected, then directly. A list that could not be fetched before connecting (for example because GitHub is blocked) is fetched through the tunnel as soon as it is verified, and you are told to reconnect to apply it.</li>
        <li><strong>Improved:</strong> The kill switch (still experimental) keeps blocking while a reconnect is in progress and while the tunnel is up but carrying no traffic, instead of letting traffic out after the first failed attempt. It lets IPv6 neighbour discovery through, keeps a refreshed list of your server's addresses, and Home shows <strong>Internet blocked by the kill switch</strong> with an <strong>Unblock internet</strong> button. For up to 20 seconds while a reconnect starts, DNS lookups are allowed so the server name can be found. It has been tested against a stand-in firewall only, so try it on your own Mac before relying on it.</li>
        <li><strong>New:</strong> An optional password for the local proxy (Settings, Reliability), for Proxy Only mode and other users on your Mac.</li>
        <li><strong>Changed:</strong> A dead tunnel is now restarted automatically by default on new installs. Existing installs keep their setting.</li>
        <li><strong>Fixed:</strong> The kill switch marker could say "released" a moment before the firewall really was. Several tests that could fail by chance now run reliably.</li>
      </ul>

      <h2 id="oct-13">13 October 2026</h2>
      <ul>
        <li><strong>New:</strong> <strong>Settings &rarr; Logs</strong>: choose how much the engine writes down. <em>Errors only</em> keeps no list of the sites you visit (apart from ones that failed to load); <em>Normal</em> and <em>Detailed</em> list every connection. The default is Normal, where it used to be Detailed. A second switch empties the log files whenever the VPN turns off.</li>
        <li><strong>Fixed:</strong> Another program (or a second copy of the app) using port 2080 or 19090 no longer stops you from connecting. Waymark moves to the next free port, tells you, and in Proxy Only mode shows the address to use on the Home page.</li>
      </ul>

      <h2 id="oct-12">12 October 2026</h2>
      <ul>
        <li><strong>New:</strong> Split tunneling by app. Add an <strong>App</strong> rule on the Routing page by picking from your installed apps, or click an app on <strong>Connections &rarr; Apps</strong> and choose Through VPN, Direct or Block. The rule covers the app's helper processes too, which typing a process name did not.</li>
        <li><strong>New:</strong> Clash and sing-box configuration files can be imported, from the Add server box or as a subscription. Servers Waymark cannot run are listed with the reason.</li>
        <li><strong>New:</strong> Subscription options: choose which client the app asks as, for providers that send a different list (or none) depending on the app, and send a device ID for providers that limit how many devices may use a subscription. Subscriptions can now be edited, including their link.</li>
        <li><strong>New:</strong> Clear messages when a provider refuses a subscription: device limit reached, device ID needed, link expired or not found. Error messages no longer include the subscription link, which carries your account token.</li>
        <li><strong>New:</strong> One notification when 90% of your provider's data is used and one when it runs out. The menu bar popover shows the data and days left for the server you use. Plans with unlimited data now show their end date.</li>
        <li><strong>New:</strong> Switch servers from the menu bar popover without disconnecting.</li>
        <li><strong>New:</strong> <strong>Remove unreachable</strong> on the Servers page deletes every server the last test could not reach, after asking.</li>
        <li><strong>New:</strong> Back up your servers, subscriptions, routing and settings to one file, and restore it on this or another Mac (Settings &rarr; Backup).</li>
        <li><strong>Fixed:</strong> While connected, <strong>Test all</strong> reported servers added after connecting (or beyond the first 150) as timed out. They are now measured directly.</li>
      </ul>

      <h2 id="oct-11">11 October 2026</h2>
      <ul>
        <li><strong>Fixed:</strong> Country lists (such as <em>CN</em> or ad lists) are now downloaded by the app, with a backup address, and kept in the data folder. Before, a network that blocks GitHub stopped the connection from starting at all once a list was turned on. A list that cannot be downloaded is now left out, with a notification, and the connection still starts. Lists refresh weekly.</li>
        <li><strong>Fixed:</strong> In Full System (TUN) mode IPv6 traffic could skip the VPN on networks that have IPv6. The tunnel now carries IPv6 as well.</li>
        <li><strong>Fixed:</strong> The app could close itself when it met a server link or a long crash log containing non-English characters. It no longer does.</li>
        <li><strong>Fixed:</strong> If saved data could not be read (for example because of file permissions), the app could replace your servers with an empty list. It now keeps the file and tells you. A single server this version does not understand, such as one added by a newer version, no longer hides all your other servers; it is kept and comes back when it is readable.</li>
        <li><strong>Fixed:</strong> Reconnecting no longer gives up for good after about a minute. If the network is still down it waits and tries again when the network changes or the Mac wakes. A reconnect also stops when you connect or disconnect yourself, and does not keep asking for your password after you cancel it.</li>
        <li><strong>Fixed:</strong> A single blocked website could make a working VPN look dead (and, with <em>Restart a dead tunnel</em> on, restart it). Three different sites are now tried before the tunnel is called down.</li>
        <li><strong>Fixed:</strong> Custom DNS servers keep their address details. A personal link such as <code>https://dns.nextdns.io/your-id</code> used to lose its path and ask the wrong resolver; <code>tls://</code>, <code>quic://</code>, <code>udp://</code> and <code>tcp://</code> work too. An invalid entry is refused instead of silently switching to the system resolver.</li>
        <li><strong>Fixed:</strong> Settings that failed to save used to look as if they had saved. The screen now only changes when the change was kept.</li>
        <li><strong>Fixed:</strong> Downloads of the engine and of country lists no longer hang when the connection drops, and cancelling works at any time. The sing-box log no longer grows without limit during a long connection.</li>
        <li><strong>Fixed:</strong> A subscription link whose server names contain spaces now keeps the whole name, and a first link preceded by an invisible byte-order mark is no longer dropped. Servers using a protocol Waymark cannot run yet (such as TUIC) are now reported with the reason instead of vanishing.</li>
        <li><strong>Improved:</strong> The subscription expiry reminder appears once for each expiry date, three days before and again when it ends, instead of on every refresh. If the subscription provider cannot be reached directly, Waymark tries through the VPN when one is running.</li>
        <li><strong>Improved:</strong> The menu bar speed readout keeps its unit above 100 MB/s. After an app update, the VPN service script is refreshed with a single password prompt if it is out of date.</li>
        <li><strong>New:</strong> You can cancel a connection that is still starting: click the mascot (or the menu bar item, now labelled <strong>Cancel</strong>) while it says Connecting.</li>
        <li><strong>Fixed:</strong> Connecting right after disconnecting no longer fails with "port already in use" while the previous engine is still shutting down; the app waits a few seconds for it.</li>
        <li><strong>Fixed:</strong> Refreshing a subscription no longer undoes a change you made while it was downloading, and no longer brings back servers of a subscription you removed in the meantime. A subscription that keeps failing is retried less and less often instead of every half hour. Placeholder rows that providers add (such as "Remaining traffic", pointing at 127.0.0.1) are no longer imported as servers.</li>
        <li><strong>Corrected:</strong> The documentation described WebRTC and IPv6 tests and STUN blocking that the app does not have. It now describes only what the Diagnostics page really does.</li>
      </ul>

      <h2 id="oct-8">8 October 2026</h2>
      <ul>
        <li><strong>Fixed:</strong> The app no longer says "You're protected" while the internet is down. It now checks that traffic really flows through the tunnel before showing green.</li>
        <li><strong>New:</strong> The tunnel is monitored for as long as you are connected. If it stops passing traffic you see "Connected, but no internet" with the reason (server not answering, server rejected the connection, or no traffic). It recovers on its own when traffic returns.</li>
        <li><strong>New:</strong> Failed connections now explain what went wrong with a button for the fix. The server is checked before connecting, so an unreachable server fails in seconds.</li>
        <li><strong>New:</strong> A Connection health card on the home screen, a status line and a warning icon in the menu bar, and loading skeletons in the menu bar popover and home screen.</li>
        <li><strong>New:</strong> The Connections page has an <strong>Apps</strong> view: every app using the VPN with its live sending and receiving speed and how much it has sent and received. Click an app to see which servers it is talking to.</li>
        <li><strong>New:</strong> When sing-box or the tunnel stops on its own, you get a notification with the reason (exit status and last error), a banner in the app, and an entry in <code>crashes.log</code> in the data folder. Open it from the banner or the <strong>Crash log</strong> button on the Logs page.</li>
        <li><strong>Changed:</strong> The <strong>Data usage</strong> page is redesigned. It opens on <em>This month</em> and says in plain words how much you used and how that compares with last month. Choose Today, 7 days, This month or Last month with one tap. A new "Where did it go?" list shows which apps, websites and servers used the data. The confusing filters moved into optional sections. The data limit and usage privacy options moved to <strong>Settings</strong>, under their own Data usage and Usage privacy sections.</li>
        <li><strong>Improved:</strong> The welcome tour is updated with the mascot and the new screens. It now has a <strong>Tap the mascot to connect</strong> step (tap to start, tap again to disconnect), a step that explains the mascot's faces (off, checking, protected, no internet), the new menu bar popover and the plain-language usage page. Replay it any time from Settings.</li>
        <li><strong>Improved:</strong> The menu bar popover shows the latency as a pill under the headline, and its usage graph now fills the free space.</li>
        <li><strong>Changed:</strong> The Waymark mascot is now the connect button on the home screen and in the menu bar popover, with a face that shows whether you are protected.</li>
        <li><strong>Changed:</strong> "Connection watchdog" is now "Restart a dead tunnel". Monitoring is always on, and the setting only controls whether a dead tunnel is restarted automatically.</li>
      </ul>

      <h2 id="oct-7">7 October 2026</h2>
      <ul>
        <li><strong>New:</strong> The app is now called <strong>Kage VPN</strong>, with a new moon-and-ninja icon and menu bar glyphs. Your servers, settings and usage history move over automatically on first launch.</li>
        <li><strong>Changed:</strong> The URL scheme is now <code>kagevpn://</code> (was <code>apzurvpn://</code>) and the data folder is <code>com.apzur.kage</code>.</li>
        <li><strong>New:</strong> Kage VPN shows a Dock icon while its main window is open, and goes back to the menu bar only when you close it.</li>
        <li><strong>Changed:</strong> The credit line now reads <strong>Kage by Apzur</strong> instead of "Powered by Apzur".</li>
      </ul>

      <h2 id="oct-5">5 October 2026</h2>
      <ul>
        <li><strong>New:</strong> Ping any server from the Servers page and see its latency in the list.</li>
        <li><strong>New:</strong> Separate privacy toggles for your IP address and server addresses.</li>
        <li><strong>New:</strong> App logs rotate automatically, and the last run's log is kept for diagnostics.</li>
        <li><strong>Improved:</strong> A root helper script now manages the sing-box lifecycle and its logging.</li>
      </ul>

      <h2 id="oct-4">4 October 2026</h2>
      <ul>
        <li><strong>New:</strong> Import Trojan, Shadowsocks, Hysteria2 and VMess servers, in addition to VLESS.</li>
        <li><strong>New:</strong> Server and IP addresses are blurred until you click the eye icon.</li>
        <li><strong>New:</strong> Apzur reconnects after your Mac wakes from sleep or the network changes.</li>
        <li><strong>Improved:</strong> The server editor shows the fields that belong to each protocol.</li>
        <li><strong>Improved:</strong> The menu bar popover uses less memory, and the usage database is faster.</li>
        <li><strong>Fixed:</strong> Add server no longer shows a stray Paste bubble.</li>
        <li><strong>Fixed:</strong> The speed test requests 25 MB per call and reports when the server refuses.</li>
      </ul>

      <h2 id="oct-3">3 October 2026</h2>
      <ul>
        <li><strong>New:</strong> The app is now called <strong>Apzur VPN</strong>. Data from earlier folders is migrated automatically.</li>
        <li><strong>New:</strong> A guided tour on first launch replaces the Home welcome card.</li>
        <li><strong>New:</strong> The speed test shows a live gauge for ping, download and upload.</li>
        <li><strong>New:</strong> System, Light and Dark theme switch in the sidebar.</li>
        <li><strong>New:</strong> First-run engine download with progress and cancel, plus an update policy (ask, auto or off).</li>
        <li><strong>New:</strong> A download manager in the title bar, and in-app updates for Apzur itself.</li>
        <li><strong>New:</strong> A feedback form with a redacted preview before anything is sent.</li>
        <li><strong>Improved:</strong> Redesigned Servers page and dialogs.</li>
        <li><strong>Improved:</strong> Data usage shows a flat, ranked table.</li>
        <li><strong>Improved:</strong> The main window opens wider so Home shows two columns.</li>
      </ul>

      <h2 id="oct-2">2 October 2026</h2>
      <ul>
        <li><strong>New:</strong> Native macOS notifications for connection events.</li>
        <li><strong>New:</strong> A status-first Home with a responsive layout and accessibility fixes.</li>
        <li><strong>Improved:</strong> Redesigned Logs, Data usage, Routing, Diagnostics and Engine pages.</li>
        <li><strong>Improved:</strong> Redesigned menu bar popover; the menu bar icon no longer flickers.</li>
        <li><strong>Improved:</strong> Routing presets, grouped sidebar navigation and leak remediation tips.</li>
        <li><strong>Fixed:</strong> Saves are atomic and owner-only; unreadable data is kept aside, and duplicate imports are skipped.</li>
      </ul>

      <h2 id="oct-1">1 October 2026</h2>
      <ul>
        <li><strong>New:</strong> First version: a menu bar manager for sing-box.</li>
        <li><strong>New:</strong> Engine management, data usage tracking and a richer VLESS client.</li>
      </ul>
    </div>
  `
};
