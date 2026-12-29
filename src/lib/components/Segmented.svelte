<script lang="ts" generics="T extends string">
	let {
		options,
		value,
		disabled = false,
		soft = false,
		label,
		onchange
	}: {
		options: { value: T; label: string; count?: number }[];
		value: T;
		disabled?: boolean;
		/** The marked option is inherited, not chosen: shown quietly instead of with the accent. */
		soft?: boolean;
		label: string;
		onchange: (value: T) => void;
	} = $props();
</script>

<div class="segmented" role="radiogroup" aria-label={label}>
	{#each options as option (option.value)}
		<button
			type="button"
			role="radio"
			aria-checked={value === option.value}
			class:active={value === option.value}
			class:soft={soft && value === option.value}
			{disabled}
			onclick={() => onchange(option.value)}
		>
			{option.label}{#if option.count}<span class="count tabular">{option.count}</span>{/if}
		</button>
	{/each}
</div>

<style>
	.segmented {
		display: inline-flex;
		gap: 1px;
		padding: 2px;
		border-radius: var(--r-control);
		background: var(--control);
	}
	button {
		flex: 1;
		min-height: 24px;
		border: 0;
		background: transparent;
		padding: 2px 13px;
		border-radius: var(--r-control);
		color: var(--fg);
		font-size: var(--text-md);
		white-space: nowrap;
		transition: background 0.15s;
	}
	button.active {
		background: var(--knob);
		font-weight: 500;
		box-shadow: var(--shadow-knob);
	}
	button.active.soft {
		background: var(--control);
		box-shadow: none;
		font-weight: 400;
	}
	button:not(.active):not(:disabled):hover {
		background: var(--control);
	}
	button:disabled {
		opacity: 0.55;
	}
	button.active:disabled {
		opacity: 0.8;
	}
	.count {
		margin-left: 6px;
		font-size: var(--text-xs);
		font-weight: 400;
		opacity: 0.75;
	}
</style>
