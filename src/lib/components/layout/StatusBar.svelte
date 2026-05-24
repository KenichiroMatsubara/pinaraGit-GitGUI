<script lang="ts">
	import { repoStore } from '$lib/stores/repo.svelte';
	import { uiStore } from '$lib/stores/ui.svelte';
	import Icon from '$lib/components/ui/Icon.svelte';
	import type { Theme } from '$lib/api/git';

	const status = $derived(repoStore.status);
	const fileCount = $derived(status?.files.length ?? 0);
	const modified = $derived(status?.files.filter((f) => f.status === 'modified').length ?? 0);
	const added = $derived(status?.files.filter((f) => f.status === 'added' || f.status === 'untracked').length ?? 0);

	function setTheme(theme: Theme): void {
		void uiStore.setTheme(theme);
	}
</script>

<footer class="statusbar">
	<div class="statusbar-left">
		{#if status}
			<span class="branch">
				<Icon name="git-branch" size={12} strokeWidth={2} />
				{status.branch}
			</span>
			{#if status.ahead > 0}<span class="ahead">↑{status.ahead}</span>{/if}
			{#if status.behind > 0}<span class="behind">↓{status.behind}</span>{/if}
			<span class="sep">|</span>
			<span>{fileCount} changed</span>
			{#if modified > 0}<span class="modified">{modified} modified</span>{/if}
			{#if added > 0}<span class="added">{added} added</span>{/if}
			{#if status.has_conflicts}<span class="conflict">Conflicts!</span>{/if}
		{:else}
			<span>No repository open</span>
		{/if}
	</div>

	<div class="statusbar-right">
		<select
			class="theme-select"
			value={uiStore.theme}
			onchange={(e) => setTheme(e.currentTarget.value as Theme)}
			title="Color theme"
		>
			<option value="system">System</option>
			<option value="light">Light</option>
			<option value="dark">Dark</option>
		</select>
	</div>
</footer>

<style>
	.statusbar {
		display: flex;
		align-items: center;
		justify-content: space-between;
		height: var(--statusbar-height);
		padding: 0 8px;
		background: var(--bg-secondary);
		border-top: 1px solid var(--border);
		font-size: 11px;
		color: var(--text-secondary);
		flex-shrink: 0;
	}

	.statusbar-left {
		display: flex;
		align-items: center;
		gap: 8px;
		flex: 1;
		min-width: 0;
		overflow: hidden;
	}

	.statusbar-right {
		display: flex;
		align-items: center;
		gap: 4px;
		flex-shrink: 0;
	}

	.branch {
		display: flex;
		align-items: center;
		gap: 4px;
		font-weight: 500;
		color: var(--text-primary);
	}

	.ahead { color: var(--git-added); }
	.behind { color: var(--git-modified); }
	.modified { color: var(--git-modified); }
	.added { color: var(--git-added); }
	.conflict { color: var(--git-conflict); font-weight: 600; }
	.sep { color: var(--text-muted); }

	.theme-select {
		padding: 1px 4px;
		font-size: 10px;
		border: 1px solid var(--border);
		border-radius: var(--radius-sm);
		background: var(--bg-tertiary);
		color: var(--text-secondary);
		cursor: pointer;
	}

	.theme-select:hover {
		border-color: var(--text-muted);
	}
</style>
