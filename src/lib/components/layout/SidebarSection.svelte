<script lang="ts">
	import { untrack } from 'svelte';
	import Icon from '$lib/components/ui/Icon.svelte';

	let {
		title,
		icon,
		count,
		defaultOpen = true,
		headerAction,
		children,
	}: {
		title: string;
		icon: string;
		count?: number;
		defaultOpen?: boolean;
		headerAction?: import('svelte').Snippet;
		children: import('svelte').Snippet;
	} = $props();

	let open = $state(untrack(() => defaultOpen));
</script>

<div class="section">
	<div class="section-header">
		<button class="section-toggle" onclick={() => (open = !open)}>
			<Icon name="chevron-right" size={12} strokeWidth={2.5} class="chevron {open ? 'open' : ''}" />
			<Icon name={icon} size={13} strokeWidth={1.75} class="section-icon" />
			<span class="section-title">{title}</span>
			{#if count !== undefined && count > 0}
				<span class="badge">{count}</span>
			{/if}
		</button>
		{#if headerAction}
			{@render headerAction()}
		{/if}
	</div>
	{#if open}
		<div class="section-body">
			{@render children()}
		</div>
	{/if}
</div>

<style>
	.section {
		border-bottom: 1px solid var(--border);
	}

	.section-header {
		display: flex;
		align-items: center;
		width: 100%;
		height: var(--section-header-height);
		background: var(--sidebar-bg);
	}

	.section-toggle {
		display: flex;
		align-items: center;
		gap: 5px;
		flex: 1;
		height: 100%;
		padding: 0 8px;
		text-align: left;
		font-size: 11px;
		font-weight: 600;
		letter-spacing: 0.03em;
		color: var(--text-secondary);
		transition: background var(--transition-fast);
		min-width: 0;
	}

	.section-toggle:hover {
		background: var(--bg-hover);
		color: var(--text-primary);
	}

	:global(.chevron) {
		color: var(--text-muted);
		transition: transform var(--transition-fast);
		flex-shrink: 0;
	}

	:global(.chevron.open) {
		transform: rotate(90deg);
	}

	:global(.section-icon) {
		color: var(--text-secondary);
		flex-shrink: 0;
	}

	.section-title {
		flex: 1;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		text-transform: uppercase;
	}

	.badge {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		min-width: 16px;
		height: 16px;
		padding: 0 4px;
		border-radius: var(--radius-pill);
		background: var(--bg-active);
		color: var(--text-secondary);
		font-size: 10px;
		font-weight: 600;
		flex-shrink: 0;
	}

	.section-body {
		padding: 2px 0;
	}
</style>
