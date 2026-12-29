<script lang="ts">
	import { saveToggle } from '$lib/toggle';
	import Select from './Select.svelte';
	import { api, type Profile, type Subscription } from '$lib/api';
	import { clickOutside, focusOnMount } from '$lib/actions';
	import { app } from '$lib/app.svelte';
	import { protocols } from '$lib/protocols.svelte';
	import PrivacyToggle from './PrivacyToggle.svelte';
	import { privacyKey } from '$lib/privacy.svelte';
	import Sensitive from './Sensitive.svelte';
	import { onboarding } from '$lib/onboarding.svelte';
	import { formatBytes, latencyLabel, latencyTone, profileFlag, stripFlag } from '$lib/format';
	import HeaderActions from './HeaderActions.svelte';
	import ConfirmDialog from './ConfirmDialog.svelte';
	import ImportDialog from './ImportDialog.svelte';
	import MiniSpark from './MiniSpark.svelte';
	import ProfileDialog from './ProfileDialog.svelte';
	import QrDialog from './QrDialog.svelte';
	import SubscriptionForm from './SubscriptionForm.svelte';
	import type { SubscriptionOptions } from '$lib/api';

	let importing = $state(false);
	let importText = $state('');
	let editing = $state<Profile | null>(null);
	let sharing = $state<Profile | null>(null);
	let menuFor = $state<string | null>(null);
	let menuPos = $state({ top: 0, right: 0 });
	let renaming = $state<string | null>(null);
	let query = $state('');
	let compact = $state(typeof localStorage !== 'undefined' && localStorage.getItem('serverDensity') === 'compact');
	$effect(() => {
		try {
			localStorage.setItem('serverDensity', compact ? 'compact' : 'comfortable');
		} catch {}
	});

	function listKeydown(e: KeyboardEvent) {
		if (e.key !== 'ArrowDown' && e.key !== 'ArrowUp') return;
		const picks = [...(e.currentTarget as HTMLElement).querySelectorAll<HTMLButtonElement>('button.pick')];
		const i = picks.indexOf(document.activeElement as HTMLButtonElement);
		if (i < 0) return;
		e.preventDefault();
		picks[Math.max(0, Math.min(picks.length - 1, i + (e.key === 'ArrowDown' ? 1 : -1)))]?.focus();
	}
	let sortBy = $state<'default' | 'latency' | 'name'>('default');
	let deleteTarget = $state<Profile | null>(null);
	let deleteSubTarget = $state<Subscription | null>(null);
	let subError = $state<string | null>(null);
	let subBusy = $state(false);
	let showSubForm = $state(false);
	/** An address read from a QR code or pasted into Add server, for the new subscription form. */
	let subUrl = $state('');
	let editingSub = $state<string | null>(null);
	let confirmPrune = $state(false);

	$effect(() => {
		if (onboarding.addServerRequested) {
			onboarding.addServerRequested = false;
			openImport();
		}
	});

	$effect(() => {
		if (app.pendingImport) {
			importText = app.pendingImport;
			app.pendingImport = null;
			importing = true;
		}
	});

	const filtered = $derived(
		app.profiles.filter((p) => {
			const q = query.trim().toLowerCase();
			return !q || p.name.toLowerCase().includes(q) || p.server.toLowerCase().includes(q) || (p.group ?? '').toLowerCase().includes(q);
		})
	);
	const sections = $derived.by(() => {
		const byGroup = new Map<string, Profile[]>();
		for (const profile of filtered) {
			const key = profile.group ?? '';
			byGroup.set(key, [...(byGroup.get(key) ?? []), profile]);
		}
		const getMs = (id: string) => {
			const l = app.latency[id];
			if (!l || 'pending' in l) return 999998;
			if ('failed' in l) return 999999;
			return l.ms;
		};

		return [...byGroup.entries()]
			.sort(([a], [b]) => (a === '' ? -1 : b === '' ? 1 : a.localeCompare(b)))
			.map(([group, items]) => {
				let sorted = [...items];
				if (sortBy === 'latency') {
					sorted.sort((a, b) => getMs(a.id) - getMs(b.id));
				} else if (sortBy === 'name') {
					sorted.sort((a, b) => a.name.localeCompare(b.name));
				} else {
					sorted.sort((a, b) => Number(b.favorite) - Number(a.favorite));
				}
				return { group, items: sorted };
			});
	});
	const testing = $derived(Object.values(app.latency).some((l) => 'pending' in l));

	async function copyLink(profile: Profile) {
		menuFor = null;
		try {
			await navigator.clipboard.writeText(await api.profileLink(profile.id));
			app.notify('Link copied.', 'info');
		} catch (e) {
			app.notify(String(e));
		}
	}

	function openImport() {
		importText = '';
		importing = true;
	}

	async function addSubscription(name: string, url: string, options: SubscriptionOptions) {
		subBusy = true;
		subError = await app.addSubscription(name, url, options);
		subBusy = false;
		if (!subError) showSubForm = false;
	}

	async function saveSubscription(id: string, name: string, url: string, options: SubscriptionOptions) {
		subBusy = true;
		subError = await app.editSubscription(id, name, url, options);
		subBusy = false;
		if (!subError) editingSub = null;
	}

	function openSubForm(id: string | null) {
		subError = null;
		editingSub = id;
		showSubForm = id === null;
		subUrl = '';
	}

	/** Servers the last test could not reach. The one carrying the live connection is never offered. */
	const unreachable = $derived(
		app.profiles.filter((p) => {
			const l = app.latency[p.id];
			return l && 'failed' in l && !(app.locked && p.id === app.activeId);
		})
	);
	const unreachableFromSubs = $derived(unreachable.filter((p) => p.subscriptionId).length);
	const pruneMessage = $derived(
		`${unreachable.length} server${unreachable.length === 1 ? '' : 's'} did not answer the last test and will be removed.` +
			(unreachableFromSubs
				? ` ${unreachableFromSubs} came from a subscription and will come back when it refreshes, if the provider still lists them.`
				: '') +
			' A server can fail a test on a network that blocks it, so check that you are on your usual network first.'
	);

	function ago(seconds: number): string {
		if (!seconds) return 'never';
		const diff = Math.max(0, Date.now() / 1000 - seconds);
		if (diff < 90) return 'just now';
		if (diff < 5400) return `${Math.round(diff / 60)} min ago`;
		if (diff < 129600) return `${Math.round(diff / 3600)} h ago`;
		return `${Math.round(diff / 86400)} d ago`;
	}

	/** The provider's figures. `total` 0 means unlimited data, which can still have an end date. */
	function quota(sub: Subscription) {
		const info = sub.userInfo;
		if (!info || (!info.total && !info.expire)) return null;
		const used = info.upload + info.download;
		const percent = info.total ? Math.min(100, (used / info.total) * 100) : null;
		const data = info.total ? `${formatBytes(used)} of ${formatBytes(info.total)}` : `${formatBytes(used)} used · unlimited data`;
		const expiry = info.expire ? ` · ${info.expire * 1000 < Date.now() ? 'expired' : 'expires'} ${new Date(info.expire * 1000).toLocaleDateString()}` : '';
		return { percent, text: data + expiry, low: percent !== null && percent >= 90 };
	}

	function commitRename(id: string, event: Event) {
		app.rename(id, (event.currentTarget as HTMLInputElement).value);
		renaming = null;
	}
</script>

<HeaderActions>
	{#if unreachable.length && !testing}
		<button class="btn danger" onclick={() => (confirmPrune = true)}>Remove {unreachable.length} unreachable…</button>
	{/if}
	<button class="btn" disabled={app.profiles.length === 0 || testing} onclick={() => app.testAll()}>{testing ? 'Testing…' : 'Test all'}</button>
	<button class="btn primary" onclick={openImport}>Add server</button>
</HeaderActions>

<div class="page">
	{#if app.profiles.length === 0}
		<div class="empty">
			<h2>No servers yet</h2>
			<p>Paste a server link (VLESS, VMess, Trojan, Shadowsocks, Hysteria, Hysteria2, TUIC, SSH or WireGuard) to get started, or add a subscription from your provider.</p>
			<div class="empty-actions">
				<button class="btn primary" onclick={openImport}>Add server</button>
				<button class="btn" onclick={() => openSubForm(null)}>Add subscription</button>
			</div>
		</div>
	{:else}
		<div class="toolbar">
			<input class="input" type="search" placeholder="Search servers" bind:value={query} aria-label="Search servers" />
			<Select
				bind:value={sortBy}
				label="Sort servers"
				options={[
					{ value: 'default', label: 'Sort: Default' },
					{ value: 'latency', label: 'Sort: Lowest ping' },
					{ value: 'name', label: 'Sort: Name' }
				]}
			/>
			<button class="btn" aria-pressed={compact} title="Toggle compact rows" onclick={() => (compact = !compact)}>{compact ? 'Comfortable' : 'Compact'}</button>
		</div>

		<div class="group">
			<label class="item">
				<span class="grow">Pick the fastest server automatically<span class="sub">Tests servers every few minutes and fails over if one stops working.</span></span>
				<input type="checkbox" checked={app.auto.enabled} onchange={(e) => saveToggle(e, (on) => app.setAuto({ ...app.auto, enabled: on }))} />
			</label>
			{#if app.auto.enabled && app.groups.length}
				<div class="item">
					<span class="grow">Only use servers from</span>
					<Select
						value={app.auto.group ?? ''}
						label="Only use servers from"
						options={[{ value: '', label: 'All servers' }, ...app.groups.map((g) => ({ value: g, label: g }))]}
						onchange={(g) => app.setAuto({ ...app.auto, group: g || null })}
					/>
				</div>
			{/if}
		</div>

		{#each sections as section (section.group)}
			<div class="section">
				<div class="section-head">
					<span class="caption">{section.group || (sections.length > 1 ? 'Ungrouped' : 'Servers')}</span>
					<span class="count tabular">{section.items.length}</span>
				</div>
				<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
				<ul class="group list" class:compact onkeydown={listKeydown}>
					{#each section.items as profile (profile.id)}
						{@const selected = profile.id === app.activeId && !app.auto.enabled}
						<li class="item row" class:selected>
							<button class="pick grow" onclick={() => app.select(profile.id)} title={app.connected ? 'Switch to this server' : 'Use this server'} aria-pressed={selected}>
								<svg class="tick" viewBox="0 0 12 10" aria-hidden="true"><path d="M1 5l3.5 3.5L11 1.5" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" /></svg>
								<span class="flag">{profileFlag(profile.name, profile.server)}</span>
								<span class="text">
									{#if renaming === profile.id}
										<input
											class="input rename"
											value={profile.name}
											use:focusOnMount
											onblur={(e) => commitRename(profile.id, e)}
											onkeydown={(e) => {
												if (e.key === 'Enter') e.currentTarget.blur();
												if (e.key === 'Escape') renaming = null;
											}}
											onclick={(e) => e.stopPropagation()}
										/>
									{:else}
										<strong ondblclick={() => (renaming = profile.id)}>{stripFlag(profile.name)}</strong>
									{/if}
									<small class="mono"><Sensitive id={privacyKey.server(profile.id)}>{profile.server}:{profile.port}</Sensitive></small>
								</span>
							</button>
							<span class="proto">{profile.summary ?? ''}</span>
							<span class="spark"><MiniSpark values={app.latencyHistory[profile.id] ?? []} /></span>
							<button class="ping" onclick={() => app.ping(profile.id)} title="Test latency">
								{#if latencyTone(app.latency[profile.id]) === 'idle' && !app.latency[profile.id]}
									<span class="muted">Test</span>
								{:else}
									<span class="state {latencyTone(app.latency[profile.id])}">{latencyLabel(app.latency[profile.id])}</span>
								{/if}
							</button>
							<PrivacyToggle id={privacyKey.server(profile.id)} label="server address" />
							<button class="icon-btn star" class:on={profile.favorite} onclick={() => app.toggleFavorite(profile.id)} aria-label={profile.favorite ? 'Remove favorite' : 'Add favorite'} aria-pressed={profile.favorite}>
								{profile.favorite ? '★' : '☆'}
							</button>
							<span class="menu-wrap" use:clickOutside={() => menuFor === profile.id && (menuFor = null)}>
								<button
									class="icon-btn"
									onclick={(e) => {
										if (menuFor === profile.id) {
											menuFor = null;
										} else {
											const rect = e.currentTarget.getBoundingClientRect();
											const spaceBelow = window.innerHeight - rect.bottom;
											menuPos = {
												top: spaceBelow > 230 ? rect.bottom + 4 : Math.max(10, rect.top - 230),
												right: Math.max(10, window.innerWidth - rect.right)
											};
											menuFor = profile.id;
										}
									}}
									aria-label="More actions for {profile.name}"
									aria-haspopup="menu"
									aria-expanded={menuFor === profile.id}
								>
									⋯
								</button>
								{#if menuFor === profile.id}
									<div class="menu menu-surface" role="menu" style="top: {menuPos.top}px; right: {menuPos.right}px;">
										<button class="menu-row" role="menuitem" onclick={() => ((editing = profile), (menuFor = null))}>Edit…</button>
										<button class="menu-row" role="menuitem" onclick={() => ((renaming = profile.id), (menuFor = null))}>Rename</button>
										<button class="menu-row" role="menuitem" onclick={() => (app.duplicate(profile.id), (menuFor = null))}>Duplicate</button>
										<hr />
										<button class="menu-row" role="menuitem" onclick={() => copyLink(profile)}>Copy link</button>
										<button class="menu-row" role="menuitem" onclick={() => ((sharing = profile), (menuFor = null))}>Show QR code</button>
										<hr />
										<button class="menu-row danger" role="menuitem" onclick={() => ((deleteTarget = profile), (menuFor = null))}>Delete…</button>
									</div>
								{/if}
							</span>
						</li>
					{/each}
					{#if section.items.length === 0}<li class="item"><span class="muted">No matches.</span></li>{/if}
				</ul>
			</div>
		{/each}
		{#if query.trim() && sections.length === 0}
			<p class="no-match">No servers match “{query.trim()}”.</p>
		{/if}
	{/if}

	{#if app.profiles.length || app.subscriptions.length || showSubForm}
	<div class="section">
		<div class="section-head"><span class="caption">Subscriptions</span></div>
		<div class="group">
			{#each app.subscriptions as sub (sub.id)}
				{@const q = quota(sub)}
				{#if editingSub === sub.id}
					<SubscriptionForm
						subscription={sub}
						busy={subBusy}
						error={subError}
						submitLabel="Save and refresh"
						onsubmit={(name, url, options) => saveSubscription(sub.id, name, url, options)}
						oncancel={() => (editingSub = null)}
					/>
				{:else}
					<div class="item sub-row">
						<div class="sub-top">
							<span class="grow">
								<strong>{sub.name}</strong>
								<span class="sub">{app.profiles.filter((p) => p.subscriptionId === sub.id).length} servers · updated {ago(sub.lastUpdated)}</span>
							</span>
							<button class="btn small" onclick={() => app.refreshSubscription(sub.id)}>Refresh</button>
							<button class="btn small" onclick={() => openSubForm(sub.id)}>Edit</button>
							<button class="btn small danger" onclick={() => (deleteSubTarget = sub)}>Remove</button>
						</div>
						{#if sub.lastError}<span class="error">{sub.lastError}</span>{/if}
						{#if q}
							<div class="quota">
								{#if q.percent !== null}<div class="meter" class:low={q.low}><div style:width="{q.percent}%"></div></div>{/if}
								<span class="sub">{q.text}</span>
							</div>
						{/if}
					</div>
				{/if}
			{/each}
			{#if showSubForm}
				{#key subUrl}
					<SubscriptionForm busy={subBusy} error={subError} initialUrl={subUrl} submitLabel="Add" onsubmit={addSubscription} oncancel={() => ((showSubForm = false), (subError = null))} />
				{/key}
			{:else}
				<div class="item">
					<button class="linkbtn" onclick={() => openSubForm(null)}>+ Add subscription…</button>
					{#if app.subscriptions.length === 0}<span class="sub">Get a list of servers from a URL and keep it up to date. Share links, Clash and sing-box lists all work.</span>{/if}
				</div>
			{/if}
		</div>
	</div>
	{/if}
</div>

<ConfirmDialog
	open={deleteTarget !== null}
	title="Delete server?"
	message={`“${stripFlag(deleteTarget?.name ?? '')}” will be removed from this app. This cannot be undone.`}
	onconfirm={() => (deleteTarget && app.remove(deleteTarget.id), (deleteTarget = null))}
	onclose={() => (deleteTarget = null)}
/>
<ConfirmDialog
	open={deleteSubTarget !== null}
	title="Remove subscription?"
	message={`“${deleteSubTarget?.name ?? ''}” and all the servers that came from it will be removed.`}
	confirmLabel="Remove"
	onconfirm={() => (deleteSubTarget && app.removeSubscription(deleteSubTarget.id), (deleteSubTarget = null))}
	onclose={() => (deleteSubTarget = null)}
/>

<ConfirmDialog
	open={confirmPrune}
	title="Remove unreachable servers?"
	message={pruneMessage}
	confirmLabel="Remove"
	onconfirm={() => ((confirmPrune = false), app.removeProfiles(unreachable.map((p) => p.id)))}
	onclose={() => (confirmPrune = false)}
/>

<ImportDialog bind:open={importing} initial={importText} onsubscription={(url) => (openSubForm(null), (subUrl = url))} onmanual={async () => (editing = await api.newProfile(protocols.list[0]?.id ?? 'vless'))} />
<ProfileDialog profile={editing} onclose={() => (editing = null)} />
<QrDialog profile={sharing} onclose={() => (sharing = null)} />

<style>
	.page {
		container-type: inline-size;
		display: grid;
		gap: 18px;
		align-content: start;
	}
	.toolbar {
		display: flex;
		gap: 8px;
		align-items: center;
	}
	.toolbar .input {
		flex: 1;
		min-width: 0;
	}
	.count {
		font-size: var(--text-xs);
		color: var(--fg-muted);
	}
	ul {
		list-style: none;
		margin: 0;
		padding: 0;
	}
	.row {
		position: relative;
		gap: 8px;
		padding-block: 4px;
		padding-right: 8px;
	}
	.row.selected {
		background: color-mix(in srgb, var(--accent) 12%, transparent);
	}
	.list.compact .row {
		padding-block: 0;
	}
	.list.compact .proto,
	.list.compact .spark {
		display: none;
	}
	.pick {
		display: flex;
		align-items: center;
		gap: 10px;
		padding: 6px 4px;
		border: 0;
		background: none;
		text-align: left;
	}
	.tick {
		flex: none;
		width: 12px;
		height: 10px;
		color: var(--link);
		visibility: hidden;
	}
	.selected .tick {
		visibility: visible;
	}
	.flag {
		flex: none;
		font-size: var(--text-xl);
	}
	.text {
		display: grid;
		min-width: 0;
	}
	.text strong {
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-weight: 600;
	}
	.text small {
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-size: var(--text-xs);
		color: var(--fg-muted);
	}
	.rename {
		font-weight: 600;
		min-height: 24px;
		padding: 1px 6px;
		width: 100%;
	}
	.proto {
		flex: none;
		width: 110px;
		font-size: var(--text-sm);
		color: var(--fg-muted);
	}
	.spark {
		flex: none;
		width: 56px;
	}
	.ping {
		flex: none;
		width: 84px;
		min-height: 26px;
		padding: 0 8px;
		border: 0;
		background: none;
		border-radius: var(--r-control);
		text-align: left;
		font-size: var(--text-sm);
		font-variant-numeric: tabular-nums;
	}
	.ping:hover {
		background: var(--control);
	}
	.ping .muted {
		color: var(--fg-muted);
	}
	.icon-btn {
		font-size: var(--text-lg);
	}
	.star.on {
		color: var(--warn);
	}
	.menu-wrap {
		position: relative;
		flex: none;
	}
	.menu {
		position: fixed;
		z-index: 999;
		min-width: 178px;
		display: grid;
	}
	.menu-row:hover,
	.menu-row:focus-visible {
		background: var(--accent-fill);
		color: white;
		outline: none;
	}
	.menu-row.danger {
		color: var(--danger-text);
	}
	.menu-row.danger:hover,
	.menu-row.danger:focus-visible {
		background: #d70015;
		color: white;
	}
	.menu hr {
		width: calc(100% - 20px);
		margin: 5px 10px;
		border: 0;
		border-top: 1px solid var(--hairline);
	}
	.empty {
		display: grid;
		justify-items: center;
		gap: 6px;
		padding: 56px 24px 40px;
		text-align: center;
	}
	.empty h2 {
		margin: 0;
		font-size: var(--text-xl);
	}
	.empty p {
		margin: 0;
		max-width: 360px;
		color: var(--fg-muted);
		line-height: 1.5;
	}
	.empty-actions {
		display: flex;
		gap: 8px;
		margin-top: 12px;
	}
	.no-match {
		margin: 0;
		text-align: center;
		color: var(--fg-muted);
	}
	.muted {
		color: var(--fg-muted);
	}
	.error {
		font-size: var(--text-sm);
		color: var(--danger-text);
	}
	.sub-row {
		display: grid;
		gap: 6px;
		align-items: stretch;
	}
	.sub-top {
		display: flex;
		align-items: center;
		gap: 8px;
	}
	.sub-top .grow {
		display: grid;
	}
	.quota {
		display: grid;
		gap: 4px;
	}
	.meter {
		height: 5px;
		border-radius: 3px;
		background: var(--control);
		overflow: hidden;
	}
	.meter div {
		height: 100%;
		background: var(--accent);
	}
	.meter.low div {
		background: var(--warn);
	}
	@container (max-width: 560px) {
		.proto,
		.spark {
			display: none;
		}
	}
</style>
