<script lang="ts">
	import type { RoutingSettings } from '$lib/api';
	import { app } from '$lib/app.svelte';
	import { reconcileDraft, sameRouting } from '$lib/appRules';
	import type { Page } from '$lib/pages';
	import AppsTab from './AppsTab.svelte';

	let { onnavigate }: { onnavigate?: (page: Page) => void } = $props();

	let draft = $state<RoutingSettings | null>(null);
	let synced = '';

	$effect(() => {
		if (!app.routing) return;
		const next = reconcileDraft(draft ? ($state.snapshot(draft) as RoutingSettings) : null, $state.snapshot(app.routing) as RoutingSettings, synced);
		synced = next.synced;
		if (next.changed) draft = next.draft;
	});

	const dirty = $derived(draft !== null && app.routing !== null && !sameRouting($state.snapshot(draft) as RoutingSettings, $state.snapshot(app.routing) as RoutingSettings));
</script>

<div class="page">
	{#if draft}
		<AppsTab {draft} {onnavigate} />
		{#if dirty}
			<div class="savebar" role="status">
				<span>You have unsaved changes. They apply the next time you connect.</span>
				<button class="btn" onclick={() => app.routing && (draft = structuredClone($state.snapshot(app.routing) as RoutingSettings))}>Discard</button>
				<button class="btn primary" onclick={() => draft && app.saveRouting($state.snapshot(draft) as RoutingSettings, true)}>Save changes</button>
			</div>
		{/if}
	{:else}
		<p class="loading">Reading your settings…</p>
	{/if}
</div>

<style>
	.page {
		display: grid;
		gap: 16px;
		align-content: start;
	}
	.loading {
		color: var(--fg-muted);
		text-align: center;
		margin: 0;
		padding: 24px;
	}
</style>
