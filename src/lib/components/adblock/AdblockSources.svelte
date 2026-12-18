<script lang="ts">
	import { adblock } from '$lib/adblock.svelte';
	import type { AdblockView } from '$lib/features';
	import { saveToggle } from '$lib/toggle';
	import Segmented from '../Segmented.svelte';

	let { view }: { view: AdblockView } = $props();

	let address = $state('');
	let name = $state('');
	let finderUrl = $state('');
	let editing = $state(false);

	const count = (n: number | null) => (n === null ? '' : `${n.toLocaleString()} names`);
	const when = (s: number | null) => (s ? new Date(s * 1000).toLocaleString(undefined, { month: 'short', day: 'numeric', hour: '2-digit', minute: '2-digit' }) : '');
	const status = (i: number) => {
		const src = view.sources[i];
		if (src.failed) return 'Could not download. Check the address.';
		if (!src.enabled) return 'Off';
		return [count(src.names), src.updated ? `updated ${when(src.updated)}` : 'not downloaded yet'].filter(Boolean).join(' · ');
	};
	const taken = (url: string) => view.settings.sources.some((s) => s.url === url);

	const withSource = (index: number, change: Partial<(typeof view.settings.sources)[number]>) =>
		adblock.save({ sources: view.settings.sources.map((s, i) => (i === index ? { ...s, ...change } : s)) });

	async function add(url: string, label = '') {
		url = url.trim();
		if (url && (await adblock.save({ sources: [...view.settings.sources, { name: label.trim(), url, enabled: true }] }))) {
			address = '';
			name = '';
		}
	}

	async function saveFinder() {
		if (await adblock.save({ suggestionsUrl: finderUrl.trim() })) editing = false;
	}
</script>

<span class="caption">Block lists</span>
<div class="card box">
	<div class="head">
		<span>
			<strong>{view.gravity.names ? `${view.gravity.names.toLocaleString()} names blocked from your lists` : 'No names loaded yet'}</strong>
			<small>{view.gravity.names ? `Combined ${when(view.gravity.builtAt)}` : 'Lists download when you connect, or press Update now.'}</small>
		</span>
		<button class="btn" disabled={adblock.busy || !view.settings.enabled} onclick={() => adblock.updateLists()}>{adblock.busy ? 'Updating…' : 'Update now'}</button>
	</div>
	{#each view.settings.sources as source, i (source.url)}
		<div class="row">
			<span class="grow">
				<strong>{source.name}</strong>
				<small class:bad={view.sources[i]?.failed}>{status(i)}</small>
				<small class="url">{source.url}</small>
			</span>
			<input type="checkbox" aria-label="Use {source.name}" checked={source.enabled} onchange={(e) => saveToggle(e, (on) => withSource(i, { enabled: on }))} />
			<button class="btn" onclick={() => adblock.save({ sources: view.settings.sources.filter((_, n) => n !== i) })}>Remove</button>
		</div>
	{:else}
		<div class="row"><small>No lists. Add one below, or find some.</small></div>
	{/each}
	<form class="row" onsubmit={(e) => (e.preventDefault(), add(address, name))}>
		<input class="input name" placeholder="Name (optional)" aria-label="Name of the list" bind:value={name} autocomplete="off" />
		<input class="input grow" placeholder="https://example.com/hosts.txt" aria-label="Address of a list" bind:value={address} autocomplete="off" spellcheck="false" />
		<button class="btn" disabled={!address.trim()}>Add list</button>
	</form>
	<div class="row">
		<span class="grow"><strong>Find lists</strong><small>Reads a page of recommended lists, like the one Pi-hole users share. You choose which to add.</small></span>
		<button class="btn" disabled={adblock.finding} onclick={() => adblock.findLists()}>{adblock.finding ? 'Looking…' : 'Find lists'}</button>
	</div>
	{#if adblock.suggestions}
		<div class="found">
			{#each adblock.suggestions as item (item.url)}
				<div class="row">
					<span class="grow"><strong>{item.name}</strong><small class="url">{item.url}</small></span>
					<button class="btn" disabled={taken(item.url)} onclick={() => add(item.url, item.name)}>{taken(item.url) ? 'Added' : 'Add'}</button>
				</div>
			{/each}
		</div>
	{/if}
	<div class="row">
		<span class="grow">
			<strong>Where to find lists</strong>
			{#if editing}
				<input class="input" aria-label="Address of the page of recommended lists" bind:value={finderUrl} spellcheck="false" autocomplete="off" />
			{:else}
				<small class="url">{view.settings.suggestionsUrl || 'Not set'}</small>
			{/if}
		</span>
		{#if editing}
			<button class="btn" onclick={saveFinder}>Save</button>
		{:else}
			<button class="btn" onclick={() => ((finderUrl = view.settings.suggestionsUrl), (editing = true))}>Change</button>
		{/if}
	</div>
	<div class="row">
		<span class="grow"><strong>Refresh lists every</strong><small>Lists are downloaded again after this many days.</small></span>
		<Segmented
			label="Refresh lists every"
			value={String(view.settings.refreshDays)}
			options={[{ value: '1', label: '1 day' }, { value: '3', label: '3 days' }, { value: '7', label: '7 days' }]}
			onchange={(days) => adblock.save({ refreshDays: Number(days) })}
		/>
	</div>
	<div class="row">
		<span class="grow"><strong>When a name is blocked</strong><small>The empty address makes apps give up at once. "Does not exist" is what some routers answer.</small></span>
		<Segmented
			label="When a name is blocked"
			value={view.settings.blockMode}
			options={[{ value: 'null', label: 'Empty address' }, { value: 'nxdomain', label: 'Does not exist' }]}
			onchange={(blockMode) => adblock.save({ blockMode })}
		/>
	</div>
</div>

<style>
	.box {
		display: grid;
	}
	.head,
	.row {
		display: flex;
		justify-content: space-between;
		align-items: center;
		gap: 12px;
		padding: 12px 14px;
	}
	.box > * + *,
	.found > * {
		border-top: 1px solid var(--hairline);
	}
	span {
		display: grid;
		min-width: 0;
	}
	.grow {
		flex: 1;
	}
	small {
		color: var(--fg-muted);
	}
	small.bad {
		color: var(--danger-text, var(--fg-muted));
	}
	.url {
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-size: var(--text-xs);
	}
	.name {
		width: 150px;
	}
	.found {
		max-height: 260px;
		overflow: auto;
	}
	input.grow {
		flex: 1;
	}
</style>
