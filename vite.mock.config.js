import { defineConfig } from 'vite';
import base from './vite.config.js';

const mock = `
(() => {
  const q = new URLSearchParams(location.search).get('s') || 'connected';
  const now = Math.floor(Date.now() / 1000);
  const on = q === 'connected' || q === 'down';
  const st = {
    state: q === 'connecting' ? 'connecting' : on ? 'connected' : 'disconnected',
    mode: 'tun', since: on ? now - 5402 : null, error: null,
    health: q === 'down' ? 'down' : on ? 'healthy' : 'idle',
    reason: q === 'down' ? { cause: 'noTraffic', message: 'Traffic is not getting through the tunnel.' } : null,
    latencyMs: on ? 38 : null, failure: null, proxyPort: 2080, blocked: false, disconnecting: false
  };
  const hist = Array.from({ length: 60 }, (_, i) => ({ down: on ? 900000 + 800000 * Math.sin(i / 6) ** 2 + (i > 40 ? 900000 : 0) : 0, up: on ? 60000 + 30000 * Math.sin(i / 3) ** 2 : 0 }));
  const profile = { id: 'p1', protocol: 'vless', name: '\\u{1F1E9}\\u{1F1EA} Frankfurt, Germany', server: 'de1.example.net', port: 443, settings: {}, group: null, favorite: false, subscriptionId: 's1', summary: 'Reality' };
  const snap = {
    profiles: [profile, { ...profile, id: 'p2', name: '\\u{1F1F8}\\u{1F1EC} Singapore', server: 'sg1.example.net' }], activeId: 'p1', mode: 'tun', status: st, logs: [],
    traffic: { up: on ? 94000 : 0, down: on ? 1700000 : 0, totalUp: 74e6, totalDown: 612e6 }, history: hist,
    settings: { showSpeed: true, autoConnect: false, logLevel: 'normal', clearLogs: false }, launchAtLogin: false,
    auto: { enabled: false, group: null },
    subscriptions: [{ id: 's1', name: 'Demo', url: 'https://example.net/sub', intervalHours: 12, lastUpdated: now, lastError: null, userInfo: { upload: 5e9, download: 40e9, total: 186e9, expire: now + 18 * 86400 }, userAgent: null, sendDeviceId: false }],
    routing: { mode: 'global', bypassLan: true, ipv6: false, finalAction: 'proxy', rules: [], ruleSets: [], ruleProvider: 'sagernet', customProviders: [], dns: { provider: 'cloudflare', custom: '', fakeIp: false } },
    reliability: { autoReconnect: true, watchdog: true, killSwitch: true, hotkey: false, proxyAuth: false, proxyPassword: '', systemProxy: false, bypass: [] },
    networks: { enabled: false, networks: [] }, hotkey: ''
  };
  const info = { name: 'Waymark', brand: 'Apzur', version: '0.3.0', updatesConfigured: true, feedbackConfigured: false, protocols: [{ id: 'vless', label: 'VLESS', schemes: ['vless'], fields: [] }] };
  const win = new URLSearchParams(location.search).get('os') === 'windows';
  const platform = win
    ? { os: 'windows', tun: false, killSwitch: false, rootService: false, systemProxy: true, appNap: false, speedInTray: false }
    : { os: 'macos', tun: true, killSwitch: true, rootService: true, systemProxy: true, appNap: true, speedInTray: true };
  const days = Array.from({ length: 30 }, (_, i) => { const d = new Date(Date.now() - (29 - i) * 864e5); return { date: d.toISOString().slice(0, 10), dns: Math.round(40 + 60 * Math.sin(i / 4) ** 2 + (i * 7) % 23), connection: Math.round(12 + 18 * Math.cos(i / 5) ** 2) }; });
  const sum = (n) => days.slice(-n).reduce((a, d) => ({ dns: a.dns + d.dns, connection: a.connection + d.connection }), { dns: 0, connection: 0 });
  const adblockStats = { today: sum(1), week: sum(7), month: sum(30), total: { dns: 18420, connection: 4210 }, days,
    top: [['googleads.g.doubleclick.net', 842], ['app-measurement.com', 611], ['graph.facebook.com', 402], ['ads.mopub.com', 310], ['adservice.google.com', 288], ['pixel.adsafeprotected.com', 190]].map(([domain, count]) => ({ domain, count })),
    recent: [['googleads.g.doubleclick.net', 'dns'], ['ads.mopub.com', 'connection'], ['app-measurement.com', 'dns'], ['adservice.google.com', 'dns']].map(([domain, layer], i) => ({ at: now - i * 7, domain, layer })) };
  const src = (name, url, names, failed = false) => ({ name, url, enabled: true, names, updated: now - 7200, failed });
  const sources = [src('StevenBlack Unified Hosts', 'https://raw.githubusercontent.com/StevenBlack/hosts/master/hosts', 90756), src("Peter Lowe's Ad Servers", 'https://pgl.yoyo.org/adservers/serverlist.php?hostformat=hosts&showintro=0&mimetype=plaintext', 3585), src('AdGuard DNS filter', 'https://adguardteam.github.io/AdGuardSDNSFilter/Filters/filter.txt', 206228)];
  const adblockView = { settings: { enabled: true, blockMode: 'null', sources: sources.map(({ name, url, enabled }) => ({ name, url, enabled })), suggestionsUrl: 'https://v.firebog.net/hosts/lists.php?type=tick', refreshDays: 3, regex: ['^ads?[0-9]*\\\\.example\\\\.com$'], captureDns: true, blockBypass: true, dnsLayer: true, connectionLayer: true, customBlock: ['ads.example.com'], allow: ['shop.example.com'] }, active: true,
    sources, gravity: { names: 287412, builtAt: now - 7200, perList: {}, failed: [] }, captureSupported: true };
  const rows = { app_info: info, platform, snapshot: snap, exit_ip: '203.0.113.42', adblock_get: adblockView, adblock_set: adblockView, adblock_suggestions: [{ name: 'adaway.org/hosts.txt', url: 'https://adaway.org/hosts.txt' }, { name: 'v.firebog.net/Easylist.txt', url: 'https://v.firebog.net/hosts/Easylist.txt' }, { name: 'hostfiles.frogeye.fr/firstparty-trackers-hosts.txt', url: 'https://hostfiles.frogeye.fr/firstparty-trackers-hosts.txt' }], adblock_stats: adblockStats,
    warp_get: { enabled: true, registered: true, address: '172.16.0.2', active: true },
    gateway_get: { enabled: true, port: 2088, username: 'phone', password: 'a1b2c3d4e5f6', addresses: [{ label: 'Local network', interface: 'en0', ip: '192.168.1.20' }, { label: 'Hotspot (Internet Sharing)', interface: 'bridge100', ip: '192.168.2.1' }], transparent: true, transparentSupported: true, sharingNetwork: '192.168.2.1', active: true },
    multiwan_get: { supported: true, active: false, settings: { enabled: true, links: [{ interface: 'en0', enabled: true }, { interface: 'en7', enabled: true }] },
      adapters: [{ interface: 'en0', name: 'Wi-Fi', address: '192.168.1.20', active: true }, { interface: 'en7', name: 'iPhone USB', address: '172.20.10.2', active: true }, { interface: 'en5', name: 'Ethernet', address: null, active: false }] } };
  let n = 0;
  window.__TAURI_EVENT_PLUGIN_INTERNALS__ = { unregisterListener() {} };
  window.__TAURI_INTERNALS__ = {
    metadata: { currentWindow: { label: 'main' }, currentWebview: { label: 'main', windowLabel: 'main' } },
    transformCallback(cb) { const id = ++n; window['_' + id] = cb; return id; },
    unregisterCallback() {},
    convertFileSrc: (p) => p,
    invoke(cmd) {
      if (cmd === 'plugin:event|listen') return Promise.resolve(++n);
      if (cmd in rows) return Promise.resolve(rows[cmd]);
      return Promise.reject('mock: ' + cmd);
    }
  };
})();
`;

export default defineConfig(() => {
	const cfg = base();
	return {
		...cfg,
		server: { ...cfg.server, port: 1431 },
		plugins: [...cfg.plugins, { name: 'tauri-mock', transform(code, id) { if (id.endsWith('/src/lib/api.ts')) return mock + code; } }
		]
	};
});
