<script lang="ts">
	import { adblock } from '$lib/adblock.svelte';
	import type { AdblockView } from '$lib/features';
	import { saveToggle } from '$lib/toggle';

	let { view }: { view: AdblockView } = $props();
</script>

<span class="caption">How it blocks</span>
<div class="card box">
	<label>
		<span><strong>Layer 1: name lookups</strong><small>Answers a blocked name with an empty address, so the app never finds the ad server.</small></span>
		<input type="checkbox" checked={view.settings.dnsLayer} onchange={(e) => saveToggle(e, (on) => adblock.save({ dnsLayer: on }))} />
	</label>
	<label>
		<span><strong>Layer 2: connections</strong><small>Cuts connections to blocked names that skipped the lookup, such as apps with their own DNS.</small></span>
		<input type="checkbox" checked={view.settings.connectionLayer} onchange={(e) => saveToggle(e, (on) => adblock.save({ connectionLayer: on }))} />
	</label>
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
</style>
