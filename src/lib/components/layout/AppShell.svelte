<script lang="ts">
	import Titlebar from './Titlebar.svelte';
	import Toolbar from './Toolbar.svelte';
	import Sidebar from './Sidebar.svelte';
	import StatusBar from './StatusBar.svelte';
	import SplitPane from './SplitPane.svelte';
	import Icon from '$lib/components/ui/Icon.svelte';
	import WorkingCopyView from '../working/WorkingCopyView.svelte';
	import CommitForm from '../working/CommitForm.svelte';
	import HistoryView from '../history/HistoryView.svelte';
	import DiffViewer from '../diff/DiffViewer.svelte';
	import RepoPicker from '../repo/RepoPicker.svelte';
	import { repoStore } from '$lib/stores/repo.svelte';
	import { uiStore } from '$lib/stores/ui.svelte';
	let { children }: { children?: import('svelte').Snippet } = $props();

	const hasRepo = $derived(!!repoStore.activeRepoId);

	function handleKeydown(e: KeyboardEvent) {
		if (!repoStore.activeRepoId) return;
		if ((e.metaKey || e.ctrlKey) && e.shiftKey && e.key === 'P') {
			e.preventDefault();
			void repoStore.push();
		}
	}
</script>

<svelte:window onkeydown={handleKeydown} />

<div class="app-shell">
	<Titlebar />
	<Toolbar />

	{#if repoStore.error}
		<div class="error-banner">
			{repoStore.error}
			<button class="dismiss" onclick={() => repoStore.clearError()}>×</button>
		</div>
	{/if}

	<main class="main">
		{#if hasRepo}
			<SplitPane
				initial={uiStore.sidebarWidth}
				min={180}
				max={400}
				side="left"
				onresize={(w) => {
					uiStore.sidebarWidth = w;
					localStorage.setItem('pinaraGit_sidebarWidth', String(w));
				}}
			>
				<Sidebar />
			</SplitPane>

			<SplitPane
				initial={uiStore.centerWidth}
				min={200}
				max={600}
				side="left"
				onresize={(w) => {
					uiStore.centerWidth = w;
					localStorage.setItem('pinaraGit_centerWidth', String(w));
				}}
			>
				<div class="center">
					<div class="center-tabs">
						<button
							class="tab"
							class:active={uiStore.centerTab === 'working'}
							onclick={() => (uiStore.centerTab = 'working')}
						>
							<Icon name="pencil" size={13} strokeWidth={1.75} />
							Working Copy
						</button>
						<button
							class="tab"
							class:active={uiStore.centerTab === 'history'}
							onclick={() => (uiStore.centerTab = 'history')}
						>
							<Icon name="clock" size={13} strokeWidth={1.75} />
							History
						</button>
						<div class="tab-spacer"></div>
					</div>

					<div class="center-content">
						{#if uiStore.centerTab === 'working'}
							<WorkingCopyView />
						{:else}
							<HistoryView />
						{/if}
					</div>

					{#if uiStore.centerTab === 'working'}
						<CommitForm />
					{/if}
				</div>
			</SplitPane>

			{#if uiStore.detailOpen}
				<div class="detail">
					<DiffViewer />
				</div>
			{/if}
		{:else}
			<RepoPicker />
		{/if}
	</main>

	<StatusBar />

	{#if uiStore.toast}
		<div class="toast">{uiStore.toast}</div>
	{/if}

	{@render children?.()}
</div>

<style>
	.app-shell {
		display: flex;
		flex-direction: column;
		height: 100vh;
		overflow: hidden;
		background: var(--bg-app);
	}

	.dismiss {
		padding: 0 var(--space-4);
		font-size: 16px;
		opacity: 0.7;
		background: none;
		border: none;
		color: inherit;
		cursor: pointer;
	}

	.main {
		display: flex;
		flex: 1;
		min-height: 0;
	}

	.center {
		display: flex;
		flex-direction: column;
		flex: 1;
		min-width: 0;
		background: var(--bg-panel);
		border-right: 1px solid var(--border);
	}

	.detail {
		flex: 1;
		min-width: 0;
		height: 100%;
		overflow: hidden;
	}

	.center-tabs {
		display: flex;
		align-items: center;
		height: 36px;
		padding: 0 var(--space-3);
		border-bottom: 1px solid var(--border);
		background: var(--bg-subtle);
		flex-shrink: 0;
		gap: var(--space-1);
	}

	.tab {
		position: relative;
		display: flex;
		align-items: center;
		gap: var(--space-3);
		padding: 0 var(--space-4);
		height: 28px;
		font-size: var(--text-sm);
		font-weight: var(--weight-medium);
		color: var(--text-secondary);
		border-radius: var(--radius-sm);
		transition: color var(--transition-fast), background var(--transition-fast);
	}

	.tab:hover {
		color: var(--text-primary);
		background: var(--bg-hover);
	}

	.tab.active {
		color: var(--text-primary);
		background: var(--bg-elevated);
		box-shadow: var(--shadow-xs);
	}

	.tab-spacer {
		flex: 1;
	}

	.center-content {
		flex: 1;
		min-height: 0;
		overflow: hidden;
	}
</style>
