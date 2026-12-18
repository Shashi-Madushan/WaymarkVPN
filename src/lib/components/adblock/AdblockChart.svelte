<script lang="ts">
	import type { BlockDay } from '$lib/features';

	let { days }: { days: BlockDay[] } = $props();

	let hovered = $state<number | null>(null);
	const peak = $derived(Math.max(1, ...days.map((d) => d.dns + d.connection)));
	const active = $derived(hovered === null ? null : days[hovered]);
	const label = (date: string) => new Date(`${date}T12:00:00`).toLocaleDateString(undefined, { month: 'short', day: 'numeric' });
	const every = $derived(Math.ceil(days.length / 6));
</script>

<section class="card chart">
	<header>
		<span class="caption">Blocked per day</span>
		<span class="legend"><i class="dns"></i>Name lookups<i class="conn"></i>Connections</span>
	</header>
	<div class="plot" role="img" aria-label="Blocked requests per day over the last 30 days" onmouseleave={() => (hovered = null)}>
		{#each days as day, i (day.date)}
			<button class="col" aria-label="{label(day.date)}: {(day.dns + day.connection).toLocaleString()} blocked" onmouseenter={() => (hovered = i)} onfocus={() => (hovered = i)}>
				<span class="conn" style:height="{(day.connection / peak) * 100}%"></span>
				<span class="dns" style:height="{(day.dns / peak) * 100}%"></span>
			</button>
		{/each}
		{#if active && hovered !== null}
			<div class="tip tabular" style:left="{((hovered + 0.5) / days.length) * 100}%" class:flip={hovered > days.length * 0.7}>
				<strong>{label(active.date)}</strong>
				<span>{active.dns.toLocaleString()} lookups</span>
				<span>{active.connection.toLocaleString()} connections</span>
			</div>
		{/if}
	</div>
	<div class="axis">
		{#each days as day, i (day.date)}<span>{i % every === 0 ? label(day.date) : ''}</span>{/each}
	</div>
</section>

<style>
	.chart {
		padding: 12px 14px;
	}
	header {
		display: flex;
		justify-content: space-between;
		align-items: center;
	}
	.legend {
		display: flex;
		align-items: center;
		gap: 6px;
		color: var(--fg-muted);
		font-size: var(--text-xs);
	}
	.legend i {
		width: 8px;
		height: 8px;
		border-radius: 50%;
	}
	.legend i + i {
		margin-left: 8px;
	}
	.dns {
		background: var(--accent);
	}
	.conn {
		background: #7c6cff;
	}
	.plot {
		position: relative;
		display: flex;
		align-items: flex-end;
		gap: 3px;
		height: 110px;
		margin-top: 10px;
	}
	.col {
		position: relative;
		display: flex;
		flex: 1;
		flex-direction: column-reverse;
		justify-content: flex-start;
		height: 100%;
		padding: 0;
		border: 0;
		border-radius: 3px;
		background: color-mix(in srgb, var(--fg-muted) 10%, transparent);
	}
	.col span {
		display: block;
		min-height: 0;
	}
	.col:hover,
	.col:focus-visible {
		background: color-mix(in srgb, var(--accent) 16%, transparent);
	}
	.tip {
		position: absolute;
		top: 0;
		z-index: 2;
		display: grid;
		gap: 1px;
		padding: 6px 9px;
		border: 1px solid var(--hairline);
		border-radius: var(--radius-sm);
		background: var(--surface-strong);
		font-size: var(--text-xs);
		pointer-events: none;
		transform: translateX(-50%);
		white-space: nowrap;
	}
	.tip.flip {
		transform: translateX(-90%);
	}
	.axis {
		display: flex;
		gap: 3px;
		margin-top: 6px;
		color: var(--fg-muted);
		font-size: var(--text-xs);
	}
	.axis span {
		flex: 1;
		overflow: visible;
		white-space: nowrap;
	}
</style>
