<script lang="ts">
	import type { AdblockStats, AdblockView } from '$lib/features';
	import { adblock } from '$lib/adblock.svelte';
	import { app } from '$lib/app.svelte';
	import { saveToggle } from '$lib/toggle';
	import Icon from '../Icon.svelte';

	let { view, stats }: { view: AdblockView; stats: AdblockStats } = $props();

	const enabled = $derived(view.settings.enabled);
	const today = $derived(stats.today.dns + stats.today.connection);
	const pending = $derived(app.connected && enabled !== view.active);
	const status = $derived.by(() => {
		if (!enabled) return 'Off. Ads and trackers load as usual.';
		if (pending) return 'Turned on. Reconnect to start blocking.';
		if (!app.connected) return 'On. Blocking starts when you connect.';
		const layers = [view.settings.dnsLayer && 'name lookups', view.settings.connectionLayer && 'connections'].filter(Boolean);
		return `Blocking through ${layers.join(' and ')}.`;
	});
</script>

<section class="card hero" class:on={enabled}>
	<span class="badge"><Icon name="shield" size={22} /></span>
	<div class="text">
		<strong>Ad blocker</strong>
		<small>{status}</small>
	</div>
	<div class="count" aria-live="polite">
		<b class="tabular">{today.toLocaleString()}</b>
		<small>blocked today</small>
	</div>
	<label class="switch" title="Turn the ad blocker on or off">
		<input type="checkbox" role="switch" checked={enabled} aria-label="Ad blocker" onchange={(e) => saveToggle(e, (on) => adblock.save({ enabled: on }))} />
	</label>
</section>

<style>
	.hero {
		display: flex;
		align-items: center;
		gap: 14px;
		padding: 14px 16px;
	}
	.badge {
		display: grid;
		place-items: center;
		width: 40px;
		height: 40px;
		border-radius: var(--r-inner);
		background: var(--control);
		color: var(--fg-muted);
	}
	.on .badge {
		background: color-mix(in srgb, var(--ok) 18%, transparent);
		color: var(--ok-text);
	}
	.text {
		display: grid;
		flex: 1;
		gap: 2px;
		min-width: 0;
	}
	.text strong {
		font-size: var(--text-lg);
	}
	small {
		font-size: var(--text-xs);
		color: var(--fg-muted);
	}
	.count {
		display: grid;
		justify-items: end;
	}
	.count b {
		font-size: var(--text-2xl);
		font-weight: 600;
		line-height: 1.1;
	}
</style>
