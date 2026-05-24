<script lang="ts">
	import { getSingletonHighlighter, type BundledLanguage } from 'shiki';
	import { gitApi, formatTimestamp, type DiffResult, type DiffLine } from '$lib/api/git';
	import { repoStore } from '$lib/stores/repo.svelte';
	import { uiStore } from '$lib/stores/ui.svelte';
	import Icon from '$lib/components/ui/Icon.svelte';
	import EmptyState from '$lib/components/ui/EmptyState.svelte';

	// ─── language detection ─────────────────────────────────────────────────────
	const EXT_LANG: Partial<Record<string, BundledLanguage>> = {
		ts: 'typescript', tsx: 'tsx', js: 'javascript', jsx: 'jsx',
		rs: 'rust', py: 'python', go: 'go', java: 'java',
		css: 'css', scss: 'scss', less: 'less',
		html: 'html', htm: 'html', xml: 'xml',
		json: 'json', jsonc: 'jsonc', json5: 'json5',
		md: 'markdown', mdx: 'mdx',
		sh: 'bash', bash: 'bash', zsh: 'bash',
		yml: 'yaml', yaml: 'yaml', toml: 'toml',
		svelte: 'svelte', vue: 'vue',
		rb: 'ruby', php: 'php', cs: 'csharp',
		kt: 'kotlin', swift: 'swift',
		c: 'c', h: 'c', cpp: 'cpp', hpp: 'cpp',
	};

	function detectLang(path: string): BundledLanguage | null {
		const ext = path.split('.').pop()?.toLowerCase() ?? '';
		return EXT_LANG[ext] ?? null;
	}

	// ─── syntax highlighting ─────────────────────────────────────────────────────
	type TokenSpan = { text: string; color: string };

	let tokenLines = $state<TokenSpan[][]>([]);

	async function highlight(diff: DiffResult) {
		const lang = detectLang(diff.path);
		if (!lang || diff.is_binary) { tokenLines = []; return; }

		try {
			const hl = await getSingletonHighlighter({ themes: ['github-light', 'github-dark'], langs: [lang] });

			const isDark =
				document.documentElement.dataset.theme === 'dark' ||
				(document.documentElement.dataset.theme !== 'light' &&
					window.matchMedia('(prefers-color-scheme: dark)').matches);
			const theme = isDark ? 'github-dark' : 'github-light';

			// Build code from content lines only (skip hunk/file headers)
			const contentIdxs: number[] = [];
			const codeLines: string[] = [];
			for (let i = 0; i < diff.lines.length; i++) {
				const l = diff.lines[i];
				if (l.kind !== 'hunkheader' && l.kind !== 'fileheader') {
					contentIdxs.push(i);
					// strip leading +/- or space
					codeLines.push(l.content.length > 0 ? l.content.slice(1) : '');
				}
			}

			const shikiTokens = hl.codeToTokensBase(codeLines.join('\n'), { lang, theme });

			const result: TokenSpan[][] = diff.lines.map(() => []);
			for (let j = 0; j < contentIdxs.length; j++) {
				result[contentIdxs[j]] = (shikiTokens[j] ?? []).map((t) => ({
					text: t.content,
					color: t.color ?? ''
				}));
			}
			tokenLines = result;
		} catch {
			tokenLines = [];
		}
	}

	// ─── hunk collapse ────────────────────────────────────────────────────────────
	let collapsedHunks = $state(new Set<number>());

	interface HunkRange { headerIdx: number; bodyEnd: number }

	function buildHunkRanges(lines: DiffLine[]): HunkRange[] {
		const out: HunkRange[] = [];
		for (let i = 0; i < lines.length; i++) {
			if (lines[i].kind !== 'hunkheader') continue;
			let end = lines.length - 1;
			for (let j = i + 1; j < lines.length; j++) {
				if (lines[j].kind === 'hunkheader') { end = j - 1; break; }
			}
			out.push({ headerIdx: i, bodyEnd: end });
		}
		return out;
	}

	const hunkRanges = $derived(buildHunkRanges(uiStore.diff?.lines ?? []));

	function isVisible(idx: number): boolean {
		if (collapsedHunks.size === 0) return true;
		for (const r of hunkRanges) {
			if (idx > r.headerIdx && idx <= r.bodyEnd) return !collapsedHunks.has(r.headerIdx);
		}
		return true;
	}

	function toggleHunk(headerIdx: number) {
		const next = new Set(collapsedHunks);
		if (next.has(headerIdx)) next.delete(headerIdx);
		else next.add(headerIdx);
		collapsedHunks = next;
	}

	// ─── diff loading (unchanged logic) ──────────────────────────────────────────
	let blameLines = $state.raw<{ line: number; author: string; commit_id: string; timestamp: number }[]>([]);

	$effect(() => {
		void loadDiff();
	});

	async function loadDiff() {
		if (!repoStore.activeRepoId) { uiStore.diff = null; return; }
		try {
			if (uiStore.showBlame && uiStore.selectedFile) {
				blameLines = await gitApi.getBlame(repoStore.activeRepoId, uiStore.selectedFile);
				uiStore.diff = null;
				return;
			}
			if (uiStore.selectedFile) {
				uiStore.diff = await gitApi.getDiff(repoStore.activeRepoId, uiStore.selectedFile, uiStore.selectedStaged);
			} else if (uiStore.selectedCommitId) {
				uiStore.diff = await gitApi.getCommitDiff(repoStore.activeRepoId, uiStore.selectedCommitId);
			} else {
				uiStore.diff = null;
			}
		} catch (err) {
			repoStore.setError(String(err));
		}
	}

	// Recompute highlighting & reset collapsed hunks when diff changes
	$effect(() => {
		const diff = uiStore.diff;
		collapsedHunks = new Set();
		tokenLines = [];
		if (diff) void highlight(diff);
	});

	async function openExternal() {
		if (!repoStore.activeRepoId || !uiStore.selectedFile) return;
		await gitApi.launchExternalDiff(repoStore.activeRepoId, uiStore.selectedFile);
	}

	// ─── breadcrumb path ──────────────────────────────────────────────────────────
	const headerPath = $derived(
		uiStore.showBlame && uiStore.selectedFile
			? uiStore.selectedFile
			: uiStore.diff?.path ?? null
	);

	const pathParts = $derived(headerPath ? headerPath.split('/').filter(Boolean) : []);

	function lineClass(line: DiffLine): string {
		switch (line.kind) {
			case 'addition': return 'add';
			case 'deletion': return 'del';
			case 'hunkheader': return 'hunk';
			default: return 'ctx';
		}
	}
</script>

<div class="diff-viewer">
	<div class="panel-header">
		<!-- breadcrumb path -->
		<div class="breadcrumb">
			{#if uiStore.showBlame}
				<span class="breadcrumb-label">Blame</span>
				<span class="sep">·</span>
			{/if}
			{#if pathParts.length > 0}
				{#each pathParts as part, i}
					<span class="part" class:filename={i === pathParts.length - 1}>{part}</span>
					{#if i < pathParts.length - 1}<span class="sep">/</span>{/if}
				{/each}
			{:else}
				<span class="part">Diff</span>
			{/if}
		</div>

		<div class="header-actions">
			{#if uiStore.selectedFile}
				<button class="btn" onclick={() => { uiStore.showBlame = !uiStore.showBlame; }}>
					{uiStore.showBlame ? 'Diff' : 'Blame'}
				</button>
				<button class="btn" onclick={openExternal} title="Open in external diff tool">
					<Icon name="terminal" size={13} />
				</button>
			{/if}
		</div>
	</div>

	<div class="diff-content">
		{#if uiStore.showBlame && blameLines.length > 0}
			<div class="blame-view">
				{#each blameLines as bl (bl.line)}
					<div class="blame-line">
						<span class="blame-num">{bl.line}</span>
						<span class="blame-author" title={bl.commit_id}>{bl.author}</span>
						<span class="blame-date">{formatTimestamp(bl.timestamp)}</span>
					</div>
				{/each}
			</div>
		{:else if uiStore.diff}
			{#if uiStore.diff.is_binary}
				<EmptyState icon="eye" title="Binary file" description="Cannot display diff for binary files." />
			{:else}
				<div class="diff-lines">{#each uiStore.diff.lines as line, i (i)}{#if isVisible(i)}<div class="diff-line {lineClass(line)}">{#if line.kind === 'hunkheader'}<span class="line-nums hunk-ctrl"><button class="hunk-toggle" onclick={() => toggleHunk(i)} title={collapsedHunks.has(i) ? 'Expand hunk' : 'Collapse hunk'}><Icon name={collapsedHunks.has(i) ? 'chevron-right' : 'chevron-down'} size={12} strokeWidth={2.5} /></button></span><span class="line-content hunk-text">{line.content}</span>{:else if line.kind === 'fileheader'}{:else}<span class="line-nums"><span class="old-num">{line.old_line ?? ''}</span><span class="new-num">{line.new_line ?? ''}</span></span><span class="diff-prefix">{line.content[0] ?? ' '}</span><span class="line-content">{#if tokenLines[i]?.length > 0}{#each tokenLines[i] as tok}<span style:color={tok.color || undefined}>{tok.text}</span>{/each}{:else}{line.content.slice(1) || ' '}{/if}</span>{/if}</div>{/if}{/each}</div>
			{/if}
		{:else}
			<EmptyState
				icon="git-commit"
				title="Nothing selected"
				description="Select a file or commit to view its changes."
			/>
		{/if}
	</div>
</div>

<style>
	.diff-viewer {
		display: flex;
		flex-direction: column;
		height: 100%;
		width: 100%;
		min-width: 0;
		min-height: 0;
		background: var(--bg-secondary);
		overflow: hidden;
	}

	/* ── breadcrumb ── */
	.breadcrumb {
		display: flex;
		align-items: center;
		gap: 3px;
		flex: 1;
		min-width: 0;
		overflow: hidden;
		font-size: 12px;
	}

	.breadcrumb-label {
		font-size: 11px;
		text-transform: uppercase;
		letter-spacing: 0.05em;
		color: var(--text-muted);
	}

	.part {
		color: var(--text-secondary);
		white-space: nowrap;
		overflow: hidden;
		text-overflow: ellipsis;
	}

	.part.filename {
		color: var(--text-primary);
		font-weight: 500;
		font-family: var(--font-mono);
	}

	.sep {
		color: var(--text-muted);
		flex-shrink: 0;
		padding: 0 1px;
	}

	.header-actions {
		display: flex;
		gap: 4px;
		flex-shrink: 0;
	}

	/* ── diff content ──
	   Layout strategy: lines have natural width (white-space: pre forces no
	   wrap). The .diff-lines container grows to fit the longest line via
	   width: max-content but enforces min-width: 100% so short-line
	   backgrounds still span the full panel. .diff-content scrolls both
	   axes. Crucially we do NOT use flex:1 on .line-content because the
	   intrinsic min-width of pre-formatted text would expand the parent
	   flex container past its bounds and break panel resizing. */
	.diff-content {
		flex: 1;
		min-width: 0;
		min-height: 0;
		overflow: auto;
	}

	.diff-lines {
		display: block;
		min-width: 100%;
		width: max-content;
		font-family: var(--font-mono);
		font-size: 12px;
		line-height: 20px;
	}

	.diff-line {
		display: flex;
		align-items: stretch;
		min-width: 100%;
		width: max-content;
		white-space: pre;
	}

	.diff-line.add { background: var(--diff-add-bg); }
	.diff-line.del { background: var(--diff-del-bg); }
	.diff-line.hunk { background: var(--bg-tertiary); }
	.diff-line.ctx { background: transparent; }

	/* line numbers */
	.line-nums {
		display: flex;
		width: 72px;
		flex-shrink: 0;
		color: var(--text-muted);
		user-select: none;
		border-right: 1px solid var(--border);
	}

	.old-num,
	.new-num {
		width: 36px;
		text-align: right;
		padding-right: 6px;
	}

	/* hunk toggle */
	.hunk-ctrl {
		width: 72px;
		justify-content: center;
		align-items: center;
	}

	.hunk-toggle {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 20px;
		height: 20px;
		border-radius: var(--radius-sm);
		color: var(--accent);
		cursor: pointer;
		transition: background var(--transition-fast, 120ms ease);
	}

	.hunk-toggle:hover {
		background: var(--bg-hover);
	}

	.hunk-text {
		padding-left: 8px;
		color: var(--accent);
		font-weight: 500;
	}

	/* diff prefix column (+/-/ ) */
	.diff-prefix {
		width: 16px;
		text-align: center;
		flex-shrink: 0;
		color: var(--text-muted);
		user-select: none;
		border-right: 1px solid var(--border);
	}

	.diff-line.add .diff-prefix { color: var(--git-added); }
	.diff-line.del .diff-prefix { color: var(--git-deleted); }

	.line-content {
		padding-left: 8px;
		padding-right: 12px;
		/* No flex:1 — let content size itself so long lines push the parent
		   to max-content width and trigger the scrollbar instead of breaking
		   the panel layout. */
		flex: 0 0 auto;
	}

	/* ── blame ── */
	.blame-view {
		font-size: 12px;
	}

	.blame-line {
		display: flex;
		gap: 12px;
		padding: 2px 8px;
		border-bottom: 1px solid var(--border);
		height: var(--row-height);
		align-items: center;
	}

	.blame-num {
		width: 40px;
		text-align: right;
		color: var(--text-muted);
		font-family: var(--font-mono);
	}

	.blame-author {
		width: 120px;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-weight: 500;
	}

	.blame-date {
		color: var(--text-muted);
		font-size: 11px;
	}
</style>
