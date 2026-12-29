<script lang="ts">
	import { platform } from '$lib/platform.svelte';
	import Segmented from './Segmented.svelte';
	import Select from './Select.svelte';
	import Icon, { type IconName } from './Icon.svelte';
	import AppPicker, { appLabel } from './AppPicker.svelte';
	import RuleSources from './RuleSources.svelte';
	import type { DnsProvider, RouteAction, RouteMode, RoutingSettings, RuleKind, RuleSetKind } from '$lib/api';
	import { reconcileDraft, sameRouting } from '$lib/appRules';
	import { dnsNote } from '$lib/dnsNote';
	import type { Page } from '$lib/pages';
	import { app } from '$lib/app.svelte';
	import { CATEGORIES, COUNTRIES, describeList, findEntry } from '$lib/ruleCatalog';
	import { ruleLists } from '$lib/ruleLists.svelte';

	type Tab = 'rules' | 'lists' | 'test';

	let { onnavigate }: { onnavigate?: (page: Page) => void } = $props();

	let draft = $state<RoutingSettings | null>(null);
	let tab = $state<Tab>('rules');

	let kind = $state<RuleKind>('domainSuffix');
	let value = $state('');
	let action = $state<RouteAction>('direct');

	let listGroup = $state<'country' | 'category'>('country');
	let listPick = $state('');
	let customKind = $state<RuleSetKind>('geosite');
	let customName = $state('');
	let setAction = $state<RouteAction>('direct');

	let probe = $state('');

	let synced = '';

	$effect(() => {
		if (!app.routing) return;
		const next = reconcileDraft(draft ? ($state.snapshot(draft) as RoutingSettings) : null, $state.snapshot(app.routing) as RoutingSettings, synced);
		synced = next.synced;
		if (next.changed) draft = next.draft;
	});

	$effect(() => {
		void app.routing;
		ruleLists.reload();
	});

	const dirty = $derived(draft !== null && app.routing !== null && !sameRouting($state.snapshot(draft) as RoutingSettings, $state.snapshot(app.routing) as RoutingSettings));

	const modes: { value: RouteMode; label: string; text: string; icon: IconName }[] = [
		{ value: 'global', label: 'Everything through the VPN', text: 'The simplest choice. All your traffic is protected.', icon: 'shield' },
		{ value: 'rule', label: 'Choose by rules', text: 'Send some sites and apps through the VPN and let others go direct.', icon: 'routing' },
		{ value: 'direct', label: 'VPN idle', text: 'The VPN stays on but no traffic uses it. Useful for testing.', icon: 'bolt' }
	];
	const kinds: { value: RuleKind; label: string; help: string; example: string }[] = [
		{ value: 'domainSuffix', label: 'Website and its subdomains', help: 'example.com also covers www.example.com and mail.example.com.', example: 'example.com' },
		{ value: 'domain', label: 'One exact website', help: 'Only this exact address, not its subdomains.', example: 'www.example.com' },
		{ value: 'domainKeyword', label: 'Address containing a word', help: 'Any website whose address contains this word.', example: 'google' },
		{ value: 'app', label: 'An app', help: 'Everything the app sends, including its helper processes.', example: '' },
		{ value: 'ipCidr', label: 'IP address range', help: 'A range of numeric addresses, for example a company network.', example: '10.0.0.0/8' },
		{ value: 'processName', label: 'Process name', help: 'For command-line tools and other programs without an app icon.', example: 'curl' }
	];
	const actions: { value: RouteAction; label: string }[] = [
		{ value: 'proxy', label: 'Use the VPN' },
		{ value: 'direct', label: 'Go direct' },
		{ value: 'block', label: 'Block' }
	];
	const dnsProviders: { value: DnsProvider; label: string }[] = [
		{ value: 'cloudflare', label: 'Cloudflare (1.1.1.1)' },
		{ value: 'google', label: 'Google (8.8.8.8)' },
		{ value: 'quad9', label: 'Quad9 (9.9.9.9)' },
		{ value: 'custom', label: 'Custom DNS server' },
		{ value: 'system', label: 'System resolver' }
	];
	const presets: { id: 'streaming' | 'ai' | 'ads'; title: string; text: string }[] = [
		{ id: 'streaming', title: 'Streaming direct', text: 'Netflix, YouTube, Disney+ and Prime Video use your normal connection.' },
		{ id: 'ai', title: 'AI through the VPN', text: 'ChatGPT and Claude always use the VPN.' },
		{ id: 'ads', title: 'Block ads', text: 'Stops common advertising and tracking addresses.' }
	];
	const tabs = $derived([
		{ value: 'rules' as Tab, label: 'Your rules', count: draft?.rules.length ?? 0 },
		{ value: 'lists' as Tab, label: 'Ready-made lists', count: draft?.ruleSets.length ?? 0 },
		{ value: 'test' as Tab, label: 'Try a website' }
	]);

	const kindInfo = $derived(kinds.find((k) => k.value === kind) ?? kinds[0]);
	const kindLabel = (k: RuleKind) => kinds.find((x) => x.value === k)?.label ?? k;
	const actionLabel = (a: RouteAction) => actions.find((x) => x.value === a)?.label ?? a;

	function addRule() {
		if (!draft || !value.trim()) return;
		draft.rules.push({ id: crypto.randomUUID(), enabled: true, kind, value: value.trim(), action });
		value = '';
	}

	function move(index: number, delta: number) {
		if (!draft) return;
		const target = index + delta;
		if (target < 0 || target >= draft.rules.length) return;
		[draft.rules[index], draft.rules[target]] = [draft.rules[target], draft.rules[index]];
	}

	function applyPreset(presetType: 'streaming' | 'ai' | 'ads') {
		if (!draft) return;
		const rulesToAdd: { kind: RuleKind; value: string; action: RouteAction }[] = [];
		if (presetType === 'streaming') {
			rulesToAdd.push(
				{ kind: 'domainSuffix', value: 'netflix.com', action: 'direct' },
				{ kind: 'domainSuffix', value: 'youtube.com', action: 'direct' },
				{ kind: 'domainSuffix', value: 'disneyplus.com', action: 'direct' },
				{ kind: 'domainSuffix', value: 'primevideo.com', action: 'direct' }
			);
		} else if (presetType === 'ai') {
			rulesToAdd.push(
				{ kind: 'domainSuffix', value: 'openai.com', action: 'proxy' },
				{ kind: 'domainSuffix', value: 'anthropic.com', action: 'proxy' },
				{ kind: 'domainSuffix', value: 'chatgpt.com', action: 'proxy' },
				{ kind: 'domainSuffix', value: 'claude.ai', action: 'proxy' }
			);
		} else if (presetType === 'ads') {
			rulesToAdd.push(
				{ kind: 'domainSuffix', value: 'doubleclick.net', action: 'block' },
				{ kind: 'domainSuffix', value: 'googleadservices.com', action: 'block' },
				{ kind: 'domainSuffix', value: 'adnxs.com', action: 'block' }
			);
		}
		for (const r of rulesToAdd) {
			if (!draft.rules.some((x) => x.value === r.value)) {
				draft.rules.push({ id: crypto.randomUUID(), enabled: true, ...r });
			}
		}
	}

	const presetAdded = (id: 'streaming' | 'ai' | 'ads') => {
		const probeValue = { streaming: 'netflix.com', ai: 'openai.com', ads: 'doubleclick.net' }[id];
		return !!draft?.rules.some((r) => r.value === probeValue);
	};

	const CUSTOM = '__custom';
	const pool = $derived(listGroup === 'country' ? COUNTRIES : CATEGORIES);
	const pickable = $derived(pool.filter((e) => !draft?.ruleSets.some((s) => s.kind === e.kind && s.country.toLowerCase() === e.name)));
	const pickOptions = $derived([
		...pickable.map((e) => ({ value: e.kind + ':' + e.name, label: e.title, hint: e.hint })),
		{ value: CUSTOM, label: 'Other (enter a name)…' }
	]);
	const customValid = $derived(/^[a-z0-9!-]+$/.test(customName.trim().toLowerCase()) && customName.trim().length > 0);
	const canAddList = $derived(listPick === CUSTOM ? customValid : listPick !== '');

	function choosePick(v: string) {
		listPick = v;
		const entry = v === CUSTOM ? undefined : findEntry(v.split(':')[0] as RuleSetKind, v.split(':')[1]);
		if (entry) setAction = entry.suggested;
	}

	function addList() {
		if (!draft || !canAddList) return;
		let listKind: RuleSetKind;
		let name: string;
		if (listPick === CUSTOM) {
			listKind = customKind;
			name = customName.trim().toLowerCase();
		} else {
			[listKind, name] = listPick.split(':') as [RuleSetKind, string];
		}
		if (draft.ruleSets.some((s) => s.kind === listKind && s.country.toLowerCase() === name)) return;
		draft.ruleSets.push({ id: crypto.randomUUID(), enabled: true, kind: listKind, country: name, action: setAction });
		listPick = '';
		customName = '';
	}

	function listTag(kind: RuleSetKind, name: string) {
		return `${kind === 'geoip' ? 'geoip' : 'geosite'}-${name.trim().toLowerCase()}`;
	}

	function stateOf(kind: RuleSetKind, name: string, saved: boolean): { text: string; tone: 'ok' | 'warn' | 'info' } {
		if (!saved) return { text: 'Save to download', tone: 'info' };
		const present = ruleLists.present(listTag(kind, name));
		if (present === null) return { text: 'Not saved yet', tone: 'info' };
		return present ? { text: 'Ready', tone: 'ok' } : { text: 'Not downloaded', tone: 'warn' };
	}

	const isSaved = (id: string) => !!app.routing?.ruleSets.some((s) => s.id === id && s.enabled);

	const verdict = $derived.by(() => {
		if (!draft || !probe.trim()) return null;
		const host = probe.trim().toLowerCase();
		if (draft.mode === 'direct') return { text: 'Goes direct', why: 'The VPN is idle in this mode.', tone: 'direct' };
		if (draft.mode === 'global') return { text: 'Uses the VPN', why: 'Everything uses the VPN in this mode.', tone: 'proxy' };
		for (const rule of draft.rules) {
			const v = rule.value.toLowerCase();
			const hit =
				rule.enabled &&
				((rule.kind === 'domain' && host === v) ||
					(rule.kind === 'domainSuffix' && (host === v.replace(/^\./, '') || host.endsWith('.' + v.replace(/^\./, '')))) ||
					(rule.kind === 'domainKeyword' && host.includes(v)));
			if (hit) return { text: actionLabel(rule.action), why: `Matched your rule: ${kindLabel(rule.kind)} “${rule.value}”.`, tone: rule.action };
		}
		const fallback = draft.finalAction === 'direct' ? 'direct' : 'proxy';
		return {
			text: fallback === 'direct' ? 'Goes direct' : 'Uses the VPN',
			why: 'None of your rules match. The ready-made lists are checked when you connect, so a site covered only by a list is not shown here.',
			tone: fallback
		};
	});
</script>

{#if draft}
	<div class="page">
		<section class="block">
			<header class="head">
				<h2 class="caption">How should traffic be handled?</h2>
				<p>Pick one. You can change it any time.</p>
			</header>
			<div class="modes" role="radiogroup" aria-label="Routing mode">
				{#each modes as m (m.value)}
					<button type="button" role="radio" aria-checked={draft.mode === m.value} class="mode" class:active={draft.mode === m.value} onclick={() => draft && (draft.mode = m.value)}>
						<span class="mode-icon"><Icon name={m.icon} size={18} /></span>
						<strong>{m.label}</strong>
						<small>{m.text}</small>
					</button>
				{/each}
			</div>
		</section>

		{#if draft.mode === 'rule'}
			<section class="block">
				<div class="row-card card">
					<div class="grow">
						<h4>Everything else</h4>
						<p>What happens to traffic that none of your rules or lists match.</p>
					</div>
					<Segmented options={[{ value: 'proxy', label: 'Use the VPN' }, { value: 'direct', label: 'Go direct' }]} value={draft.finalAction} label="Unmatched traffic" onchange={(v) => draft && (draft.finalAction = v as RouteAction)} />
				</div>
			</section>

			<section class="block">
				<div class="tabs">
					<Segmented options={tabs} value={tab} label="Routing rules" onchange={(v) => (tab = v)} />
				</div>

				{#if tab === 'rules'}
					<div class="panel">
						<p class="lead">Rules are checked from top to bottom. The first one that matches decides.</p>
						{#if onnavigate}
							<p class="lead">
								Choices for whole apps and their data limits are on the
								<button type="button" class="linkbtn" onclick={() => onnavigate('apps')}>Apps</button> page.
							</p>
						{/if}

						{#if draft.rules.length === 0}
							<div class="starter card">
								<h4>Start with a ready-made set</h4>
								<div class="presets">
									{#each presets as p (p.id)}
										<div class="preset">
											<strong>{p.title}</strong>
											<small>{p.text}</small>
											<button type="button" class="btn" onclick={() => applyPreset(p.id)}>Add</button>
										</div>
									{/each}
								</div>
							</div>
						{:else}
							<div class="group">
								{#each draft.rules as rule, i (rule.id)}
									<div class="item rule" class:off={!rule.enabled}>
										<span class="order">{i + 1}</span>
										<input type="checkbox" bind:checked={rule.enabled} aria-label="Turn this rule on or off" />
										<span class="grow what">
											<span class="val" title={rule.value}>{rule.kind === 'app' ? appLabel(rule.value) : rule.value}</span>
											<small>{kindLabel(rule.kind)}</small>
										</span>
										<span class="act"><Select bind:value={rule.action} label="What to do" options={actions} grow /></span>
										<span class="tools">
											<button class="icon-btn" onclick={() => move(i, -1)} disabled={i === 0} aria-label="Move up">↑</button>
											<button class="icon-btn" onclick={() => move(i, 1)} disabled={i === draft.rules.length - 1} aria-label="Move down">↓</button>
											<button class="icon-btn del" onclick={() => draft?.rules.splice(i, 1)} aria-label="Delete rule">✕</button>
										</span>
									</div>
								{/each}
							</div>
						{/if}

						<form class="adder card" onsubmit={(e) => (e.preventDefault(), addRule())}>
							<h4>Add a rule</h4>
							<div class="fields">
								<label class="field">
									<span class="field-label">Match</span>
									<Select bind:value={kind} label="What to match" options={kinds} onchange={() => (value = '')} />
								</label>
								<label class="field grow">
									<span class="field-label">{kind === 'app' ? 'App' : kind === 'ipCidr' ? 'IP range' : kind === 'processName' ? 'Process' : 'Address'}</span>
									{#if kind === 'app'}
										<AppPicker bind:value />
									{:else}
										<input class="input" bind:value placeholder={kindInfo.example} aria-label="Value to match" spellcheck="false" />
									{/if}
								</label>
								<label class="field">
									<span class="field-label">Then</span>
									<Select bind:value={action} label="What to do" options={actions} />
								</label>
								<button class="btn primary" disabled={!value.trim()}>Add rule</button>
							</div>
							<small class="help">{kindInfo.help}</small>
						</form>

						{#if draft.rules.length > 0}
							<div class="more">
								<span>More ready-made sets:</span>
								{#each presets as p (p.id)}
									<button type="button" class="btn small" disabled={presetAdded(p.id)} onclick={() => applyPreset(p.id)} title={p.text}>{presetAdded(p.id) ? '✓ ' : '+ '}{p.title}</button>
								{/each}
							</div>
						{/if}
						{#if platform.isMac && (kind === 'app' || draft.rules.some((r) => r.kind === 'app'))}
							<p class="note">Safari and apps built on its engine send their traffic from a shared system process, so they cannot be routed by app. Use a website rule for them.</p>
						{/if}
					</div>
				{:else if tab === 'lists'}
					<div class="panel">
						<p class="lead">Lists are kept up to date for you: whole countries, ad networks, and popular services. Turn on what you need and choose what to do with it.</p>

						{#if draft.ruleSets.length > 0}
							<div class="group">
								{#each draft.ruleSets as set, i (set.id)}
									{@const info = describeList(set.kind, set.country)}
									{@const st = stateOf(set.kind, set.country, isSaved(set.id))}
									<div class="item rule" class:off={!set.enabled}>
										<input type="checkbox" bind:checked={set.enabled} aria-label="Turn this list on or off" />
										<span class="grow what">
											<span class="val">{info.title}<span class="tag kind">{set.kind === 'geoip' ? 'Country' : 'Websites'}</span></span>
											<small>{info.hint}</small>
										</span>
										{#if set.enabled}<span class="status {st.tone}">{st.text}</span>{/if}
										<span class="act"><Select bind:value={set.action} label="What to do" options={actions} grow /></span>
										<span class="tools"><button class="icon-btn del" onclick={() => draft?.ruleSets.splice(i, 1)} aria-label="Remove list">✕</button></span>
									</div>
								{/each}
							</div>
						{/if}

						<form class="adder card" onsubmit={(e) => (e.preventDefault(), addList())}>
							<h4>Add a list</h4>
							<div class="fields">
								<div class="field">
									<span class="field-label">Type</span>
									<Segmented
										options={[{ value: 'country', label: 'Countries' }, { value: 'category', label: 'Websites & services' }]}
										value={listGroup}
										label="List type"
										onchange={(v) => ((listGroup = v), (listPick = ''))}
									/>
								</div>
								<label class="field grow">
									<span class="field-label">{listGroup === 'country' ? 'Country' : 'Service or category'}</span>
									<Select value={listPick} label="List" options={pickOptions} placeholder="Choose…" onchange={choosePick} />
								</label>
								<label class="field">
									<span class="field-label">Then</span>
									<Select bind:value={setAction} label="What to do" options={actions} />
								</label>
								<button class="btn primary" disabled={!canAddList}>Add list</button>
							</div>
							{#if listPick === CUSTOM}
								<div class="fields custom">
									<div class="field">
										<span class="field-label">Kind</span>
										<Select bind:value={customKind} label="Kind of list" options={[{ value: 'geosite', label: 'Websites' }, { value: 'geoip', label: 'Countries (addresses)' }]} />
									</div>
									<label class="field grow">
										<span class="field-label">List name</span>
										<input class="input" bind:value={customName} placeholder={customKind === 'geoip' ? 'a country code such as de' : 'a category such as category-ads-all'} spellcheck="false" maxlength="48" />
									</label>
								</div>
							{/if}
							<small class="help">
								{#if listGroup === 'country'}
									A country list matches network addresses registered in that country. “Go direct” is common for your own country.
								{:else}
									A service list matches the websites a service uses, for example every Netflix address.
								{/if}
							</small>
						</form>

						<RuleSources {draft} {dirty} />
					</div>
				{:else}
					<div class="panel">
						<p class="lead">Type a website to see what your rules would do with it.</p>
						<input class="input" bind:value={probe} placeholder="example.com" aria-label="Website to test" spellcheck="false" />
						{#if verdict}
							<div class="result">
								<strong class="state {{ proxy: 'ok', direct: 'info', block: 'bad' }[verdict.tone]}">{verdict.text}</strong>
								<small>{verdict.why}</small>
							</div>
						{/if}
					</div>
				{/if}
			</section>
		{/if}

		<section class="block">
			<header class="head">
				<h2 class="caption">Network</h2>
				<p>Applies in every mode.</p>
			</header>
			<div class="group">
				<label class="item">
					<span class="grow">Keep my local network reachable<span class="sub">Printers, routers and other devices at home or work keep working.</span></span>
					<input type="checkbox" bind:checked={draft.bypassLan} />
				</label>
				<label class="item">
					<span class="grow">Allow IPv6<span class="sub">Turn on only if your server has IPv6, or some sites will half-load. While off, the VPN carries IPv4 only, and on a network with its own IPv6 that traffic goes outside the VPN.</span></span>
					<input type="checkbox" bind:checked={draft.ipv6} />
				</label>
				<div class="item">
					<span class="grow">DNS provider<span class="sub">{dnsNote(draft.dns.provider, draft.mode, app.mode)}</span></span>
					<Select bind:value={draft.dns.provider} label="DNS provider" options={dnsProviders} />
				</div>
				{#if draft.dns.provider === 'custom'}
					<div class="item"><input class="input grow" bind:value={draft.dns.custom} placeholder="dns.example.com or https://dns.example.com/your-id" aria-label="Custom DNS server" spellcheck="false" /></div>
				{/if}
				<label class="item">
					<span class="grow">Route by site name (FakeIP)<span class="sub">Full system mode only. Sites are routed by their name, which keeps domain rules exact and avoids wrong answers from your local resolver. Turn off if an app that remembers addresses misbehaves.</span></span>
					<input type="checkbox" bind:checked={draft.dns.fakeIp} />
				</label>
			</div>
		</section>

		{#if dirty}
			<div class="savebar" role="status">
				<span>You have unsaved changes. They apply the next time you connect.</span>
				<button class="btn" onclick={() => (draft = structuredClone($state.snapshot(app.routing!)))}>Discard</button>
				<button class="btn primary" onclick={() => draft && app.saveRouting($state.snapshot(draft) as RoutingSettings)}>Save changes</button>
			</div>
		{/if}
	</div>
{/if}

<style>
	.page {
		display: grid;
		gap: 22px;
		align-content: start;
		container-type: inline-size;
	}
	h2,
	h4,
	p {
		margin: 0;
	}
	h4 {
		font-size: var(--text-md);
		font-weight: 600;
	}
	p,
	.lead,
	.help,
	small {
		color: var(--fg-muted);
		font-size: var(--text-xs);
	}
	.block {
		display: grid;
		gap: 10px;
	}
	.head {
		display: grid;
		gap: 1px;
		padding: 0 4px;
	}

	.modes {
		display: grid;
		grid-template-columns: repeat(3, 1fr);
		gap: 10px;
	}
	.mode {
		display: grid;
		gap: 3px;
		align-content: start;
		justify-items: start;
		text-align: left;
		padding: 14px;
		border: 1px solid var(--card-line);
		border-radius: var(--r-card);
		background: var(--surface);
		transition: background 0.15s;
	}
	.mode:hover {
		background: var(--control);
	}
	.mode.active {
		background: color-mix(in srgb, var(--accent) 13%, transparent);
		box-shadow: inset 0 0 0 2px var(--accent);
	}
	.mode-icon {
		display: grid;
		place-items: center;
		width: 30px;
		height: 30px;
		border-radius: var(--r-row);
		background: var(--control);
		color: var(--fg-muted);
		margin-bottom: 5px;
	}
	.mode.active .mode-icon {
		background: var(--accent-fill);
		color: #fff;
	}

	.row-card {
		display: flex;
		align-items: center;
		gap: 12px;
		flex-wrap: wrap;
		padding: 10px 14px;
	}
	.grow {
		flex: 1;
		min-width: 0;
	}

	.tabs {
		display: flex;
		justify-content: center;
		overflow-x: auto;
		scrollbar-width: none;
	}
	.panel {
		display: grid;
		gap: 14px;
		padding-top: 6px;
	}

	.rule.off .what,
	.rule.off .status {
		opacity: 0.45;
	}
	.order {
		width: 18px;
		flex: none;
		font-size: var(--text-xs);
		color: var(--fg-muted);
		text-align: center;
	}
	.what {
		display: grid;
		gap: 1px;
	}
	.val {
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-weight: 500;
		user-select: text;
	}
	.kind {
		margin-left: 8px;
	}
	.act {
		width: 128px;
		flex: none;
	}
	.status {
		width: 112px;
		flex: none;
		font-size: var(--text-xs);
		white-space: nowrap;
		display: inline-flex;
		align-items: center;
		gap: 5px;
	}
	.status::before {
		content: '';
		width: 6px;
		height: 6px;
		border-radius: 50%;
		background: var(--fg-muted);
	}
	.status.ok {
		color: var(--ok-text);
	}
	.status.ok::before {
		background: var(--ok);
	}
	.status.warn {
		color: var(--warn-text);
	}
	.status.warn::before {
		background: var(--warn);
	}
	.status.info::before {
		background: var(--accent);
	}
	.tools {
		display: flex;
		opacity: 0;
		transition: opacity 0.12s;
	}
	.rule:hover .tools,
	.rule:focus-within .tools {
		opacity: 1;
	}

	.starter {
		display: grid;
		gap: 10px;
		padding: 14px;
	}
	.presets {
		display: grid;
		grid-template-columns: repeat(3, 1fr);
		gap: 10px;
	}
	.preset {
		display: grid;
		gap: 3px;
		align-content: start;
		justify-items: start;
		padding: 12px;
		border-radius: var(--r-inner);
		background: var(--inset);
	}
	.preset .btn {
		margin-top: 6px;
	}
	.more {
		display: flex;
		flex-wrap: wrap;
		gap: 8px;
		align-items: center;
		font-size: var(--text-sm);
		color: var(--fg-muted);
	}

	.adder {
		display: grid;
		gap: 10px;
		padding: 14px;
	}
	.fields {
		display: flex;
		flex-wrap: wrap;
		gap: 12px;
		align-items: flex-end;
	}
	.fields.custom {
		padding-top: 2px;
	}
	.field {
		display: grid;
		gap: 5px;
		min-width: 0;
	}
	.field.grow {
		flex: 1;
		min-width: 160px;
	}
	.note {
		font-size: var(--text-sm);
		color: var(--fg-muted);
	}

	.result {
		display: grid;
		gap: 2px;
		padding: 12px 14px;
		border-radius: var(--r-card);
		background: var(--surface);
	}
	.result strong {
		font-size: var(--text-lg);
	}

	.lead .linkbtn {
		font: inherit;
	}
	@container (max-width: 620px) {
		.modes,
		.presets {
			grid-template-columns: 1fr;
		}
		.tools {
			opacity: 1;
		}
		.status {
			display: none;
		}
	}
</style>
