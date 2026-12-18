<script lang="ts">
	import { adblock } from '$lib/adblock.svelte';
	import type { AdblockSettings } from '$lib/features';

	type Key = 'customBlock' | 'allow' | 'regex';
	const groups: { key: Key; title: string; note: string; placeholder: string; empty: string }[] = [
		{ key: 'customBlock', title: 'Blocked by you', note: 'Websites you added. They and everything under them are blocked.', placeholder: 'ads.example.com', empty: 'You have not added any.' },
		{ key: 'regex', title: 'Patterns', note: 'Block every name that matches a pattern, like Pi-hole\'s regex filters. Example: ^ads[0-9]*\\.example\\.com$', placeholder: '^ads[0-9]*\\.example\\.com$', empty: 'No patterns.' },
		{ key: 'allow', title: 'Never block', note: 'Websites that always load, even if a list blocks them. Use this when a site breaks.', placeholder: 'shop.example.com', empty: 'No exceptions.' }
	];

	let drafts = $state<Record<Key, string>>({ customBlock: '', allow: '', regex: '' });

	const names = (key: Key): string[] => adblock.view?.settings[key] ?? [];

	async function add(key: Key) {
		const value = drafts[key].trim();
		if (!value) return;
		if (await adblock.save({ [key]: [...names(key), value] } as Partial<AdblockSettings>)) drafts[key] = '';
	}

	const remove = (key: Key, name: string) => adblock.save({ [key]: names(key).filter((n) => n !== name) } as Partial<AdblockSettings>);
</script>

<div class="grid">
	{#each groups as group (group.key)}
		<section class="card">
			<span class="caption">{group.title}</span>
			<small>{group.note}</small>
			<form onsubmit={(e) => (e.preventDefault(), add(group.key))}>
				<input class="input" placeholder={group.placeholder} aria-label={group.title} bind:value={drafts[group.key]} autocapitalize="off" autocomplete="off" spellcheck="false" />
				<button class="btn" disabled={!drafts[group.key].trim()}>Add</button>
			</form>
			{#if names(group.key).length}
				<ul>
					{#each names(group.key) as name (name)}
						<li>
							<span>{name}</span>
							<button class="x" aria-label="Remove {name}" onclick={() => remove(group.key, name)}>×</button>
						</li>
					{/each}
				</ul>
			{:else}
				<p class="empty">{group.empty}</p>
			{/if}
		</section>
	{/each}
</div>

<style>
	.grid {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(300px, 1fr));
		gap: 12px;
	}
	section {
		display: grid;
		align-content: start;
		gap: 8px;
		padding: 12px 14px;
	}
	small,
	.empty {
		margin: 0;
		color: var(--fg-muted);
		font-size: var(--text-sm);
	}
	form {
		display: flex;
		gap: 8px;
	}
	.input {
		flex: 1;
		min-width: 0;
	}
	ul {
		display: flex;
		flex-wrap: wrap;
		gap: 6px;
		margin: 0;
		padding: 0;
		list-style: none;
	}
	li {
		display: inline-flex;
		align-items: center;
		gap: 4px;
		padding: 3px 4px 3px 10px;
		border: 1px solid var(--hairline);
		border-radius: 99px;
		font-size: var(--text-sm);
	}
	.x {
		width: 20px;
		height: 20px;
		border: 0;
		border-radius: 50%;
		background: transparent;
		color: var(--fg-muted);
		cursor: pointer;
	}
	.x:hover {
		background: color-mix(in srgb, var(--danger) 16%, transparent);
		color: var(--danger);
	}
</style>
