<script lang="ts">
	import { repoStore } from '$lib/stores/repo.svelte';
	import FileTree from './FileTree.svelte';

	const status = $derived(repoStore.status);
	const unstaged = $derived(status?.files.filter((f) => !f.staged) ?? []);
	const staged = $derived(status?.files.filter((f) => f.staged) ?? []);
</script>

<div class="working-copy">
	<div class="stack">
		<FileTree
			files={staged}
			title="Staged"
			staged={true}
			onunstage={(paths) => repoStore.unstage(paths)}
		/>
		<div class="divider" aria-hidden="true"></div>
		<FileTree
			files={unstaged}
			title="Unstaged"
			staged={false}
			onstage={(paths) => repoStore.stage(paths)}
			ondiscard={(paths) => repoStore.discard(paths)}
		/>
	</div>
</div>

<style>
	.working-copy {
		display: flex;
		flex-direction: column;
		height: 100%;
		min-height: 0;
		background: var(--bg-panel);
	}

	.stack {
		display: flex;
		flex-direction: column;
		flex: 1;
		min-height: 0;
	}

	.divider {
		height: 1px;
		background: var(--border);
		flex-shrink: 0;
	}
</style>
