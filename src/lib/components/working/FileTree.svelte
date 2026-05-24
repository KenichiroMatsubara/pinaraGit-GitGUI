<script lang="ts">
	import { statusLabel, type FileStatus, type StatusKind } from '$lib/api/git';
	import { uiStore } from '$lib/stores/ui.svelte';
	import Icon from '$lib/components/ui/Icon.svelte';

	let {
		files,
		title,
		staged,
		onstage,
		onunstage,
		ondiscard
	}: {
		files: FileStatus[];
		title: string;
		staged: boolean;
		onstage?: (paths: string[]) => void;
		onunstage?: (paths: string[]) => void;
		ondiscard?: (paths: string[]) => void;
	} = $props();

	function selectFile(file: FileStatus) {
		uiStore.selectFile(file.path, staged);
	}

	function isSelected(path: string) {
		return uiStore.selectedFile === path && uiStore.selectedStaged === staged;
	}

	function badgeBg(kind: StatusKind): string {
		switch (kind) {
			case 'added':
			case 'copied':
				return 'var(--git-added)';
			case 'deleted':
				return 'var(--git-deleted)';
			case 'renamed':
				return 'var(--git-renamed)';
			case 'untracked':
				return 'var(--git-untracked)';
			case 'conflict':
				return 'var(--git-conflict)';
			case 'modified':
				return 'var(--git-modified)';
			default:
				return 'var(--text-muted)';
		}
	}

	function splitPath(p: string): { dir: string; name: string } {
		const i = Math.max(p.lastIndexOf('/'), p.lastIndexOf('\\'));
		if (i < 0) return { dir: '', name: p };
		return { dir: p.slice(0, i + 1), name: p.slice(i + 1) };
	}

	// ── keyboard navigation ─────────────────────────────────────────────
	let listEl: HTMLDivElement | undefined;

	function getRows(): HTMLButtonElement[] {
		return listEl ? [...listEl.querySelectorAll<HTMLButtonElement>('.row-main')] : [];
	}

	function handleRowKey(e: KeyboardEvent, idx: number) {
		if (e.key === 'ArrowDown') {
			e.preventDefault();
			getRows()[idx + 1]?.focus();
		} else if (e.key === 'ArrowUp') {
			e.preventDefault();
			getRows()[idx - 1]?.focus();
		}
	}
</script>

<section class="panel">
	<header class="panel-header">
		<span class="title">
			{title}
			<span class="count">{files.length}</span>
		</span>
		{#if files.length > 0}
			{#if staged && onunstage}
				<button class="btn btn-sm btn-ghost" onclick={() => onunstage(files.map((f) => f.path))}>
					Unstage all
				</button>
			{:else if !staged && onstage}
				<button class="btn btn-sm btn-ghost" onclick={() => onstage(files.map((f) => f.path))}>
					Stage all
				</button>
			{/if}
		{/if}
	</header>

	<div class="list" bind:this={listEl} role="listbox" aria-label={title}>
		{#each files as file, i (file.path + String(file.staged))}
			{@const parts = splitPath(file.path)}
			<div
				class="row"
				class:selected={isSelected(file.path)}
				class:conflict={file.status === 'conflict'}
				role="option"
				aria-selected={isSelected(file.path)}
			>
				<button
					class="row-main"
					onclick={() => selectFile(file)}
					onkeydown={(e) => handleRowKey(e, i)}
					title={file.path}
				>
					<span class="badge" style:background={badgeBg(file.status)} title={file.status}>
						{statusLabel(file.status)}
					</span>
					<span class="name">{parts.name}</span>
					{#if parts.dir}
						<span class="dir">{parts.dir.replace(/\/$/, '')}</span>
					{/if}
				</button>
				<div class="actions">
					{#if staged && onunstage}
						<button class="act" title="Unstage" onclick={() => onunstage([file.path])}>
							<Icon name="x" size={12} strokeWidth={2.5} />
						</button>
					{:else if !staged}
						{#if ondiscard}
							<button class="act danger" title="Discard changes" onclick={() => ondiscard([file.path])}>
								<Icon name="trash" size={12} strokeWidth={2} />
							</button>
						{/if}
						{#if onstage}
							<button class="act primary" title="Stage" onclick={() => onstage([file.path])}>
								<Icon name="plus" size={13} strokeWidth={2.5} />
							</button>
						{/if}
					{/if}
				</div>
			</div>
		{:else}
			<div class="empty">No {title.toLowerCase()} changes</div>
		{/each}
	</div>
</section>

<style>
	.panel {
		display: flex;
		flex-direction: column;
		min-height: 0;
		flex: 1;
	}

	.title {
		display: flex;
		align-items: center;
		gap: var(--space-3);
	}

	.count {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		min-width: 18px;
		height: 16px;
		padding: 0 5px;
		font-size: 10px;
		font-weight: var(--weight-semibold);
		color: var(--text-secondary);
		background: var(--bg-elevated);
		border-radius: var(--radius-pill);
		letter-spacing: 0;
		text-transform: none;
	}

	.list {
		flex: 1;
		overflow-y: auto;
		background: var(--bg-panel);
	}

	.row {
		position: relative;
		display: flex;
		align-items: center;
		height: var(--row-height);
		border-bottom: 1px solid var(--border-subtle);
		transition: background var(--transition-fast);
	}

	.row:hover {
		background: var(--bg-hover);
	}

	.row.selected {
		background: var(--bg-selected);
	}

	.row.selected::before {
		content: '';
		position: absolute;
		left: 0;
		top: 0;
		bottom: 0;
		width: 2px;
		background: var(--accent);
	}

	.row.conflict {
		background: rgba(255, 142, 60, 0.08);
	}

	.row-main {
		display: flex;
		align-items: center;
		gap: var(--space-3);
		flex: 1;
		min-width: 0;
		padding: 0 var(--space-4);
		height: 100%;
		text-align: left;
	}

	.badge {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 16px;
		height: 16px;
		font-size: 10px;
		font-weight: var(--weight-bold);
		font-family: var(--font-mono);
		color: white;
		border-radius: var(--radius-xs);
		flex-shrink: 0;
	}

	.name {
		color: var(--text-primary);
		font-weight: var(--weight-medium);
		font-family: var(--font-mono);
		font-size: var(--text-sm);
		flex-shrink: 0;
		white-space: nowrap;
	}

	.dir {
		color: var(--text-muted);
		font-family: var(--font-mono);
		font-size: var(--text-xs);
		min-width: 0;
		flex: 1 1 auto;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}


	.actions {
		display: flex;
		align-items: center;
		gap: 2px;
		padding-right: var(--space-3);
		opacity: 0;
		transition: opacity var(--transition-fast);
	}

	.row:hover .actions,
	.row.selected .actions,
	.row:focus-within .actions {
		opacity: 1;
	}

	.act {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 22px;
		height: 22px;
		border-radius: var(--radius-xs);
		color: var(--text-secondary);
		transition: background var(--transition-fast), color var(--transition-fast);
	}

	.act:hover {
		background: var(--bg-pressed);
		color: var(--text-primary);
	}

	.act.primary:hover {
		background: var(--accent);
		color: white;
	}

	.act.danger:hover {
		background: var(--danger);
		color: white;
	}

	.empty {
		padding: var(--space-7) var(--space-5);
		text-align: center;
		color: var(--text-muted);
		font-size: var(--text-sm);
		font-style: italic;
	}
</style>
