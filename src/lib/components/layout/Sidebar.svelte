<script lang="ts">
	import { open } from '@tauri-apps/plugin-dialog';
	import { gitApi, type BranchInfo, type RemoteInfo, type StashInfo, type TagInfo } from '$lib/api/git';
	import { repoStore } from '$lib/stores/repo.svelte';
	import Icon from '$lib/components/ui/Icon.svelte';
	import SidebarSection from './SidebarSection.svelte';
	import ContextMenu, { type ContextMenuItem } from '$lib/components/ui/ContextMenu.svelte';
	import { focusTrap } from '$lib/actions/focusTrap';

	let branches = $state.raw<BranchInfo[]>([]);
	let remotes = $state.raw<RemoteInfo[]>([]);
	let tags = $state.raw<TagInfo[]>([]);
	let stashes = $state.raw<StashInfo[]>([]);
	let newBranchName = $state('');
	let showNewBranch = $state(false);

	// add repo
	let showAddMenu = $state(false);
	let addMenuRef = $state<HTMLDivElement | null>(null);
	let showClone = $state(false);
	let cloneUrl = $state('');
	let clonePath = $state('');
	let showInit = $state(false);
	let initPath = $state('');

	async function addOpenFolder() {
		showAddMenu = false;
		const selected = await open({ directory: true, multiple: false });
		if (selected) await repoStore.openRepo(selected as string);
	}

	async function pickCloneDir() {
		const selected = await open({ directory: true, multiple: false });
		if (selected) clonePath = selected as string;
	}

	async function doClone() {
		if (!cloneUrl.trim() || !clonePath.trim()) return;
		await repoStore.cloneRepo(cloneUrl.trim(), clonePath.trim());
		showClone = false;
		cloneUrl = '';
		clonePath = '';
	}

	async function pickInitDir() {
		const selected = await open({ directory: true, multiple: false });
		if (selected) initPath = selected as string;
	}

	async function doInit() {
		if (!initPath.trim()) return;
		await repoStore.initRepo(initPath.trim());
		showInit = false;
		initPath = '';
	}

	const localBranches = $derived(branches.filter((b) => !b.is_remote));
	const remoteBranches = $derived(branches.filter((b) => b.is_remote));

	$effect(() => {
		if (repoStore.activeRepoId) {
			void loadSidebar();
		}
	});

	async function loadSidebar(): Promise<void> {
		if (!repoStore.activeRepoId) return;
		const id = repoStore.activeRepoId;
		[branches, remotes, tags, stashes] = await Promise.all([
			gitApi.getBranches(id),
			gitApi.getRemotes(id),
			gitApi.getTags(id),
			gitApi.stashList(id)
		]);
	}

	async function checkout(name: string): Promise<void> {
		await repoStore.checkout(name);
		await loadSidebar();
	}

	async function createBranch(): Promise<void> {
		if (!repoStore.activeRepoId || !newBranchName.trim()) return;
		await gitApi.createBranch(repoStore.activeRepoId, newBranchName.trim());
		newBranchName = '';
		showNewBranch = false;
		await loadSidebar();
		await repoStore.refreshActive();
	}

	async function mergeBranch(name: string): Promise<void> {
		if (!repoStore.activeRepoId) return;
		await gitApi.mergeBranch(repoStore.activeRepoId, name);
		await loadSidebar();
		await repoStore.refreshActive();
	}

	async function stashPop(index: number): Promise<void> {
		if (!repoStore.activeRepoId) return;
		await gitApi.stashPop(repoStore.activeRepoId, index);
		await loadSidebar();
		await repoStore.refreshActive();
	}

	async function deleteBranch(name: string): Promise<void> {
		if (!repoStore.activeRepoId) return;
		await gitApi.deleteBranch(repoStore.activeRepoId, name);
		await loadSidebar();
	}

	// ─── context menu ────────────────────────────────────────────────────────
	let ctxMenu: { x: number; y: number; items: ContextMenuItem[] } | null = $state(null);

	function openBranchMenu(e: MouseEvent, branch: BranchInfo) {
		e.preventDefault();
		ctxMenu = {
			x: e.clientX,
			y: e.clientY,
			items: [
				{
					label: 'Checkout',
					disabled: branch.is_head,
					action: () => checkout(branch.name)
				},
				{ separator: true },
				{
					label: 'Merge into current branch',
					disabled: branch.is_head,
					action: () => mergeBranch(branch.name)
				},
				{
					label: 'Delete branch',
					disabled: branch.is_head,
					danger: true,
					action: () => deleteBranch(branch.name)
				}
			]
		};
	}

	function openRepoMenu(e: MouseEvent, repo: import('$lib/api/git').RepoInfo) {
		e.preventDefault();
		ctxMenu = {
			x: e.clientX,
			y: e.clientY,
			items: [
				{
					label: 'Open in New Window',
					action: () => gitApi.openInNewWindow(repo.id)
				}
			]
		};
	}
</script>

<aside class="sidebar">
	<!-- Repositories -->
	<SidebarSection title="Repositories" icon="folder" count={repoStore.repos.length}>
		{#snippet headerAction()}
			<div class="add-repo-wrapper" bind:this={addMenuRef}>
				<button
					class="header-action-btn"
					title="Add repository"
					onclick={(e) => { e.stopPropagation(); showAddMenu = !showAddMenu; }}
				>
					<Icon name="plus" size={13} strokeWidth={2} />
				</button>
				{#if showAddMenu}
					<div class="add-menu" role="menu" use:focusTrap>
						<button role="menuitem" onclick={addOpenFolder}>
							<Icon name="folder" size={13} strokeWidth={1.75} />
							Open Folder
						</button>
						<button role="menuitem" onclick={() => { showAddMenu = false; showClone = true; }}>
							<Icon name="remote" size={13} strokeWidth={1.75} />
							Clone
						</button>
						<button role="menuitem" onclick={() => { showAddMenu = false; showInit = true; }}>
							<Icon name="git-branch" size={13} strokeWidth={1.75} />
							Init
						</button>
					</div>
				{/if}
			</div>
		{/snippet}
		<div class="repo-list">
			{#each repoStore.repos as repo (repo.id)}
				<button
					class="repo-item"
					class:active={repo.id === repoStore.activeRepoId}
					onclick={() => repoStore.selectRepo(repo.id)}
					oncontextmenu={(e) => openRepoMenu(e, repo)}
					title={repo.path}
				>
					<Icon name="folder" size={13} strokeWidth={1.75} />
					<span class="item-label">{repo.name}</span>
				</button>
			{/each}
		</div>
	</SidebarSection>

	{#if repoStore.activeRepoId}
		<!-- Local Branches -->
		<SidebarSection title="Branches" icon="git-branch" count={localBranches.length}>
			{#snippet children()}
				<div class="section-actions">
					<button
						class="action-btn"
						onclick={() => (showNewBranch = !showNewBranch)}
						title="New branch"
					>
						<Icon name="plus" size={13} strokeWidth={2} />
						New Branch
					</button>
				</div>
				{#if showNewBranch}
					<div class="new-branch-form">
						<input
							bind:value={newBranchName}
							placeholder="branch-name"
							onkeydown={(e) => e.key === 'Enter' && createBranch()}
						/>
						<button class="btn btn-primary" onclick={createBranch}>Create</button>
					</div>
				{/if}
				{#each localBranches as branch (branch.name)}
					<button
						class="branch-item"
						class:head={branch.is_head}
						onclick={() => checkout(branch.name)}
						oncontextmenu={(e) => openBranchMenu(e, branch)}
						title={branch.name}
					>
						<Icon
							name="git-branch"
							size={13}
							strokeWidth={branch.is_head ? 2 : 1.75}
							class={branch.is_head ? 'branch-icon-head' : 'branch-icon'}
						/>
						<span class="branch-name">{branch.name}</span>
						{#if branch.ahead > 0 || branch.behind > 0}
							<span class="tracking-info">
								{#if branch.ahead > 0}<span class="ahead">↑{branch.ahead}</span>{/if}
								{#if branch.behind > 0}<span class="behind">↓{branch.behind}</span>{/if}
							</span>
						{/if}
					</button>
				{/each}
			{/snippet}
		</SidebarSection>

		<!-- Remote Branches -->
		{#if remoteBranches.length > 0}
			<SidebarSection title="Remotes" icon="remote" count={remotes.length} defaultOpen={false}>
				{#snippet children()}
					{#each remotes as remote (remote.name)}
						<div class="remote-group">
							<div class="remote-group-header">
								<Icon name="remote" size={12} strokeWidth={1.75} />
								<span>{remote.name}</span>
								<span class="remote-url" title={remote.url}>{remote.url}</span>
							</div>
							{#each remoteBranches.filter((b) => b.name.startsWith(remote.name + '/')) as branch (branch.name)}
								<button
									class="branch-item remote-branch"
									onclick={() => checkout(branch.name)}
									title={branch.name}
								>
									<Icon name="git-branch" size={12} strokeWidth={1.5} class="branch-icon" />
									<span class="branch-name">{branch.name.replace(remote.name + '/', '')}</span>
								</button>
							{/each}
						</div>
					{/each}
				{/snippet}
			</SidebarSection>
		{/if}

		<!-- Tags -->
		{#if tags.length > 0}
			<SidebarSection title="Tags" icon="git-tag" count={tags.length} defaultOpen={false}>
				{#snippet children()}
					{#each tags as tag (tag.name)}
						<div class="tag-item">
							<Icon name="git-tag" size={12} strokeWidth={1.75} class="tag-icon" />
							<span class="item-label">{tag.name}</span>
						</div>
					{/each}
				{/snippet}
			</SidebarSection>
		{/if}

		<!-- Stash -->
		{#if stashes.length > 0}
			<SidebarSection title="Stash" icon="stash" count={stashes.length}>
				{#snippet children()}
					{#each stashes as stash (stash.index)}
						<button class="stash-item" onclick={() => stashPop(stash.index)} title="Click to pop stash">
							<Icon name="stash" size={12} strokeWidth={1.75} class="stash-icon" />
							<span class="item-label">{stash.message || `stash@{${stash.index}}`}</span>
						</button>
					{/each}
				{/snippet}
			</SidebarSection>
		{/if}
	{/if}
</aside>

{#if ctxMenu}
	<ContextMenu
		items={ctxMenu.items}
		x={ctxMenu.x}
		y={ctxMenu.y}
		onclose={() => (ctxMenu = null)}
	/>
{/if}

{#if showAddMenu}
	<!-- svelte-ignore a11y_click_events_have_key_events a11y_no_static_element_interactions -->
	<div class="menu-dismiss" onclick={() => (showAddMenu = false)}></div>
{/if}

{#if showClone}
	<div class="modal-overlay">
		<button type="button" class="modal-backdrop" aria-label="Close" onclick={() => (showClone = false)}></button>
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
		<button type="button" class="modal-backdrop" aria-label="Close" onclick={() => (showInit = false)}></button>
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

<style>
	.sidebar {
		height: 100%;
		background: var(--bg-sidebar);
		border-right: 1px solid var(--border);
		display: flex;
		flex-direction: column;
		overflow-y: auto;
		overflow-x: hidden;
	}

	/* Add repo button */
	.add-repo-wrapper {
		position: relative;
		flex-shrink: 0;
		padding-right: 4px;
	}

	.header-action-btn {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 20px;
		height: 20px;
		border-radius: var(--radius-sm);
		color: var(--text-muted);
		transition: background var(--transition-fast), color var(--transition-fast);
	}

	.header-action-btn:hover {
		background: var(--bg-hover);
		color: var(--accent);
	}

	.add-menu {
		position: absolute;
		top: calc(100% + 4px);
		right: 0;
		z-index: 200;
		background: var(--bg-secondary);
		border: 1px solid var(--border);
		border-radius: var(--radius-md);
		box-shadow: var(--shadow-md);
		padding: 4px;
		min-width: 140px;
		display: flex;
		flex-direction: column;
		gap: 1px;
	}

	.add-menu button {
		display: flex;
		align-items: center;
		gap: 8px;
		width: 100%;
		padding: 6px 10px;
		border-radius: var(--radius-sm);
		font-size: 12px;
		color: var(--text-primary);
		text-align: left;
		transition: background var(--transition-fast);
	}

	.add-menu button:hover {
		background: var(--bg-hover);
	}

	.menu-dismiss {
		position: fixed;
		inset: 0;
		z-index: 199;
	}

	/* Modals */
	.modal-overlay {
		position: fixed;
		inset: 0;
		display: flex;
		align-items: center;
		justify-content: center;
		z-index: 300;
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

	/* Repo list */
	.repo-list {
		padding: var(--space-1) var(--space-2);
	}

	.repo-item {
		display: flex;
		align-items: center;
		gap: var(--space-3);
		width: 100%;
		padding: 5px var(--space-4);
		border-radius: var(--radius-sm);
		text-align: left;
		height: var(--sidebar-item-height);
		font-size: var(--text-sm);
		color: var(--text-primary);
		transition: background var(--transition-fast);
	}

	.repo-item:hover {
		background: var(--bg-hover);
	}

	.repo-item.active {
		background: var(--bg-selected-strong);
		color: var(--text-on-accent);
	}

	/* Branches */
	.section-actions {
		padding: 4px 8px 2px;
	}

	.action-btn {
		display: flex;
		align-items: center;
		gap: 5px;
		font-size: 11px;
		color: var(--accent);
		padding: 3px 4px;
		border-radius: var(--radius-sm);
		transition: background var(--transition-fast);
	}

	.action-btn:hover {
		background: var(--bg-hover);
	}

	.new-branch-form {
		display: flex;
		gap: 4px;
		padding: 4px 8px;
	}

	.new-branch-form input {
		flex: 1;
		padding: 4px 8px;
		font-size: 12px;
	}

	.branch-item {
		display: flex;
		align-items: center;
		gap: 6px;
		width: 100%;
		padding: 4px 8px 4px 16px;
		border-radius: var(--radius-sm);
		text-align: left;
		height: var(--row-height);
		font-size: 12px;
		color: var(--text-primary);
		transition: background var(--transition-fast);
	}

	.branch-item:hover {
		background: var(--bg-hover);
	}

	.branch-item.head {
		font-weight: 600;
	}

	.branch-name {
		flex: 1;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	:global(.branch-icon-head) {
		color: var(--accent);
		flex-shrink: 0;
	}

	:global(.branch-icon) {
		color: var(--text-muted);
		flex-shrink: 0;
	}

	.tracking-info {
		display: flex;
		gap: 3px;
		font-size: 10px;
		flex-shrink: 0;
	}

	.ahead { color: var(--git-added); }
	.behind { color: var(--git-deleted); }

	/* Remote groups */
	.remote-group {
		margin-bottom: 2px;
	}

	.remote-group-header {
		display: flex;
		align-items: center;
		gap: 5px;
		padding: 3px 8px 3px 16px;
		font-size: 11px;
		font-weight: 600;
		color: var(--text-secondary);
	}

	.remote-url {
		flex: 1;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		color: var(--text-muted);
		font-weight: 400;
	}

	.remote-branch {
		padding-left: 28px;
		color: var(--text-secondary);
	}

	/* Tags */
	.tag-item {
		display: flex;
		align-items: center;
		gap: 6px;
		padding: 4px 8px 4px 16px;
		height: var(--row-height);
		font-size: 12px;
		color: var(--text-secondary);
	}

	:global(.tag-icon) {
		color: var(--git-conflict);
		flex-shrink: 0;
	}

	/* Stash */
	.stash-item {
		display: flex;
		align-items: center;
		gap: 6px;
		width: 100%;
		padding: 4px 8px 4px 16px;
		height: var(--row-height);
		text-align: left;
		font-size: 12px;
		color: var(--text-secondary);
		border-radius: var(--radius-sm);
		transition: background var(--transition-fast);
	}

	.stash-item:hover {
		background: var(--bg-hover);
		color: var(--text-primary);
	}

	:global(.stash-icon) {
		color: var(--git-untracked);
		flex-shrink: 0;
	}

	/* Shared */
	.item-label {
		flex: 1;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}
</style>
