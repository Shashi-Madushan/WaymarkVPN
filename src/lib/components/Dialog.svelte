<script lang="ts">
	import type { Snippet } from 'svelte';

	let {
		open,
		title,
		subtitle,
		width = 440,
		onclose,
		bare = false,
		alert = false,
		children,
		footer
	}: {
		open: boolean;
		title: string;
		subtitle?: string;
		width?: number;
		onclose: () => void;
		bare?: boolean;
		/** A short question with two buttons, laid out like a macOS alert. */
		alert?: boolean;
		children: Snippet;
		footer?: Snippet;
	} = $props();

	let dialog: HTMLDialogElement;
	const titleId = `dialog-${Math.random().toString(36).slice(2, 8)}`;

	$effect(() => {
		if (open && !dialog.open) dialog.showModal();
		if (!open && dialog.open) dialog.close();
	});

	function onclick(event: MouseEvent) {
		if (event.target === dialog) onclose();
	}
</script>

{#snippet cross()}
	<svg width="10" height="10" viewBox="0 0 10 10" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" aria-hidden="true"><path d="M1.5 1.5l7 7M8.5 1.5l-7 7" /></svg>
{/snippet}

<dialog bind:this={dialog} class:alert style:--dialog-w="{width}px" aria-labelledby={titleId} {onclick} onclose={onclose}>
	{#if bare}
		<span id={titleId} class="sr-only">{title}</span>
		<button type="button" class="icon-btn x floating" onclick={onclose} aria-label="Close">{@render cross()}</button>
	{:else}
		<header>
			<div>
				<h2 id={titleId}>{title}</h2>
				{#if subtitle}<p>{subtitle}</p>{/if}
			</div>
			{#if !alert}<button type="button" class="icon-btn x" onclick={onclose} aria-label="Close">{@render cross()}</button>{/if}
		</header>
	{/if}
	<div class="body" class:bare>{@render children()}</div>
	{#if footer}<footer>{@render footer()}</footer>{/if}
</dialog>

<style>
	dialog {
		width: min(var(--dialog-w), calc(100vw - 32px));
		max-height: calc(100vh - 48px);
		padding: 0;
		border: 0;
		border-radius: var(--r-dialog);
		background: var(--dialog-bg);
		color: var(--fg);
		box-shadow: 0 0 0 0.5px var(--edge), 0 24px 64px rgb(0 0 0 / 0.35);
		overflow: hidden;
	}
	dialog[open] {
		display: flex;
		flex-direction: column;
		animation: appear 0.18s ease-out;
	}
	@keyframes appear {
		from {
			opacity: 0;
			transform: scale(0.97);
		}
	}
	dialog::backdrop {
		background: rgb(0 0 0 / 0.25);
	}
	header {
		display: flex;
		align-items: flex-start;
		justify-content: space-between;
		gap: 12px;
		padding: 18px 16px 4px 22px;
	}
	h2 {
		margin: 0;
		font-size: var(--text-lg);
		font-weight: 600;
	}
	header p {
		margin: 2px 0 0;
		font-size: var(--text-sm);
		color: var(--fg-muted);
	}
	.x {
		margin-top: -3px;
		background: var(--control);
	}
	.x:hover {
		background: var(--control-hover);
	}
	.x.floating {
		position: absolute;
		z-index: 2;
		top: 14px;
		right: 14px;
		margin: 0;
	}
	.body {
		padding: 12px 22px 18px;
		overflow-y: auto;
		display: grid;
		gap: 14px;
		align-content: start;
	}
	.body.bare {
		padding: 0;
		gap: 0;
	}
	.sr-only {
		position: absolute;
		width: 1px;
		height: 1px;
		overflow: hidden;
		clip: rect(0 0 0 0);
		white-space: nowrap;
	}
	.body > :global(*) {
		min-width: 0;
	}
	footer {
		display: flex;
		align-items: center;
		justify-content: flex-end;
		gap: 8px;
		padding: 4px 18px 18px;
	}

	.alert header {
		padding: 22px 20px 0;
	}
	.alert h2 {
		font-size: var(--text-md);
	}
	.alert .body {
		padding: 6px 20px 18px;
	}
	.alert footer {
		padding: 0 16px 16px;
	}
	.alert footer :global(.btn) {
		flex: 1 1 0;
		min-height: 32px;
		white-space: normal;
	}
</style>
