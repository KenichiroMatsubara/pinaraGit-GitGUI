<script lang="ts">
	import { gitApi } from '$lib/api/git';
	import { repoStore } from '$lib/stores/repo.svelte';
	import Icon from '$lib/components/ui/Icon.svelte';

	async function handleAction(action: () => Promise<void>, label: string): Promise<void> {
		try {
			await action();
			repoStore.clearError();
		} catch (err) {
			repoStore.setError(`${label} failed: ${err}`);
		}
	}
</script>

<header class="toolbar">
	<div class="toolbar-actions">
		<div class="action-group">
			<button
				class="tool-btn"
				disabled={!repoStore.activeRepoId}
				onclick={() => handleAction(() => repoStore.fetch(), 'Fetch')}
				title="Fetch (⌘⇧F)"
			>
				<Icon name="refresh" size={18} strokeWidth={1.75} />
				<span class="btn-label">Fetch</span>
			</button>
			<button
				class="tool-btn"
				disabled={!repoStore.activeRepoId}
				onclick={() => handleAction(() => repoStore.pull(), 'Pull')}
				title="Pull"
			>
				<Icon name="pull" size={18} strokeWidth={1.75} />
				<span class="btn-label">Pull</span>
			</button>
			<button
				class="tool-btn primary"
				disabled={!repoStore.activeRepoId}
				onclick={() => handleAction(() => repoStore.push(), 'Push')}
				title="Push (⌘⇧P)"
			>
				<Icon name="push" size={18} strokeWidth={1.75} />
				<span class="btn-label">Push</span>
			</button>
		</div>

		<div class="separator"></div>

		<div class="action-group">
			<button
				class="tool-btn"
				disabled={!repoStore.activeRepoId}
				onclick={() => handleAction(async () => {
					if (!repoStore.activeRepoId) return;
					await gitApi.stashSave(repoStore.activeRepoId, `WIP ${new Date().toLocaleString()}`);
					await repoStore.refreshActive();
				}, 'Stash')}
				title="Stash changes"
			>
				<Icon name="stash" size={18} strokeWidth={1.75} />
				<span class="btn-label">Stash</span>
			</button>
		</div>
	</div>

	<div class="toolbar-right" data-tauri-drag-region></div>
</header>

<style>
	.toolbar {
		display: flex;
		align-items: center;
		justify-content: space-between;
		height: var(--toolbar-height);
		padding: 0 var(--space-5);
		background: var(--bg-panel);
		border-bottom: 1px solid var(--border);
		flex-shrink: 0;
	}

	.toolbar-actions {
		display: flex;
		align-items: center;
		gap: var(--space-2);
	}

	.toolbar-right {
		display: flex;
		align-items: center;
		flex: 1;
		height: 100%;
		cursor: grab;
		-webkit-app-region: drag;
		app-region: drag;
	}

	.toolbar-right:active {
		cursor: grabbing;
	}

	.action-group {
		display: flex;
		align-items: center;
		gap: 2px;
	}

	.separator {
		width: 1px;
		height: 24px;
		background: var(--border);
		margin: 0 4px;
	}

	.tool-btn {
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		gap: 2px;
		min-width: 52px;
		height: 40px;
		padding: 4px 8px;
		border-radius: var(--radius-md);
		color: var(--text-primary);
		transition: background var(--transition-fast), color var(--transition-fast);
	}

	.tool-btn:hover:not(:disabled) {
		background: var(--bg-hover);
	}

	.tool-btn:active:not(:disabled) {
		background: var(--bg-active);
	}

	.tool-btn:disabled {
		opacity: 0.35;
		cursor: default;
	}

	.tool-btn.primary {
		color: var(--accent);
	}

	.tool-btn.primary:hover:not(:disabled) {
		background: rgba(0, 122, 255, 0.1);
	}

	.btn-label {
		font-size: 10px;
		font-weight: 500;
		letter-spacing: 0.01em;
		color: var(--text-secondary);
	}

	.tool-btn.primary .btn-label {
		color: var(--accent);
	}
</style>
