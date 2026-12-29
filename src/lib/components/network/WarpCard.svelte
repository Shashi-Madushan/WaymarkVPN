<script lang="ts">
	import { onMount } from 'svelte';
	import { app } from '$lib/app.svelte';
	import { featuresApi, type WarpView } from '$lib/features';
	import { saveToggle } from '$lib/toggle';
	import FeatureHead from './FeatureHead.svelte';

	let view = $state<WarpView | null>(null);
	let busy = $state(false);

	onMount(async () => {
		view = await featuresApi.warpGet().catch(() => null);
	});

	async function run(action: () => Promise<WarpView>): Promise<boolean> {
		busy = true;
		try {
			view = await action();
			return true;
		} catch (e) {
			app.notify(String(e));
			return false;
		} finally {
			busy = false;
		}
	}

	const pending = $derived(!!view && app.connected && view.enabled !== view.active);
	const status = $derived(!view ? '' : !view.registered ? 'Not set up' : !view.enabled ? 'Off' : pending ? 'Reconnect to apply' : app.connected ? 'Active' : 'On');
	const tone = $derived(pending ? 'warn' : view?.enabled ? 'ok' : 'off');
</script>

<section class="card">
	<FeatureHead title="Cloudflare WARP chain" text="Websites see a Cloudflare address instead of your VPN server's." {status} {tone}>
		{#if view?.registered}
			<input type="checkbox" role="switch" aria-label="WARP chain" checked={view.enabled} disabled={busy} onchange={(e) => saveToggle(e, (on) => run(() => featuresApi.warpSetEnabled(on)))} />
		{/if}
	</FeatureHead>
	<div class="body">
		<p class="path"><span>You</span> › <span>Your VPN server</span> › <span class="hl">Cloudflare WARP</span> › <span>Website</span></p>
		{#if view?.registered}
			<p class="note">Registered with address <b class="tabular">{view.address}</b>. The WARP link travels through your VPN server. Turning it on or off applies at your next connect.</p>
			<div class="actions">
				<button class="btn" disabled={busy} onclick={() => run(featuresApi.warpRegister)}>{busy ? 'Working…' : 'Get a new WARP identity'}</button>
				<button class="btn danger" disabled={busy} onclick={() => run(featuresApi.warpForget)}>Remove WARP</button>
			</div>
		{:else if view}
			<p class="note">One click creates a free WARP identity on this computer. This sends a registration request to Cloudflare and nothing else about you. Needs a server that allows UDP.</p>
			<div class="actions">
				<button class="btn primary" disabled={busy} onclick={() => run(featuresApi.warpRegister)}>{busy ? 'Setting up…' : 'Set up WARP'}</button>
			</div>
		{/if}
	</div>
</section>

<style>
	.body {
		display: grid;
		gap: 8px;
		padding: 0 14px 14px;
	}
	.path {
		display: flex;
		flex-wrap: wrap;
		gap: 6px;
		margin: 0;
		color: var(--fg-muted);
		font-size: var(--text-sm);
	}
	.path span {
		padding: 2px 9px;
		border-radius: var(--r-tag);
		background: var(--control);
	}
	.path .hl {
		background: color-mix(in srgb, #f6821f 20%, transparent);
		color: var(--warn-text);
	}
	.note {
		margin: 0;
		color: var(--fg-muted);
		font-size: var(--text-sm);
	}
	.actions {
		display: flex;
		flex-wrap: wrap;
		gap: 8px;
	}
</style>
