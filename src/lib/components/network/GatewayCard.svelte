<script lang="ts">
	import { writeText } from '@tauri-apps/plugin-clipboard-manager';
	import { onMount } from 'svelte';
	import { app } from '$lib/app.svelte';
	import { featuresApi, type GatewayView } from '$lib/features';
	import { saveToggle } from '$lib/toggle';
	import FeatureHead from './FeatureHead.svelte';

	let view = $state<GatewayView | null>(null);
	let port = $state(2088);
	let reveal = $state(false);

	onMount(async () => {
		view = await featuresApi.gatewayGet().catch(() => null);
		if (view) port = view.port;
	});

	async function save(enabled: boolean): Promise<boolean> {
		try {
			view = await featuresApi.gatewaySet(enabled, port);
			return true;
		} catch (e) {
			app.notify(String(e));
			return false;
		}
	}

	async function newPassword() {
		try {
			view = await featuresApi.gatewayNewPassword();
		} catch (e) {
			app.notify(String(e));
		}
	}

	async function setTransparent(enabled: boolean): Promise<boolean> {
		try {
			view = await featuresApi.gatewaySetTransparent(enabled);
			return true;
		} catch (e) {
			app.notify(String(e));
			return false;
		}
	}

	const copy = (text: string) => writeText(text).then(() => app.notify('Copied.', 'info'));
	const pending = $derived(!!view && app.connected && view.enabled !== view.active);
	const status = $derived(!view ? '' : !view.enabled ? 'Off' : pending ? 'Reconnect to apply' : app.connected ? 'Sharing' : 'On');
</script>

<section class="card">
	<FeatureHead title="Phone gateway" text="Let phones and other devices on your network use this VPN." {status} tone={pending ? 'warn' : view?.enabled ? 'ok' : 'off'}>
		{#if view}
			<input type="checkbox" role="switch" aria-label="Phone gateway" checked={view.enabled} onchange={(e) => saveToggle(e, save)} />
		{/if}
	</FeatureHead>
	{#if view}
		{@const v = view}
		<div class="body">
			{#if view.transparentSupported}
				<div class="transparent">
					<label>
						<span>
							<strong>Transparent hotspot <em>Experimental</em></strong>
							<small>Phones that join this Mac's Internet Sharing hotspot use the VPN with no proxy settings at all. Works in Full System mode, right away.</small>
						</span>
						<input type="checkbox" role="switch" aria-label="Transparent hotspot" checked={v.transparent} onchange={(e) => saveToggle(e, setTransparent)} />
					</label>
					{#if v.transparent}
						<p class="note">
							{#if !v.sharingNetwork}
								Waiting for Internet Sharing. Open System Settings › General › Sharing, turn on Internet Sharing, share from Ethernet or a USB connection, and share to Wi-Fi.
							{:else if !app.connected || app.status.mode !== 'tun'}
								Internet Sharing is on ({v.sharingNetwork}). Connect in Full System mode and phones on the hotspot will use the VPN.
							{:else}
								Phones on the hotspot ({v.sharingNetwork}) now go through the VPN. Check it from a phone with the Diagnostics page or any IP-check site.
							{/if}
						</p>
					{/if}
				</div>
			{/if}
			{#if view.enabled}
				<div class="grid">
					{#each view.addresses as address (address.ip)}
						<div class="line">
							<span class="k">{address.label}</span>
							<code class="tabular">{address.ip}:{view.port}</code>
							<button class="btn" onclick={() => copy(`${address.ip}:${view?.port}`)}>Copy</button>
						</div>
					{:else}
						<p class="note">No local network address was found. Connect to Wi-Fi or Ethernet first.</p>
					{/each}
					<div class="line">
						<span class="k">Login</span>
						<code>{view.username} / {reveal ? view.password : '••••••••••••'}</code>
						<button class="btn" onclick={() => (reveal = !reveal)}>{reveal ? 'Hide' : 'Show'}</button>
						<button class="btn" onclick={() => copy(v.password)}>Copy password</button>
					</div>
				</div>
				<ol class="steps">
					<li><b>iPhone:</b> Settings › Wi-Fi › (i) next to your network › Configure Proxy › Manual. Enter the address and port above, turn on Authentication, and enter the login.</li>
					<li><b>Android:</b> Settings › Wi-Fi › your network › Edit › Proxy › Manual. Enter the address and port. For a login, use an app that supports one, since the Wi-Fi setting does not ask for it.</li>
				</ol>
			{/if}
			<div class="line">
				<label for="gw-port" class="k">Port</label>
				<input id="gw-port" class="input num" type="number" min="1024" max="65535" bind:value={port} onchange={() => save(view!.enabled)} />
				{#if view.enabled}<button class="btn" onclick={newPassword}>New password</button>{/if}
			</div>
			<p class="note">The proxy above works on any network, including Wi-Fi you are both on. Only devices that know the login can connect. Applies at your next connect.</p>
		</div>
	{/if}
</section>

<style>
	.body {
		display: grid;
		gap: 10px;
		padding: 0 14px 14px;
	}
	.grid {
		display: grid;
		gap: 6px;
	}
	.line {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 8px;
	}
	.k {
		min-width: 130px;
		color: var(--fg-muted);
		font-size: var(--text-sm);
	}
	code {
		padding: 3px 8px;
		border-radius: 7px;
		background: var(--surface-strong);
		font-size: var(--text-sm);
	}
	.num {
		width: 100px;
	}
	.steps {
		display: grid;
		gap: 4px;
		margin: 0;
		padding-left: 18px;
		color: var(--fg-muted);
		font-size: var(--text-sm);
	}
	.transparent {
		border: 1px solid var(--hairline);
		border-radius: var(--radius-sm);
	}
	.transparent label {
		display: flex;
		justify-content: space-between;
		align-items: center;
		gap: 16px;
		padding: 10px 12px;
	}
	.transparent label span {
		display: grid;
	}
	.transparent small {
		color: var(--fg-muted);
	}
	.transparent em {
		margin-left: 6px;
		padding: 1px 7px;
		border-radius: 99px;
		background: color-mix(in srgb, var(--warn) 20%, transparent);
		color: var(--warn);
		font-size: var(--text-xs);
		font-style: normal;
		font-weight: 500;
	}
	.transparent .note {
		padding: 0 12px 10px;
	}
	.note {
		margin: 0;
		color: var(--fg-muted);
		font-size: var(--text-sm);
	}
</style>
