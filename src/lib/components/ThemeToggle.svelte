<script lang="ts">
	import { theme, type ThemeMode } from '$lib/theme.svelte';

	const options: { value: ThemeMode; label: string }[] = [
		{ value: 'system', label: 'Auto' },
		{ value: 'light', label: 'Light' },
		{ value: 'dark', label: 'Dark' }
	];

	function onkeydown(event: KeyboardEvent) {
		const step = { ArrowRight: 1, ArrowDown: 1, ArrowLeft: -1, ArrowUp: -1 }[event.key];
		if (!step) return;
		event.preventDefault();
		const index = options.findIndex((o) => o.value === theme.mode);
		const next = options[(index + step + options.length) % options.length];
		theme.set(next.value);
		(event.currentTarget as HTMLElement).querySelector<HTMLButtonElement>(`[data-value="${next.value}"]`)?.focus();
	}
</script>

{#snippet pane(kind: 'light' | 'dark')}
	<span class="pane {kind}"><span class="win"><i></i><b></b></span></span>
{/snippet}

<!-- svelte-ignore a11y_interactive_supports_focus -->
<div class="themes" role="radiogroup" aria-label="Appearance" {onkeydown}>
	{#each options as option (option.value)}
		<button
			type="button"
			role="radio"
			data-value={option.value}
			aria-checked={theme.mode === option.value}
			class:active={theme.mode === option.value}
			tabindex={theme.mode === option.value ? 0 : -1}
			onclick={() => theme.set(option.value)}
		>
			<span class="thumb" aria-hidden="true">
				{#if option.value !== 'dark'}{@render pane('light')}{/if}
				{#if option.value !== 'light'}{@render pane('dark')}{/if}
			</span>
			{option.label}
		</button>
	{/each}
</div>

<style>
	.themes {
		display: flex;
		gap: 12px;
	}
	button {
		display: grid;
		justify-items: center;
		gap: 5px;
		padding: 0;
		border: 0;
		background: none;
		font-size: var(--text-xs);
		color: var(--fg-muted);
	}
	button.active {
		color: var(--fg);
		font-weight: 600;
	}
	button:focus-visible {
		outline: none;
	}
	button:focus-visible .thumb {
		box-shadow: 0 0 0 4px color-mix(in srgb, var(--accent) 55%, transparent);
	}
	.thumb {
		display: flex;
		width: 66px;
		height: 44px;
		overflow: hidden;
		border-radius: var(--r-row);
		box-shadow: 0 0 0 1px var(--edge);
	}
	.active .thumb {
		box-shadow: 0 0 0 3px var(--accent);
	}
	/* A small window on a desktop, in the look it stands for. */
	.pane {
		flex: 1;
		padding: 9px 0 0 9px;
		overflow: hidden;
	}
	.pane.light {
		background: linear-gradient(160deg, #a9cdf7, #dbe9fb);
	}
	.pane.dark {
		background: linear-gradient(160deg, #1d3157, #35507f);
	}
	.win {
		display: flex;
		width: 60px;
		height: 40px;
		overflow: hidden;
		border-radius: 5px;
	}
	.light .win {
		background: #ffffff;
	}
	.dark .win {
		background: #2a2a2c;
	}
	.win i {
		width: 14px;
		background: rgb(128 128 128 / 0.22);
	}
	.win b {
		width: 22px;
		height: 5px;
		margin: 7px 0 0 6px;
		border-radius: 3px;
		background: var(--accent);
	}
</style>
