<script lang="ts">
	import { adblock } from '$lib/adblock.svelte';
	import type { AdblockView } from '$lib/features';
	import { formatBytes } from '$lib/format';
	import { saveToggle } from '$lib/toggle';
	import Segmented from '../Segmented.svelte';

	let { view }: { view: AdblockView } = $props();

	const when = (seconds: number | null) => (seconds ? new Date(seconds * 1000).toLocaleDateString(undefined, { month: 'short', day: 'numeric' }) : '');
</script>

<span class="caption">Block lists</span>
<div class="card box">
	<div class="row">
		<span><strong>How much to block</strong><small>Standard blocks advertising. Strict also blocks trackers and analytics, which can break some sites and apps.</small></span>
		<Segmented
			label="How much to block"
			value={view.settings.level}
			options={[{ value: 'standard', label: 'Standard' }, { value: 'strict', label: 'Strict' }]}
			onchange={(level) => adblock.save({ level })}
		/>
	</div>
	<label>
		<span><strong>Layer 1: name lookups</strong><small>Answers a blocked name with an empty address, so the app never finds the ad server.</small></span>
		<input type="checkbox" checked={view.settings.dnsLayer} onchange={(e) => saveToggle(e, (on) => adblock.save({ dnsLayer: on }))} />
	</label>
	<label>
		<span><strong>Layer 2: connections</strong><small>Cuts connections to blocked names that skipped the lookup, such as apps with their own DNS.</small></span>
		<input type="checkbox" checked={view.settings.connectionLayer} onchange={(e) => saveToggle(e, (on) => adblock.save({ connectionLayer: on }))} />
	</label>
	{#each view.lists as list (list.name)}
		<div class="row list">
			<span><strong>{list.label}</strong><small>{list.present ? `${formatBytes(list.bytes)} · updated ${when(list.modified)}` : 'Not downloaded yet'}</small></span>
			<em class:ok={list.present}>{list.present ? 'Ready' : 'Waiting'}</em>
		</div>
	{/each}
	<div class="row">
		<span><strong>Update lists</strong><small>Lists refresh by themselves every few days. Updating works best while connected.</small></span>
		<button class="btn" disabled={adblock.busy || !view.settings.enabled} onclick={() => adblock.updateLists()}>{adblock.busy ? 'Updating…' : 'Update now'}</button>
	</div>
	<div class="row">
		<span><strong>Clear counts</strong><small>Starts the numbers above from zero. This cannot be undone.</small></span>
		<button class="btn danger" onclick={() => adblock.clearStats()}>Clear counts</button>
	</div>
</div>

<style>
	.box {
		display: grid;
	}
	label,
	.row {
		display: flex;
		justify-content: space-between;
		align-items: center;
		gap: 16px;
		padding: 12px 14px;
	}
	label + label,
	.box > * + * {
		border-top: 1px solid var(--hairline);
	}
	span {
		display: grid;
	}
	small {
		color: var(--fg-muted);
	}
	em {
		color: var(--fg-muted);
		font-size: var(--text-sm);
		font-style: normal;
	}
	em.ok {
		color: var(--ok-text);
	}
</style>
