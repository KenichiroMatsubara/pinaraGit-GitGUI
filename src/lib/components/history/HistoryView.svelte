<script lang="ts">
	import { gitApi, formatTimestamp, type CommitInfo } from '$lib/api/git';
	import { repoStore } from '$lib/stores/repo.svelte';
	import { uiStore } from '$lib/stores/ui.svelte';
	import CommitGraph from './CommitGraph.svelte';
	import LoadingSkeleton from '$lib/components/ui/LoadingSkeleton.svelte';
	import EmptyState from '$lib/components/ui/EmptyState.svelte';

	let searchResults = $state.raw<CommitInfo[]>([]);
	let searching = $state(false);

	const displayCommits = $derived(
		uiStore.searchQuery.trim() ? searchResults : repoStore.commits
	);

	$effect(() => {
		void doSearch();
	});

	async function doSearch() {
		const q = uiStore.searchQuery.trim();
		if (!q || !repoStore.activeRepoId) {
			searchResults = [];
			searching = false;
			return;
		}
		searching = true;
		try {
			searchResults = await gitApi.searchCommits(repoStore.activeRepoId, q);
		} finally {
			searching = false;
		}
	}

	async function cherryPick(commitId: string) {
		if (!repoStore.activeRepoId) return;
		await gitApi.cherryPick(repoStore.activeRepoId, commitId);
		await repoStore.refreshActive();
		uiStore.showToast('Cherry-pick applied');
	}

	async function revert(commitId: string) {
		if (!repoStore.activeRepoId) return;
		await gitApi.revertCommit(repoStore.activeRepoId, commitId);
		await repoStore.refreshActive();
		uiStore.showToast('Revert committed');
	}
</script>

<div class="history-view">
	<div class="history-toolbar">
		<input
			type="search"
			placeholder="Search commits…"
			bind:value={uiStore.searchQuery}
		/>
		{#if searching}<span class="searching">Searching…</span>{/if}
		{#if repoStore.activeRepoId}
			<button
				class="btn"
				title="Interactive rebase (last 10 commits)"
				onclick={async () => {
					if (!repoStore.activeRepoId) return;
					await gitApi.interactiveRebase(repoStore.activeRepoId, 10);
					await repoStore.refreshActive();
					uiStore.showToast('Interactive rebase finished');
				}}
			>
				Rebase
			</button>
		{/if}
	</div>

	{#if uiStore.searchQuery.trim()}
		<div class="search-results">
			{#each displayCommits as commit (commit.id)}
				<div
					class="commit-row"
					class:selected={uiStore.selectedCommitId === commit.id}
					role="button"
					tabindex="0"
					onclick={() => uiStore.selectCommit(commit.id)}
					onkeydown={(e) => e.key === 'Enter' && uiStore.selectCommit(commit.id)}
				>
					<span class="short-id">{commit.short_id}</span>
					<span class="summary">{commit.summary}</span>
					<span class="author">{commit.author}</span>
					<div class="commit-actions">
						<button class="btn" onclick={(e) => { e.stopPropagation(); cherryPick(commit.id); }}>Cherry-pick</button>
						<button class="btn" onclick={(e) => { e.stopPropagation(); revert(commit.id); }}>Revert</button>
					</div>
				</div>
			{/each}
		</div>
	{:else if repoStore.loading}
		<LoadingSkeleton lines={12} />
	{:else if repoStore.graph}
		<CommitGraph nodes={repoStore.graph.nodes} />
	{:else}
		<EmptyState icon="git-commit" title="No commits" description="This repository has no commits yet." />
	{/if}
</div>

<style>
	.history-view {
		display: flex;
		flex-direction: column;
		height: 100%;
	}

	.history-toolbar {
		display: flex;
		align-items: center;
		gap: 8px;
		padding: 8px;
		border-bottom: 1px solid var(--border);
	}

	.history-toolbar input {
		flex: 1;
		padding: 6px 10px;
	}

	.searching {
		font-size: 11px;
		color: var(--text-muted);
	}

	.search-results {
		flex: 1;
		overflow: auto;
	}

	.commit-row {
		display: flex;
		align-items: center;
		gap: 10px;
		width: 100%;
		height: var(--row-height);
		padding: 0 8px;
		text-align: left;
		border-bottom: 1px solid var(--border);
	}

	.commit-row:hover {
		background: var(--bg-hover);
	}

	.commit-row.selected {
		background: var(--bg-active);
	}

	.short-id {
		font-family: var(--font-mono);
		font-size: 11px;
		color: var(--accent);
		width: 56px;
	}

	.summary {
		flex: 1;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.author {
		color: var(--text-secondary);
		font-size: 11px;
	}

	.commit-actions {
		display: flex;
		gap: 4px;
		opacity: 0;
	}

	.commit-row:hover .commit-actions {
		opacity: 1;
	}
</style>
