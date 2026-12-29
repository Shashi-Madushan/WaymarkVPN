<script lang="ts">
	import { downloads } from '$lib/downloads.svelte';
	import { formatBytes } from '$lib/format';
	import Icon from './Icon.svelte';
	import ProgressBar from './ProgressBar.svelte';

	let open = $state(false);
	let root = $state<HTMLDivElement>();

	const busy = $derived(downloads.active.length > 0);
	const failed = $derived(downloads.finished.some((i) => i.state === 'failed'));
	const ring = 2 * Math.PI * 9;

	function onwindowpointer(e: PointerEvent) {
		if (open && root && !root.contains(e.target as Node)) open = false;
	}

	/** Turn noisy raw reqwest/URL failures into concise readable text; full detail stays in title tooltip. */
	function friendlyError(raw: string): string {
		if (/error sending request for url/i.test(raw)) {
			return 'Could not reach the download server. Check your connection and try again.';
		}
		if (/no published release/i.test(raw)) {
			return 'No published release was found at the update address yet.';
		}
		if (/stalled/i.test(raw)) {
			return 'Download stalled. Check your connection and try again.';
		}
		return raw.replace(/\s*\(https?:\/\/[^)]+\)/gi, '').trim();
	}
</script>

<svelte:window onpointerdown={onwindowpointer} onkeydown={(e) => e.key === 'Escape' && (open = false)} onblur={() => (open = false)} />

<div class="downloads" bind:this={root}>
	<button
		type="button"
		class="icon-btn trigger"
		class:busy
		class:open
		aria-label={busy ? `Downloads, ${downloads.active.length} in progress` : 'Downloads'}
		aria-haspopup="dialog"
		aria-expanded={open}
		title="Downloads"
		onclick={() => (open = !open)}
	>
		{#if busy}
			<svg class="ring" viewBox="0 0 24 24" aria-hidden="true">
				<circle cx="12" cy="12" r="9" class="track" />
				<circle
					cx="12"
					cy="12"
					r="9"
					class="fill"
					class:spin={downloads.overall === null}
					stroke-dasharray={ring}
					stroke-dashoffset={ring * (1 - (downloads.overall ?? 30) / 100)}
				/>
			</svg>
			<span class="arrow"><Icon name="download" size={11} /></span>
		{:else}
			<Icon name="download" size={15} />
		{/if}
		{#if failed && !busy}<span class="dot" aria-hidden="true"></span>{/if}
	</button>

	{#if open}
		<div class="panel menu-surface" role="dialog" aria-label="Downloads">
			<div class="panel-head">
				<strong>Downloads</strong>
				{#if downloads.finished.length}
					<button type="button" class="btn small" onclick={() => downloads.clearFinished()}>Clear</button>
				{/if}
			</div>

			<div class="list">
				{#each downloads.items as item (item.id)}
					<div class="row" class:failed={item.state === 'failed'} class:done={item.state === 'done'}>
						<div class="row-top">
							<span class="status-icon" aria-hidden="true">
								{#if item.state === 'active'}
									<span class="mini-spin"></span>
								{:else if item.state === 'done'}
									<svg width="12" height="12" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"><path d="M3 8.5l3.2 3.2L13 4.8" /></svg>
								{:else}
									<svg width="12" height="12" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round"><path d="M8 4.5v4.2" /><circle cx="8" cy="11.6" r="0.8" fill="currentColor" stroke="none" /></svg>
								{/if}
							</span>

							<span class="title" title={item.title}>{item.title}</span>

							{#if item.state === 'active' && item.cancel}
								<button type="button" class="btn small" onclick={item.cancel}>Cancel</button>
							{:else if item.state !== 'active' && item.state !== 'done' && item.retry}
								<button type="button" class="btn small primary" onclick={item.retry}>Retry</button>
							{/if}
						</div>

						{#if item.state === 'active'}
							<ProgressBar value={item.percent} label={item.title} />
							<div class="detail sizes">
								<span>{item.detail}</span>
								{#if item.received !== null && item.total}
									<span class="tabular">{formatBytes(item.received)} / {formatBytes(item.total)}</span>
								{/if}
							</div>
						{:else if item.error}
							<p class="detail error-msg" title={item.error}>{friendlyError(item.error)}</p>
						{:else}
							<p class="detail" class:ok={item.state === 'done'}>{item.detail}</p>
						{/if}
					</div>
				{:else}
					<div class="empty">
						<span class="empty-icon" aria-hidden="true"><Icon name="download" size={18} /></span>
						<p class="empty-title">No active downloads</p>
						<p class="empty-sub">Engine builds and app updates appear here.</p>
					</div>
				{/each}
			</div>
		</div>
	{/if}
</div>

<style>
	.downloads {
		position: relative;
	}
	.trigger {
		position: relative;
	}
	.trigger.open {
		background: var(--control);
		color: var(--fg);
	}
	.trigger.busy {
		color: var(--link);
	}
	.ring {
		position: absolute;
		inset: 1px;
		width: 24px;
		height: 24px;
		transform: rotate(-90deg);
	}
	.ring circle {
		fill: none;
		stroke-width: 2;
	}
	.ring .track {
		stroke: var(--control-hover);
	}
	.ring .fill {
		stroke: var(--accent);
		stroke-linecap: round;
		transition: stroke-dashoffset 0.25s;
	}
	.ring .fill.spin {
		transform-origin: center;
		animation: spin 1.1s linear infinite;
	}
	@keyframes spin {
		to {
			transform: rotate(360deg);
		}
	}
	.arrow {
		display: grid;
		place-items: center;
	}
	.dot {
		position: absolute;
		top: 4px;
		right: 4px;
		width: 7px;
		height: 7px;
		border-radius: 50%;
		background: var(--danger);
		border: 1.5px solid var(--bg);
	}

	/* ---- Popover Panel (strictly bounded, zero horizontal overflow) ---- */
	.panel {
		position: absolute;
		top: calc(100% + 8px);
		right: 0;
		z-index: 60;
		width: 336px;
		max-width: calc(100vw - 24px);
		overflow: hidden;
		padding: 0;
		border-radius: var(--r-card);
	}
	.panel-head {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 8px;
		min-height: 42px;
		padding: 9px 10px 4px 16px;
	}
	.panel-head strong {
		font-size: var(--text-md);
		font-weight: 600;
	}

	.list {
		display: flex;
		flex-direction: column;
		padding: 0 0 6px;
		max-height: 320px;
		overflow-y: auto;
	}

	.row {
		min-width: 0;
		display: flex;
		flex-direction: column;
		gap: 6px;
		padding: 9px 14px 10px;
	}

	.row + .row {
		background: var(--row-line);
	}
	.row-top {
		display: flex;
		align-items: center;
		gap: 8px;
		min-width: 0;
	}
	.status-icon {
		width: 22px;
		height: 22px;
		border-radius: 50%;
		flex: none;
		display: grid;
		place-items: center;
		background: color-mix(in srgb, var(--accent) 14%, transparent);
		color: var(--link);
	}
	.row.done .status-icon {
		background: color-mix(in srgb, var(--ok) 16%, transparent);
		color: var(--ok-text);
	}
	.row.failed .status-icon {
		background: color-mix(in srgb, var(--danger) 16%, transparent);
		color: var(--danger-text);
	}
	.mini-spin {
		width: 11px;
		height: 11px;
		border-radius: 50%;
		border: 2px solid color-mix(in srgb, var(--accent) 26%, transparent);
		border-top-color: var(--accent);
		animation: spin 0.8s linear infinite;
	}

	.title {
		flex: 1;
		min-width: 0;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-size: var(--text-md);
		font-weight: 500;
	}

	.detail {
		margin: 0;
		min-width: 0;
		font-size: var(--text-xs);
		line-height: 1.45;
		color: var(--fg-muted);
		overflow-wrap: anywhere;
		word-break: break-word;
	}
	.detail.sizes {
		display: flex;
		justify-content: space-between;
		gap: 8px;
	}
	.detail.ok {
		color: var(--ok-text);
	}
	.detail.error-msg {
		color: var(--danger-text);
	}

	.empty {
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 4px;
		padding: 18px 12px 20px;
		text-align: center;
	}
	.empty-icon {
		width: 36px;
		height: 36px;
		border-radius: var(--r-inner);
		display: grid;
		place-items: center;
		background: var(--control);
		color: var(--fg-muted);
		margin-bottom: 4px;
	}
	.empty-title {
		margin: 0;
		font-size: var(--text-md);
		font-weight: 600;
		color: var(--fg);
	}
	.empty-sub {
		margin: 0;
		font-size: var(--text-xs);
		color: var(--fg-muted);
	}
</style>
