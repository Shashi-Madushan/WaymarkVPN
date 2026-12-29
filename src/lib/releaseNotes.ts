export type NoteKind = 'new' | 'improved' | 'fixed';

export type Note = { kind: NoteKind; title: string; text: string; page?: 'apps' | 'settings' | 'profiles' | 'routing' | 'connections' | 'home' | 'usage' | 'adblock' | 'network' };

export type Release = { version: string; date: string; headline: string; notes: Note[] };

export const releaseNotes: Release[] = [
	{
		version: '0.6.0',
		date: '2026-12-29',
		headline: 'A native macOS look, an ad blocker and network sharing',
		notes: [
			{ kind: 'new', title: 'Ad blocker', text: 'Block ads and trackers with lists you choose, your own rules and exceptions, and see what was stopped.', page: 'adblock' },
			{ kind: 'new', title: 'WARP, phone gateway and multiple links', text: 'Add Cloudflare WARP after your server, let a phone use this VPN, or connect over several networks at once.', page: 'network' },
			{ kind: 'improved', title: 'A new look', text: 'Every page, dialog and menu is redesigned to follow macOS, with a floating sidebar and grouped settings.', page: 'home' },
			{ kind: 'improved', title: 'Appearance moved to Settings', text: 'Choose light, dark or automatic at the top of Settings.', page: 'settings' },
			{ kind: 'improved', title: 'See where your data went', text: 'Data usage shows a ring chart beside the list of apps, websites and servers.', page: 'usage' }
		]
	},
	{
		version: '0.5.0',
		date: '2026-12-17',
		headline: 'Waymark, a cleaner popover and checking servers first',
		notes: [
			{ kind: 'new', title: 'Check servers before adding them', text: 'Add server now lists what it found and tests each one, with a plain reason when a server does not answer or a link cannot be read.', page: 'profiles' },
			{ kind: 'new', title: 'Shortcuts and automation', text: 'Connect, disconnect or toggle from Shortcuts, Control Center, Raycast or a terminal with waymarkvpn:// links. Turning the VPN off always asks first.' },
			{ kind: 'improved', title: 'Now called Waymark', text: 'The app has a new name and identity. Your servers and settings move over automatically.' },
			{ kind: 'improved', title: 'Cleaner menu bar popover', text: 'The blue dotted background is gone and the loading placeholder now matches the real layout.', page: 'home' },
			{ kind: 'improved', title: 'Redesigned Diagnostics and a tray speed test', text: 'Run a speed test from the menu bar popover.' }
		]
	},
	{
		version: '0.4.0',
		date: '2026-12-08',
		headline: 'A new Home, QR codes and Intel Macs',
		notes: [
			{ kind: 'new', title: 'Add servers from a QR code image', text: 'Drop a screenshot on Add server, choose an image, or paste one. A code with a web address can be added as a subscription.', page: 'profiles' },
			{ kind: 'improved', title: 'One app for every Mac', text: 'The app now runs natively on both Apple Silicon and Intel Macs.' },
			{ kind: 'improved', title: 'A redesigned Home screen', text: 'Home and the menu bar popover have a new layout.', page: 'home' },
			{ kind: 'improved', title: 'Stronger security', text: 'The background helper, deep links, downloads and file permissions are hardened.' },
			{ kind: 'fixed', title: 'Connections fits narrow windows', text: 'Every column of the Apps view now fits.', page: 'connections' }
		]
	},
	{
		version: '0.3.0',
		date: '2026-10-25',
		headline: 'More protocols, per-app controls and a fresh Home',
		notes: [
			{ kind: 'new', title: 'A redesigned Home and menu bar popover', text: 'A larger mascot, a Connect/Disconnect button, a server and mode card, a wide activity chart and health chips.', page: 'home' },
			{ kind: 'new', title: 'App controls and data caps', text: 'Send each app through the VPN, direct, or block it, and give any app a daily, weekly or monthly data limit.', page: 'apps' },
			{ kind: 'new', title: 'WireGuard, TUIC, Hysteria and SSH servers', text: 'Import links, WireGuard .conf files and subscription entries for four more protocols.', page: 'profiles' },
			{ kind: 'new', title: 'Set system proxy', text: 'In Proxy Only mode the macOS proxy settings follow the VPN and are restored when you disconnect.', page: 'settings' },
			{ kind: 'improved', title: 'Earlier subscription expiry warnings', text: 'You are told 7 days, 3 days and 1 day before a plan ends, and when it ends.' },
			{ kind: 'improved', title: 'IPv6 is off by default', text: 'New installs carry IPv4 only, so sites no longer half-load on servers without IPv6.', page: 'routing' },
			{ kind: 'fixed', title: 'App icons now appear', text: 'Icons for every installed app show up, and retry or fall back to the initial if one cannot be read.', page: 'apps' }
		]
	},
	{
		version: '0.2.0',
		date: '2026-10-20',
		headline: 'A clearer Connections page and safer updates',
		notes: [
			{ kind: 'improved', title: 'Connections redesigned', text: 'Wider columns, per-app connection counts, a busy bar and sortable headings.', page: 'connections' },
			{ kind: 'improved', title: 'Updates go through the VPN', text: 'A network that blocks GitHub no longer stops update checks and downloads.' },
			{ kind: 'fixed', title: 'Tidy speed readings', text: 'Speeds under 1 KB are rounded instead of showing long raw numbers.' }
		]
	}
];
