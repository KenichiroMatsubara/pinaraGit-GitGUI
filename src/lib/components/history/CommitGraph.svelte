<script lang="ts">
	import { formatTimestamp, type GraphNode } from '$lib/api/git';
	import { uiStore } from '$lib/stores/ui.svelte';

	let {
		nodes,
		onselect,
	}: {
		nodes: GraphNode[];
		onselect?: (commitId: string) => void;
	} = $props();

	const COLORS = ['#007aff', '#34c759', '#ff9500', '#ff3b30', '#af52de', '#5856d6', '#00c7be', '#ff2d55'];
	const COL_WIDTH = 18;
	const ROW_HEIGHT = 28;
	const NODE_R = 4;
	const MERGE_R_OUTER = 6;

	const maxCol = $derived(Math.max(...nodes.map((n) => n.column), 0));
	const svgWidth = $derived((maxCol + 2) * COL_WIDTH);
	const svgHeight = $derived(nodes.length * ROW_HEIGHT);

	function color(idx: number): string {
		return COLORS[idx % COLORS.length];
	}

	function cx(col: number): number {
		return col * COL_WIDTH + COL_WIDTH / 2;
	}

	function cy(row: number): number {
		return row * ROW_HEIGHT + ROW_HEIGHT / 2;
	}

	function isMerge(node: GraphNode): boolean {
		return node.commit.parents.length > 1;
	}

	/** Cubic bezier path from (x1,y1) to (x2,y2) with vertical control points */
	function lanePath(fromCol: number, toCol: number, fromRow: number): string {
		const x1 = cx(fromCol);
		const y1 = cy(fromRow);
		const x2 = cx(toCol);
		const y2 = cy(fromRow + 1);
		if (fromCol === toCol) {
			return `M ${x1} ${y1} L ${x2} ${y2}`;
		}
		const mid = (y1 + y2) / 2;
		return `M ${x1} ${y1} C ${x1} ${mid} ${x2} ${mid} ${x2} ${y2}`;
	}

	// ─── keyboard navigation ─────────────────────────────────────────────────
	let containerEl: HTMLDivElement | undefined;

	function getRows(): HTMLButtonElement[] {
		return containerEl ? [...containerEl.querySelectorAll<HTMLButtonElement>('.commit-row')] : [];
	}

	function handleKeydown(e: KeyboardEvent) {
		const rows = getRows();
		if (!rows.length) return;
		const focused = rows.findIndex((r) => r === document.activeElement);
		if (e.key === 'ArrowDown') {
			e.preventDefault();
			rows[focused < 0 ? 0 : Math.min(focused + 1, rows.length - 1)]?.focus();
		} else if (e.key === 'ArrowUp') {
			e.preventDefault();
			rows[focused < 0 ? rows.length - 1 : Math.max(focused - 1, 0)]?.focus();
		}
	}
</script>

<div class="graph-container" bind:this={containerEl} onkeydown={handleKeydown} role="listbox" aria-label="Commit history" tabindex="-1">
	<svg class="graph-svg" width={svgWidth} height={svgHeight}>
		{#each nodes as node, row (node.commit.id)}
			<!-- Lane connections from this row to the next -->
			{#each node.lanes as lane}
				<path
					d={lanePath(lane.from_col, lane.to_col, row)}
					stroke={color(lane.color_index)}
					stroke-width="1.75"
					fill="none"
					opacity="0.85"
				/>
			{/each}

			<!-- Commit node circle -->
			{#if isMerge(node)}
				<!-- Merge commit: outer ring -->
				<circle
					cx={cx(node.column)}
					cy={cy(row)}
					r={MERGE_R_OUTER}
					fill="var(--bg-secondary)"
					stroke={color(node.color_index)}
					stroke-width="2"
				/>
			{/if}
			<circle
				cx={cx(node.column)}
				cy={cy(row)}
				r={NODE_R}
				fill={color(node.color_index)}
			/>
		{/each}
	</svg>

	<div class="commit-rows">
		{#each nodes as node, i (node.commit.id)}
			<button
				class="commit-row"
				class:selected={uiStore.selectedCommitId === node.commit.id}
				tabindex={i === 0 ? 0 : -1}
				onclick={() => {
					uiStore.selectCommit(node.commit.id);
					onselect?.(node.commit.id);
				}}
				onfocus={() => {
					// Update roving tabindex when focus changes
					const rows = getRows();
					rows.forEach((r, j) => r.setAttribute('tabindex', j === i ? '0' : '-1'));
				}}
			>
				<span class="short-id">{node.commit.short_id}</span>
				<span class="summary">{node.commit.summary}</span>
				{#if isMerge(node)}
					<span class="merge-badge">merge</span>
				{/if}
				<span class="author">{node.commit.author}</span>
				<span class="date">{formatTimestamp(node.commit.timestamp)}</span>
			</button>
		{/each}
	</div>
</div>

<style>
	.graph-container {
		display: flex;
		height: 100%;
		overflow: auto;
	}

	.graph-svg {
		flex-shrink: 0;
		padding: 0 2px;
		align-self: flex-start;
	}

	.commit-rows {
		flex: 1;
		min-width: 0;
	}

	.commit-row {
		display: flex;
		align-items: center;
		gap: 8px;
		width: 100%;
		height: var(--row-height);
		padding: 0 8px;
		text-align: left;
		border-bottom: 1px solid var(--border);
		transition: background var(--transition-fast);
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
		flex-shrink: 0;
	}

	.summary {
		flex: 1;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-size: 12px;
	}

	.merge-badge {
		font-size: 10px;
		font-weight: 600;
		padding: 1px 5px;
		border-radius: var(--radius-pill);
		background: rgba(88, 86, 214, 0.15);
		color: #5856d6;
		flex-shrink: 0;
	}

	.author {
		width: 100px;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		color: var(--text-secondary);
		font-size: 11px;
		flex-shrink: 0;
	}

	.date {
		width: 130px;
		color: var(--text-muted);
		font-size: 11px;
		flex-shrink: 0;
		text-align: right;
	}
</style>
