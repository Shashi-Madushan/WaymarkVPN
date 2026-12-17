<script lang="ts">
	import { platform } from '$lib/platform.svelte';
	import { onMount } from 'svelte';
	import { fly } from 'svelte/transition';
	import { cubicOut } from 'svelte/easing';
	import { getCurrentWindow, LogicalSize } from '@tauri-apps/api/window';
	import { api, type Sample } from '$lib/api';
	import { app } from '$lib/app.svelte';
	import { formatBytes, formatDuration, formatRate, latencyLabel, latencyTone, planSummary, profileFlag } from '$lib/format';
	import { SpeedTestController } from '$lib/speedTest.svelte';
	import Icon from '$lib/components/Icon.svelte';
	import Mascot from '$lib/components/Mascot.svelte';
	import { usage } from '$lib/usage.svelte';
	import PrivacyToggle from '$lib/components/PrivacyToggle.svelte';
	import { privacyKey } from '$lib/privacy.svelte';
	import Sensitive from '$lib/components/Sensitive.svelte';
	import Select from '$lib/components/Select.svelte';
	import Segmented from '$lib/components/Segmented.svelte';
	import Skeleton from '$lib/components/Skeleton.svelte';
	import SpeedGauge from '$lib/components/SpeedGauge.svelte';

	const WIDTH = 280;
	const modes = $derived(
		[
			{ value: 'tun' as const, label: 'Full System' },
			{ value: 'proxy' as const, label: 'Proxy Only' }
		].filter((m) => m.value !== 'tun' || platform.info.tun)
	);
	const isConnecting = $derived(app.status.state === 'connecting');
	const tone = $derived(
		app.disconnecting ? 'checking' : app.tunnelDown ? 'down' : app.verifying || isConnecting ? 'checking' : app.protectedNow ? 'ok' : 'off'
	);
	const mood = $derived(tone === 'ok' ? 'happy' : tone === 'down' ? 'worried' : tone === 'checking' || isConnecting ? 'busy' : 'sleep');
	const via = $derived(app.connected ? 'tunnel' : 'server');
	const check = $derived(
		app.check && app.checkVia === via ? app.check : app.connected && app.delayMs !== null ? { ms: app.delayMs } : undefined
	);
	const pinging = $derived(!!check && 'pending' in check);

	let now = $state(Math.floor(Date.now() / 1000));
	let popover: HTMLDivElement;
	let speedView = $state(false);
	let reducedMotion = $state(false);
	const speedTest = new SpeedTestController();

	const speedLabel = $derived(
		{ idle: 'Ready', ping: 'Ping…', download: 'Download…', upload: 'Upload…', done: 'Complete' }[speedTest.phase]
	);

	function openSpeedView() {
		speedView = true;
		if (app.connected && !speedTest.testing) {
			speedTest.start();
		}
	}

	function closeSpeedView() {
		if (speedTest.testing) speedTest.cancel();
		speedView = false;
	}

	function toggleSpeedView() {
		if (speedView) closeSpeedView();
		else openSpeedView();
	}

	/** The window follows the content, so the popover never shows an empty band or clips. */
	function fitWindow() {
		const height = Math.ceil(popover.getBoundingClientRect().height);
		if (height && Math.abs(height - window.innerHeight) > 1) {
			getCurrentWindow().setSize(new LogicalSize(WIDTH, height)).catch(() => {});
		}
	}

	onMount(() => {
		reducedMotion = window.matchMedia?.('(prefers-reduced-motion: reduce)').matches ?? false;
		app.init().then(() => setTimeout(() => usage.loadToday(), 0));
		const timer = setInterval(() => (now = Math.floor(Date.now() / 1000)), 1000);

		const handleKey = (e: KeyboardEvent) => {
			if (e.key === 'Escape') {
				if (speedView) closeSpeedView();
				else api.hideTray();
			}
		};
		window.addEventListener('keydown', handleKey);
		const observer = new ResizeObserver(fitWindow);
		observer.observe(popover);

		return () => {
			clearInterval(timer);
			window.removeEventListener('keydown', handleKey);
			observer.disconnect();
			speedTest.dispose();
		};
	});

	const serverValue = $derived(app.auto.enabled ? 'auto' : (app.activeId ?? ''));
	function latencyNote(id: string): string {
		const found = app.latency[id];
		return found && 'ms' in found ? ` · ${found.ms} ms` : '';
	}
	const serverOptions = $derived([
		...(app.profiles.length > 1 ? [{ value: 'auto', label: 'Auto (fastest server)', icon: '↯' }] : []),
		...app.profiles.map((p) => ({ value: p.id, label: p.name.replace(/^\p{RI}{2}\s*/u, '') + latencyNote(p.id), icon: profileFlag(p.name, p.server) }))
	]);

	const statusText = $derived(
		app.disconnecting ? 'Disconnecting…' : app.tunnelDown ? 'No internet' : app.verifying ? 'Checking…' : app.protectedNow ? 'Protected' : isConnecting ? 'Connecting…' : 'Not connected'
	);
	const sub = $derived(
		app.disconnecting
			? 'Closing the tunnel…'
			: app.tunnelDown
				? (app.status.reason?.message ?? 'Traffic is not getting through the tunnel.')
				: isConnecting
					? 'Establishing secure tunnel…'
					: !app.profiles.length
						? 'Add a server to get started'
						: null
	);
	const actionLabel = $derived(app.disconnecting ? 'Disconnecting…' : app.busy ? 'Cancel' : app.connected ? 'Disconnect' : 'Connect');
	const actionTitle = $derived(app.disconnecting ? 'Disconnecting from VPN…' : app.busy ? 'Cancel connecting' : app.connected ? 'Disconnect from VPN' : 'Connect to VPN');
	const elapsed = $derived(app.status.since ? formatDuration(Math.max(0, now - app.status.since)) : null);
	const plan = $derived.by(() => {
		const subId = app.auto.enabled ? null : app.activeProfile?.subscriptionId;
		const info = app.subscriptions.find((s) => s.id === subId)?.userInfo;
		return info ? planSummary(info, now) : null;
	});

	// ---- Smooth Traffic Curve (matching HomePage) ----
	const CW = 240;
	const CH = 54;
	function buildCurve(samples: Sample[], pick: (s: Sample) => number, peak: number): { line: string; area: string } {
		if (samples.length < 2) return { line: `M 0 ${CH - 3} L ${CW} ${CH - 3}`, area: '' };
		const usableH = CH - 10;
		const pts = samples.map((s, i) => ({
			x: (i / (samples.length - 1)) * CW,
			y: CH - 3 - (pick(s) / peak) * usableH
		}));
		let d = `M ${pts[0].x.toFixed(1)} ${pts[0].y.toFixed(1)}`;
		for (let i = 0; i < pts.length - 1; i++) {
			const p0 = pts[Math.max(0, i - 1)];
			const p1 = pts[i];
			const p2 = pts[i + 1];
			const p3 = pts[Math.min(pts.length - 1, i + 2)];
			const cp1x = p1.x + (p2.x - p0.x) / 6;
			const cp1y = Math.min(CH - 3, Math.max(4, p1.y + (p2.y - p0.y) / 6));
			const cp2x = p2.x - (p3.x - p1.x) / 6;
			const cp2y = Math.min(CH - 3, Math.max(4, p2.y - (p3.y - p1.y) / 6));
			d += ` C ${cp1x.toFixed(1)} ${cp1y.toFixed(1)}, ${cp2x.toFixed(1)} ${cp2y.toFixed(1)}, ${p2.x.toFixed(1)} ${p2.y.toFixed(1)}`;
		}
		return { line: d, area: `${d} L ${CW} ${CH} L 0 ${CH} Z` };
	}
	const chartPeak = $derived(Math.max(1024, ...app.history.map((s) => Math.max(s.down, s.up))));
	const downCurve = $derived(buildCurve(app.history, (s) => s.down, chartPeak));
	const upCurve = $derived(buildCurve(app.history, (s) => s.up, chartPeak));
</script>

<div class="popover" bind:this={popover}>
	<header class="topbar">
		<span class="brand">{app.info.name || 'Waymark VPN'}</span>
		<button class="icon-btn close" onclick={() => api.hideTray()} aria-label="Close" title="Close (Esc)">
			<svg width="10" height="10" viewBox="0 0 10 10" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" aria-hidden="true"><path d="M1.5 1.5l7 7M8.5 1.5l-7 7" /></svg>
		</button>
	</header>

	{#if !app.loaded}
		<div class="skeleton" aria-hidden="true">
			<!-- Same order and heights as the loaded layout: hero, server picker, connection, traffic, mode -->
			<Skeleton height="115px" radius="12px" />
			<Skeleton height="29px" radius="8px" />
			<Skeleton height="36px" radius="12px" />
			<Skeleton height="129px" radius="12px" />
			<Skeleton height="31px" radius="10px" />
		</div>
	{:else}
		<!-- Hero Card matching HomePage (clean neutral surface + dotted world map) -->
		<section class="card hero {tone}" aria-label="VPN status">
			<svg class="hero-map" viewBox="0 0 260 120" fill="none" aria-hidden="true">
				<defs>
					<pattern id="tray-world-dots" width="7" height="7" patternUnits="userSpaceOnUse">
						<circle cx="1.8" cy="1.8" r="1.15" fill="currentColor" />
					</pattern>
					<mask id="tray-world-mask">
						<g fill="white">
							<path d="M116 14 C138 6, 174 8, 198 22 C216 32, 232 34, 244 48 C252 60, 242 78, 224 80 C206 82, 190 70, 174 72 C158 74, 148 92, 136 92 C124 92, 118 72, 114 54 C110 38, 108 20, 116 14 Z" />
							<path d="M206 88 C222 84, 242 90, 246 102 C248 112, 234 118, 218 116 C206 114, 198 104, 200 94 Z" />
						</g>
					</mask>
				</defs>
				<rect x="104" y="6" width="152" height="112" fill="url(#tray-world-dots)" mask="url(#tray-world-mask)" class="map-dots" />
				<path class="map-arc" d="M 134 56 Q 180 14 226 48" stroke-width="1.3" stroke-dasharray="3 3.5" />
				<circle class="map-node-halo" cx="226" cy="48" r="9" />
				<circle class="map-node" cx="226" cy="48" r="3" />
				<circle class="map-origin" cx="134" cy="56" r="2.2" />
			</svg>

			<div class="hero-top">
				<div class="mascot-wrap {tone}" aria-hidden="true">
					<Mascot {mood} size={48} />
				</div>
				<div class="hero-meta">
					<div class="status-group">
						<span class="dot {tone}" class:pulse={isConnecting || app.verifying || app.disconnecting} aria-hidden="true"></span>
						<h1 class="status-title {tone}">{statusText}</h1>
					</div>
					{#if app.activeProfile || app.auto.enabled || app.profiles.length}
						<div class="pill-row">
							{#if app.activeProfile || app.auto.enabled}
								<button
									class="ping {latencyTone(check)}"
									onclick={() => app.checkServer()}
									disabled={pinging || !app.activeProfile}
									title={app.connected ? 'Check that traffic flows through the tunnel' : 'Check that the server answers'}
								>
									<Icon name="bolt" size={10} /><span class="tabular">{check ? (pinging ? 'Pinging…' : latencyLabel(check)) : 'Test latency'}</span>
								</button>
							{/if}
							{#if app.profiles.length}
								<button
									type="button"
									class="speed-pill"
									class:active={speedView}
									aria-pressed={speedView}
									onclick={toggleSpeedView}
									title={speedView ? 'Back to server and mode controls' : 'Run a tunnel speed test'}
								>
									<Icon name="diagnostics" size={10} /><span>{speedView ? 'Controls' : 'Speed test'}</span>
								</button>
							{/if}
						</div>
					{/if}
				</div>
			</div>

			{#if sub}
				<p class="sub">{sub}</p>
			{/if}

			{#if app.profiles.length}
				<button
					class="power-btn {tone}"
					class:connected={app.connected && !app.tunnelDown && !app.disconnecting}
					disabled={app.disconnecting || (!app.busy && !app.activeProfile)}
					onclick={() => app.toggle()}
					aria-label={actionTitle}
					title={actionTitle}
					aria-busy={isConnecting || app.disconnecting}
				>
					{#if isConnecting}
						<span class="spinner" aria-hidden="true"></span>
					{:else}
						<svg class="power-icon" width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
							<path d="M12 2v10" />
							<path d="M18.4 6.6a9 9 0 1 1-12.8 0" />
						</svg>
					{/if}
					<span>{actionLabel}</span>
				</button>
			{/if}
		</section>

		{#if app.profiles.length}
			<div class="tray-stage">
				{#if !speedView}
					<div
						class="stage-pane"
						in:fly={{ x: -20, duration: reducedMotion ? 0 : 220, opacity: 0, easing: cubicOut }}
						out:fly={{ x: -20, duration: reducedMotion ? 0 : 170, opacity: 0, easing: cubicOut }}
					>
						{#snippet serverPicker()}
							<Select grow value={serverValue} options={serverOptions} label="Server" placeholder="No servers" onchange={(choice) => app.chooseServer(choice)} />
						{/snippet}
						{#if app.connected || !app.locked}
							<div class="pick" title={app.connected ? 'Switch server without disconnecting' : undefined}>{@render serverPicker()}</div>
						{/if}

						<section class="card info" aria-label="Connection">
							<span class="elapsed tabular" title="Time connected">{elapsed && app.connected ? elapsed : '--:--:--'}</span>
							<span class="ip" title="Exit IP">
								{#if !app.connected}
									<span class="none">Not connected</span>
								{:else if app.exitIp}
									<span class="ip-text"><Sensitive id={privacyKey.exitIp}><span class="mono tabular">{app.exitIp}</span></Sensitive></span>
									<PrivacyToggle id={privacyKey.exitIp} label="IP address" />
								{:else if app.tunnelDown}
									<span class="none">No IP</span>
								{:else}
									<Skeleton width="84px" height="14px" />
								{/if}
							</span>
						</section>

						<section class="card usage" aria-label="Live traffic">
							<div class="head">
								<h2 class="title">Live traffic</h2>
								<span class="today tabular" title="Total used today">Today: {#if usage.todayLoading}…{:else}{usage.today ? formatBytes(usage.today.up + usage.today.down) : '—'}{/if}</span>
							</div>
							<div class="speeds">
								<strong class="rate down tabular" title="Download">↓ {formatRate(app.traffic.down)}</strong>
								<strong class="rate up tabular" title="Upload">↑ {formatRate(app.traffic.up)}</strong>
							</div>
							{#if plan}<p class="plan" class:low={plan.low} title="What your provider reports for this server's subscription">{plan.text}</p>{/if}
							<div class="graph">
								<svg viewBox="0 0 {CW} {CH}" preserveAspectRatio="none" aria-hidden="true">
									<line x1="0" y1="27" x2={CW} y2="27" class="grid-line" />
									{#if app.connected && app.history.length > 1}
										<path d={downCurve.area} class="area-down" />
										<path d={upCurve.line} class="line-up" />
										<path d={downCurve.line} class="line-down" />
									{:else}
										<line x1="0" y1={CH - 3} x2={CW} y2={CH - 3} class="baseline" />
									{/if}
								</svg>
							</div>
						</section>

						<div class="mode" title={app.connected ? 'Disconnect to change mode' : undefined}>
							{#if modes.length > 1}<Segmented options={modes} value={app.mode} label="Mode" disabled={app.locked} onchange={(m) => app.setMode(m)} />{/if}
						</div>
						{#if app.busy}<p class="lock">Disconnect to change server or mode</p>{/if}
					</div>
				{:else}
					<section
						class="stage-pane card speed-panel"
						aria-label="Speed test"
						aria-live="polite"
						in:fly={{ x: 20, duration: reducedMotion ? 0 : 220, opacity: 0, easing: cubicOut }}
						out:fly={{ x: 20, duration: reducedMotion ? 0 : 170, opacity: 0, easing: cubicOut }}
					>
						<div class="speed-head">
							<div class="speed-head-left">
								<h2 class="title">Speed test</h2>
								<span class="phase-tag {speedTest.phase}" class:active={speedTest.testing}>{speedLabel}</span>
							</div>
							<button type="button" class="back-btn" onclick={closeSpeedView}>
								<span aria-hidden="true">←</span> Back
							</button>
						</div>

						{#if speedTest.testing}
							<div class="phase-track" aria-hidden="true">
								<div class="phase-fill {speedTest.phase}" style:width="{Math.round((speedTest.live?.progress ?? 0) * 100)}%"></div>
							</div>
						{/if}

						<div class="gauge-wrap">
							<SpeedGauge
								compact
								phase={speedTest.phase}
								mbps={speedTest.live?.mbps ?? 0}
								samples={speedTest.samples}
								pingMs={speedTest.live?.pingMs ?? speedTest.partial.ping}
								final={speedTest.result?.downMbps ?? null}
							/>
						</div>

						<div class="mini-stats">
							<div class="mini-stat" class:now={speedTest.live?.phase === 'ping'}>
								<span class="ms-label">Ping</span>
								<strong class="ms-val tabular" class:empty={speedTest.partial.ping === null}>
									{speedTest.partial.ping === null ? '—' : speedTest.partial.ping.toFixed(0)}<small> ms</small>
								</strong>
							</div>
							<div class="mini-stat down" class:now={speedTest.live?.phase === 'download'}>
								<span class="ms-label">Down</span>
								<strong class="ms-val tabular" class:empty={speedTest.partial.down === null}>
									{speedTest.partial.down === null ? '—' : speedTest.partial.down.toFixed(1)}<small> Mbps</small>
								</strong>
							</div>
							<div class="mini-stat up" class:now={speedTest.live?.phase === 'upload'}>
								<span class="ms-label">Up</span>
								<strong class="ms-val tabular" class:empty={speedTest.partial.up === null}>
									{speedTest.partial.up === null ? '—' : speedTest.partial.up.toFixed(1)}<small> Mbps</small>
								</strong>
							</div>
						</div>

						{#if speedTest.error}
							<p class="speed-err" role="alert">{speedTest.error}</p>
						{:else if !app.connected && !speedTest.testing}
							<p class="speed-note">Connect to the VPN to measure tunnel speed.</p>
						{/if}

						<div class="speed-actions">
							{#if speedTest.testing}
								<button type="button" class="speed-act" onclick={() => speedTest.cancel()}>Cancel</button>
							{:else if !app.connected}
								<button type="button" class="speed-act primary" disabled={app.busy || !app.activeProfile} onclick={() => app.toggle()}>
									Connect to test
								</button>
							{:else}
								<button type="button" class="speed-act primary" onclick={() => speedTest.start()}>
									{speedTest.result ? 'Test again' : 'Start test'}
								</button>
							{/if}
						</div>
					</section>
				{/if}
			</div>
		{:else}
			<button class="btn primary add" onclick={() => api.openMainWindow()}>Add a server…</button>
		{/if}
	{/if}

	<footer>
		<button class="foot-btn" onclick={() => api.openMainWindow()}>Open {app.info.name}</button>
		<button class="foot-btn quit" onclick={() => app.quit()}>Quit</button>
	</footer>
</div>

<style>
	:global(body) {
		background: transparent;
	}
	:global(:root[data-os='windows'] body) {
		background: var(--win-bg);
	}
	.popover {
		position: relative;
		display: flex;
		flex-direction: column;
		gap: 8px;
		padding: 9px 10px 6px;
		background: color-mix(in srgb, var(--dialog-bg) 94%, transparent);
		backdrop-filter: blur(24px);
		-webkit-backdrop-filter: blur(24px);
		border: 1px solid var(--hairline);
		border-radius: 13px;
		overflow: hidden;
		box-sizing: border-box;
	}
	:global(:root[data-os='windows']) .popover {
		border-radius: 0;
		background: var(--win-bg);
		backdrop-filter: none;
		-webkit-backdrop-filter: none;
	}
	.topbar {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 8px;
		padding: 0 2px;
	}
	.brand {
		font-size: 11px;
		font-weight: 700;
		letter-spacing: 0.06em;
		text-transform: uppercase;
		color: var(--fg-muted);
		white-space: nowrap;
		overflow: hidden;
		text-overflow: ellipsis;
	}
	.icon-btn {
		width: 22px;
		height: 22px;
		display: grid;
		place-items: center;
		border: 0;
		border-radius: 50%;
		background: none;
		color: var(--fg-muted);
		font-size: 12px;
		transition: background 0.14s, color 0.14s;
	}
	.icon-btn:hover {
		background: var(--hairline);
		color: var(--fg);
	}
	.popover > :global(*) {
		flex-shrink: 0;
	}
	.skeleton {
		display: grid;
		gap: 8px;
	}

	/* ---- Hero Card (clean neutral surface + dotted world map, NO green wash) ---- */
	.hero {
		--tone: var(--fg-muted);
		position: relative;
		overflow: hidden;
		display: flex;
		flex-direction: column;
		gap: 9px;
		padding: 11px 10px 10px;
		background: var(--surface-strong);
		border: 1px solid var(--hairline);
		transition: border-color 0.2s;
	}
	.hero.ok {
		--tone: var(--ok);
	}
	.hero.checking {
		--tone: var(--warn);
	}
	.hero.down {
		--tone: var(--danger);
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
		opacity: 0.4;
	}
	.hero-map .map-arc {
		stroke: var(--accent);
		stroke-opacity: 0.55;
	}
	.hero-map .map-node {
		fill: var(--accent);
	}
	.hero-map .map-node-halo {
		fill: color-mix(in srgb, var(--accent) 22%, transparent);
	}
	.hero-map .map-origin {
		fill: var(--fg-muted);
		opacity: 0.6;
	}
	.hero.ok .hero-map {
		color: color-mix(in srgb, var(--ok) 42%, var(--fg-muted));
	}
	.hero.ok .hero-map .map-arc {
		stroke: var(--ok);
		stroke-opacity: 0.7;
	}
	.hero.ok .hero-map .map-node {
		fill: var(--ok);
	}
	.hero.ok .hero-map .map-node-halo {
		fill: color-mix(in srgb, var(--ok) 26%, transparent);
	}
	.hero-top,
	.sub,
	.power-btn {
		position: relative;
		z-index: 1;
	}
	.hero-top {
		display: flex;
		align-items: center;
		gap: 8px;
	}
	.mascot-wrap {
		flex: none;
		display: grid;
		place-items: center;
		width: 48px;
		height: 48px;
		border-radius: 13px;
		background: radial-gradient(closest-side, color-mix(in srgb, var(--tone) 18%, transparent), transparent);
	}
	.hero-meta {
		display: flex;
		flex-direction: column;
		align-items: flex-start;
		gap: 5px;
		min-width: 0;
		flex: 1;
	}
	.status-group {
		display: flex;
		align-items: center;
		gap: 7px;
		min-width: 0;
		max-width: 100%;
	}
	.dot {
		flex: none;
		width: 8px;
		height: 8px;
		border-radius: 50%;
		background: var(--fg-muted);
		transition: background 0.2s, box-shadow 0.2s;
	}
	.dot.ok {
		background: var(--ok);
		box-shadow: 0 0 0 3px color-mix(in srgb, var(--ok) 22%, transparent);
	}
	.dot.checking {
		background: var(--warn);
		box-shadow: 0 0 0 3px color-mix(in srgb, var(--warn) 22%, transparent);
	}
	.dot.down {
		background: var(--danger);
		box-shadow: 0 0 0 3px color-mix(in srgb, var(--danger) 22%, transparent);
	}
	.dot.pulse {
		animation: dot-pulse 1.3s ease-in-out infinite;
	}
	.status-title {
		margin: 0;
		font-size: 14px;
		font-weight: 700;
		letter-spacing: -0.015em;
		color: var(--fg);
		white-space: nowrap;
		overflow: hidden;
		text-overflow: ellipsis;
	}
	.status-title.ok {
		color: var(--ok-text);
	}
	.status-title.checking {
		color: var(--warn);
	}
	.status-title.down {
		color: var(--danger);
	}
	.sub {
		margin: -3px 0 0;
		max-width: 100%;
		font-size: 11.5px;
		line-height: 1.35;
		color: var(--fg-muted);
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}
	.pill-row {
		display: flex;
		align-items: center;
		flex-wrap: nowrap;
		gap: 4px;
		max-width: 100%;
	}
	.ping,
	.speed-pill {
		flex: 0 1 auto;
		min-width: 0;
		display: inline-flex;
		align-items: center;
		gap: 3px;
		min-height: 21px;
		padding: 0 6px;
		border-radius: 999px;
		font-size: 10px;
		font-weight: 600;
		white-space: nowrap;
	}
	.ping span,
	.speed-pill span {
		overflow: hidden;
		text-overflow: ellipsis;
	}
	.ping {
		--c: var(--fg-muted);
		border: 1px solid color-mix(in srgb, var(--c) 30%, var(--hairline));
		background: color-mix(in srgb, var(--surface-strong) 88%, transparent);
		color: var(--c);
		transition: background 0.14s, border-color 0.14s;
	}
	.ping.ok {
		--c: var(--ok-text);
	}
	.ping.warn {
		--c: var(--warn);
	}
	.ping.bad {
		--c: var(--danger);
	}
	.ping:hover:not(:disabled) {
		border-color: var(--c);
	}
	.speed-pill {
		flex: none;
		border: 1px solid var(--hairline);
		background: color-mix(in srgb, var(--surface-strong) 88%, transparent);
		color: var(--fg-muted);
		transition: background 0.14s, border-color 0.14s, color 0.14s;
	}
	.speed-pill:hover {
		color: var(--fg);
		border-color: var(--accent);
	}
	.speed-pill.active {
		background: color-mix(in srgb, var(--accent) 16%, var(--surface-strong));
		border-color: color-mix(in srgb, var(--accent) 45%, var(--hairline));
		color: var(--accent);
	}
	.power-btn {
		display: flex;
		align-items: center;
		justify-content: center;
		gap: 7px;
		width: 100%;
		height: 35px;
		padding: 0 12px;
		border: 1px solid transparent;
		border-radius: 9px;
		background: var(--accent);
		color: #fff;
		font-size: 12.5px;
		font-weight: 600;
		letter-spacing: -0.01em;
		transition: background 0.15s, border-color 0.15s, color 0.15s, transform 0.1s;
	}
	.power-btn:hover:not(:disabled) {
		filter: brightness(1.06);
	}
	.power-btn:active:not(:disabled) {
		transform: scale(0.985);
	}
	.power-btn.connected {
		background: var(--surface);
		border-color: var(--hairline);
		color: var(--fg);
	}
	.power-btn.connected:hover:not(:disabled) {
		filter: none;
		background: color-mix(in srgb, var(--danger) 12%, var(--surface));
		border-color: color-mix(in srgb, var(--danger) 40%, transparent);
		color: var(--danger);
	}
	.power-btn.checking {
		background: color-mix(in srgb, var(--warn) 14%, var(--surface));
		border-color: color-mix(in srgb, var(--warn) 38%, transparent);
		color: var(--warn);
	}
	.power-btn.down {
		background: color-mix(in srgb, var(--danger) 14%, var(--surface));
		border-color: color-mix(in srgb, var(--danger) 38%, transparent);
		color: var(--danger);
	}
	.power-icon {
		flex: none;
	}
	.spinner {
		width: 13px;
		height: 13px;
		border-radius: 50%;
		border: 2px solid color-mix(in srgb, currentColor 28%, transparent);
		border-top-color: currentColor;
		animation: spin 0.75s linear infinite;
	}
	@keyframes spin {
		to {
			transform: rotate(360deg);
		}
	}
	@keyframes dot-pulse {
		50% {
			opacity: 0.4;
			transform: scale(0.88);
		}
	}

	.pick {
		display: flex;
	}
	.card {
		border: 1px solid var(--hairline);
		border-radius: 12px;
		background: var(--surface-strong);
	}
	.info {
		display: grid;
		grid-template-columns: auto minmax(0, 1fr);
		align-items: center;
		min-height: 34px;
	}
	.elapsed {
		padding: 0 10px;
		border-right: 1px solid var(--hairline);
		line-height: 34px;
		font-size: 12px;
		font-weight: 600;
		color: var(--fg);
	}
	.ip {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 6px;
		min-width: 0;
		padding: 0 6px 0 10px;
		font-size: 12px;
		color: var(--fg);
		user-select: text;
	}
	.ip .none {
		color: var(--fg-muted);
	}
	.ip-text {
		min-width: 0;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	/* ---- Live Traffic Card ---- */
	.usage {
		display: flex;
		flex-direction: column;
		gap: 6px;
		padding: 10px 11px;
	}
	.head {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 6px;
	}
	.title {
		margin: 0;
		font-size: 11px;
		font-weight: 600;
		color: var(--fg-muted);
	}
	.speeds {
		display: grid;
		grid-template-columns: 1fr 1fr;
		gap: 6px;
		white-space: nowrap;
	}
	.rate {
		font-size: 14px;
		font-weight: 700;
		letter-spacing: -0.015em;
	}
	.today {
		flex: none;
		padding: 2px 8px;
		border-radius: 999px;
		background: var(--surface);
		border: 1px solid var(--hairline);
		color: var(--fg);
		font-size: 11px;
		font-weight: 600;
	}
	.plan {
		margin: 0;
		font-size: 11px;
		color: var(--fg-muted);
		white-space: nowrap;
		overflow: hidden;
		text-overflow: ellipsis;
	}
	.plan.low {
		color: var(--warn);
		font-weight: 600;
	}
	.down {
		color: var(--down);
	}
	.up {
		color: var(--fg);
	}
	.graph {
		position: relative;
		width: 100%;
		height: 54px;
		border-radius: 8px;
		border: 1px solid var(--hairline);
		background: var(--surface);
		overflow: hidden;
	}
	.graph svg {
		position: absolute;
		inset: 0;
		width: 100%;
		height: 100%;
		display: block;
	}
	.grid-line {
		stroke: var(--hairline);
		stroke-width: 1;
		opacity: 0.6;
		vector-effect: non-scaling-stroke;
	}
	.area-down {
		fill: color-mix(in srgb, var(--down) 14%, transparent);
	}
	.line-down {
		fill: none;
		stroke: var(--down);
		stroke-width: 1.7;
		stroke-linecap: round;
		stroke-linejoin: round;
		vector-effect: non-scaling-stroke;
	}
	.line-up {
		fill: none;
		stroke: var(--up);
		stroke-width: 1.2;
		stroke-linecap: round;
		stroke-linejoin: round;
		vector-effect: non-scaling-stroke;
	}
	.baseline {
		stroke: var(--hairline);
		stroke-width: 1;
		vector-effect: non-scaling-stroke;
	}

	.mode {
		font-size: 12px;
	}
	.lock {
		margin: -2px 0 0;
		font-size: 11px;
		color: var(--fg-muted);
		text-align: center;
	}
	.tray-stage {
		display: grid;
		overflow: hidden;
	}
	.stage-pane {
		grid-area: 1 / 1;
		display: flex;
		flex-direction: column;
		gap: 8px;
		min-width: 0;
	}
	.speed-panel {
		padding: 9px 10px;
		gap: 6px;
	}
	.speed-head {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 6px;
	}
	.speed-head-left {
		display: flex;
		align-items: center;
		gap: 6px;
		min-width: 0;
	}
	.phase-tag {
		font-size: 10px;
		font-weight: 600;
		padding: 1px 7px;
		border-radius: 999px;
		border: 1px solid var(--hairline);
		background: var(--surface);
		color: var(--fg-muted);
	}
	.phase-tag.active {
		border-color: color-mix(in srgb, var(--accent) 45%, var(--hairline));
		color: var(--accent);
	}
	.phase-tag.done {
		border-color: color-mix(in srgb, var(--ok) 40%, var(--hairline));
		color: var(--ok-text);
	}
	.back-btn {
		display: inline-flex;
		align-items: center;
		gap: 4px;
		min-height: 22px;
		padding: 0 7px;
		border: 1px solid var(--hairline);
		border-radius: 6px;
		background: var(--surface);
		color: var(--fg-muted);
		font-size: 11px;
		font-weight: 500;
		transition: color 0.14s, border-color 0.14s;
	}
	.back-btn:hover {
		color: var(--fg);
		border-color: var(--accent);
	}
	.phase-track {
		height: 3px;
		border-radius: 2px;
		background: var(--hairline);
		overflow: hidden;
	}
	.phase-fill {
		height: 100%;
		border-radius: 2px;
		background: var(--down);
		transition: width 0.15s linear, background-color 0.25s;
	}
	.phase-fill.ping {
		background: var(--accent);
	}
	.phase-fill.upload {
		background: var(--up);
	}
	.gauge-wrap {
		display: grid;
		place-items: center;
		padding: 6px 6px 4px;
		border-radius: 9px;
		border: 1px solid var(--hairline);
		background: var(--surface);
	}
	.mini-stats {
		display: grid;
		grid-template-columns: repeat(3, minmax(0, 1fr));
		gap: 5px;
	}
	.mini-stat {
		display: grid;
		gap: 1px;
		padding: 6px 7px;
		border-radius: 8px;
		border: 1px solid var(--hairline);
		background: var(--surface);
		transition: border-color 0.2s;
	}
	.mini-stat.now {
		border-color: var(--accent);
	}
	.mini-stat.down.now {
		border-color: var(--down);
	}
	.mini-stat.up.now {
		border-color: var(--up);
	}
	.ms-label {
		font-size: 10px;
		font-weight: 500;
		color: var(--fg-muted);
	}
	.ms-val {
		display: inline-flex;
		align-items: baseline;
		gap: 2px;
		font-size: 12px;
		font-weight: 700;
		color: var(--fg);
		white-space: nowrap;
	}
	.mini-stat.down .ms-val:not(.empty) {
		color: var(--down);
	}
	.ms-val.empty {
		color: var(--fg-muted);
		font-weight: 500;
	}
	.ms-val small {
		font-size: 9.5px;
		font-weight: 500;
		color: var(--fg-muted);
	}
	.speed-err {
		margin: 0;
		padding: 6px 8px;
		border-radius: 7px;
		font-size: 11px;
		color: var(--danger);
		background: color-mix(in srgb, var(--danger) 10%, transparent);
	}
	.speed-note {
		margin: 0;
		font-size: 11px;
		color: var(--fg-muted);
		text-align: center;
	}
	.speed-actions {
		display: flex;
	}
	.speed-act {
		width: 100%;
		height: 28px;
		border: 1px solid var(--hairline);
		border-radius: 8px;
		background: var(--surface);
		color: var(--fg);
		font-size: 12px;
		font-weight: 600;
		transition: filter 0.14s, border-color 0.14s;
	}
	.speed-act:hover:not(:disabled) {
		border-color: var(--accent);
	}
	.speed-act.primary {
		background: var(--accent);
		border-color: var(--accent);
		color: #fff;
	}
	.speed-act.primary:hover:not(:disabled) {
		filter: brightness(1.06);
	}
	.add {
		min-height: 34px;
	}
	footer {
		display: flex;
		justify-content: space-between;
		border-top: 1px solid var(--hairline);
		padding-top: 5px;
	}
	.foot-btn {
		min-height: 24px;
		border: 0;
		background: none;
		padding: 3px 8px;
		border-radius: 6px;
		color: var(--accent);
		font-size: 12px;
		font-weight: 500;
	}
	.foot-btn:hover {
		background: var(--hairline);
	}
	.foot-btn.quit {
		color: var(--fg-muted);
	}
	.foot-btn.quit:hover {
		color: var(--danger);
	}
</style>
