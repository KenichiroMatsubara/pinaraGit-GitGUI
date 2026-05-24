<script lang="ts">
	import '$lib/styles/base.css';
	import AppShell from '$lib/components/layout/AppShell.svelte';
	import { repoStore } from '$lib/stores/repo.svelte';
	import { uiStore } from '$lib/stores/ui.svelte';
	import { onMount } from 'svelte';

	let { children } = $props();

	onMount(() => {
		void repoStore.init();
		void uiStore.initTheme();
		return () => repoStore.destroy();
	});
</script>

<svelte:head>
	<title>PinaraGit</title>
</svelte:head>

<AppShell>
	{@render children()}
</AppShell>
