<script module lang="ts">
	// Exported so consumers can import the type alongside the component
	export interface ContextMenuItem {
		label?: string;
		action?: () => void;
		disabled?: boolean;
		separator?: boolean;
		danger?: boolean;
	}
</script>

<script lang="ts">
	import { onMount } from 'svelte';

	let {
		items,
		x,
		y,
		onclose
	}: {
		items: ContextMenuItem[];
		x: number;
		y: number;
		onclose: () => void;
	} = $props();

	let menuEl: HTMLDivElement | undefined;

	// Nudge menu to stay inside viewport
	const clampedX = $derived(Math.min(x, Math.max(0, (globalThis.window?.innerWidth ?? 800) - 200)));
	const clampedY = $derived(
		Math.min(y, Math.max(0, (globalThis.window?.innerHeight ?? 600) - items.length * 30 - 16))
	);

	function pick(item: ContextMenuItem) {
		if (item.disabled || item.separator) return;
		item.action?.();
		onclose();
	}

	function handleDocMousedown(e: MouseEvent) {
		if (menuEl && !menuEl.contains(e.target as Node)) onclose();
	}

	function handleDocKeydown(e: KeyboardEvent) {
		if (e.key === 'Escape') onclose();
	}

	onMount(() => {
		menuEl?.focus();
		document.addEventListener('mousedown', handleDocMousedown, { capture: true });
		document.addEventListener('keydown', handleDocKeydown);
		return () => {
			document.removeEventListener('mousedown', handleDocMousedown, { capture: true });
			document.removeEventListener('keydown', handleDocKeydown);
		};
	});
</script>

<div
	bind:this={menuEl}
	class="context-menu"
	style:left="{clampedX}px"
	style:top="{clampedY}px"
	role="menu"
	tabindex="-1"
>
	{#each items as item, i (i)}
		{#if item.separator}
			<div class="separator" role="separator"></div>
		{:else}
			<button
				class="menu-item"
				class:danger={item.danger}
				disabled={item.disabled}
				role="menuitem"
				onclick={() => pick(item)}
			>
				{item.label}
			</button>
		{/if}
	{/each}
</div>

<style>
	.context-menu {
		position: fixed;
		z-index: var(--z-dropdown, 100);
		min-width: 160px;
		background: var(--bg-secondary);
		border: 1px solid var(--border);
		border-radius: var(--radius-md);
		box-shadow: var(--shadow-lg);
		padding: 4px;
		outline: none;
	}

	.menu-item {
		display: block;
		width: 100%;
		padding: 6px 10px;
		border-radius: var(--radius-sm);
		text-align: left;
		font-size: 12px;
		color: var(--text-primary);
		transition: background var(--transition-fast, 120ms ease);
	}

	.menu-item:hover:not(:disabled) {
		background: var(--bg-hover);
	}

	.menu-item:disabled {
		color: var(--text-muted);
		cursor: default;
	}

	.menu-item.danger {
		color: var(--danger);
	}

	.separator {
		height: 1px;
		background: var(--border);
		margin: 4px 0;
	}
</style>
