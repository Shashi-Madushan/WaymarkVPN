<script lang="ts">
	import type { AdblockStats } from '$lib/features';

	let { stats }: { stats: AdblockStats } = $props();

	const peak = $derived(Math.max(1, ...stats.top.map((t) => t.count)));
	const time = (at: number) => new Date(at * 1000).toLocaleTimeString(undefined, { hour: '2-digit', minute: '2-digit', second: '2-digit' });
</script>

<div class="grid">
	<section class="card">
		<span class="caption">Most blocked</span>
		{#if stats.top.length}
			<ol>
				{#each stats.top as row (row.domain)}
					<li>
						<span class="bar" style:width="{(row.count / peak) * 100}%"></span>
						<span class="name" title={row.domain}>{row.domain}</span>
						<b class="tabular">{row.count.toLocaleString()}</b>
					</li>
				{/each}
			</ol>
		{:else}
			<p class="empty">Nothing blocked yet. Names that get blocked show up here.</p>
		{/if}
	</section>
	<section class="card">
		<span class="caption">Just blocked</span>
		{#if stats.recent.length}
			<ul>
				{#each stats.recent as row, i (row.at + row.domain + i)}
					<li>
						<span class="name" title={row.domain}>{row.domain}</span>
						<em class="pill" class:conn={row.layer === 'connection'}>{row.layer === 'dns' ? 'lookup' : 'connection'}</em>
						<time class="tabular">{time(row.at)}</time>
					</li>
				{/each}
			</ul>
		{:else}
			<p class="empty">Blocks from this session appear here as they happen.</p>
		{/if}
	</section>
</div>

<style>
	.grid {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(min(300px, 100%), 1fr));
		gap: 12px;
	}
	section {
		display: grid;
		align-content: start;
		gap: 6px;
		padding: 12px 14px;
	}
	ol,
	ul {
		display: grid;
		gap: 2px;
		margin: 0;
		padding: 0;
		list-style: none;
	}
	li {
		position: relative;
		display: flex;
		align-items: center;
		gap: 8px;
		min-height: 26px;
		padding: 0 6px;
		font-size: var(--text-sm);
	}
	.bar {
		position: absolute;
		inset: 2px auto 2px 0;
		border-radius: var(--r-row);
		background: color-mix(in srgb, var(--accent) 14%, transparent);
	}
	.name {
		position: relative;
		flex: 1;
		min-width: 0;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}
	b {
		position: relative;
	}
	time {
		color: var(--fg-muted);
		font-size: var(--text-xs);
	}
	.pill {
		padding: 1px 7px;
		border-radius: var(--r-tag);
		background: color-mix(in srgb, var(--accent) 16%, transparent);
		color: var(--link);
		font-size: var(--text-xs);
		font-style: normal;
	}
	.pill.conn {
		background: color-mix(in srgb, var(--alt) 18%, transparent);
		color: var(--alt-text);
	}
	.empty {
		margin: 6px 0;
		color: var(--fg-muted);
		font-size: var(--text-sm);
	}
</style>
