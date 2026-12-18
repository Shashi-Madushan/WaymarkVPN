<script lang="ts">
	import type { Snippet } from 'svelte';

	let {
		title,
		text,
		status,
		tone = 'off',
		children
	}: { title: string; text: string; status: string; tone?: 'off' | 'ok' | 'warn'; children?: Snippet } = $props();
</script>

<header>
	<span class="title"><strong>{title}</strong><small>{text}</small></span>
	<em class={tone}>{status}</em>
	{@render children?.()}
</header>

<style>
	header {
		display: flex;
		align-items: center;
		gap: 14px;
		padding: 14px;
	}
	.title {
		display: grid;
		flex: 1;
		gap: 2px;
		min-width: 0;
	}
	strong {
		font-size: var(--text-lg);
	}
	small {
		color: var(--fg-muted);
	}
	em {
		padding: 2px 9px;
		border-radius: 99px;
		background: var(--surface-strong);
		color: var(--fg-muted);
		font-size: var(--text-xs);
		font-style: normal;
		white-space: nowrap;
	}
	em.ok {
		background: color-mix(in srgb, var(--ok) 18%, transparent);
		color: var(--ok-text);
	}
	em.warn {
		background: color-mix(in srgb, var(--warn) 20%, transparent);
		color: var(--warn);
	}
</style>
