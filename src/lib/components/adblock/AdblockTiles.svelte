<script lang="ts">
	import type { AdblockStats, BlockCounts } from '$lib/features';

	let { stats }: { stats: AdblockStats } = $props();

	const tiles: { label: string; counts: BlockCounts }[] = $derived([
		{ label: 'Today', counts: stats.today },
		{ label: 'Last 7 days', counts: stats.week },
		{ label: 'Last 30 days', counts: stats.month },
		{ label: 'All time', counts: stats.total }
	]);
</script>

<div class="tiles">
	{#each tiles as tile (tile.label)}
		<div class="card tile">
			<span class="label">{tile.label}</span>
			<b class="tabular">{(tile.counts.dns + tile.counts.connection).toLocaleString()}</b>
			<small class="tabular">{tile.counts.dns.toLocaleString()} lookups · {tile.counts.connection.toLocaleString()} connections</small>
		</div>
	{/each}
</div>

<style>
	.tiles {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(150px, 1fr));
		gap: 10px;
	}
	.tile {
		display: grid;
		gap: 2px;
		padding: 12px 14px;
	}
	.label,
	small {
		color: var(--fg-muted);
		font-size: var(--text-xs);
	}
	b {
		font-size: var(--text-2xl);
		font-weight: 600;
		line-height: 1.2;
	}
</style>
