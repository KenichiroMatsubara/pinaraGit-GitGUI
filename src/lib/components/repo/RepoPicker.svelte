<script lang="ts">
	import { open } from '@tauri-apps/plugin-dialog';
	import { repoStore } from '$lib/stores/repo.svelte';
	import { focusTrap } from '$lib/actions/focusTrap';

	let showClone = $state(false);
	let cloneUrl = $state('');
	let clonePath = $state('');
	let showInit = $state(false);
	let initPath = $state('');

	async function openFolder() {
		const selected = await open({ directory: true, multiple: false });
		if (selected) {
			await repoStore.openRepo(selected as string);
		}
	}

	async function openRecent(path: string) {
		await repoStore.openRepo(path);
	}

	async function doClone() {
		if (!cloneUrl.trim() || !clonePath.trim()) return;
		await repoStore.cloneRepo(cloneUrl.trim(), clonePath.trim());
		showClone = false;
		cloneUrl = '';
		clonePath = '';
	}

	async function doInit() {
		if (!initPath.trim()) return;
		await repoStore.initRepo(initPath.trim());
		showInit = false;
		initPath = '';
	}

	async function pickCloneDir() {
		const selected = await open({ directory: true, multiple: false });
		if (selected) clonePath = selected as string;
	}

	async function pickInitDir() {
		const selected = await open({ directory: true, multiple: false });
		if (selected) initPath = selected as string;
	}
</script>

<div class="repo-picker">
	<div class="hero">
		<h1>PinaraGit</h1>
		<p class="subtitle">Lightweight Git GUI for your daily workflow</p>

		<div class="actions">
			<button class="btn btn-primary action-btn" onclick={openFolder}>
				<svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M22 19a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h5l2 3h9a2 2 0 0 1 2 2z"/></svg>
				Open Repository
			</button>
			<button class="btn action-btn" onclick={() => (showClone = true)}>Clone</button>
			<button class="btn action-btn" onclick={() => (showInit = true)}>Init</button>
		</div>

		{#if repoStore.recentRepos.length > 0}
			<div class="recent">
				<h2>Recent</h2>
				<ul>
					{#each repoStore.recentRepos as path (path)}
						<li>
							<button class="recent-item" onclick={() => openRecent(path)}>
								<svg class="recent-icon" width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><circle cx="12" cy="12" r="10"/><polyline points="12 6 12 12 16 14"/></svg>
								<div class="recent-info">
									<span class="recent-name">{path.split(/[/\\]/).filter(Boolean).pop() ?? path}</span>
									<span class="recent-path">{path}</span>
								</div>
							</button>
						</li>
					{/each}
				</ul>
			</div>
		{/if}
	</div>

	{#if showClone}
		<div class="modal-overlay">
			<button type="button" class="modal-backdrop" aria-label="Close dialog" onclick={() => (showClone = false)}></button>
			<div class="modal" role="dialog" aria-modal="true" aria-labelledby="clone-title" use:focusTrap>
				<h3 id="clone-title">Clone Repository</h3>
				<label>
					URL
					<input bind:value={cloneUrl} placeholder="https://github.com/user/repo.git" />
				</label>
				<label>
					Path
					<div class="path-row">
						<input bind:value={clonePath} placeholder="Local path" />
						<button class="btn" onclick={pickCloneDir}>Browse</button>
					</div>
				</label>
				<div class="modal-actions">
					<button class="btn" onclick={() => (showClone = false)}>Cancel</button>
					<button class="btn btn-primary" onclick={doClone}>Clone</button>
				</div>
			</div>
		</div>
	{/if}

	{#if showInit}
		<div class="modal-overlay">
			<button type="button" class="modal-backdrop" aria-label="Close dialog" onclick={() => (showInit = false)}></button>
			<div class="modal" role="dialog" aria-modal="true" aria-labelledby="init-title" use:focusTrap>
				<h3 id="init-title">Initialize Repository</h3>
				<label>
					Path
					<div class="path-row">
						<input bind:value={initPath} placeholder="Local path" />
						<button class="btn" onclick={pickInitDir}>Browse</button>
					</div>
				</label>
				<div class="modal-actions">
					<button class="btn" onclick={() => (showInit = false)}>Cancel</button>
					<button class="btn btn-primary" onclick={doInit}>Init</button>
				</div>
			</div>
		</div>
	{/if}
</div>

<style>
	.repo-picker {
		display: flex;
		align-items: center;
		justify-content: center;
		height: 100%;
		background: var(--bg-primary);
	}

	.hero {
		text-align: center;
		max-width: 520px;
		padding: 40px;
	}

	h1 {
		font-size: 32px;
		font-weight: 700;
		margin-bottom: 8px;
		background: linear-gradient(135deg, var(--accent), #5856d6);
		-webkit-background-clip: text;
		-webkit-text-fill-color: transparent;
		background-clip: text;
	}

	.subtitle {
		color: var(--text-secondary);
		margin-bottom: 32px;
	}

	.actions {
		display: flex;
		gap: 10px;
		justify-content: center;
		margin-bottom: 40px;
	}

	.action-btn {
		padding: 10px 20px;
		font-size: 14px;
	}

	.recent {
		text-align: left;
	}

	.recent h2 {
		font-size: 12px;
		text-transform: uppercase;
		letter-spacing: 0.05em;
		color: var(--text-secondary);
		margin-bottom: 8px;
	}

	.recent ul {
		list-style: none;
	}

	.recent-item {
		display: flex;
		align-items: center;
		gap: 10px;
		width: 100%;
		padding: 8px 10px;
		border-radius: var(--radius-sm);
		text-align: left;
		color: var(--text-secondary);
	}

	.recent-item:hover {
		background: var(--bg-hover);
	}

	.recent-icon {
		flex-shrink: 0;
		color: var(--text-muted);
	}

	.recent-info {
		display: flex;
		flex-direction: column;
		gap: 1px;
		min-width: 0;
	}

	.recent-name {
		font-size: 13px;
		font-weight: 500;
		color: var(--text-primary);
		white-space: nowrap;
		overflow: hidden;
		text-overflow: ellipsis;
	}

	.recent-path {
		font-size: 11px;
		color: var(--text-muted);
		white-space: nowrap;
		overflow: hidden;
		text-overflow: ellipsis;
	}

	.recent-item:hover .recent-path {
		color: var(--text-secondary);
	}

	.modal-overlay {
		position: fixed;
		inset: 0;
		display: flex;
		align-items: center;
		justify-content: center;
		z-index: 100;
	}

	.modal-backdrop {
		position: absolute;
		inset: 0;
		border: none;
		padding: 0;
		background: rgba(0, 0, 0, 0.5);
		cursor: default;
	}

	.modal {
		position: relative;
		z-index: 1;
		background: var(--bg-secondary);
		border: 1px solid var(--border);
		border-radius: var(--radius-md);
		padding: 24px;
		width: 420px;
		display: flex;
		flex-direction: column;
		gap: 12px;
	}

	.modal h3 {
		font-size: 16px;
		margin-bottom: 4px;
	}

	.modal label {
		display: flex;
		flex-direction: column;
		gap: 4px;
		font-size: 12px;
		color: var(--text-secondary);
	}

	.modal input {
		padding: 8px;
	}

	.path-row {
		display: flex;
		gap: 6px;
	}

	.path-row input {
		flex: 1;
	}

	.modal-actions {
		display: flex;
		justify-content: flex-end;
		gap: 8px;
		margin-top: 8px;
	}
</style>
