<script lang="ts">
	import Icon from './Icon.svelte';

	let {
		icon = 'folder',
		title,
		description,
		action
	}: {
		icon?: string;
		title: string;
		description?: string;
		action?: { label: string; onclick: () => void };
	} = $props();
</script>

<div class="empty-state">
	<div class="icon-wrap">
		<Icon name={icon} size={32} strokeWidth={1} />
	</div>
	<p class="title">{title}</p>
	{#if description}
		<p class="desc">{description}</p>
	{/if}
	{#if action}
		<button class="btn btn-primary" onclick={action.onclick}>{action.label}</button>
	{/if}
</div>

<style>
	.empty-state {
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		gap: 10px;
		padding: 40px 20px;
		color: var(--text-secondary);
		text-align: center;
		height: 100%;
	}

	.icon-wrap {
		opacity: 0.25;
		margin-bottom: 4px;
	}

	.title {
		font-weight: 500;
		font-size: 13px;
		color: var(--text-primary);
	}

	.desc {
		font-size: 12px;
		color: var(--text-muted);
		max-width: 240px;
		line-height: 1.6;
	}
</style>
