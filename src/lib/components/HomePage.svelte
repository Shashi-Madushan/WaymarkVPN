<script lang="ts">
	import { platform } from '$lib/platform.svelte';
	import { api, type Sample } from '$lib/api';
	import { app } from '$lib/app.svelte';
	import { privacy, privacyKey } from '$lib/privacy.svelte';
	import { protocols } from '$lib/protocols.svelte';
	import PingButton from './PingButton.svelte';
	import PrivacyToggle from './PrivacyToggle.svelte';
	import Sensitive from './Sensitive.svelte';
	import { appUpdate } from '$lib/appUpdate.svelte';
	import { onMount } from 'svelte';
	import { caps } from '$lib/caps.svelte';
	import { periodWord } from '$lib/capView';
	import { core } from '$lib/core.svelte';
	import { downloads, STAGES } from '$lib/downloads.svelte';
	import { onboarding } from '$lib/onboarding.svelte';
	import { usage } from '$lib/usage.svelte';
	import { formatBytes, formatDuration, formatRate, latencyLabel, profileFlag } from '$lib/format';
	import HeaderActions from './HeaderActions.svelte';
	import HintBanner from './HintBanner.svelte';
	import MascotButton from './MascotButton.svelte';
	import Skeleton from './Skeleton.svelte';
	import StatusBanner from './StatusBanner.svelte';
	import Select from './Select.svelte';
	import Segmented from './Segmented.svelte';
	import type { Page } from './Sidebar.svelte';

	onMount(() => caps.use());
	let { onnavigate }: { onnavigate: (page: Page) => void } = $props();

	const modes = $derived(
		[
			{ value: 'tun' as const, label: 'Full System (TUN)' },
			{ value: 'proxy' as const, label: 'Proxy Only' }
		].filter((m) => m.value !== 'tun' || platform.info.tun)
	);

	let now = $state(Math.floor(Date.now() / 1000));

	$effect(() => {
		usage.loadToday();
		const clock = setInterval(() => (now = Math.floor(Date.now() / 1000)), 1000);
		const refresh = setInterval(() => app.connected && usage.loadToday(), 15000);
		return () => {
			clearInterval(clock);
			clearInterval(refresh);
		};
	});

	let repairing = $state(false);
	async function repairSystemProxy() {
		repairing = true;
		await api.repairSystemProxy().then(
			() => app.notify('Your proxy settings are back as they were.', 'info'),
			(e) => app.notify(String(e))
		);
		repairing = false;
	}

	let savingKillSwitch = $state(false);
	let savingAutoReconnect = $state(false);

	async function toggleKillSwitch(e: Event) {
		const input = e.currentTarget as HTMLInputElement;
		const wanted = input.checked;
		savingKillSwitch = true;
		const ok = await app.saveReliability({ killSwitch: wanted });
		if (!ok) input.checked = app.reliability.killSwitch;
		savingKillSwitch = false;
	}

	async function toggleAutoReconnect(e: Event) {
		const input = e.currentTarget as HTMLInputElement;
		const wanted = input.checked;
		savingAutoReconnect = true;
		const ok = await app.saveReliability({ autoReconnect: wanted });
		if (!ok) input.checked = app.reliability.autoReconnect;
		savingAutoReconnect = false;
	}

	const isConnecting = $derived(app.status.state === 'connecting');
	const heroTone = $derived(
		app.disconnecting
			? 'connecting'
			: app.status.blocked && app.reliability.killSwitch
				? 'down'
				: app.tunnelDown
					? 'down'
					: app.verifying
						? 'connecting'
						: app.protectedNow
							? 'connected'
							: isConnecting
								? 'connecting'
								: 'idle'
	);
	const headline = $derived(
		app.disconnecting
			? 'Disconnecting…'
			: app.status.blocked && app.reliability.killSwitch
				? 'Internet blocked by kill switch'
				: app.tunnelDown
					? 'Connected, no internet'
					: app.verifying
						? 'Checking connection…'
						: app.protectedNow
							? "You're protected"
							: isConnecting
								? 'Connecting…'
								: 'Not connected'
	);
	const elapsed = $derived(app.status.since ? formatDuration(Math.max(0, now - app.status.since)) : null);
	const serverValue = $derived(app.auto.enabled ? 'auto' : (app.activeId ?? ''));
	const serverOptions = $derived([
		...(app.profiles.length > 1 ? [{ value: 'auto', label: 'Auto (fastest server)', icon: '↯' }] : []),
		...app.profiles.map((p) => {
			const cleanName = p.name.replace(/^\p{RI}{2}\s*/u, '');
			const proto = protocols.label(p.protocol);
			return {
				value: p.id,
				label: `${cleanName} · ${proto}`,
				icon: profileFlag(p.name, p.server),
				hint: app.latency[p.id] ? latencyLabel(app.latency[p.id]) : undefined
			};
		})
	]);

	function pickServer(id: string) {
		if (id === 'auto') return app.setAuto({ ...app.auto, enabled: true });
		if (app.auto.enabled) app.setAuto({ ...app.auto, enabled: false });
		app.select(id);
	}

	async function copyExitIp() {
		if (!app.exitIp) return;
		await navigator.clipboard.writeText(app.exitIp).catch(() => null);
		app.notify(privacy.isHidden(privacyKey.exitIp) ? 'Copied IP address' : `Copied IP: ${app.exitIp}`, 'info');
	}

	// ---- Clean Live Traffic Curve ----
	const CHART_W = 460;
	const CHART_H = 196;
	const PAD_TOP = 14;
	const PAD_BOT = 6;

	function buildCurve(samples: Sample[], pick: (s: Sample) => number, peak: number): { line: string; area: string } {
		if (samples.length < 2) {
			const y = CHART_H - PAD_BOT;
			return { line: `M 0 ${y} L ${CHART_W} ${y}`, area: '' };
		}
		const usableH = CHART_H - PAD_TOP - PAD_BOT;
		const pts = samples.map((s, i) => ({
			x: (i / (samples.length - 1)) * CHART_W,
			y: CHART_H - PAD_BOT - (pick(s) / peak) * usableH
		}));
		let d = `M ${pts[0].x.toFixed(1)} ${pts[0].y.toFixed(1)}`;
		for (let i = 0; i < pts.length - 1; i++) {
			const p0 = pts[Math.max(0, i - 1)];
			const p1 = pts[i];
			const p2 = pts[i + 1];
			const p3 = pts[Math.min(pts.length - 1, i + 2)];
			const cp1x = p1.x + (p2.x - p0.x) / 6;
			const cp1y = Math.min(CHART_H - PAD_BOT, Math.max(PAD_TOP, p1.y + (p2.y - p0.y) / 6));
			const cp2x = p2.x - (p3.x - p1.x) / 6;
			const cp2y = Math.min(CHART_H - PAD_BOT, Math.max(PAD_TOP, p2.y - (p3.y - p1.y) / 6));
			d += ` C ${cp1x.toFixed(1)} ${cp1y.toFixed(1)}, ${cp2x.toFixed(1)} ${cp2y.toFixed(1)}, ${p2.x.toFixed(1)} ${p2.y.toFixed(1)}`;
		}
		return { line: d, area: `${d} L ${CHART_W} ${CHART_H} L 0 ${CHART_H} Z` };
	}

	const chartPeak = $derived(Math.max(1024, ...app.history.map((s) => Math.max(s.down, s.up))));
	const downCurve = $derived(buildCurve(app.history, (s) => s.down, chartPeak));
	const upCurve = $derived(buildCurve(app.history, (s) => s.up, chartPeak));

	// ---- Real Per-App Donut Ring ----
	const RING_COLORS = ['#0a84ff', '#28b463', '#7c6cff', '#f29d0e', '#8e95a8'];
	const RING_R = 46;
	const RING_C = 2 * Math.PI * RING_R;

	const todayTotal = $derived((usage.today?.up ?? 0) + (usage.today?.down ?? 0));
	const capPercent = $derived(usage.quota?.limit ? Math.min(100, Math.max(0, usage.quota.percent)) : null);

	type RingSlice = { label: string; bytes: number; color: string; dash: number; offset: number };

	const ringSlices = $derived.by((): RingSlice[] => {
		const raw: { label: string; bytes: number }[] = [];
		const appRows = usage.todayApps
			.map((r) => ({ label: r.key || 'Other', bytes: r.down + r.up }))
			.filter((r) => r.bytes > 0)
			.sort((a, b) => b.bytes - a.bytes);

		if (appRows.length > 0) {
			const top = appRows.slice(0, 3);
			const topSum = top.reduce((acc, r) => acc + r.bytes, 0);
			const totalBase = Math.max(todayTotal, topSum);
			for (const r of top) raw.push(r);
			const rest = totalBase - topSum;
			if (rest > 0) raw.push({ label: 'Other', bytes: rest });
		} else if (todayTotal > 0 && usage.today) {
			if (usage.today.down > 0) raw.push({ label: 'Download', bytes: usage.today.down });
			if (usage.today.up > 0) raw.push({ label: 'Upload', bytes: usage.today.up });
		}

		const sum = raw.reduce((acc, r) => acc + r.bytes, 0);
		if (sum <= 0) return [];

		const gap = raw.length > 1 ? 3 : 0;
		let cursor = 0;
		return raw.map((r, i) => {
			const segLen = Math.max(2, (r.bytes / sum) * RING_C - gap);
			const slice: RingSlice = {
				label: r.label,
				bytes: r.bytes,
				color: RING_COLORS[i % RING_COLORS.length],
				dash: segLen,
				offset: -cursor
			};
			cursor += (r.bytes / sum) * RING_C;
			return slice;
		});
	});

	// ---- Connection Health ----
	type HealthTone = 'ok' | 'bad' | 'pending' | 'idle';
	const cause = $derived(app.status.reason?.cause);
	const healthRows = $derived.by((): { label: string; tone: HealthTone; note: string }[] => {
		if (!app.connected) {
			return [
				{ label: 'Engine', tone: core.missing ? 'bad' : 'idle', note: core.missing ? 'Not installed' : 'Ready' },
				{ label: 'Server', tone: 'idle', note: app.activeProfile ? 'Selected' : 'None' },
				{ label: 'Tunnel', tone: 'idle', note: isConnecting ? 'Starting…' : 'Disconnected' }
			];
		}
		const pending = app.verifying;
		const noNetwork = cause === 'noNetwork';
		const serverBad = cause === 'serverUnreachable' || cause === 'handshake';
		return [
			{ label: 'Engine', tone: 'ok', note: 'Running' },
			{
				label: 'Server',
				tone: pending ? 'pending' : serverBad || noNetwork ? 'bad' : 'ok',
				note: pending ? 'Checking…' : noNetwork ? 'No network' : cause === 'serverUnreachable' ? 'No answer' : cause === 'handshake' ? 'Rejected' : 'Reachable'
			},
			{
				label: 'Tunnel',
				tone: pending ? 'pending' : app.tunnelDown ? 'bad' : 'ok',
				note: pending ? 'Checking…' : noNetwork ? 'Offline' : app.tunnelDown ? 'No traffic' : app.status.latencyMs != null ? `${app.status.latencyMs} ms` : 'Verified'
			}
		];
	});
</script>

<HeaderActions>
	<div class="home-toolbar">
		{#if modes.length > 1}
			<div class="mode-seg">
				<Segmented options={modes} value={app.mode} label="Connection Mode" disabled={app.locked} onchange={(m) => app.setMode(m)} />
			</div>
		{/if}
		{#if platform.info.killSwitch}
			<label class="quick-toggle" title="Block internet if the tunnel drops (TUN mode)">
				<span>Kill switch</span>
				<input type="checkbox" checked={app.reliability.killSwitch} disabled={savingKillSwitch} onchange={toggleKillSwitch} />
			</label>
		{/if}
		<label class="quick-toggle" title="Reconnect automatically if the tunnel drops">
			<span>Auto-reconnect</span>
			<input type="checkbox" checked={app.reliability.autoReconnect} disabled={savingAutoReconnect} onchange={toggleAutoReconnect} />
		</label>
	</div>
</HeaderActions>

<div class="home">
	{#each caps.pending as c (c.path)}
		<div class="banner card danger" role="status">
			<div class="banner-text grow">
				<strong>{c.name} reached its {formatBytes(c.limitBytes)} {periodWord(c.period)} data cap</strong>
				<small>Blocking stops it using the network until the {c.period} ends. The VPN reconnects once.</small>
			</div>
			<button class="primary" onclick={() => caps.block(c.path)}>Block now</button>
			<button onclick={() => caps.notNow(c.path)}>Not now</button>
		</div>
	{/each}
	{#if app.status.systemProxy?.state === 'failed'}
		<div class="banner card danger" role="status">
			<div class="banner-text grow">
				<strong>{app.status.systemProxy.action === 'set' ? 'Could not set the system proxy' : 'Your proxy settings may still point at Waymark'}</strong>
				<small>{app.status.systemProxy.reason}</small>
			</div>
			<button class="primary" disabled={repairing} onclick={repairSystemProxy}>{repairing ? 'Repairing…' : 'Repair'}</button>
		</div>
	{/if}
	{#if core.downloading}
		<div class="banner card info" role="status">
			<div class="banner-text grow">
				<strong>Downloading the {core.coreName} engine…</strong>
				<small>{core.progress ? STAGES[core.progress.stage] : 'Starting'}{core.percent !== null ? ` ${core.percent.toFixed(0)}%` : ''}. You can keep using the app.</small>
				<div class="bar-track"><div class="bar-fill" class:indeterminate={core.percent === null} style:width={core.percent === null ? '100%' : `${core.percent}%`}></div></div>
			</div>
			<button onclick={() => core.cancel()}>Cancel</button>
		</div>
	{:else if core.missing}
		<div class="banner card danger">
			<div class="banner-text">
				<strong>{core.failure ? 'Engine download failed' : 'The VPN engine is not installed'}</strong>
				<small>{core.failure ?? `Download ${core.coreName} once and connections can start. It is verified before it is used.`}</small>
			</div>
			<button class="primary" onclick={() => (core.promptInstall = true)}>{core.failure ? 'Try again' : 'Download engine'}</button>
		</div>
	{:else if core.updateAvailable && core.latestVersion}
		<div class="banner card info">
			<div class="banner-text">
				<strong>Engine update available: {core.latestVersion}</strong>
				<small>{core.status?.settings.pendingVersion ? `${core.status.settings.pendingVersion} is ready and applies on the next connect.` : 'Downloads in the background and is verified before it is used.'}</small>
			</div>
			<button onclick={() => core.installBackground(core.latestVersion)}>Update</button>
		</div>
	{/if}

	{#if appUpdate.restartPending}
		<div class="banner card info" role="status">
			<div class="banner-text">
				<strong>{app.info.name} {appUpdate.restartPending} is installed</strong>
				<small>Restart to start using it.{app.locked ? ' This will disconnect the VPN.' : ''}</small>
			</div>
			<button class="primary" onclick={() => appUpdate.restart()}>Restart</button>
		</div>
	{:else if appUpdate.installing}
		<div class="banner card info" role="status">
			<div class="banner-text">
				<strong>Downloading the {app.info.name} update…</strong>
				<small>It installs when the download finishes. See the downloads menu for progress.</small>
			</div>
			<button onclick={() => downloads.items.find((i) => i.id === 'app')?.cancel?.()}>Cancel</button>
		</div>
	{:else if appUpdate.available}
		<div class="banner card info">
			<div class="banner-text">
				<strong>{app.info.name} {appUpdate.available.version} is available</strong>
				<small>{appUpdate.failure ?? 'Verified before it is installed. You choose when to restart.'}</small>
			</div>
			<button onclick={() => appUpdate.install()}>{appUpdate.failure ? 'Try again' : 'Update'}</button>
		</div>
	{/if}

	<StatusBanner {onnavigate} />

	<!-- Native Hero Connection Card with Visible Dotted World Map -->
	<section class="card hero {heroTone}" aria-label="Connection status">
		<svg class="hero-map" viewBox="0 0 680 220" fill="none" aria-hidden="true">
			<defs>
				<pattern id="waymark-world-dots" width="8" height="8" patternUnits="userSpaceOnUse">
					<circle cx="2" cy="2" r="1.45" fill="currentColor" />
				</pattern>
				<mask id="waymark-world-mask">
					<g fill="white">
						<path d="M226 44 C252 28, 298 28, 318 48 C326 62, 316 88, 298 100 C286 108, 282 124, 272 134 C258 122, 246 108, 234 90 C222 72, 214 56, 226 44 Z" />
						<path d="M276 136 C294 130, 314 142, 318 162 C320 180, 306 200, 292 208 C282 194, 274 176, 272 158 C270 148, 270 140, 276 136 Z" />
						<path d="M364 38 C396 24, 446 24, 480 42 C502 52, 520 48, 544 58 C568 68, 578 92, 562 114 C550 132, 522 136, 498 128 C474 120, 458 106, 442 108 C424 110, 414 126, 410 148 C406 168, 392 186, 378 182 C366 178, 362 152, 360 132 C358 110, 350 96, 356 74 C360 60, 354 44, 364 38 Z" />
						<path d="M524 142 C548 136, 578 144, 584 164 C588 180, 570 194, 548 192 C528 190, 512 174, 514 158 C515 150, 518 144, 524 142 Z" />
					</g>
				</mask>
			</defs>
			<rect x="200" y="16" width="410" height="196" fill="url(#waymark-world-dots)" mask="url(#waymark-world-mask)" class="map-dots" />
			<path class="map-arc" d="M 276 86 Q 378 18 470 80" stroke-width="1.6" stroke-dasharray="3.5 4" />
			<circle class="map-node-halo" cx="470" cy="80" r="13" />
			<circle class="map-node" cx="470" cy="80" r="3.8" />
			<circle class="map-origin" cx="276" cy="86" r="3" />
		</svg>

		<div class="hero-left">
			<MascotButton size={84} />
			<div class="hero-copy">
				<div class="headline-row">
					<h2 class="headline {heroTone}">{headline}</h2>
					{#if elapsed}
						<span class="elapsed tabular">{elapsed}</span>
					{/if}
				</div>

				<div class="meta-row">
					{#if app.connected}
						{#if app.exitIp}
							<button type="button" class="ip-btn mono" onclick={copyExitIp} title="Copy exit IP">
								<Sensitive id={privacyKey.exitIp}>{app.exitIp}</Sensitive>
							</button>
							<PrivacyToggle id={privacyKey.exitIp} label="IP address" />
						{/if}
						<PingButton />
						{#if app.status.mode === 'proxy' && app.status.proxyPort}
							<span class="meta-tag mono" title={app.reliability.proxyAuth ? 'SOCKS5/HTTP proxy (user: waymark, password in Settings)' : 'Local SOCKS5/HTTP proxy address'}>
								127.0.0.1:{app.status.proxyPort}
							</span>
						{/if}
						{#if app.status.systemProxy?.state === 'set'}
							<span class="meta-tag">System proxy</span>
						{/if}
					{:else if app.profiles.length}
						<span class="muted">{isConnecting ? 'Establishing tunnel…' : `Traffic leaves your ${platform.device} directly.`}</span>
						{#if !isConnecting}<PingButton />{/if}
					{:else}
						<span class="muted">Add a server to start a connection.</span>
					{/if}
				</div>

				<div class="hero-actions">
					{#if app.profiles.length}
						<button type="button" class="primary-btn" class:stop={app.connected || app.busy} disabled={app.disconnecting} onclick={() => app.toggle()}>
							{app.disconnecting ? 'Disconnecting…' : app.busy ? 'Cancel' : app.connected ? 'Disconnect' : 'Connect'}
						</button>
					{:else}
						<button type="button" class="linkbtn" onclick={() => onboarding.show()}>Run quick setup</button>
					{/if}
				</div>
			</div>
		</div>

		<div class="hero-right">
			<span class="caption">Server</span>
			{#if app.profiles.length}
				<Select grow size="lg" label="Server" value={serverValue} options={serverOptions} disabled={app.locked} onchange={pickServer} />
				{#if app.activeProfile && !app.auto.enabled}
					<div class="server-addr mono">
						<Sensitive id={privacyKey.server(app.activeProfile.id)}>{app.activeProfile.server}:{app.activeProfile.port}</Sensitive>
						<PrivacyToggle id={privacyKey.server(app.activeProfile.id)} label="server address" />
					</div>
				{:else if app.auto.enabled}
					<div class="server-addr">Picks the lowest-latency server automatically</div>
				{/if}
			{:else}
				<button type="button" class="add-server-btn" onclick={() => onnavigate('profiles')}>Add a server</button>
			{/if}
		</div>
	</section>

	<!-- Bottom 2-Column Bento Row (Taller & Balanced) -->
	<div class="bento">
		<section class="card traffic-card" aria-label="Live traffic">
			<div class="card-head">
				<span class="card-title">Live traffic</span>
				<span class="session-totals tabular">{formatBytes(app.traffic.totalDown)} down · {formatBytes(app.traffic.totalUp)} up</span>
			</div>

			<div class="speeds tabular">
				<div class="speed-col">
					<span class="speed-label">Download</span>
					<strong class="speed-val down">{formatRate(app.traffic.down)}</strong>
				</div>
				<div class="speed-col">
					<span class="speed-label">Upload</span>
					<strong class="speed-val up">{formatRate(app.traffic.up)}</strong>
				</div>
			</div>

			<div class="chart-box">
				<svg class="chart-svg" viewBox="0 0 {CHART_W} {CHART_H}" preserveAspectRatio="none" aria-hidden="true">
					<g class="grid-lines">
						<line x1="0" y1="49" x2={CHART_W} y2="49" />
						<line x1="0" y1="98" x2={CHART_W} y2="98" />
						<line x1="0" y1="147" x2={CHART_W} y2="147" />
					</g>
					{#if app.connected && app.history.length > 1}
						<path d={downCurve.area} class="area-down" />
						<path d={upCurve.line} class="line-up" />
						<path d={downCurve.line} class="line-down" />
					{:else}
						<line x1="0" y1={CHART_H - PAD_BOT} x2={CHART_W} y2={CHART_H - PAD_BOT} class="baseline" />
					{/if}
				</svg>
				{#if !app.connected}
					<span class="chart-empty">No active traffic</span>
				{/if}
			</div>
		</section>

		<section class="card summary-card" aria-label="Usage and connection health">
			<div class="usage-block">
				<div class="card-head">
					<span class="card-title">Today's usage</span>
					<button type="button" class="linkbtn" onclick={() => onnavigate('usage')}>Details</button>
				</div>

				<div class="ring-row">
					<div class="ring-wrap" title="Today's usage breakdown">
						<svg class="ring-svg" viewBox="0 0 116 116" aria-hidden="true">
							<circle class="ring-track" cx="58" cy="58" r={RING_R} />
							{#each ringSlices as slice (slice.label)}
								<circle
									class="ring-seg"
									cx="58"
									cy="58"
									r={RING_R}
									stroke={slice.color}
									stroke-dasharray="{slice.dash} {RING_C}"
									stroke-dashoffset={slice.offset}
									transform="rotate(-90 58 58)"
								/>
							{/each}
						</svg>
						<div class="ring-center tabular">
							<strong class="ring-val">{#if usage.todayLoading}…{:else}{formatBytes(todayTotal)}{/if}</strong>
							<span class="ring-sub">
								{#if capPercent !== null}
									{capPercent.toFixed(0)}% cap
								{:else}
									today
								{/if}
							</span>
						</div>
					</div>

					<div class="ring-legend">
						{#if ringSlices.length > 0}
							{#each ringSlices as slice (slice.label)}
								<div class="leg-row">
									<i class="leg-dot" style:background={slice.color}></i>
									<span class="leg-name">{slice.label}</span>
									<span class="leg-bytes tabular">{formatBytes(slice.bytes)}</span>
								</div>
							{/each}
						{:else}
							<span class="leg-empty">No data recorded yet today.</span>
						{/if}
					</div>
				</div>
			</div>

			<div class="health-block">
				<span class="caption">Connection health</span>
				<ul class="health-list">
					{#each healthRows as row}
						<li class="health-row {row.tone}">
							<i class="dot" aria-hidden="true"></i>
							<span class="h-name">{row.label}</span>
							{#if row.tone === 'pending'}
								<span class="h-val"><Skeleton width="46px" height="10px" /></span>
							{:else}
								<span class="h-val tabular">{row.note}</span>
							{/if}
						</li>
					{/each}
				</ul>
			</div>
		</section>
	</div>

	<HintBanner />
</div>

<style>
	/* ---- Header Toolbar ---- */
	.home-toolbar {
		display: inline-flex;
		align-items: center;
		flex-wrap: nowrap;
		gap: 12px;
	}
	.mode-seg :global(.segmented button) {
		padding: 4px 10px;
		font-size: 12px;
	}
	.quick-toggle {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		font-size: 12px;
		color: var(--fg-muted);
		cursor: pointer;
		white-space: nowrap;
	}
	.quick-toggle:hover {
		color: var(--fg);
	}
	.quick-toggle input[type='checkbox'] {
		width: 30px;
		height: 17px;
	}
	.quick-toggle input[type='checkbox']::after {
		width: 13px;
		height: 13px;
	}
	.quick-toggle input[type='checkbox']:checked::after {
		transform: translateX(13px);
	}

	/* ---- Layout ---- */
	.home {
		container-type: inline-size;
		display: flex;
		flex-direction: column;
		gap: 14px;
	}

	/* ---- Alert / Update Banners ---- */
	.banner {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 12px;
		padding: 10px 14px;
		border-radius: var(--radius);
	}
	.banner.danger {
		border-color: var(--danger);
		background: color-mix(in srgb, var(--danger) 12%, var(--surface));
	}
	.banner.info {
		border-color: var(--accent);
		background: color-mix(in srgb, var(--accent) 10%, var(--surface));
	}
	.banner-text {
		display: grid;
		gap: 2px;
	}
	.banner-text.grow {
		flex: 1;
	}
	.banner-text strong {
		font-size: 13px;
	}
	.banner-text small {
		color: var(--fg-muted);
		font-size: 11px;
	}
	.bar-track {
		height: 4px;
		border-radius: 2px;
		background: var(--hairline);
		overflow: hidden;
		margin-top: 4px;
	}
	.bar-fill {
		height: 100%;
		background: var(--accent);
		transition: width 0.2s;
	}
	.bar-fill.indeterminate {
		animation: pulse 1.1s ease-in-out infinite;
	}
	@keyframes pulse {
		50% {
			opacity: 0.35;
		}
	}
	.banner button {
		border: 1px solid var(--hairline);
		border-radius: 8px;
		padding: 5px 12px;
		background: var(--surface-strong);
		font-weight: 600;
	}
	.banner button.primary {
		background: var(--accent);
		border-color: var(--accent);
		color: white;
	}

	/* ---- Hero Connection Card ---- */
	.hero {
		position: relative;
		overflow: hidden;
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 24px;
		min-height: 184px;
		padding: 28px 26px;
		background: var(--surface-strong);
		transition: background-color 0.25s ease, border-color 0.25s ease;
	}
	.hero.connected {
		background: var(--surface-strong);
		border-color: var(--hairline);
	}
	.hero.down {
		background: var(--surface-strong);
		border-color: color-mix(in srgb, var(--danger) 35%, var(--hairline));
	}
	.hero-map {
		position: absolute;
		inset: 0;
		width: 100%;
		height: 100%;
		color: color-mix(in srgb, var(--accent) 45%, var(--fg-muted));
		pointer-events: none;
		z-index: 0;
	}
	.hero-map .map-dots {
		opacity: 0.44;
	}
	.hero-map .map-arc {
		stroke: var(--accent);
		stroke-opacity: 0.58;
	}
	.hero-map .map-node {
		fill: var(--accent);
	}
	.hero-map .map-node-halo {
		fill: color-mix(in srgb, var(--accent) 24%, transparent);
	}
	.hero-map .map-origin {
		fill: var(--fg-muted);
		opacity: 0.65;
	}
	.hero.connected .hero-map {
		color: color-mix(in srgb, var(--ok) 40%, var(--fg-muted));
	}
	.hero.connected .hero-map .map-arc {
		stroke: var(--ok);
		stroke-opacity: 0.72;
	}
	.hero.connected .hero-map .map-node {
		fill: var(--ok);
	}
	.hero.connected .hero-map .map-node-halo {
		fill: color-mix(in srgb, var(--ok) 28%, transparent);
	}
	.hero-left,
	.hero-right {
		position: relative;
		z-index: 1;
	}
	.hero-left {
		display: flex;
		align-items: center;
		gap: 16px;
		min-width: 0;
	}
	.hero-copy {
		display: flex;
		flex-direction: column;
		gap: 6px;
		min-width: 0;
	}
	.headline-row {
		display: flex;
		align-items: baseline;
		flex-wrap: wrap;
		gap: 10px;
	}
	.headline {
		margin: 0;
		font-size: 21px;
		font-weight: 650;
		letter-spacing: -0.02em;
		line-height: 1.15;
		color: var(--fg);
	}
	.headline.connected {
		color: var(--ok-text);
	}
	.headline.down {
		color: var(--danger);
	}
	.headline.connecting {
		color: var(--warn);
	}
	.elapsed {
		font-size: 12.5px;
		font-weight: 500;
		color: var(--fg-muted);
	}
	.meta-row {
		display: flex;
		align-items: center;
		flex-wrap: wrap;
		gap: 7px;
		font-size: 12px;
		min-height: 22px;
	}
	.muted {
		color: var(--fg-muted);
	}
	.ip-btn {
		border: 1px solid var(--hairline);
		background: var(--surface);
		padding: 2px 8px;
		border-radius: 6px;
		font-size: 11.5px;
		color: var(--fg);
	}
	.ip-btn:hover {
		border-color: var(--accent);
	}
	.meta-tag {
		font-size: 11px;
		color: var(--fg-muted);
		padding: 2px 7px;
		border-radius: 6px;
		background: var(--surface);
		border: 1px solid var(--hairline);
	}
	.hero-actions {
		margin-top: 2px;
	}
	.primary-btn {
		min-height: 32px;
		padding: 0 18px;
		border: 0;
		border-radius: 8px;
		background: var(--accent);
		color: #fff;
		font-size: 12.5px;
		font-weight: 600;
		transition: filter 0.15s;
	}
	.primary-btn:hover:not(:disabled) {
		filter: brightness(1.06);
	}
	.primary-btn.stop {
		background: var(--danger);
	}

	.hero-right {
		display: flex;
		flex-direction: column;
		gap: 5px;
		width: 268px;
		max-width: 100%;
		flex: 0 1 268px;
	}
	.server-addr {
		display: flex;
		align-items: center;
		gap: 5px;
		font-size: 11px;
		color: var(--fg-muted);
		padding-left: 2px;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}
	.add-server-btn {
		border: 1px dashed var(--hairline);
		background: transparent;
		border-radius: 9px;
		padding: 9px 12px;
		color: var(--accent);
		font-weight: 600;
	}

	/* ---- Bottom 2-Column Bento Row (Taller & Balanced) ---- */
	.bento {
		display: grid;
		grid-template-columns: minmax(0, 1.45fr) minmax(0, 1.05fr);
		gap: 14px;
		align-items: stretch;
		min-height: 310px;
	}
	.card-head {
		display: flex;
		align-items: baseline;
		justify-content: space-between;
		gap: 10px;
	}
	.card-title {
		font-size: 13px;
		font-weight: 600;
		color: var(--fg);
	}

	/* Live Traffic Card */
	.traffic-card {
		padding: 18px 20px;
		display: flex;
		flex-direction: column;
		gap: 10px;
		background: var(--surface-strong);
	}
	.session-totals {
		font-size: 11.5px;
		color: var(--fg-muted);
	}
	.speeds {
		display: flex;
		gap: 28px;
	}
	.speed-col {
		display: flex;
		flex-direction: column;
		gap: 1px;
	}
	.speed-label {
		font-size: 11px;
		color: var(--fg-muted);
	}
	.speed-val {
		font-size: 22px;
		font-weight: 650;
		letter-spacing: -0.02em;
		line-height: 1.2;
	}
	.speed-val.down {
		color: var(--down);
	}
	.speed-val.up {
		color: var(--fg);
	}
	.chart-box {
		position: relative;
		flex: 1;
		min-height: 204px;
		border-radius: 10px;
		border: 1px solid var(--hairline);
		background: var(--surface);
		overflow: hidden;
	}
	.chart-svg {
		width: 100%;
		height: 100%;
		min-height: 204px;
		display: block;
	}
	.grid-lines line {
		stroke: var(--hairline);
		stroke-width: 1;
		opacity: 0.65;
		vector-effect: non-scaling-stroke;
	}
	.area-down {
		fill: color-mix(in srgb, var(--down) 14%, transparent);
	}
	.line-down {
		fill: none;
		stroke: var(--down);
		stroke-width: 1.8;
		stroke-linecap: round;
		stroke-linejoin: round;
		vector-effect: non-scaling-stroke;
	}
	.line-up {
		fill: none;
		stroke: var(--up);
		stroke-width: 1.4;
		stroke-linecap: round;
		stroke-linejoin: round;
		vector-effect: non-scaling-stroke;
	}
	.baseline {
		stroke: var(--hairline);
		stroke-width: 1;
		vector-effect: non-scaling-stroke;
	}
	.chart-empty {
		position: absolute;
		inset: 0;
		display: grid;
		place-items: center;
		font-size: 12px;
		color: var(--fg-muted);
	}

	/* Usage Ring & Health Card */
	.summary-card {
		padding: 18px 20px;
		display: flex;
		flex-direction: column;
		justify-content: space-between;
		gap: 16px;
		background: var(--surface-strong);
	}
	.usage-block {
		display: flex;
		flex-direction: column;
		gap: 14px;
	}
	.ring-row {
		display: flex;
		align-items: center;
		gap: 16px;
	}
	.ring-wrap {
		position: relative;
		width: 116px;
		height: 116px;
		flex: none;
		display: grid;
		place-items: center;
	}
	.ring-svg {
		width: 116px;
		height: 116px;
	}
	.ring-track {
		fill: none;
		stroke: var(--hairline);
		stroke-width: 10;
	}
	.ring-seg {
		fill: none;
		stroke-width: 10;
		stroke-linecap: butt;
		transition: stroke-dasharray 0.35s ease, stroke-dashoffset 0.35s ease;
	}
	.ring-center {
		position: absolute;
		inset: 0;
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		text-align: center;
	}
	.ring-val {
		font-size: 16px;
		font-weight: 700;
		letter-spacing: -0.02em;
		line-height: 1.15;
		color: var(--fg);
	}
	.ring-sub {
		font-size: 10.5px;
		color: var(--fg-muted);
		margin-top: 2px;
	}
	.ring-legend {
		flex: 1;
		min-width: 0;
		display: flex;
		flex-direction: column;
		gap: 7px;
	}
	.leg-row {
		display: flex;
		align-items: center;
		gap: 7px;
		font-size: 12px;
	}
	.leg-dot {
		width: 8px;
		height: 8px;
		border-radius: 50%;
		flex: none;
	}
	.leg-name {
		color: var(--fg);
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		flex: 1;
		min-width: 0;
	}
	.leg-bytes {
		font-size: 11.5px;
		color: var(--fg-muted);
		flex: none;
	}
	.leg-empty {
		font-size: 12px;
		color: var(--fg-muted);
	}

	.health-block {
		display: flex;
		flex-direction: column;
		gap: 9px;
		padding-top: 14px;
		border-top: 1px solid var(--hairline);
	}
	.health-list {
		list-style: none;
		margin: 0;
		padding: 0;
		display: flex;
		flex-direction: column;
		gap: 9px;
	}
	.health-row {
		display: flex;
		align-items: center;
		gap: 8px;
		font-size: 12.5px;
	}
	.health-row .dot {
		width: 7px;
		height: 7px;
		border-radius: 50%;
		flex: none;
		background: var(--fg-muted);
		opacity: 0.5;
	}
	.health-row.ok .dot {
		background: var(--ok);
		opacity: 1;
	}
	.health-row.bad .dot {
		background: var(--danger);
		opacity: 1;
	}
	.health-row.pending .dot {
		background: var(--warn);
		opacity: 1;
	}
	.h-name {
		color: var(--fg);
		font-weight: 500;
	}
	.h-val {
		margin-left: auto;
		font-size: 12px;
		color: var(--fg-muted);
	}
	.health-row.ok .h-val {
		color: var(--ok-text);
	}
	.health-row.bad .h-val {
		color: var(--danger);
	}

	/* ---- Responsive ---- */
	@container (max-width: 720px) {
		.hero {
			flex-direction: column;
			align-items: stretch;
			min-height: 0;
			padding: 20px;
		}
		.hero-right {
			width: 100%;
			flex: none;
		}
		.bento {
			grid-template-columns: 1fr;
			min-height: 0;
		}
		.chart-box,
		.chart-svg {
			min-height: 160px;
		}
	}
</style>
