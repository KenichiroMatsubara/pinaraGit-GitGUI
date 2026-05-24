<script lang="ts">
	import { untrack } from 'svelte';

	let {
		initial = 240,
		min = 160,
		max = 480,
		side = 'left',
		onresize,
		children
	}: {
		initial?: number;
		min?: number;
		max?: number;
		side?: 'left' | 'right';
		onresize?: (width: number) => void;
		children?: import('svelte').Snippet;
	} = $props();

	let width = $state(untrack(() => initial));
	let dragging = $state(false);

	function onMouseDown(e: MouseEvent) {
		e.preventDefault();
		dragging = true;
		const startX = e.clientX;
		const startW = width;

		function onMove(ev: MouseEvent) {
			const delta = side === 'left' ? ev.clientX - startX : startX - ev.clientX;
			width = Math.min(max, Math.max(min, startW + delta));
		}

		function onUp() {
			dragging = false;
			onresize?.(width);
			window.removeEventListener('mousemove', onMove);
			window.removeEventListener('mouseup', onUp);
		}

		window.addEventListener('mousemove', onMove);
		window.addEventListener('mouseup', onUp);
	}
</script>

<div class="split-pane" class:right={side === 'right'} style:width="{width}px">
	{@render children?.()}
	<button
		type="button"
		class="resizer"
		class:dragging
		aria-label="Resize panel"
		onmousedown={onMouseDown}
	></button>
</div>

<style>
	.split-pane {
		position: relative;
		flex-shrink: 0;
		height: 100%;
		overflow: hidden;
		display: flex;
		flex-direction: column;
	}

	.split-pane.right {
		flex-direction: row-reverse;
	}

	.resizer {
		position: absolute;
		top: 0;
		bottom: 0;
		width: 4px;
		cursor: col-resize;
		z-index: 10;
		right: -2px;
		padding: 0;
		border: none;
		background: transparent;
	}

	.split-pane.right .resizer {
		right: auto;
		left: -2px;
	}

	.resizer:hover,
	.resizer.dragging {
		background: var(--accent);
		opacity: 0.5;
	}
</style>
