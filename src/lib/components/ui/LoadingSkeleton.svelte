<script lang="ts">
	let {
		lines = 6,
		rowHeight = 28
	}: {
		lines?: number;
		rowHeight?: number;
	} = $props();

	// Vary widths so it looks like real content
	const widths = [72, 58, 85, 64, 78, 55, 90, 68];
</script>

<div class="skeleton" aria-busy="true" aria-label="Loading…">
	{#each { length: lines } as _, i (i)}
		<div
			class="skeleton-row"
			style:height="{rowHeight}px"
		>
			<div class="bone circle"></div>
			<div class="bone line" style:width="{widths[i % widths.length]}%"></div>
		</div>
	{/each}
</div>

<style>
	.skeleton {
		padding: 4px 0;
	}

	.skeleton-row {
		display: flex;
		align-items: center;
		gap: 10px;
		padding: 0 12px;
		border-bottom: 1px solid var(--border);
	}

	.bone {
		background: linear-gradient(
			90deg,
			var(--bg-tertiary) 25%,
			var(--bg-active) 50%,
			var(--bg-tertiary) 75%
		);
		background-size: 200% 100%;
		border-radius: var(--radius-sm);
		animation: shimmer 1.4s infinite linear;
	}

	.bone.circle {
		width: 10px;
		height: 10px;
		border-radius: 50%;
		flex-shrink: 0;
	}

	.bone.line {
		height: 10px;
		flex-shrink: 0;
	}

	@keyframes shimmer {
		0% { background-position: 200% 0; }
		100% { background-position: -200% 0; }
	}
</style>
