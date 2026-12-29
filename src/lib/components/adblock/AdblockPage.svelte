<script lang="ts">
	import { onMount } from 'svelte';
	import { adblock } from '$lib/adblock.svelte';
	import AdblockActivity from './AdblockActivity.svelte';
	import AdblockChart from './AdblockChart.svelte';
	import AdblockHero from './AdblockHero.svelte';
	import AdblockInfo from './AdblockInfo.svelte';
	import AdblockLists from './AdblockLists.svelte';
	import AdblockNames from './AdblockNames.svelte';
	import AdblockSources from './AdblockSources.svelte';
	import AdblockTiles from './AdblockTiles.svelte';

	onMount(() => {
		adblock.load();
		const timer = setInterval(() => adblock.refreshStats(), 3000);
		return () => clearInterval(timer);
	});
</script>

{#if adblock.view && adblock.stats}
	<div class="page">
		<AdblockHero view={adblock.view} stats={adblock.stats} />
		<AdblockTiles stats={adblock.stats} />
		<AdblockChart days={adblock.stats.days} />
		<AdblockActivity stats={adblock.stats} />
		<AdblockNames />
		<AdblockSources view={adblock.view} />
		<AdblockLists view={adblock.view} />
		<AdblockInfo />
	</div>
{:else}
	<p class="loading">Loading…</p>
{/if}

<style>
	.page {
		display: grid;
		grid-template-columns: minmax(0, 1fr);
		gap: 12px;
	}
	.page > :global(.caption) {
		margin: 6px 0 -4px;
		padding-left: 4px;
	}
	.loading {
		color: var(--fg-muted);
	}
</style>
