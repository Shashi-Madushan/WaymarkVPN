<script lang="ts">
	import { readImage, readText } from '@tauri-apps/plugin-clipboard-manager';
	import { protocols } from '$lib/protocols.svelte';
	import { app } from '$lib/app.svelte';
	import { importMessage, isWireGuardFile } from '$lib/format';
	import { decodeImage, decodeRgba, isImageFile, webAddress } from '$lib/qr';
	import { api, type ImportPreview } from '$lib/api';
	import Dialog from './Dialog.svelte';

	let {
		open = $bindable(),
		initial = '',
		onmanual,
		onsubscription
	}: {
		open: boolean;
		initial?: string;
		onmanual?: () => void;
		/** A lone web address was pasted or read from a QR code; offered as a subscription. */
		onsubscription?: (url: string) => void;
	} = $props();

	let text = $state('');
	let error = $state<string | null>(null);
	let dragging = $state(false);
	let busy = $state(false);
	let fileInput: HTMLInputElement;

	const found = $derived(text.split(/\s+/).filter((t) => protocols.isLink(t)).length);
	/** A Clash or sing-box configuration file. The backend reads the servers out of it. */
	const wireGuardFile = $derived(isWireGuardFile(text));
	const isConfig = $derived(/^proxies:/m.test(text) || /^\s*\{[\s\S]*"(outbounds|endpoints)"\s*:/.test(text) || wireGuardFile);
	let dropped = $state<{ name: string; text: string } | null>(null);
	const ready = $derived(found > 0 || isConfig);
	const address = $derived(found === 0 && !isConfig ? webAddress(text) : null);
	let reading = $state(false);

	type Probe = { state: 'checking' } | { state: 'ok'; ms: number } | { state: 'fail'; reason: string } | { state: 'skip' };
	let preview = $state<ImportPreview | null>(null);
	let probes = $state<Probe[]>([]);
	let checking = $state(false);
	let checkedText = '';

	// The check belongs to the text it was run on.
	$effect(() => {
		if (text !== checkedText) {
			preview = null;
			probes = [];
		}
	});

	async function check() {
		checking = true;
		error = null;
		const mine = text;
		checkedText = mine;
		try {
			const result = await api.previewImport(mine, dropped?.text === mine ? dropped.name : undefined);
			if (checkedText !== mine) return;
			preview = result;
			probes = result.servers.map((s) => (s.checkable ? { state: 'checking' } : { state: 'skip' }));
			const queue = result.servers.map((s, i) => [s, i] as const).filter(([s]) => s.checkable);
			await Promise.all(
				Array.from({ length: Math.min(8, queue.length) }, async () => {
					for (let next = queue.shift(); next; next = queue.shift()) {
						const [server, i] = next;
						const outcome = await api.probeServer(server.server, server.port).then(
							(ms): Probe => ({ state: 'ok', ms }),
							(reason): Probe => ({ state: 'fail', reason: String(reason) })
						);
						if (checkedText === mine) probes[i] = outcome;
					}
				})
			);
		} catch (err) {
			error = String(err);
		} finally {
			checking = false;
		}
	}

	$effect(() => {
		if (open) {
			error = null;
			dragging = false;
			text = initial;
			if (!initial) pasteFromClipboard();
		}
	});

	async function pasteFromClipboard() {
		try {
			const clip = ((await readText()) ?? '').trim();
			if (protocols.hasLink(clip)) text = clip;
		} catch {
		}
	}

	async function loadFile(file: File | undefined) {
		if (!file) return;
		if (isImageFile(file)) return readQr(() => decodeImage(file), 'No QR code found in this image.');
		try {
			text = await file.text();
			dropped = { name: file.name, text };
			error = null;
		} catch (err) {
			error = `Could not read the file: ${err}`;
		}
	}

	/** Puts the text of a QR code in the box, so it is checked like pasted text before adding. */
	async function readQr(decode: () => Promise<string | null>, notFound: string) {
		reading = true;
		try {
			const decoded = await decode();
			if (decoded) {
				text = decoded;
				dropped = null;
				error = null;
			} else {
				error = notFound;
			}
		} catch (err) {
			error = `Could not read the image: ${err}`;
		} finally {
			reading = false;
		}
	}

	function qrFromClipboard() {
		readQr(async () => {
			const image = await readImage().catch(() => null);
			if (!image) throw 'the clipboard has no image';
			const { width, height } = await image.size();
			return decodeRgba(new Uint8ClampedArray(await image.rgba()), width, height);
		}, 'No QR code found in the image on the clipboard.');
	}

	function onpaste(e: ClipboardEvent) {
		const file = [...(e.clipboardData?.files ?? [])].find(isImageFile);
		if (!file) return;
		e.preventDefault();
		readQr(() => decodeImage(file), 'No QR code found in the pasted image.');
	}

	function ondrop(e: DragEvent) {
		e.preventDefault();
		dragging = false;
		loadFile(e.dataTransfer?.files?.[0]);
	}

	async function save() {
		busy = true;
		const { summary, error: failure } = await app.importText(text, dropped?.text === text ? dropped.name : undefined);
		busy = false;
		error = failure;
		if (summary) {
			app.notify(importMessage(summary), 'info');
			text = '';
			open = false;
		}
	}

	function manual() {
		open = false;
		onmanual?.();
	}
</script>

<Dialog {open} title="Add server" subtitle="Paste server links or a Clash or sing-box configuration, or drop a file or a QR code image." onclose={() => (open = false)}>
	<div
		class="drop"
		class:dragging
		ondragover={(e) => (e.preventDefault(), (dragging = true))}
		ondragleave={() => (dragging = false)}
		{ondrop}
		role="region"
		aria-label="Drop a file with links"
	>
		<textarea class="input mono" bind:value={text} {onpaste} rows="6" spellcheck="false" placeholder="vless://…  trojan://…  ss://…  hysteria2://…  tuic://…  wireguard://…  or a WireGuard .conf file" aria-label="Server links"></textarea>
		{#if dragging}<div class="overlay">Drop the file to load its servers</div>{/if}
	</div>

	<div class="meta">
		<span class="found" class:ok={ready}>
			{#if reading}Reading the QR code…{:else if address}A web address, likely a subscription{:else if wireGuardFile}WireGuard file: its server will be added{:else if isConfig}Configuration file: its servers will be added{:else if found > 0}{found} link{found === 1 ? '' : 's'} ready to add{:else if text.trim()}No supported links found{:else}Nothing pasted yet{/if}
		</span>
		<span class="links">
			<input type="file" accept=".txt,.json,.yaml,.yml,.conf,text/plain,image/*" hidden bind:this={fileInput} onchange={(e) => loadFile(e.currentTarget.files?.[0])} />
			<button type="button" class="linkbtn" onclick={() => fileInput.click()}>Choose file…</button>
			<button type="button" class="linkbtn" onclick={qrFromClipboard} disabled={reading}>QR from clipboard</button>
			<button type="button" class="linkbtn" onclick={manual}>Enter details manually</button>
		</span>
	</div>

	{#if error}<p class="error" role="alert">{error}</p>{/if}

	{#if preview}
		<div class="check" aria-live="polite">
			{#each preview.servers as server, i (i)}
				<div class="row">
					<span class="dot {probes[i]?.state}" aria-hidden="true"></span>
					<span class="name" title="{server.protocol} · {server.server}:{server.port}">{server.name}</span>
					<span class="result">
						{#if probes[i]?.state === 'checking'}Checking…
						{:else if probes[i]?.state === 'ok'}Reachable · {probes[i].ms} ms
						{:else if probes[i]?.state === 'fail'}{probes[i].reason}
						{:else}Can't pre-check {server.protocol} (UDP){/if}
					</span>
				</div>
			{/each}
			{#each preview.errors as reason}
				<div class="row"><span class="dot fail" aria-hidden="true"></span><span class="result bad">Skipped: {reason}</span></div>
			{/each}
			{#if !preview.servers.length && !preview.errors.length}<p class="result">No servers were found in this text.</p>{/if}
		</div>
	{/if}

	{#snippet footer()}
		<button class="btn" onclick={() => (open = false)}>Cancel</button>
		{#if ready && !address}
			<button class="btn" disabled={checking || busy} onclick={check}>{checking ? 'Checking…' : 'Check servers'}</button>
		{/if}
		{#if address && onsubscription}
			<button class="btn primary" onclick={() => ((open = false), onsubscription(address))}>Add as subscription</button>
		{:else}
			<button class="btn primary" disabled={!ready || busy} onclick={save}>
				{busy ? 'Adding…' : wireGuardFile ? 'Add server' : isConfig ? 'Add servers' : found > 1 ? `Add ${found} servers` : 'Add server'}
			</button>
		{/if}
	{/snippet}
</Dialog>

<style>
	.drop {
		position: relative;
	}
	textarea {
		width: 100%;
		font-size: var(--text-xs);
		line-height: 1.5;
		display: block;
	}
	.drop.dragging textarea {
		border-color: var(--accent);
	}
	.overlay {
		position: absolute;
		inset: 0;
		display: grid;
		place-items: center;
		border: 2px dashed var(--accent);
		border-radius: var(--r-inner);
		background: color-mix(in srgb, var(--accent) 14%, var(--dialog-bg));
		color: var(--link);
		font-weight: 600;
		pointer-events: none;
	}
	.meta {
		display: flex;
		align-items: center;
		justify-content: space-between;
		flex-wrap: wrap;
		gap: 6px 12px;
		margin-top: -4px;
		font-size: var(--text-sm);
	}
	.found {
		color: var(--fg-muted);
	}
	.found.ok {
		color: var(--ok-text);
		font-weight: 500;
	}
	.links {
		display: flex;
		gap: 14px;
	}
	.check {
		display: grid;
		gap: 4px;
		max-height: 150px;
		overflow: auto;
		padding: 10px 12px;
		border-radius: var(--r-inner);
		background: var(--surface);
		font-size: var(--text-sm);
	}
	.row {
		display: flex;
		align-items: baseline;
		gap: 8px;
	}
	.name {
		flex: 1;
		min-width: 0;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}
	.result {
		color: var(--fg-muted);
		font-size: var(--text-xs);
	}
	.result.bad {
		color: var(--danger-text);
	}
	.dot {
		flex: none;
		width: 7px;
		height: 7px;
		border-radius: 50%;
		background: var(--fg-muted);
	}
	.dot.ok {
		background: var(--ok);
	}
	.dot.fail {
		background: var(--danger);
	}
	.error {
		margin: 0;
		padding: 8px 10px;
		border-radius: var(--r-row);
		font-size: var(--text-sm);
		color: var(--danger-text);
		background: color-mix(in srgb, var(--danger) 10%, transparent);
	}
</style>
