<script lang="ts">
	const PATHS: Record<string, string> = {
		'git-branch':   'M6 3a3 3 0 1 1 0 6 3 3 0 0 1 0-6zm12 0a3 3 0 1 1 0 6 3 3 0 0 1 0-6zM6 21a3 3 0 1 1 0-6 3 3 0 0 1 0 6zM6 9v3m0 3v3M18 9c0 3.31-2.69 6-6 6H9',
		'git-commit':   'M12 12m-4 0a4 4 0 1 0 8 0 4 4 0 1 0-8 0M2 12h6m8 0h6',
		'git-merge':    'M18 21a3 3 0 1 1 0-6 3 3 0 0 1 0 6zM6 3a3 3 0 1 1 0 6A3 3 0 0 1 6 3zm0 6v6a6 6 0 0 0 6 6h3',
		'git-tag':      'M12 2H7a2 2 0 0 0-2 2v5l7 7 7-7-5-5a2 2 0 0 0-2-2zM7.5 8a1.5 1.5 0 1 1 0-3 1.5 1.5 0 0 1 0 3z',
		'remote':       'M21 16V8a2 2 0 0 0-1-1.73l-7-4a2 2 0 0 0-2 0l-7 4A2 2 0 0 0 3 8v8a2 2 0 0 0 1 1.73l7 4a2 2 0 0 0 2 0l7-4A2 2 0 0 0 21 16z',
		'stash':        'M5 8h14M5 8a2 2 0 1 0 0-4h14a2 2 0 1 0 0 4M5 8v10a2 2 0 0 0 2 2h10a2 2 0 0 0 2-2V8m-9 4h4',
		'fetch':        'M23 4v6h-6M1 20v-6h6M20.49 9A9 9 0 0 0 5.64 5.64L1 10m22 4-4.64 4.36A9 9 0 0 1 3.51 15',
		'pull':         'M12 5v14M5 12l7 7 7-7',
		'push':         'M12 19V5M5 12l7-7 7 7',
		'plus':         'M12 5v14M5 12h14',
		'x':            'M18 6 6 18M6 6l12 12',
		'check':        'M20 6 9 17l-5-5',
		'chevron-right':'M9 18l6-6-6-6',
		'chevron-down': 'M6 9l6 6 6-6',
		'chevron-up':   'M18 15l-6-6-6 6',
		'folder':       'M22 19a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h5l2 3h9a2 2 0 0 1 2 2z',
		'search':       'M21 21l-4.35-4.35M17 11A6 6 0 1 1 5 11a6 6 0 0 1 12 0z',
		'settings':     'M12 15a3 3 0 1 0 0-6 3 3 0 0 0 0 6zm8.94-4a9.21 9.21 0 0 0 .06-1 9.21 9.21 0 0 0-.06-1l2.03-1.58a.5.5 0 0 0 .12-.64l-1.92-3.32a.5.5 0 0 0-.61-.22l-2.39.96a8.81 8.81 0 0 0-1.73-1l-.36-2.54A.484.484 0 0 0 16 2h-4a.484.484 0 0 0-.48.41l-.36 2.54c-.63.25-1.21.58-1.73 1l-2.39-.96a.488.488 0 0 0-.61.22L4.51 8.53a.477.477 0 0 0 .12.64L6.66 10.8c-.04.32-.06.65-.06 1s.02.68.06 1l-2.03 1.58a.477.477 0 0 0-.12.64l1.92 3.32c.12.22.37.29.61.22l2.39-.96c.52.42 1.1.75 1.73 1l.36 2.54c.05.24.27.41.48.41h4c.21 0 .43-.17.48-.41l.36-2.54c.63-.25 1.21-.58 1.73-1l2.39.96c.24.07.49 0 .61-.22l1.92-3.32a.477.477 0 0 0-.12-.64l-2.03-1.58z',
		'clock':        'M12 2a10 10 0 1 0 0 20A10 10 0 0 0 12 2zm0 5v5l4 2',
		'pencil':       'M11 4H4a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h14a2 2 0 0 0 2-2v-7M18.5 2.5a2.121 2.121 0 0 1 3 3L12 15l-4 1 1-4 9.5-9.5z',
		'trash':        'M3 6h18M8 6V4h8v2M19 6l-1 14H6L5 6',
		'arrow-right':  'M5 12h14M12 5l7 7-7 7',
		'help-circle':  'M12 2a10 10 0 1 0 0 20A10 10 0 0 0 12 2zm0 16v.01M12 8a2 2 0 0 1 .001 4 2 2 0 0 1-.001-4z',
		'alert-circle': 'M12 2a10 10 0 1 0 0 20A10 10 0 0 0 12 2zm0 6v4m0 4v.01',
		'refresh':      'M23 4v6h-6M1 20v-6h6M20.49 9A9 9 0 0 0 5.64 5.64L1 10m22 4-4.64 4.36A9 9 0 0 1 3.51 15',
		'terminal':     'M4 17l6-6-6-6m8 14h8',
		'eye':          'M1 12S5 4 12 4s11 8 11 8-4 8-11 8S1 12 1 12zm11 0a3 3 0 1 0 0-6 3 3 0 0 0 0 6z',
	};

	let {
		name,
		size = 16,
		strokeWidth = 1.5,
		class: className = '',
	}: {
		name: string;
		size?: number;
		strokeWidth?: number;
		class?: string;
	} = $props();

	const path = $derived(PATHS[name] ?? '');
</script>

<svg
	width={size}
	height={size}
	viewBox="0 0 24 24"
	fill="none"
	stroke="currentColor"
	stroke-width={strokeWidth}
	stroke-linecap="round"
	stroke-linejoin="round"
	class="icon {className}"
	aria-hidden="true"
>
	{#if path}
		<path d={path} />
	{/if}
</svg>

<style>
	.icon {
		flex-shrink: 0;
		display: inline-block;
		vertical-align: middle;
	}
</style>
