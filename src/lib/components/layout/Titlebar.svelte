<script lang="ts">
	import { getCurrentWindow } from '@tauri-apps/api/window';
	import Icon from '$lib/components/ui/Icon.svelte';
	import { repoStore } from '$lib/stores/repo.svelte';
	import { onMount } from 'svelte';

	let maximized = $state(false);
	let isMac = $state(false);

	onMount(() => {
		// platform detection — keep simple, falls back to non-mac
		const p = (navigator.platform || '').toLowerCase();
		isMac = p.includes('mac');

		const win = getCurrentWindow();
		void win.isMaximized().then((m) => (maximized = m));
		const unlistenPromise = win.onResized(async () => {
			maximized = await win.isMaximized();
		});
		return () => {
			void unlistenPromise.then((u) => u());
		};
	});

	async function minimize() {
		await getCurrentWindow().minimize();
	}

	async function toggleMaximize() {
		const w = getCurrentWindow();
		if (await w.isMaximized()) await w.unmaximize();
		else await w.maximize();
	}

	async function close() {
		await getCurrentWindow().close();
	}

	const branchLabel = $derived(repoStore.activeRepo?.branch ?? '');
	const titleText = $derived(
		repoStore.activeRepo
			? `${repoStore.activeRepo.name}${branchLabel ? ` — ${branchLabel}` : ''}`
			: 'PinaraGit'
	);
</script>

<header class="titlebar" class:mac={isMac}>
	<!-- macOS reserves ~76px on the left for traffic lights (when re-enabled) -->
	{#if isMac}
		<div class="mac-spacer" aria-hidden="true"></div>
	{/if}

	<div class="brand no-drag">
		<div class="app-icon" aria-hidden="true">
			<svg viewBox="0 0 16 16" width="14" height="14" fill="none" stroke="currentColor" stroke-width="1.5">
				<circle cx="5" cy="4" r="1.6" />
				<circle cx="5" cy="12" r="1.6" />
				<circle cx="12" cy="8" r="1.6" />
				<path d="M5 5.6v4.8" />
				<path d="M5.9 11.2l5.4-2.8" />
			</svg>
		</div>
		<span class="app-name">PinaraGit</span>
	</div>

	<div class="title-text" data-tauri-drag-region>{titleText}</div>

	<div class="spacer" data-tauri-drag-region></div>

	{#if !isMac}
		<div class="window-controls no-drag">
			<button class="ctrl" onclick={minimize} aria-label="Minimize" title="Minimize">
				<svg viewBox="0 0 12 12" width="12" height="12" fill="none" stroke="currentColor" stroke-width="1.2">
					<line x1="2" y1="6" x2="10" y2="6" />
				</svg>
			</button>
			<button class="ctrl" onclick={toggleMaximize} aria-label="Maximize" title={maximized ? 'Restore' : 'Maximize'}>
				{#if maximized}
					<svg viewBox="0 0 12 12" width="12" height="12" fill="none" stroke="currentColor" stroke-width="1.2">
						<rect x="3.5" y="2" width="6.5" height="6.5" />
						<rect x="2" y="3.5" width="6.5" height="6.5" fill="var(--bg-titlebar)" />
					</svg>
				{:else}
					<svg viewBox="0 0 12 12" width="12" height="12" fill="none" stroke="currentColor" stroke-width="1.2">
						<rect x="2.5" y="2.5" width="7" height="7" />
					</svg>
				{/if}
			</button>
			<button class="ctrl close" onclick={close} aria-label="Close" title="Close">
				<svg viewBox="0 0 12 12" width="12" height="12" fill="none" stroke="currentColor" stroke-width="1.2">
					<line x1="3" y1="3" x2="9" y2="9" />
					<line x1="9" y1="3" x2="3" y2="9" />
				</svg>
			</button>
		</div>
	{/if}
</header>

<style>
	.titlebar {
		display: flex;
		align-items: center;
		height: var(--titlebar-height);
		background: var(--bg-titlebar);
		border-bottom: 1px solid var(--border);
		flex-shrink: 0;
		user-select: none;
		font-size: var(--text-xs);
		color: var(--text-secondary);
		z-index: var(--z-titlebar);
		position: relative;
		-webkit-app-region: drag;
		app-region: drag;
	}

	.mac-spacer {
		width: 76px;
		height: 100%;
		flex-shrink: 0;
	}

	.brand {
		display: flex;
		align-items: center;
		gap: 7px;
		padding: 0 var(--space-5);
		height: 100%;
		flex-shrink: 0;
	}

	.app-icon {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 18px;
		height: 18px;
		color: var(--accent);
	}

	.app-name {
		font-weight: var(--weight-semibold);
		font-size: var(--text-sm);
		color: var(--text-primary);
		letter-spacing: -0.01em;
	}

	.title-text {
		font-size: var(--text-xs);
		color: var(--text-muted);
		padding-left: var(--space-4);
		white-space: nowrap;
		overflow: hidden;
		text-overflow: ellipsis;
		max-width: 50ch;
		cursor: grab;
	}

	.title-text:active {
		cursor: grabbing;
	}

	.spacer {
		flex: 1;
		height: 100%;
		cursor: grab;
	}

	.spacer:active {
		cursor: grabbing;
	}

	.window-controls {
		display: flex;
		height: 100%;
		flex-shrink: 0;
	}

	.ctrl {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 44px;
		height: 100%;
		color: var(--text-secondary);
		transition: background var(--transition-fast), color var(--transition-fast);
	}

	.ctrl:hover {
		background: var(--bg-hover);
		color: var(--text-primary);
	}

	.ctrl.close:hover {
		background: var(--danger);
		color: white;
	}

	/* macOS — center the title visually since traffic lights are in mac-spacer */
	.titlebar.mac .title-text {
		position: absolute;
		left: 50%;
		transform: translateX(-50%);
		padding-left: 0;
	}
</style>
