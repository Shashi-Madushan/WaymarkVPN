<script lang="ts" generics="T extends string">
	type Option = { value: T; label: string; icon?: string; hint?: string };

	let {
		options,
		value = $bindable(),
		disabled = false,
		label,
		placeholder = 'Select…',
		grow = false,
		size = 'sm',
		onchange
	}: {
		options: Option[];
		value: T;
		disabled?: boolean;
		label: string;
		placeholder?: string;
		grow?: boolean;
		size?: 'sm' | 'lg';
		onchange?: (value: T) => void;
	} = $props();

	const ROW = 24;
	const MARGIN = 12;

	let open = $state(false);
	let trigger = $state<HTMLButtonElement>();
	let menu = $state<HTMLDivElement>();
	let focused = $state(0);
	let pos = $state({ left: 0, right: 0, width: 0, top: 0, bottom: 0, max: 0, up: false, end: false });

	const selected = $derived(options.find((o) => o.value === value));

	function show() {
		if (disabled || !trigger) return;
		const r = trigger.getBoundingClientRect();
		const room = window.innerHeight - r.bottom;
		const wanted = Math.min(320, options.length * ROW + 10);
		const up = room < wanted + MARGIN && r.top > room;
		pos = {
			left: r.left,
			right: window.innerWidth - r.right,
			end: r.left + r.width / 2 > window.innerWidth / 2,
			width: r.width,
			top: r.bottom + 4,
			bottom: window.innerHeight - r.top + 4,
			max: Math.max(80, Math.min(320, (up ? r.top : room) - MARGIN)),
			up
		};
		focused = Math.max(0, options.findIndex((o) => o.value === value));
		open = true;
		queueMicrotask(() => menu?.querySelector<HTMLElement>('[data-focused="true"]')?.scrollIntoView({ block: 'nearest' }));
	}

	function close(refocus = true) {
		open = false;
		if (refocus) trigger?.focus();
	}

	function pick(option: Option) {
		close();
		if (option.value === value) return;
		value = option.value;
		onchange?.(option.value);
	}

	function move(delta: number) {
		focused = (focused + delta + options.length) % options.length;
		queueMicrotask(() => menu?.querySelector<HTMLElement>('[data-focused="true"]')?.scrollIntoView({ block: 'nearest' }));
	}

	function onkeydown(e: KeyboardEvent) {
		if (!open) {
			if (['ArrowDown', 'ArrowUp', 'Enter', ' '].includes(e.key)) {
				e.preventDefault();
				show();
			}
			return;
		}
		if (e.key === 'ArrowDown') (e.preventDefault(), move(1));
		else if (e.key === 'ArrowUp') (e.preventDefault(), move(-1));
		else if (e.key === 'Enter' || e.key === ' ') (e.preventDefault(), options[focused] && pick(options[focused]));
		else if (e.key === 'Escape') (e.preventDefault(), e.stopPropagation(), close());
		else if (e.key === 'Tab') close(false);
	}

	function onwindowpointer(e: PointerEvent) {
		if (!open) return;
		const t = e.target as Node;
		if (!trigger?.contains(t) && !menu?.contains(t)) close(false);
	}
</script>

<svelte:window onpointerdown={onwindowpointer} onresize={() => (open = false)} onblur={() => (open = false)} />

<span class="select" class:grow class:lg={size === 'lg'}>
<button
	type="button"
	class="select-trigger"
	class:open
	bind:this={trigger}
	{disabled}
	aria-label={label}
	aria-haspopup="listbox"
	aria-expanded={open}
	onclick={() => (open ? close() : show())}
	{onkeydown}
>
	{#if selected?.icon}<span class="s-icon">{selected.icon}</span>{/if}
	<span class="s-label" class:placeholder={!selected}>{selected?.label ?? placeholder}</span>
	<svg class="chev" viewBox="0 0 8 12" aria-hidden="true"><path d="M1.2 4.2 4 1.4l2.8 2.8M1.2 7.8 4 10.6l2.8-2.8" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" /></svg>
</button>
</span>

{#if open}
	<div
		class="select-menu menu-surface"
		bind:this={menu}
		role="listbox"
		aria-label={label}
		style:left={pos.end ? 'auto' : `${pos.left}px`}
		style:right={pos.end ? `${pos.right}px` : 'auto'}
		style:min-width="{pos.width}px"
		style:max-width="min({Math.max(pos.width, 260)}px, calc(100vw - 16px))"
		style:top={pos.up ? 'auto' : `${pos.top}px`}
		style:bottom={pos.up ? `${pos.bottom}px` : 'auto'}
		style:max-height="{pos.max}px"
	>
		{#each options as option, i (option.value)}
			<!-- svelte-ignore a11y_click_events_have_key_events -->
			<div
				class="s-option menu-row"
				role="option"
				tabindex="-1"
				aria-selected={option.value === value}
				data-focused={i === focused}
				class:focused={i === focused}
				onpointermove={() => (focused = i)}
				onclick={() => pick(option)}
			>
				<svg class="check" class:on={option.value === value} viewBox="0 0 12 10" aria-hidden="true"><path d="M1 5l3.5 3.5L11 1.5" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" /></svg>
				{#if option.icon}<span class="s-icon">{option.icon}</span>{/if}
				<span class="s-label">{option.label}</span>
				{#if option.hint}<span class="s-hint">{option.hint}</span>{/if}
			</div>
		{/each}
	</div>
{/if}

<style>
	.select {
		display: inline-flex;
		min-width: 0;
	}
	.select.grow {
		flex: 1;
		width: 100%;
	}
	.select-trigger {
		display: inline-flex;
		align-items: center;
		gap: 8px;
		min-width: 0;
		width: 100%;
		min-height: 28px;
		padding: 4px 9px 4px 12px;
		border: 0;
		border-radius: var(--r-control);
		background: var(--control);
		color: var(--fg);
		font-size: var(--text-md);
		text-align: left;
		transition: background 0.12s;
	}
	.lg .select-trigger {
		min-height: 34px;
		padding: 6px 12px 6px 14px;
	}
	.select-trigger:hover:not(:disabled) {
		background: var(--control-hover);
	}
	.select-trigger.open {
		background: var(--control-press);
	}
	.s-label {
		flex: 1;
		min-width: 0;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}
	.s-label.placeholder {
		color: var(--fg-muted);
	}
	.s-icon {
		flex: none;
	}
	.chev {
		width: 8px;
		height: 12px;
		flex: none;
		color: var(--fg-muted);
	}
	.select-menu {
		position: fixed;
		z-index: 2000;
		overflow-y: auto;
		font-weight: 400;
	}
	.s-option {
		padding-left: 6px;
	}
	.s-option.focused {
		background: var(--accent-fill);
		color: white;
	}
	.s-hint {
		flex: none;
		font-size: var(--text-xs);
		color: var(--fg-muted);
	}
	.focused .s-hint {
		color: rgb(255 255 255 / 0.85);
	}
	.check {
		width: 11px;
		height: 9px;
		flex: none;
		visibility: hidden;
	}
	.check.on {
		visibility: visible;
	}
</style>
