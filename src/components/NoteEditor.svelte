<script lang="ts">
	import { createEventDispatcher } from 'svelte';
	import { graphStore } from '$stores/graph';
	import { selectedNodeStore } from '$stores/selectedNode';
	import { toastStore } from '$stores/toast';

	const dispatch = createEventDispatcher();

	let title = '';
	let body = '';
	let isSaving = false;

	async function handleSave() {
		if (!title.trim() || !body.trim()) {
			toastStore.show('Please enter both title and content', 'warning');
			return;
		}

		isSaving = true;
		try {
			await graphStore.addNode(title, body);
			toastStore.show('Note saved successfully', 'success');
			title = '';
			body = '';
			dispatch('close');
		} catch (error) {
			console.error('Failed to save note:', error);
			toastStore.show('Failed to save note', 'error');
		} finally {
			isSaving = false;
		}
	}

	function handleClose() {
		dispatch('close');
	}
</script>

<div class="editor">
	<div class="editor-header">
		<h2>New Note</h2>
		<button class="secondary" on:click={handleClose} aria-label="Close editor">×</button>
	</div>

	<div class="editor-body">
		<input
			type="text"
			placeholder="Note title..."
			bind:value={title}
			class="title-input"
			aria-label="Note title"
		/>
		<textarea
			placeholder="Start writing..."
			bind:value={body}
			class="body-input"
			aria-label="Note content"
		/>
	</div>

	<div class="editor-footer">
		<button class="secondary" on:click={handleClose}>Cancel</button>
		<button class="primary" on:click={handleSave} disabled={isSaving}>
			{isSaving ? 'Saving...' : 'Save'}
		</button>
	</div>
</div>

<style>
	.editor {
		display: flex;
		flex-direction: column;
		height: 100%;
		padding: 1rem;
	}

	.editor-header {
		display: flex;
		justify-content: space-between;
		align-items: center;
		margin-bottom: 1rem;
	}

	.editor-header h2 {
		font-size: 1.125rem;
		font-weight: 600;
	}

	.editor-body {
		flex: 1;
		display: flex;
		flex-direction: column;
		gap: 1rem;
	}

	.title-input {
		width: 100%;
		font-size: 1.25rem;
		font-weight: 600;
		border: none;
		border-bottom: 2px solid var(--border-color);
		border-radius: 0;
		padding: 0.5rem 0;
	}

	.title-input:focus {
		border-bottom-color: var(--accent-color);
	}

	.body-input {
		flex: 1;
		width: 100%;
		resize: none;
		border: none;
		font-size: 1rem;
		line-height: 1.6;
		padding: 0.5rem 0;
	}

	.body-input:focus {
		outline: none;
	}

	.editor-footer {
		display: flex;
		justify-content: flex-end;
		gap: 0.5rem;
		padding-top: 1rem;
		border-top: 1px solid var(--border-color);
	}
</style>
