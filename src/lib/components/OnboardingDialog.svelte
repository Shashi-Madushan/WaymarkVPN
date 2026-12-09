<script lang="ts">
	import { platform } from '$lib/platform.svelte';
	import { app } from '$lib/app.svelte';
	import { core } from '$lib/core.svelte';
	import { onboarding } from '$lib/onboarding.svelte';
	import Dialog from './Dialog.svelte';
	import PoweredBy from './PoweredBy.svelte';
	import Icon from './Icon.svelte';
	import Mascot from './Mascot.svelte';
	import AppIcon from './AppIcon.svelte';
	import CapBar from './CapBar.svelte';
	import ProgressBar from './ProgressBar.svelte';
	import Segmented from './Segmented.svelte';
	import Select from './Select.svelte';
	import { installedApps } from './AppPicker.svelte';
	import { importMessage } from '$lib/format';
	import type { InstalledApp, RouteAction } from '$lib/api';
	import type { Page } from './Sidebar.svelte';

	let { onnavigate }: { onnavigate: (page: Page) => void } = $props();

	const STEPS = [
		{ id: 'welcome', label: 'Welcome' },
		{ id: 'setup', label: 'Setup' },
		{ id: 'explore', label: 'Explore' },
		{ id: 'ready', label: 'Ready' }
	] as const;

	type FeatureTab = 'mascot' | 'tray' | 'usage' | 'routing' | 'apps';
	const FEATURE_TABS: { id: FeatureTab; label: string; caption: string }[] = [
		{
			id: 'mascot',
			label: 'Mascot',
			caption: 'Tap the mascot on Home or in the menu bar to connect. Green appears only after real traffic flows through the tunnel.'
		},
		{
			id: 'tray',
			label: 'Menu bar',
			caption: `Switch servers without dropping, check latency, and watch live traffic directly from the ${platform.trayName} popover.`
		},
		{
			id: 'usage',
			label: 'Usage',
			caption: 'Home shows today’s per-app usage ring alongside live speeds. Open Data usage for monthly trends and CSV export.'
		},
		{
			id: 'routing',
			label: 'Routing',
			caption: 'Route sites through the VPN, direct, or block them—using your own rules or ready-made country and ad lists.'
		},
		{
			id: 'apps',
			label: 'Apps & Caps',
			caption: `Pick VPN, Direct, or Block per installed app and set daily, weekly, or monthly data caps with one-click blocking.`
		}
	];

	let step = $state(0);
	let featureTab = $state<FeatureTab>('mascot');

	// Server import state (Step 2)
	let pasted = $state('');
	let adding = $state(false);
	let addError = $state<string | null>(null);
	const trimmedPaste = $derived(pasted.trim());
	const isSubscription = $derived(/^https?:\/\/\S+$/i.test(trimmedPaste));
	const detectedFormat = $derived.by(() => {
		if (!trimmedPaste) return null;
		if (isSubscription) return 'Subscription';
		const m = trimmedPaste.match(/^([a-z0-9]+):\/\//i);
		if (m) return m[1].toUpperCase();
		if (/\[Interface\]/i.test(trimmedPaste)) return 'WireGuard';
		return 'Config';
	});

	async function addServer() {
		if (!trimmedPaste || adding) return;
		adding = true;
		addError = null;
		if (isSubscription) {
			addError = await app.addSubscription('My subscription', trimmedPaste, { userAgent: null, sendDeviceId: false });
		} else {
			const { summary, error } = await app.importText(pasted);
			addError = error;
			if (summary) app.notify(importMessage(summary), 'info');
		}
		adding = false;
		if (!addError) pasted = '';
	}

	// Sample installed apps for the Apps & Caps explorer tab
	const FALLBACK_APPS: InstalledApp[] = $derived(
		(platform.isWindows ? ['Microsoft Edge', 'Google Chrome', 'Slack'] : ['Safari', 'Mail', 'Notes']).map((name) => ({
			name,
			path: platform.isWindows ? `C:\\Program Files\\${name}` : `/Applications/${name}.app`,
			bundleId: null
		}))
	);
	const PREFERRED = $derived(
		platform.isWindows
			? ['Microsoft Edge', 'Google Chrome', 'Mozilla Firefox', 'Slack', 'Discord', 'Visual Studio Code', 'Spotify', 'Telegram']
			: ['Safari', 'Mail', 'Notes', 'Messages', 'Calendar', 'Maps', 'Music', 'Photos']
	);
	let sample = $state<InstalledApp[]>([]);
	const demoApps = $derived(sample.length === 3 ? sample : FALLBACK_APPS);

	$effect(() => {
		if (!onboarding.open) return;
		installedApps().then((list) => {
			const known = PREFERRED.map((name) => list.find((a) => a.name === name)).filter((a): a is InstalledApp => !!a);
			const rest = list.filter((a) => !known.includes(a));
			sample = [...known, ...rest].slice(0, 3);
		});
	});

	const appChoices: { value: RouteAction; label: string }[] = [
		{ value: 'proxy', label: 'VPN' },
		{ value: 'direct', label: 'Direct' },
		{ value: 'block', label: 'Block' }
	];
	let demoAppChoices = $state<RouteAction[]>(['proxy', 'direct', 'block']);
	const ruleActions: { value: RouteAction; label: string }[] = [
		{ value: 'proxy', label: 'VPN' },
		{ value: 'direct', label: 'Direct' },
		{ value: 'block', label: 'Block' }
	];
	let demoRules = $state<{ value: string; action: RouteAction }[]>([
		{ value: 'netflix.com', action: 'direct' },
		{ value: 'company.internal', action: 'proxy' },
		{ value: 'ads.example.com', action: 'block' }
	]);

	const modes = $derived(
		[
			{ value: 'tun' as const, label: 'Full System (TUN)' },
			{ value: 'proxy' as const, label: 'Proxy Only' }
		].filter((m) => m.value !== 'tun' || platform.info.tun)
	);

	const hasServer = $derived(app.profiles.length > 0);
	const setupDoneCount = $derived((!core.missing ? 1 : 0) + (hasServer ? 1 : 0) + 1);
	const hotkey = $derived(app.reliability.hotkey && app.hotkey ? platform.shortcut(app.hotkey) : '');
	const activeFeature = $derived(FEATURE_TABS.find((t) => t.id === featureTab) ?? FEATURE_TABS[0]);

	$effect(() => {
		if (onboarding.open) {
			step = 0;
			featureTab = 'mascot';
		}
	});

	const last = STEPS.length - 1;
	const next = () => (step = Math.min(last, step + 1));
	const back = () => (step = Math.max(0, step - 1));

	function finish() {
		if (!hasServer) onnavigate('profiles');
		onboarding.finish();
	}

	function primary() {
		if (step < last) return next();
		finish();
	}

	function installEngineAndClose() {
		core.promptInstall = true;
		onboarding.finish();
	}

	function onkeydown(e: KeyboardEvent) {
		if (!onboarding.open || e.metaKey || e.ctrlKey || e.altKey) return;
		const tag = (e.target as HTMLElement)?.tagName;
		if (tag === 'INPUT' || tag === 'TEXTAREA') return;
		if (e.key === 'ArrowRight') (e.preventDefault(), next());
		if (e.key === 'ArrowLeft') (e.preventDefault(), back());
	}

	const DEMO_R = 36;
	const DEMO_C = 2 * Math.PI * DEMO_R;
</script>

<svelte:window {onkeydown} />

<Dialog open={onboarding.open} title="Setup guide" width={620} bare onclose={() => onboarding.finish()}>
	<div class="shell">
		<!-- Top Compact 4-Step Stepper -->
		<header class="stepper" role="tablist" aria-label="Setup steps">
			{#each STEPS as s, i (s.id)}
				<button
					type="button"
					role="tab"
					class="step-pill"
					class:active={step === i}
					class:done={i < step}
					aria-selected={step === i}
					onclick={() => (step = i)}
				>
					<span class="step-num">
						{#if i < step}
							<svg width="10" height="10" viewBox="0 0 12 12" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"><path d="M2 6.2l2.6 2.6L10 3.2" /></svg>
						{:else}
							{i + 1}
						{/if}
					</span>
					<span>{s.label}</span>
				</button>
				{#if i < last}
					<span class="step-line" class:filled={i < step} aria-hidden="true"></span>
				{/if}
			{/each}
		</header>

		<!-- Fixed-Height Body (ZERO vertical jumping between steps!) -->
		<div class="stage-body">
			{#key step}
				<div class="step-view">
					{#if step === 0}
						<!-- STEP 1: WELCOME -->
						<div class="welcome-view">
							<div class="welcome-halo">
								<Mascot mood="happy" size={102} />
							</div>
							<h1>Welcome to {app.info.name || 'Waymark VPN'}</h1>
							<p class="lead">
								A clean, native sing-box manager for your {platform.device}. Connect in one click, control every app, and see exactly where your traffic goes.
							</p>
							<div class="pillars">
								<div class="pillar">
									<strong>9 protocols</strong>
									<span>VLESS to WireGuard</span>
								</div>
								<div class="pillar">
									<strong>Per-app control</strong>
									<span>Split tunnel &amp; caps</span>
								</div>
								<div class="pillar">
									<strong>Zero telemetry</strong>
									<span>Stored strictly local</span>
								</div>
							</div>
							<div class="welcome-brand"><PoweredBy align="center" /></div>
						</div>
					{:else if step === 1}
						<!-- STEP 2: ALL-IN-ONE INTERACTIVE SETUP CHECKLIST -->
						<div class="setup-view">
							<div class="view-head">
								<h2>Get connected in 3 quick steps</h2>
								<span class="setup-count tabular">{setupDoneCount}/3 ready</span>
							</div>

							<div class="setup-list">
								<!-- 1. Engine -->
								<div class="setup-row" class:done={!core.missing}>
									<span class="row-badge" class:ok={!core.missing}>
										{#if !core.missing}✓{:else}1{/if}
									</span>
									<div class="row-main">
										<div class="row-title">
											<strong>{core.coreName || 'sing-box'} engine</strong>
											{#if !core.missing}
												<span class="tag ok">Ready{core.activeVersion ? ` · v${core.activeVersion}` : ''}</span>
											{:else if core.installing}
												<span class="tag info">Downloading{core.percent !== null ? ` ${Math.round(core.percent)}%` : '…'}</span>
											{:else}
												<span class="tag">Required once</span>
											{/if}
										</div>
										<p class="row-sub">Official release, SHA-256 verified before use.</p>
										{#if core.installing}
											<div class="row-bar"><ProgressBar value={core.percent} label="Engine download" /></div>
										{:else if core.failure}
											<p class="row-err">{core.failure}</p>
										{/if}
									</div>
									{#if core.missing && !core.installing}
										<button type="button" class="btn primary" onclick={() => core.installBackground()}>Install</button>
									{/if}
								</div>

								<!-- 2. Server or Subscription -->
								<div class="setup-row" class:done={hasServer}>
									<span class="row-badge" class:ok={hasServer}>
										{#if hasServer}✓{:else}2{/if}
									</span>
									<div class="row-main">
										<div class="row-title">
											<strong>Server or subscription</strong>
											{#if hasServer}
												<span class="tag ok">{app.profiles.length} saved</span>
											{:else if detectedFormat}
												<span class="tag info">{detectedFormat}</span>
											{/if}
										</div>
										<div class="inline-import">
											<input
												type="text"
												class="input mono"
												bind:value={pasted}
												spellcheck="false"
												placeholder="Paste vless://, wireguard://, or subscription URL…"
												aria-label="Server link or subscription URL"
												onkeydown={(e) => e.key === 'Enter' && addServer()}
											/>
											<button type="button" class="btn primary" disabled={!trimmedPaste || adding} onclick={addServer}>
												{adding ? 'Adding…' : isSubscription ? 'Add' : 'Import'}
											</button>
										</div>
										{#if addError}<p class="row-err" role="alert">{addError}</p>{/if}
									</div>
								</div>

								<!-- 3. Connection Mode -->
								<div class="setup-row done">
									<span class="row-badge ok">✓</span>
									<div class="row-main">
										<div class="row-title">
											<strong>Connection mode</strong>
											{#if modes.length > 1}
												<div class="inline-seg">
													<Segmented options={modes} value={app.mode} label="Connection mode" disabled={app.locked} onchange={(m) => app.setMode(m)} />
												</div>
											{/if}
										</div>
										<p class="row-sub">
											{app.mode === 'tun'
												? `Full System routes every app (asks for ${platform.isWindows ? 'administrator permission' : 'your password'} once).`
												: 'Proxy Only protects apps pointed at the local proxy.'}
										</p>
									</div>
								</div>
							</div>
						</div>
					{:else if step === 2}
						<!-- STEP 3: INTERACTIVE FEATURE EXPLORER (5 TABS IN ONE SCREEN!) -->
						<div class="explore-view">
							<div class="tab-strip" role="tablist" aria-label="Waymark VPN features">
								{#each FEATURE_TABS as t (t.id)}
									<button
										type="button"
										role="tab"
										class="tab-btn"
										class:active={featureTab === t.id}
										aria-selected={featureTab === t.id}
										onclick={() => (featureTab = t.id)}
									>
										{t.label}
									</button>
								{/each}
							</div>

							<div class="explorer-canvas">
								{#key featureTab}
									<div class="explorer-inner">
										{#if featureTab === 'mascot'}
											<div class="exp-moods">
												<div class="mood-tile"><Mascot mood="sleep" size={64} /><b>Off</b><small>Tap to connect</small></div>
												<div class="mood-tile"><Mascot mood="busy" size={64} /><b class="warn">Checking</b><small>Verifying tunnel</small></div>
												<div class="mood-tile"><Mascot mood="happy" size={64} /><b class="ok">Protected</b><small>Traffic flowing</small></div>
												<div class="mood-tile"><Mascot mood="worried" size={64} /><b class="bad">No internet</b><small>One-click fix</small></div>
											</div>
										{:else if featureTab === 'tray'}
											<div class="exp-tray">
												<div class="mini-menubar">
													<svg viewBox="0 0 24 24" width="12" height="12" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round" aria-hidden="true"><path d="M12 3v8" /><path d="M6.6 6.6a8 8 0 1 0 10.8 0" /></svg>
													{#if platform.info.speedInTray}<span class="mono">↓ 2.3 MB/s · ↑ 178 KB/s</span>{/if}
												</div>
												<div class="mini-popover">
													<div class="mp-top">
														<Mascot mood="happy" size={44} />
														<div>
															<strong class="ok">Protected</strong>
															<span class="mp-ping"><Icon name="bolt" size={10} /> 38 ms · Frankfurt</span>
														</div>
													</div>
													<div class="mp-speeds tabular">
														<span><small>Download</small><b class="down">2.3 MB/s</b></span>
														<span><small>Upload</small><b>178 KB/s</b></span>
													</div>
												</div>
											</div>
										{:else if featureTab === 'usage'}
											<div class="exp-usage">
												<div class="ring-box">
													<svg viewBox="0 0 92 92" width="92" height="92" aria-hidden="true">
														<circle cx="46" cy="46" r={DEMO_R} fill="none" stroke="var(--hairline)" stroke-width="9" />
														<circle cx="46" cy="46" r={DEMO_R} fill="none" stroke="#0a84ff" stroke-width="9" stroke-dasharray="{DEMO_C * 0.52} {DEMO_C}" transform="rotate(-90 46 46)" />
														<circle cx="46" cy="46" r={DEMO_R} fill="none" stroke="#28b463" stroke-width="9" stroke-dasharray="{DEMO_C * 0.26} {DEMO_C}" stroke-dashoffset={-DEMO_C * 0.54} transform="rotate(-90 46 46)" />
														<circle cx="46" cy="46" r={DEMO_R} fill="none" stroke="#7c6cff" stroke-width="9" stroke-dasharray="{DEMO_C * 0.16} {DEMO_C}" stroke-dashoffset={-DEMO_C * 0.82} transform="rotate(-90 46 46)" />
													</svg>
													<div class="ring-mid tabular"><strong>9.5 GB</strong><span>today</span></div>
												</div>
												<div class="ring-leg">
													<div><i style="background:#0a84ff"></i><span>{platform.isMac ? 'Safari' : 'Edge'}</span><b>5.4 GB</b></div>
													<div><i style="background:#28b463"></i><span>Slack</span><b>2.5 GB</b></div>
													<div><i style="background:#7c6cff"></i><span>Spotify</span><b>1.6 GB</b></div>
												</div>
											</div>
										{:else if featureTab === 'routing'}
											<div class="exp-rules">
												{#each demoRules as rule, i (rule.value)}
													<div class="rule-row">
														<span class="rule-idx">{i + 1}</span>
														<span class="mono grow">{rule.value}</span>
														<Select bind:value={rule.action} label="Action for {rule.value}" options={ruleActions} />
													</div>
												{/each}
											</div>
										{:else}
											<div class="exp-apps">
												{#each demoApps.slice(0, 2) as a, i (a.path)}
													<div class="app-row">
														<AppIcon path={a.path} name={a.name} />
														<span class="grow app-name">{a.name}</span>
														<Segmented options={appChoices} value={demoAppChoices[i]} label="Route for {a.name}" onchange={(v) => (demoAppChoices[i] = v)} />
													</div>
												{/each}
												<div class="cap-preview">
													<div class="cap-top">
														<span>{demoApps[0].name} daily cap</span>
														<span class="tabular cap-warn">1.6 / 2.0 GB · 80%</span>
													</div>
													<CapBar percent={80} tone="warn" label="Daily cap" height={6} />
												</div>
											</div>
										{/if}
									</div>
								{/key}
							</div>

							<p class="explore-caption">{activeFeature.caption}</p>
						</div>
					{:else}
						<!-- STEP 4: ALL SET -->
						<div class="ready-view">
							<div class="welcome-halo">
								<Mascot mood="happy" size={86} />
							</div>
							<h2>You’re all set</h2>
							<p class="lead">Everything stays locally on your {platform.device}. You can reopen this guide anytime from Settings.</p>

							<div class="summary-grid">
								<div class="summary-item">
									<span class="s-label">Engine</span>
									<span class="state" class:ok={!core.missing} class:bad={core.missing}>{core.missing ? 'Not installed' : 'Ready'}</span>
								</div>
								<div class="summary-item">
									<span class="s-label">Servers</span>
									<span class="state" class:ok={hasServer} class:warn={!hasServer}>{hasServer ? `${app.profiles.length} added` : 'None yet'}</span>
								</div>
								<div class="summary-item">
									<span class="s-label">Mode</span>
									<span class="state info">{app.mode === 'tun' ? 'Full System' : 'Proxy Only'}</span>
								</div>
							</div>

							{#if core.missing}
								<button type="button" class="btn" onclick={installEngineAndClose}>Download engine now</button>
							{:else if hotkey}
								<p class="hotkey-tip">Tip: press <kbd>{hotkey}</kbd> anywhere to toggle the VPN.</p>
							{/if}
						</div>
					{/if}
				</div>
			{/key}
		</div>

		<!-- Locked Bottom Footer -->
		<footer class="foot">
			{#if step < last}
				<button type="button" class="linkbtn skip" onclick={() => onboarding.finish()}>Skip</button>
			{:else}
				<span></span>
			{/if}
			<div class="foot-right">
				{#if step > 0}
					<button type="button" class="btn" onclick={back}>Back</button>
				{/if}
				<button type="button" class="btn primary" onclick={primary}>
					{step < last ? 'Continue' : hasServer ? `Open ${app.info.name || 'Waymark'}` : 'Add a server'}
				</button>
			</div>
		</footer>
	</div>
</Dialog>

<style>
	/* ---- Fixed-Height Shell (Zero layout shift between steps!) ---- */
	.shell {
		display: flex;
		flex-direction: column;
		height: 472px;
		max-height: calc(100vh - 64px);
		overflow: hidden;
	}

	/* ---- Top 4-Step Stepper ---- */
	.stepper {
		flex: none;
		display: flex;
		align-items: center;
		gap: 8px;
		padding: 16px 46px 14px 22px;
		border-bottom: 1px solid var(--hairline);
		background: color-mix(in srgb, var(--surface) 60%, transparent);
	}
	.step-pill {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		padding: 3px 6px;
		border: 0;
		border-radius: 999px;
		background: none;
		font-size: 12px;
		font-weight: 500;
		color: var(--fg-muted);
		white-space: nowrap;
		transition: color 0.15s;
	}
	.step-pill:hover {
		color: var(--fg);
	}
	.step-pill.active {
		color: var(--fg);
		font-weight: 650;
	}
	.step-num {
		width: 19px;
		height: 19px;
		border-radius: 50%;
		display: grid;
		place-items: center;
		font-size: 10.5px;
		font-weight: 700;
		background: var(--hairline);
		color: var(--fg-muted);
		transition: background 0.15s, color 0.15s;
	}
	.step-pill.active .step-num {
		background: var(--accent);
		color: #fff;
	}
	.step-pill.done .step-num {
		background: color-mix(in srgb, var(--ok) 20%, transparent);
		color: var(--ok-text);
	}
	.step-line {
		flex: 1;
		height: 1.5px;
		background: var(--hairline);
		border-radius: 2px;
		transition: background 0.2s;
	}
	.step-line.filled {
		background: color-mix(in srgb, var(--ok) 55%, var(--hairline));
	}

	/* ---- Fixed-Height Content Stage ---- */
	.stage-body {
		flex: 1;
		min-height: 0;
		overflow-y: auto;
		display: flex;
		flex-direction: column;
	}
	.step-view {
		flex: 1;
		display: flex;
		flex-direction: column;
		padding: 22px 26px 18px;
		animation: fade-in 0.2s ease-out;
	}
	@keyframes fade-in {
		from {
			opacity: 0;
			transform: translateY(4px);
		}
	}

	/* ---- Step 1: Welcome ---- */
	.welcome-view,
	.ready-view {
		flex: 1;
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		text-align: center;
		gap: 10px;
	}
	.welcome-halo {
		width: 112px;
		height: 112px;
		border-radius: 50%;
		display: grid;
		place-items: center;
		background: radial-gradient(closest-side, color-mix(in srgb, var(--ok) 15%, transparent), transparent);
	}
	.welcome-view h1,
	.ready-view h2 {
		margin: 0;
		font-size: 22px;
		font-weight: 700;
		letter-spacing: -0.025em;
		line-height: 1.18;
	}
	.lead {
		margin: 0;
		max-width: 440px;
		font-size: 13px;
		line-height: 1.55;
		color: var(--fg-muted);
	}
	.pillars {
		display: grid;
		grid-template-columns: repeat(3, 1fr);
		gap: 10px;
		width: 100%;
		max-width: 480px;
		margin-top: 10px;
	}
	.pillar {
		display: flex;
		flex-direction: column;
		gap: 2px;
		padding: 11px 10px;
		border-radius: 10px;
		border: 1px solid var(--hairline);
		background: var(--surface);
	}
	.pillar strong {
		font-size: 12.5px;
		font-weight: 650;
		color: var(--fg);
	}
	.pillar span {
		font-size: 11px;
		color: var(--fg-muted);
	}
	.welcome-brand {
		margin-top: 6px;
		opacity: 0.78;
	}

	/* ---- Step 2: All-in-one Setup Checklist ---- */
	.setup-view {
		display: flex;
		flex-direction: column;
		gap: 12px;
	}
	.view-head {
		display: flex;
		align-items: baseline;
		justify-content: space-between;
		gap: 12px;
	}
	.view-head h2 {
		margin: 0;
		font-size: 17px;
		font-weight: 700;
		letter-spacing: -0.02em;
	}
	.setup-count {
		font-size: 11.5px;
		font-weight: 600;
		color: var(--fg-muted);
	}
	.setup-list {
		display: flex;
		flex-direction: column;
		gap: 10px;
	}
	.setup-row {
		display: flex;
		align-items: flex-start;
		gap: 12px;
		padding: 13px 14px;
		border-radius: 12px;
		border: 1px solid var(--hairline);
		background: var(--surface);
	}
	.row-badge {
		width: 22px;
		height: 22px;
		border-radius: 50%;
		flex: none;
		display: grid;
		place-items: center;
		font-size: 11px;
		font-weight: 700;
		background: var(--hairline);
		color: var(--fg-muted);
		margin-top: 1px;
	}
	.row-badge.ok {
		background: color-mix(in srgb, var(--ok) 18%, transparent);
		color: var(--ok-text);
	}
	.row-main {
		flex: 1;
		min-width: 0;
		display: flex;
		flex-direction: column;
		gap: 5px;
	}
	.row-title {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 10px;
		flex-wrap: wrap;
	}
	.row-title strong {
		font-size: 13px;
		font-weight: 650;
	}
	.row-sub {
		margin: 0;
		font-size: 11.5px;
		color: var(--fg-muted);
	}
	.row-bar {
		margin-top: 2px;
	}
	.row-err {
		margin: 0;
		font-size: 11.5px;
		color: var(--danger);
	}
	.tag {
		font-size: 11px;
		font-weight: 600;
		padding: 2px 8px;
		border-radius: 999px;
		background: var(--hairline);
		color: var(--fg-muted);
	}
	.tag.ok {
		background: color-mix(in srgb, var(--ok) 16%, transparent);
		color: var(--ok-text);
	}
	.tag.info {
		background: color-mix(in srgb, var(--accent) 16%, transparent);
		color: var(--accent);
	}
	.inline-import {
		display: flex;
		align-items: center;
		gap: 8px;
		margin-top: 2px;
	}
	.inline-import .input {
		flex: 1;
		min-width: 0;
		font-size: 11.5px;
		background: var(--surface-strong);
	}
	.inline-seg :global(.segmented button) {
		padding: 3px 10px;
		font-size: 11.5px;
	}

	/* ---- Step 3: Interactive 5-Tab Feature Explorer ---- */
	.explore-view {
		flex: 1;
		display: flex;
		flex-direction: column;
		gap: 14px;
	}
	.tab-strip {
		display: flex;
		justify-content: center;
		gap: 4px;
		padding: 3px;
		border-radius: 10px;
		background: var(--surface);
		border: 1px solid var(--hairline);
		align-self: center;
	}
	.tab-btn {
		padding: 5px 12px;
		border: 0;
		border-radius: 7px;
		background: none;
		font-size: 12px;
		font-weight: 500;
		color: var(--fg-muted);
		transition: background 0.14s, color 0.14s;
	}
	.tab-btn:hover {
		color: var(--fg);
	}
	.tab-btn.active {
		background: var(--surface-strong);
		color: var(--fg);
		font-weight: 600;
		box-shadow: 0 1px 3px rgb(0 0 0 / 0.12);
	}
	.explorer-canvas {
		flex: 1;
		display: grid;
		place-items: center;
		padding: 16px 20px;
		border-radius: 12px;
		border: 1px solid var(--hairline);
		background: var(--surface);
	}
	.explorer-inner {
		width: 100%;
		display: grid;
		place-items: center;
		animation: fade-in 0.18s ease-out;
	}
	.explore-caption {
		margin: 0 auto;
		max-width: 470px;
		text-align: center;
		font-size: 12.5px;
		line-height: 1.5;
		color: var(--fg-muted);
	}

	.exp-moods {
		display: grid;
		grid-template-columns: repeat(4, 1fr);
		gap: 10px;
		width: 100%;
		max-width: 470px;
	}
	.mood-tile {
		display: grid;
		justify-items: center;
		gap: 2px;
		padding: 10px 6px 8px;
		border-radius: 10px;
		border: 1px solid var(--hairline);
		background: var(--surface-strong);
	}
	.mood-tile b {
		font-size: 11.5px;
		margin-top: 3px;
	}
	.mood-tile b.ok,
	.ok {
		color: var(--ok-text);
	}
	.mood-tile b.warn {
		color: var(--warn);
	}
	.mood-tile b.bad {
		color: var(--danger);
	}
	.mood-tile small {
		font-size: 10px;
		color: var(--fg-muted);
	}

	.exp-tray {
		display: grid;
		justify-items: center;
		gap: 8px;
	}
	.mini-menubar {
		display: inline-flex;
		align-items: center;
		gap: 8px;
		padding: 4px 12px;
		border-radius: 7px;
		background: rgb(22 22 26 / 0.85);
		color: #fff;
		font-size: 11px;
	}
	.mini-popover {
		width: 240px;
		padding: 12px 14px;
		border-radius: 12px;
		border: 1px solid var(--hairline);
		background: var(--surface-strong);
		display: flex;
		flex-direction: column;
		gap: 10px;
	}
	.mp-top {
		display: flex;
		align-items: center;
		gap: 10px;
	}
	.mp-top strong {
		display: block;
		font-size: 13.5px;
	}
	.mp-ping {
		display: inline-flex;
		align-items: center;
		gap: 4px;
		font-size: 11px;
		color: var(--fg-muted);
	}
	.mp-speeds {
		display: grid;
		grid-template-columns: 1fr 1fr;
		gap: 8px;
		padding-top: 8px;
		border-top: 1px solid var(--hairline);
		font-size: 12px;
	}
	.mp-speeds span {
		display: grid;
	}
	.mp-speeds small {
		font-size: 10px;
		color: var(--fg-muted);
	}
	.mp-speeds .down {
		color: var(--down);
	}

	.exp-usage {
		display: flex;
		align-items: center;
		gap: 22px;
		padding: 12px 18px;
		border-radius: 12px;
		border: 1px solid var(--hairline);
		background: var(--surface-strong);
		width: min(100%, 340px);
	}
	.ring-box {
		position: relative;
		width: 92px;
		height: 92px;
		flex: none;
		display: grid;
		place-items: center;
	}
	.ring-mid {
		position: absolute;
		inset: 0;
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		font-size: 10px;
		color: var(--fg-muted);
	}
	.ring-mid strong {
		font-size: 13.5px;
		color: var(--fg);
	}
	.ring-leg {
		flex: 1;
		display: flex;
		flex-direction: column;
		gap: 7px;
	}
	.ring-leg div {
		display: flex;
		align-items: center;
		gap: 7px;
		font-size: 12px;
	}
	.ring-leg i {
		width: 8px;
		height: 8px;
		border-radius: 50%;
		flex: none;
	}
	.ring-leg span {
		flex: 1;
	}
	.ring-leg b {
		font-weight: 600;
		color: var(--fg-muted);
	}

	.exp-rules,
	.exp-apps {
		width: min(100%, 420px);
		display: flex;
		flex-direction: column;
		gap: 8px;
		padding: 12px 14px;
		border-radius: 12px;
		border: 1px solid var(--hairline);
		background: var(--surface-strong);
	}
	.rule-row,
	.app-row {
		display: flex;
		align-items: center;
		gap: 10px;
		font-size: 12px;
	}
	.rule-idx {
		width: 16px;
		text-align: center;
		color: var(--fg-muted);
		font-size: 11px;
	}
	.grow {
		flex: 1;
		min-width: 0;
	}
	.app-name {
		font-weight: 600;
	}
	.cap-preview {
		margin-top: 4px;
		padding-top: 8px;
		border-top: 1px solid var(--hairline);
		display: grid;
		gap: 5px;
	}
	.cap-top {
		display: flex;
		justify-content: space-between;
		font-size: 11px;
		color: var(--fg-muted);
	}
	.cap-warn {
		color: var(--warn);
		font-weight: 600;
	}

	/* ---- Step 4: Ready ---- */
	.summary-grid {
		display: grid;
		grid-template-columns: repeat(3, 1fr);
		gap: 10px;
		width: 100%;
		max-width: 460px;
		margin-top: 8px;
	}
	.summary-item {
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 4px;
		padding: 12px 10px;
		border-radius: 10px;
		border: 1px solid var(--hairline);
		background: var(--surface);
	}
	.s-label {
		font-size: 11px;
		color: var(--fg-muted);
	}
	.hotkey-tip {
		margin: 4px 0 0;
		font-size: 12px;
		color: var(--fg-muted);
	}
	kbd {
		padding: 1px 6px;
		border-radius: 5px;
		border: 1px solid var(--hairline);
		background: var(--surface);
		font: inherit;
		color: var(--fg);
	}

	/* ---- Locked Footer ---- */
	.foot {
		flex: none;
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 10px;
		padding: 12px 22px;
		border-top: 1px solid var(--hairline);
		background: color-mix(in srgb, var(--surface) 60%, transparent);
	}
	.foot-right {
		display: flex;
		align-items: center;
		gap: 8px;
	}
	.skip {
		color: var(--fg-muted);
	}

	@media (max-width: 560px) {
		.pillars,
		.summary-grid {
			grid-template-columns: 1fr;
		}
		.exp-moods {
			grid-template-columns: repeat(2, 1fr);
		}
	}
</style>
