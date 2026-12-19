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
	{#if view.captureSupported}
		<label>
			<span><strong>Send this Mac's lookups through the tunnel</strong><small>Needed when your router is your DNS: those lookups never reach the blocker otherwise. Changes your DNS while connected in Full System mode and puts it back when you disconnect. Applies at your next connect.</small></span>
			<input type="checkbox" checked={view.settings.captureDns} onchange={(e) => saveToggle(e, (on) => adblock.save({ captureDns: on }))} />
		</label>
	{/if}
	<label>
		<span><strong>Keep browsers from going around it</strong><small>Tells Firefox not to switch to its own secure DNS by itself and turns off iCloud Private Relay while connected, because both hide lookups from the blocker. Applies at your next connect.</small></span>
		<input type="checkbox" checked={view.settings.blockBypass} onchange={(e) => saveToggle(e, (on) => adblock.save({ blockBypass: on }))} />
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
