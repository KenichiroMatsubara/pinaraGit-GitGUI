<script lang="ts">
	import { repoStore } from '$lib/stores/repo.svelte';
	import { uiStore } from '$lib/stores/ui.svelte';

	let message = $state('');
	let amend = $state(false);
	let committing = $state(false);

	const stagedCount = $derived(repoStore.status?.files.filter((f) => f.staged).length ?? 0);
	const canCommit = $derived(!!message.trim() && stagedCount > 0 && !committing);

	const subjectLength = $derived(message.split('\n')[0]?.length ?? 0);
	const subjectColor = $derived(
		subjectLength > 72 ? 'var(--danger)' : subjectLength > 50 ? 'var(--warning)' : 'var(--text-muted)'
	);

	async function commit() {
		if (!canCommit) return;
		committing = true;
		try {
			await repoStore.commit(message.trim(), amend);
			message = '';
			amend = false;
			uiStore.showToast('Committed');
		} catch (err) {
			repoStore.setError(String(err));
		} finally {
			committing = false;
		}
	}

	function handleKeydown(e: KeyboardEvent) {
		if ((e.metaKey || e.ctrlKey) && e.key === 'Enter') {
			e.preventDefault();
			void commit();
		}
	}
</script>

<div class="commit-form">
	<div class="textarea-wrap">
		<textarea
			bind:value={message}
			placeholder={amend ? 'Amend commit message…' : 'Commit message'}
			rows="3"
			onkeydown={handleKeydown}
			class="selectable"
		></textarea>
		{#if subjectLength > 0}
			<span class="char-count" style:color={subjectColor}>{subjectLength}</span>
		{/if}
	</div>

	<div class="actions">
		<label class="amend">
			<input type="checkbox" bind:checked={amend} />
			<span>Amend previous commit</span>
		</label>
		<div class="hint">⌘/Ctrl+Enter</div>
		<button class="btn btn-primary" disabled={!canCommit} onclick={commit}>
			{committing ? 'Committing…' : `Commit ${stagedCount > 0 ? `(${stagedCount})` : ''}`}
		</button>
	</div>
</div>

<style>
	.commit-form {
		display: flex;
		flex-direction: column;
		gap: var(--space-4);
		padding: var(--space-5);
		border-top: 1px solid var(--border);
		background: var(--bg-subtle);
		flex-shrink: 0;
	}

	.textarea-wrap {
		position: relative;
	}

	textarea {
		width: 100%;
		min-height: 64px;
		resize: vertical;
		padding: 8px 36px 8px 10px;
		font-family: var(--font-sans);
		font-size: var(--text-sm);
		line-height: var(--leading-base);
	}

	.char-count {
		position: absolute;
		top: 6px;
		right: 8px;
		font-size: var(--text-xs);
		font-family: var(--font-mono);
		pointer-events: none;
	}

	.actions {
		display: flex;
		align-items: center;
		gap: var(--space-4);
	}

	.amend {
		display: flex;
		align-items: center;
		gap: var(--space-3);
		font-size: var(--text-sm);
		color: var(--text-secondary);
		cursor: pointer;
		user-select: none;
	}

	.amend input {
		width: 14px;
		height: 14px;
		padding: 0;
		margin: 0;
		cursor: pointer;
	}

	.hint {
		flex: 1;
		text-align: right;
		font-size: var(--text-xs);
		color: var(--text-muted);
		font-family: var(--font-mono);
	}
</style>
