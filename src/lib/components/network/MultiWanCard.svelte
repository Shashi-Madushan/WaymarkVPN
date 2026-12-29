<script lang="ts">
	import { onMount } from 'svelte';
	import { app } from '$lib/app.svelte';
	import { featuresApi, type MultiWanView } from '$lib/features';
	import { saveToggle } from '$lib/toggle';
	import FeatureHead from './FeatureHead.svelte';

	let view = $state<MultiWanView | null>(null);

	onMount(async () => {
		view = await featuresApi.multiwanGet().catch(() => null);
	});

	async function save(change: Partial<{ enabled: boolean; links: { interface: string; enabled: boolean }[] }>): Promise<boolean> {
		if (!view) return false;
		try {
			view = await featuresApi.multiwanSet({ ...$state.snapshot(view.settings), ...change });
			return true;
		} catch (e) {
			app.notify(String(e));
			return false;
		}
	}

	const chosen = (name: string) => !!view?.settings.links.find((l) => l.interface === name)?.enabled;

	function toggleLink(name: string, enabled: boolean) {
		const others = (view?.settings.links ?? []).filter((l) => l.interface !== name);
		return save({ links: [...others, { interface: name, enabled }] });
	}

	const count = $derived(view?.settings.links.filter((l) => l.enabled).length ?? 0);
	const pending = $derived(!!view && app.connected && view.settings.enabled !== view.active);
	const status = $derived(!view?.supported ? 'Not on this system yet' : !view.settings.enabled ? 'Off' : pending ? 'Reconnect to apply' : `${count} link${count === 1 ? '' : 's'}`);
</script>

<section class="card">
	<FeatureHead title="Multiple network links" text="Use Wi-Fi, Ethernet and a phone shared by USB or hotspot together." {status} tone={pending ? 'warn' : view?.settings.enabled ? 'ok' : 'off'}>
		{#if view?.supported}
			<input type="checkbox" role="switch" aria-label="Multiple network links" checked={view.settings.enabled} onchange={(e) => saveToggle(e, (enabled) => save({ enabled }))} />
		{/if}
	</FeatureHead>
	{#if view?.supported}
		<div class="body">
			<ul>
				{#each view.adapters as adapter (adapter.interface)}
					<li>
						<label class="check">
							<input type="checkbox" checked={chosen(adapter.interface)} onchange={(e) => saveToggle(e, (on) => toggleLink(adapter.interface, on))} />
							<span><strong>{adapter.name}</strong><small>{adapter.interface}{adapter.address ? ` · ${adapter.address}` : ''}</small></span>
						</label>
						<em class:ok={adapter.active}>{adapter.active ? 'Connected' : 'Not connected'}</em>
					</li>
				{:else}
					<li class="note">No network links were found.</li>
				{/each}
			</ul>
			<p class="note">The VPN connects over every link you tick and each new connection uses whichever is fastest at that moment. If one link drops, traffic moves to the others. This does not add the speeds together for a single download. Applies at your next connect.</p>
		</div>
	{:else if view}
		<p class="body note">This is available on macOS first.</p>
	{/if}
</section>

<style>
	.body {
		display: grid;
		gap: 10px;
		padding: 0 14px 14px;
	}
	ul {
		display: grid;
		margin: 0;
		padding: 0;
		list-style: none;
	}
	li {
		display: flex;
		justify-content: space-between;
		align-items: center;
		gap: 12px;
		padding: 8px 0;
	}
	li + li {
		border-top: 1px solid var(--hairline);
	}
	label {
		display: flex;
		align-items: center;
		gap: 10px;
	}
	label span {
		display: grid;
	}
	small,
	.note {
		margin: 0;
		color: var(--fg-muted);
		font-size: var(--text-sm);
	}
	em {
		color: var(--fg-muted);
		font-size: var(--text-xs);
		font-style: normal;
	}
	em.ok {
		color: var(--ok-text);
	}
</style>
