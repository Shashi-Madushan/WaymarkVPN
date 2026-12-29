<script lang="ts" module>
	export const DONUT_COLORS = ['var(--down)', 'var(--ok)', 'var(--alt)', 'var(--warn)', 'var(--pink)', 'var(--up)'];
	export type DonutSlice = { key: string; label: string; bytes: number; flag?: string | null; other?: boolean };
</script>

<script lang="ts">
	import { formatBytes } from '$lib/format';

	let {
		slices,
		center,
		caption,
		active = $bindable(null),
		onselect
	}: {
		slices: DonutSlice[];
		/** Big text in the middle, such as the total. */
		center: string;
		/** Small text under it. */
		caption: string;
		/** The slice the pointer is on, shared with the list beside the chart. */
		active?: string | null;
		onselect?: (slice: DonutSlice) => void;
	} = $props();

	const R = 46;
	const C = 2 * Math.PI * R;

	const sum = $derived(slices.reduce((n, s) => n + s.bytes, 0));
	const arcs = $derived.by(() => {
		const gap = slices.length > 1 ? 3 : 0;
		let cursor = 0;
		return slices.map((s, i) => {
			const share = sum ? s.bytes / sum : 0;
			const arc = { ...s, color: DONUT_COLORS[i % DONUT_COLORS.length], dash: Math.max(2, share * C - gap), offset: -cursor, percent: share * 100 };
			cursor += share * C;
			return arc;
		});
	});
	const percentText = (p: number) => (p > 0 && p < 1 ? '<1%' : `${Math.round(p)}%`);
</script>

<div class="donut">
	<div class="ring" role="img" aria-label="{caption}: {center}">
		<svg viewBox="0 0 116 116" aria-hidden="true">
			<circle class="track" cx="58" cy="58" r={R} />
			{#each arcs as arc (arc.key)}
				<circle
					role="presentation"
					class="seg"
					class:dim={active !== null && active !== arc.key}
					cx="58"
					cy="58"
					r={R}
					stroke={arc.color}
					stroke-dasharray="{arc.dash} {C}"
					stroke-dashoffset={arc.offset}
					transform="rotate(-90 58 58)"
					onpointerenter={() => (active = arc.key)}
					onpointerleave={() => (active = null)}
				/>
			{/each}
		</svg>
		<div class="middle tabular">
			<strong>{center}</strong>
			<span>{caption}</span>
		</div>
	</div>

	<ul class="legend">
		{#each arcs as arc (arc.key)}
			<li>
				<button
					type="button"
					class="row"
					class:dim={active !== null && active !== arc.key}
					disabled={arc.other || !onselect}
					title={arc.other ? 'Everything else' : `Show only ${arc.label}`}
					onclick={() => onselect?.(arc)}
					onpointerenter={() => (active = arc.key)}
					onpointerleave={() => (active = null)}
					onfocus={() => (active = arc.key)}
					onblur={() => (active = null)}
				>
					<i style:background={arc.color}></i>
					<span class="label">{#if arc.flag}<span aria-hidden="true">{arc.flag} </span>{/if}{arc.label}</span>
					<span class="bytes tabular">{formatBytes(arc.bytes)}</span>
					<span class="pct tabular">{percentText(arc.percent)}</span>
				</button>
			</li>
		{/each}
	</ul>
</div>

<style>
	.donut {
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 16px;
		min-width: 0;
	}
	.ring {
		position: relative;
		width: 168px;
		height: 168px;
		flex: none;
	}
	svg {
		width: 100%;
		height: 100%;
	}
	.track {
		fill: none;
		stroke: var(--hairline);
		stroke-width: 10;
	}
	.seg {
		fill: none;
		stroke-width: 10;
		stroke-linecap: butt;
		transition: stroke-dasharray 0.35s ease, stroke-dashoffset 0.35s ease, opacity 0.15s;
	}
	.seg.dim,
	.row.dim {
		opacity: 0.35;
	}
	.middle {
		position: absolute;
		inset: 0;
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		text-align: center;
		pointer-events: none;
	}
	.middle strong {
		font-size: var(--text-2xl);
		font-weight: 600;
		line-height: 1.15;
	}
	.middle span {
		font-size: var(--text-xs);
		color: var(--fg-muted);
		margin-top: 2px;
	}
	.legend {
		list-style: none;
		margin: 0;
		padding: 0;
		width: 100%;
		display: grid;
		gap: 2px;
	}
	.row {
		width: 100%;
		display: flex;
		align-items: center;
		gap: 8px;
		padding: 5px 8px;
		border: 0;
		border-radius: var(--r-row);
		background: none;
		color: inherit;
		font: inherit;
		font-size: var(--text-md);
		text-align: left;
		transition: opacity 0.15s, background 0.14s;
	}
	.row:disabled:not(.dim) {
		opacity: 1;
	}
	.row:not(:disabled):hover {
		background: var(--control);
	}
	i {
		width: 8px;
		height: 8px;
		border-radius: 50%;
		flex: none;
	}
	.label {
		flex: 1;
		min-width: 0;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}
	.bytes,
	.pct {
		flex: none;
		font-size: var(--text-xs);
		color: var(--fg-muted);
	}
	.pct {
		min-width: 30px;
		text-align: right;
	}
</style>
