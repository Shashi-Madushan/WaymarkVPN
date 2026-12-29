<script lang="ts">
	import { app } from '$lib/app.svelte';
	import { latencyLabel, latencyTone } from '$lib/format';
	import Icon from './Icon.svelte';

	const via = $derived(app.connected ? 'tunnel' : 'server');
	const check = $derived(
		app.check && app.checkVia === via
			? app.check
			: app.connected && app.delayMs !== null
				? { ms: app.delayMs }
				: undefined
	);
	const pending = $derived(!!check && 'pending' in check);
	const tone = $derived(latencyTone(check));
	const title = $derived(
		app.connected ? 'Check that traffic flows through the tunnel' : 'Check that the server answers'
	);
</script>

<button class="ping {tone}" disabled={pending || !app.activeProfile} {title} onclick={() => app.checkServer()}>
	<Icon name="bolt" size={12} />
	{check ? (pending ? 'Pinging…' : latencyLabel(check)) : 'Ping'}
</button>

<style>
	.ping {
		display: inline-flex;
		align-items: center;
		gap: 5px;
		min-height: 22px;
		padding: 3px 10px;
		border: 0;
		border-radius: var(--r-control);
		background: var(--control);
		color: var(--fg);
		font-size: var(--text-xs);
		font-weight: 500;
		flex: none;
		white-space: nowrap;
	}
	.ping:hover:not(:disabled) {
		background: var(--control-hover);
	}
	.ping.ok {
		color: var(--ok-text);
	}
	.ping.warn {
		color: var(--warn-text);
	}
	.ping.bad {
		color: var(--danger-text);
	}
</style>
