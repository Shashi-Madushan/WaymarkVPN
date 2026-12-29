<script lang="ts">
	import { api } from '$lib/api';
	import { app } from '$lib/app.svelte';
	import { core } from '$lib/core.svelte';
	import { crashLog } from '$lib/crashLog.svelte';
	import type { Page } from './Sidebar.svelte';

	let { onnavigate }: { onnavigate: (page: Page) => void } = $props();

	const failure = $derived(app.status.state === 'disconnected' ? app.status.failure : null);
	const down = $derived(app.tunnelDown);
	const blocked = $derived(app.status.blocked && app.reliability.killSwitch);
	let unblocking = $state(false);

	async function unblock() {
		unblocking = true;
		try {
			await api.unblockInternet();
		} finally {
			unblocking = false;
		}
	}

	function act(action: string | null) {
		if (action === 'installEngine') core.promptInstall = true;
		else if (action === 'diagnostics') onnavigate('diagnostics');
		else app.toggle();
	}
</script>

{#if blocked}
	<div class="banner danger" role="alert">
		<div class="banner-text">
			<strong>Internet is blocked by the kill switch</strong>
			<small>
				{app.status.state === 'connected'
					? 'The tunnel stopped carrying traffic, so nothing else is allowed out. It lifts when the tunnel is back.'
					: 'Reconnecting. Nothing is allowed out until the tunnel is back, so your real address stays hidden.'}
			</small>
		</div>
		<div class="banner-actions">
			<button class="btn" disabled={unblocking} onclick={unblock}>{unblocking ? 'Working…' : 'Unblock internet'}</button>
		</div>
	</div>
{:else if failure}
	<div class="banner danger" role="alert">
		<div class="banner-text">
			<strong>{failure.title}</strong>
			<small>{failure.detail}</small>
		</div>
		<div class="banner-actions">
			<button class="btn primary" onclick={() => act(failure.action)}>
				{failure.action === 'installEngine' ? 'Download engine' : failure.action === 'diagnostics' ? 'Open diagnostics' : 'Try again'}
			</button>
			{#if failure.code === 'engineStopped'}<button class="btn" onclick={() => crashLog.show()}>View crash log</button>{/if}
		</div>
	</div>
{:else if down}
	<div class="banner danger" role="alert">
		<div class="banner-text">
			<strong>Connected, but no internet</strong>
			<small>{app.status.reason?.message ?? 'Traffic is not getting through the tunnel.'}</small>
		</div>
		<div class="banner-actions">
			{#if app.profiles.length > 1}<button class="btn" onclick={() => app.switchServer()}>Try another server</button>{/if}
			<button class="btn primary" onclick={() => app.restartTunnel()}>Reconnect</button>
			<button class="btn" onclick={() => onnavigate('diagnostics')}>Diagnostics</button>
			<button class="btn" onclick={() => app.toggle()}>Disconnect</button>
		</div>
	</div>
{/if}
