<script lang="ts" module>
	export type { Page } from '$lib/pages';
	export { pageOrder } from '$lib/pages';
</script>

<script lang="ts">
	import { platform } from '$lib/platform.svelte';
	import Icon, { type IconName } from './Icon.svelte';
	import { shortcutFor, type Page } from '$lib/pages';

	let { page, badges = {}, onselect }: { page: Page; badges?: Partial<Record<Page, string>>; onselect: (page: Page) => void } = $props();

	const sections: {
		title?: string;
		items: { page: Page; label: string; icon: IconName }[];
	}[] = [
		{
			items: [
				{ page: 'home', label: 'Home', icon: 'home' },
				{ page: 'profiles', label: 'Servers', icon: 'profiles' },
				{ page: 'usage', label: 'Data usage', icon: 'usage' }
			]
		},
		{
			title: 'Protection',
			items: [
				{ page: 'routing', label: 'Routing', icon: 'routing' },
				{ page: 'adblock', label: 'Ad blocker', icon: 'shield' },
				{ page: 'network', label: 'Network', icon: 'globe' },
				{ page: 'diagnostics', label: 'Diagnostics', icon: 'diagnostics' }
			]
		},
		{
			title: 'Apps',
			items: [
				{ page: 'apps', label: 'App controls', icon: 'apps' },
				{ page: 'connections', label: 'Connections', icon: 'connections' }
			]
		},
		{
			title: 'System',
			items: [
				{ page: 'core', label: 'Engine', icon: 'core' },
				{ page: 'logs', label: 'Logs', icon: 'logs' },
				{ page: 'settings', label: 'Settings', icon: 'settings' }
			]
		}
	];

	function navKeydown(e: KeyboardEvent) {
		if (e.key !== 'ArrowDown' && e.key !== 'ArrowUp') return;
		const items = [...(e.currentTarget as HTMLElement).querySelectorAll<HTMLButtonElement>('button')];
		const i = items.indexOf(document.activeElement as HTMLButtonElement);
		if (i < 0) return;
		e.preventDefault();
		items[(i + (e.key === 'ArrowDown' ? 1 : -1) + items.length) % items.length].focus();
	}
</script>

<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
<nav aria-label="Main Navigation" onkeydown={navKeydown}>
	{#each sections as section, idx (section.title ?? idx)}
		<div class="section-group">
			{#if section.title}<span class="section-title">{section.title}</span>{/if}
			{#each section.items as item (item.page)}
				<button class:active={page === item.page} title={shortcutFor(item.page) ? `${item.label} (${platform.modKey}${shortcutFor(item.page)})` : item.label} aria-label={item.label} aria-current={page === item.page ? 'page' : undefined} onclick={() => onselect(item.page)}>
					<Icon name={item.icon} />
					<span>{item.label}</span>
					{#if badges[item.page]}<em>{badges[item.page]}</em>{/if}
				</button>
			{/each}
		</div>
	{/each}
</nav>

<style>
	nav {
		display: grid;
		gap: 14px;
		padding: 0 10px 12px;
	}
	.section-group {
		display: grid;
		gap: 1px;
	}
	.section-title {
		font-size: var(--text-xs);
		font-weight: 600;
		color: var(--fg-muted);
		padding: 0 8px 4px;
	}
	button {
		display: flex;
		align-items: center;
		gap: 8px;
		min-height: 28px;
		border: 0;
		background: none;
		padding: 4px 8px;
		border-radius: var(--r-row);
		color: var(--fg);
		text-align: left;
		font-size: var(--text-md);
	}
	button :global(svg) {
		flex: none;
		color: var(--accent);
	}
	button:not(.active):hover {
		background: var(--control);
	}
	button.active {
		background: var(--accent-fill);
		color: white;
	}
	button.active :global(svg) {
		color: white;
	}
	em {
		margin-left: auto;
		font-style: normal;
		font-size: var(--text-xs);
		font-weight: 600;
		min-width: 18px;
		padding: 1px 5px;
		border-radius: var(--r-tag);
		background: var(--danger);
		color: white;
		text-align: center;
	}
	@media (max-width: 759px) {
		nav {
			padding: 0 8px 8px;
			gap: 8px;
		}
		.section-title,
		button span {
			display: none;
		}
		.section-group + .section-group {
			border-top: 1px solid var(--hairline);
			padding-top: 8px;
		}
		button {
			position: relative;
			justify-content: center;
			min-height: 32px;
		}
		em {
			position: absolute;
			top: 4px;
			right: 10px;
			width: 8px;
			min-width: 0;
			height: 8px;
			padding: 0;
			font-size: 0;
		}
	}
</style>
