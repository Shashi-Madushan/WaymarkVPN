<script lang="ts">
	import Dialog from './Dialog.svelte';

	let {
		open,
		title,
		message,
		confirmLabel = 'Delete',
		danger = true,
		onconfirm,
		onclose
	}: {
		open: boolean;
		title: string;
		message: string;
		confirmLabel?: string;
		danger?: boolean;
		onconfirm: () => void;
		onclose: () => void;
	} = $props();
</script>

<Dialog {open} {title} width={300} alert {onclose}>
	<p class="message">{message}</p>
	{#snippet footer()}
		<button class="btn" onclick={onclose}>Cancel</button>
		<button class="btn" class:danger class:primary={!danger} onclick={onconfirm}>{confirmLabel}</button>
	{/snippet}
</Dialog>

<style>
	.message {
		margin: 0;
		font-size: var(--text-xs);
		line-height: 1.45;
		color: var(--fg);
	}
</style>
