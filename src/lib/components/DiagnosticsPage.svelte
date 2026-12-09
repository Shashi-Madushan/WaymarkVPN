<script lang="ts">
	import { platform } from '$lib/platform.svelte';
	import { onDestroy } from 'svelte';
	import { api, type Diagnostics, type IpInfo } from '$lib/api';
	import { app } from '$lib/app.svelte';
	import { core } from '$lib/core.svelte';
	import { feedback } from '$lib/feedback.svelte';
	import { SpeedTestController } from '$lib/speedTest.svelte';
	import HeaderActions from './HeaderActions.svelte';
	import Icon from './Icon.svelte';
	import Skeleton from './Skeleton.svelte';
	import SpeedGauge from './SpeedGauge.svelte';
	import ConfirmDialog from './ConfirmDialog.svelte';

	let result = $state<Diagnostics | null>(null);
	let checking = $state(false);
	let checkedAt = $state<Date | null>(null);
	const speedTest = new SpeedTestController();

	async function run() {
		checking = true;
		result = await api.runDiagnostics().catch((e) => (app.notify(String(e)), null));
		checking = false;
		checkedAt = new Date();
	}

	let exporting = $state(false);
	let repairAsk = $state(false);
	let repairing = $state(false);

	async function exportBundle() {
		exporting = true;
		try {
			const out = await api.exportDiagnostics();
			await navigator.clipboard.writeText(out.summary).catch(() => null);
			app.notify(`Saved ${out.path}. A short summary was copied.`, 'info');
		} catch (e) {
			app.notify(String(e));
		}
		exporting = false;
	}

	async function repair() {
		repairAsk = false;
		repairing = true;
		try {
			app.notify(await api.repairService(), 'info');
		} catch (e) {
			app.notify(String(e));
		}
		repairing = false;
	}

	onDestroy(() => speedTest.dispose());

	const place = (info: IpInfo | null) => (info ? [info.city, info.country].filter(Boolean).join(', ') : '');

	const verdict = $derived.by(() => {
		if (!result) return null;
		if (!app.connected) return { tone: 'idle', text: 'Not connected. Connect to compare the tunnel with your system route.' };
		if (!result.tunnel) return { tone: 'bad', text: 'The tunnel did not answer. Check the connection.' };
		if (app.status.mode === 'tun' && result.system && result.system.ip !== result.tunnel.ip) {
			return { tone: 'bad', text: 'Possible leak: your system route shows a different IP than the tunnel.' };
		}
		if (app.status.mode === 'proxy') {
			return { tone: 'idle', text: 'Proxy-only mode: only apps using the local proxy go through the VPN.' };
		}
		return { tone: 'ok', text: 'No IP leak detected. System traffic exits through the tunnel.' };
	});

	const routeMatch = $derived.by(() => {
		if (!result?.tunnel || !result?.system) return null;
		return result.tunnel.ip === result.system.ip ? 'match' : 'mismatch';
	});

	const speedLabel = $derived(
		{ idle: 'Ready', ping: 'Measuring ping…', download: 'Testing download…', upload: 'Testing upload…', done: 'Complete' }[speedTest.phase]
	);

	async function copyReport() {
		const errors = app.logs.filter((l) => l.level === 'error').slice(-8).map((l) => l.text);
		const s = speedTest.result;
		const lines = [
			`${app.info.name} diagnostics`,
			`State: ${app.status.state} (${app.status.mode})`,
			`Profile: ${app.activeProfile?.summary ?? 'none'}`,
			`Core: ${core.status?.active ? `${core.status.active.version} (${core.status.active.source})` : 'none'}`,
			`Tunnel IP: ${result?.tunnel?.ip ?? 'n/a'} ${place(result?.tunnel ?? null)}`,
			`System IP: ${result?.system?.ip ?? 'n/a'} ${place(result?.system ?? null)}`,
			`DNS resolver: ${result?.dns ? `${result.dns.ip} (${result.dns.geo})` : 'n/a'}`,
			s ? `Speed: ${s.downMbps.toFixed(1)} Mbps down, ${s.upMbps.toFixed(1)} Mbps up, ping ${s.pingMs.toFixed(0)} ms (jitter ${s.jitterMs.toFixed(0)} ms)` : '',
			'Recent errors (review before sharing):',
			...errors
		].filter(Boolean);
		await navigator.clipboard.writeText(lines.join('\n')).catch(() => null);
		app.notify('Diagnostics copied.', 'info');
	}
</script>

<HeaderActions>
	<button class="btn" onclick={copyReport}>Copy report</button>
	<button class="btn" disabled={exporting} onclick={exportBundle}>{exporting ? 'Exporting…' : 'Export diagnostics'}</button>
	{#if platform.info.rootService}<button class="btn" disabled={repairing || app.locked} onclick={() => (repairAsk = true)}>{repairing ? 'Repairing…' : 'Repair VPN service'}</button>{/if}
	{#if app.info.feedbackConfigured}<button class="btn" onclick={() => feedback.show('bug')}>Report a problem</button>{/if}
</HeaderActions>

<div class="page">
	<!-- Leak & Route Check Card -->
	<section class="card audit-hero {verdict?.tone ?? 'none'}" aria-live="polite">
		<div class="audit-head">
			<div class="audit-title-wrap">
				<span class="badge {verdict?.tone ?? 'none'}" aria-hidden="true">
					<Icon name="shield" size={20} />
				</span>
				<div class="audit-copy">
					<div class="headline-row">
						<span class="dot {verdict?.tone ?? 'none'}" class:pulse={checking} aria-hidden="true"></span>
						<h2 class="headline {verdict?.tone ?? 'none'}">
							{verdict ? { ok: 'No leaks detected', bad: 'Needs attention', idle: 'Check complete' }[verdict.tone] : 'Leak & route check'}
						</h2>
						{#if checkedAt}
							<span class="time-pill tabular">Last run {checkedAt.toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' })}</span>
						{/if}
					</div>
					<p class="audit-sub">{verdict?.text ?? 'Compare your tunnel IP, system route, and DNS resolver side by side.'}</p>
				</div>
			</div>

			<button type="button" class="btn primary run-btn" disabled={checking} onclick={run}>
				{#if checking}<span class="spinner" aria-hidden="true"></span>{/if}
				<span>{checking ? 'Checking…' : result ? 'Run again' : 'Run checks'}</span>
			</button>
		</div>

		<div class="route-grid">
			<div class="route-cell">
				<div class="cell-head">
					<span class="caption">Tunnel</span>
					<span class="cell-tag">{app.connected ? 'VPN' : 'Offline'}</span>
				</div>
				{#if checking}
					<Skeleton width="118px" height="17px" />
					<Skeleton width="86px" height="12px" />
				{:else if result}
					<strong class="mono cell-ip">{result.tunnel?.ip ?? '—'}</strong>
					<small class="cell-meta">{place(result.tunnel) || (app.connected ? 'Unknown location' : 'Not connected')}</small>
					{#if result.tunnel?.org}<small class="cell-org">{result.tunnel.org}</small>{/if}
				{:else}
					<strong class="mono cell-ip muted">—</strong>
					<small class="cell-meta">Exit seen through the tunnel</small>
				{/if}
			</div>

			<div class="route-cell">
				<div class="cell-head">
					<span class="caption">System route</span>
					{#if !checking && routeMatch === 'match'}
						<span class="cell-tag ok">Matches</span>
					{:else if !checking && routeMatch === 'mismatch'}
						<span class="cell-tag bad">Differs</span>
					{:else}
						<span class="cell-tag">Direct OS</span>
					{/if}
				</div>
				{#if checking}
					<Skeleton width="118px" height="17px" />
					<Skeleton width="86px" height="12px" />
				{:else if result}
					<strong class="mono cell-ip">{result.system?.ip ?? '—'}</strong>
					<small class="cell-meta">{place(result.system) || 'Unknown location'}</small>
					{#if result.system?.org}<small class="cell-org">{result.system.org}</small>{/if}
				{:else}
					<strong class="mono cell-ip muted">—</strong>
					<small class="cell-meta">Exit seen outside the proxy</small>
				{/if}
			</div>

			<div class="route-cell">
				<div class="cell-head">
					<span class="caption">DNS resolver</span>
					<span class="cell-tag">EDNS</span>
				</div>
				{#if checking}
					<Skeleton width="118px" height="17px" />
					<Skeleton width="86px" height="12px" />
				{:else if result}
					<strong class="mono cell-ip">{result.dns?.ip ?? '—'}</strong>
					<small class="cell-meta">{result.dns?.geo || 'Unknown location'}</small>
				{:else}
					<strong class="mono cell-ip muted">—</strong>
					<small class="cell-meta">Resolver answering lookups</small>
				{/if}
			</div>
		</div>

		{#if verdict && app.connected && app.status.mode === 'proxy' && platform.info.tun}
			<div class="remediation">
				<span>Want every app protected?</span>
				<button type="button" class="btn" onclick={() => app.setMode('tun')}>Switch to full system (TUN)</button>
			</div>
		{/if}
	</section>

	<!-- Speed Test Card -->
	<section class="card speed-card" aria-label="Speed test">
		<div class="speed-head">
			<div class="speed-title-block">
				<div class="speed-title-row">
					<h2 class="card-title">Speed test</h2>
					<span class="phase-pill {speedTest.phase}" class:active={speedTest.testing}>{speedLabel}</span>
				</div>
				<small>Measured through the tunnel with Cloudflare · ~8s each way (30–100 MB)</small>
			</div>

			{#if speedTest.testing}
				<button type="button" class="btn" onclick={() => speedTest.cancel()}>Cancel</button>
			{:else}
				<button type="button" class="btn primary" disabled={!app.connected} onclick={() => speedTest.start()}>
					{speedTest.result ? 'Test again' : 'Start test'}
				</button>
			{/if}
		</div>

		{#if speedTest.testing}
			<div class="phase-track" aria-hidden="true">
				<div class="phase-fill {speedTest.phase}" style:width="{Math.round((speedTest.live?.progress ?? 0) * 100)}%"></div>
			</div>
		{/if}

		<div class="speed-body">
			<div class="gauge-panel">
				<SpeedGauge
					phase={speedTest.phase}
					mbps={speedTest.live?.mbps ?? 0}
					samples={speedTest.samples}
					pingMs={speedTest.live?.pingMs ?? speedTest.partial.ping}
					final={speedTest.result?.downMbps ?? null}
				/>
			</div>

			<div class="metrics-panel" aria-live="polite">
				<div class="metric-card" class:now={speedTest.live?.phase === 'ping'}>
					<div class="metric-head">
						<span class="caption">Ping</span>
						<span class="metric-sub tabular">
							{speedTest.partial.jitter === null ? 'Jitter —' : `Jitter ${speedTest.partial.jitter.toFixed(0)} ms`}
						</span>
					</div>
					<strong class="metric-val tabular" class:empty={speedTest.partial.ping === null}>
						{speedTest.partial.ping === null ? '—' : speedTest.partial.ping.toFixed(0)}<small> ms</small>
					</strong>
				</div>

				<div class="metric-card down" class:now={speedTest.live?.phase === 'download'}>
					<div class="metric-head">
						<span class="caption">Download</span>
						{#if speedTest.live?.phase === 'download'}<span class="live-dot down" aria-hidden="true"></span>{/if}
					</div>
					<strong class="metric-val tabular" class:empty={speedTest.partial.down === null}>
						{speedTest.partial.down === null ? '—' : speedTest.partial.down.toFixed(1)}<small> Mbps</small>
					</strong>
				</div>

				<div class="metric-card up" class:now={speedTest.live?.phase === 'upload'}>
					<div class="metric-head">
						<span class="caption">Upload</span>
						{#if speedTest.live?.phase === 'upload'}<span class="live-dot up" aria-hidden="true"></span>{/if}
					</div>
					<strong class="metric-val tabular" class:empty={speedTest.partial.up === null}>
						{speedTest.partial.up === null ? '—' : speedTest.partial.up.toFixed(1)}<small> Mbps</small>
					</strong>
				</div>

				{#if speedTest.error}
					<p class="speed-error" role="alert">{speedTest.error}</p>
				{:else if !app.connected && !speedTest.testing}
					<div class="hint">
						<small>Connect to the VPN to measure tunnel speed.</small>
						<button type="button" class="btn" disabled={app.busy || !app.activeProfile} onclick={() => app.toggle()}>Connect</button>
					</div>
				{/if}
			</div>
		</div>
	</section>
</div>

<ConfirmDialog
	open={repairAsk}
	title="Repair the VPN service?"
	message="This installs the VPN service again and clears leftovers of an interrupted connection. {platform.isWindows ? 'Windows asks for administrator permission once.' : 'macOS asks for your password once.'} Your servers and settings are not touched."
	confirmLabel="Repair"
	onconfirm={repair}
	onclose={() => (repairAsk = false)}
/>

<style>
	.page {
		container-type: inline-size;
		display: flex;
		flex-direction: column;
		gap: 14px;
	}
	small {
		color: var(--fg-muted);
	}

	/* ---- Audit Hero Card ---- */
	.audit-hero {
		display: flex;
		flex-direction: column;
		gap: 14px;
		padding: 18px 20px;
		background: var(--surface-strong);
		transition: border-color 0.2s;
	}
	.audit-hero.bad {
		border-color: color-mix(in srgb, var(--danger) 40%, var(--hairline));
	}
	.audit-head {
		display: flex;
		align-items: center;
		justify-content: space-between;
		flex-wrap: wrap;
		gap: 12px 16px;
	}
	.audit-title-wrap {
		display: flex;
		align-items: center;
		gap: 13px;
		min-width: 0;
		flex: 1;
	}
	.badge {
		--tone: var(--fg-muted);
		flex: none;
		display: grid;
		place-items: center;
		width: 44px;
		height: 44px;
		border-radius: 13px;
		border: 1px solid var(--hairline);
		background: radial-gradient(closest-side, color-mix(in srgb, var(--tone) 18%, transparent), transparent), var(--surface);
		color: var(--tone);
	}
	.badge.ok {
		--tone: var(--ok-text);
	}
	.badge.bad {
		--tone: var(--danger);
	}
	.badge.idle {
		--tone: var(--accent);
	}
	.audit-copy {
		display: grid;
		gap: 3px;
		min-width: 0;
	}
	.headline-row {
		display: flex;
		align-items: center;
		flex-wrap: wrap;
		gap: 8px;
	}
	.dot {
		flex: none;
		width: 8px;
		height: 8px;
		border-radius: 50%;
		background: var(--fg-muted);
	}
	.dot.ok {
		background: var(--ok);
		box-shadow: 0 0 0 3px color-mix(in srgb, var(--ok) 22%, transparent);
	}
	.dot.bad {
		background: var(--danger);
		box-shadow: 0 0 0 3px color-mix(in srgb, var(--danger) 22%, transparent);
	}
	.dot.idle {
		background: var(--accent);
		box-shadow: 0 0 0 3px color-mix(in srgb, var(--accent) 22%, transparent);
	}
	.dot.pulse {
		animation: dot-pulse 1.2s ease-in-out infinite;
	}
	@keyframes dot-pulse {
		50% {
			opacity: 0.4;
			transform: scale(0.88);
		}
	}
	.headline {
		margin: 0;
		font-size: 16px;
		font-weight: 650;
		letter-spacing: -0.015em;
		color: var(--fg);
	}
	.headline.ok {
		color: var(--ok-text);
	}
	.headline.bad {
		color: var(--danger);
	}
	.time-pill {
		font-size: 11px;
		font-weight: 500;
		padding: 1px 8px;
		border-radius: 999px;
		border: 1px solid var(--hairline);
		background: var(--surface);
		color: var(--fg-muted);
	}
	.audit-sub {
		margin: 0;
		font-size: 12.5px;
		color: var(--fg-muted);
	}
	.run-btn {
		gap: 7px;
	}
	.spinner {
		width: 12px;
		height: 12px;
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

	/* ---- Route Comparison Strip ---- */
	.route-grid {
		display: grid;
		grid-template-columns: repeat(3, minmax(0, 1fr));
		gap: 10px;
	}
	.route-cell {
		display: grid;
		gap: 4px;
		align-content: start;
		padding: 11px 13px;
		border-radius: 10px;
		border: 1px solid var(--hairline);
		background: var(--surface);
	}
	.cell-head {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 6px;
	}
	.cell-tag {
		font-size: 10.5px;
		font-weight: 600;
		padding: 1px 7px;
		border-radius: 999px;
		border: 1px solid var(--hairline);
		color: var(--fg-muted);
		background: var(--surface-strong);
	}
	.cell-tag.ok {
		color: var(--ok-text);
		border-color: color-mix(in srgb, var(--ok) 35%, var(--hairline));
	}
	.cell-tag.bad {
		color: var(--danger);
		border-color: color-mix(in srgb, var(--danger) 40%, var(--hairline));
	}
	.cell-ip {
		font-size: 14.5px;
		font-weight: 650;
		color: var(--fg);
		user-select: text;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}
	.cell-ip.muted {
		color: var(--fg-muted);
		font-weight: 500;
	}
	.cell-meta,
	.cell-org {
		font-size: 11.5px;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}
	.remediation {
		display: flex;
		align-items: center;
		justify-content: space-between;
		flex-wrap: wrap;
		gap: 8px;
		padding-top: 12px;
		border-top: 1px solid var(--hairline);
		color: var(--fg-muted);
		font-size: 12.5px;
	}

	/* ---- Speed Test Bento Card ---- */
	.speed-card {
		display: flex;
		flex-direction: column;
		gap: 14px;
		padding: 18px 20px;
		background: var(--surface-strong);
	}
	.speed-head {
		display: flex;
		align-items: center;
		justify-content: space-between;
		flex-wrap: wrap;
		gap: 10px 16px;
	}
	.speed-title-block {
		display: grid;
		gap: 2px;
		min-width: 0;
		flex: 1;
	}
	.speed-title-row {
		display: flex;
		align-items: center;
		gap: 8px;
	}
	.card-title {
		margin: 0;
		font-size: 15px;
		font-weight: 650;
		letter-spacing: -0.01em;
		color: var(--fg);
	}
	.phase-pill {
		font-size: 11px;
		font-weight: 600;
		padding: 1px 8px;
		border-radius: 999px;
		border: 1px solid var(--hairline);
		background: var(--surface);
		color: var(--fg-muted);
	}
	.phase-pill.active {
		border-color: color-mix(in srgb, var(--accent) 45%, var(--hairline));
		color: var(--accent);
	}
	.phase-pill.done {
		border-color: color-mix(in srgb, var(--ok) 40%, var(--hairline));
		color: var(--ok-text);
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
	.speed-body {
		display: grid;
		grid-template-columns: minmax(220px, 1.05fr) minmax(220px, 0.95fr);
		gap: 14px;
		align-items: stretch;
	}
	.gauge-panel {
		display: grid;
		place-items: center;
		padding: 14px 16px;
		border-radius: 12px;
		border: 1px solid var(--hairline);
		background: var(--surface);
	}
	.metrics-panel {
		display: flex;
		flex-direction: column;
		gap: 10px;
	}
	.metric-card {
		flex: 1;
		display: flex;
		flex-direction: column;
		justify-content: center;
		gap: 4px;
		padding: 12px 15px;
		border-radius: 12px;
		border: 1px solid var(--hairline);
		background: var(--surface);
		transition: border-color 0.2s, background-color 0.2s;
	}
	.metric-card.now {
		border-color: var(--accent);
		background: color-mix(in srgb, var(--accent) 6%, var(--surface));
	}
	.metric-card.down.now {
		border-color: var(--down);
		background: color-mix(in srgb, var(--down) 7%, var(--surface));
	}
	.metric-card.up.now {
		border-color: var(--up);
		background: color-mix(in srgb, var(--up) 7%, var(--surface));
	}
	.metric-head {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 8px;
	}
	.metric-sub {
		font-size: 11px;
		color: var(--fg-muted);
	}
	.live-dot {
		width: 7px;
		height: 7px;
		border-radius: 50%;
		background: var(--accent);
		animation: dot-pulse 1.1s ease-in-out infinite;
	}
	.live-dot.down {
		background: var(--down);
	}
	.live-dot.up {
		background: var(--up);
	}
	.metric-val {
		display: inline-flex;
		align-items: baseline;
		gap: 3px;
		font-size: 24px;
		font-weight: 700;
		letter-spacing: -0.025em;
		line-height: 1.1;
		color: var(--fg);
	}
	.metric-card.down .metric-val:not(.empty) {
		color: var(--down);
	}
	.metric-val.empty {
		color: var(--fg-muted);
		font-weight: 600;
	}
	.metric-val small {
		font-size: 12px;
		font-weight: 500;
		color: var(--fg-muted);
	}
	.hint {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 10px;
		padding: 10px 12px;
		border-radius: 10px;
		border: 1px solid var(--hairline);
		background: var(--surface);
	}
	.speed-error {
		margin: 0;
		padding: 9px 12px;
		border-radius: 10px;
		font-size: 12px;
		color: var(--danger);
		border: 1px solid color-mix(in srgb, var(--danger) 30%, transparent);
		background: color-mix(in srgb, var(--danger) 10%, transparent);
	}

	@container (max-width: 640px) {
		.route-grid,
		.speed-body {
			grid-template-columns: 1fr;
		}
	}
</style>
