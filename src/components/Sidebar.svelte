<script lang="ts">
	import { createEventDispatcher } from 'svelte';
	import { graphStore } from '$stores/graph';

	export let width = 300;
	const dispatch = createEventDispatcher();

	let searchQuery = '';
	let searchResults: any[] = [];

	async function handleSearch() {
		if (searchQuery.trim()) {
			searchResults = await graphStore.searchNodes(searchQuery);
		} else {
			searchResults = [];
		}
	}

	function handleNewNote() {
		dispatch('newNote');
	}

	function handleResultClick(resultId: string) {
		// Dispatch event to open/select the result
		// This could be enhanced to actually open the note
		console.log('Selected result:', resultId);
	}

	function handleResultKeyDown(e: KeyboardEvent, resultId: string) {
		if (e.key === 'Enter' || e.key === ' ') {
			e.preventDefault();
			handleResultClick(resultId);
		}
	}
</script>

<aside class="sidebar" style="width: {width}px">
	<div class="sidebar-header">
		<h1>Knowledge Graph</h1>
		<button class="primary" on:click={handleNewNote} aria-label="Create new note">
			<span aria-hidden="true">+</span>
			<span class="sr-only">New Note</span>
		</button>
	</div>

	<div class="search-section">
		<input
			type="search"
			placeholder="Search notes..."
			bind:value={searchQuery}
			on:input={handleSearch}
			aria-label="Search notes"
		/>
	</div>

	{#if searchResults.length > 0}
		<div class="search-results">
			<h2>Results</h2>
			<ul role="listbox" aria-label="Search results">
				{#each searchResults as result}
					<li role="option">
						<button
							class="result-item"
							tabindex="0"
							on:click={() => handleResultClick(result.id)}
							on:keydown={(e) => handleResultKeyDown(e, result.id)}
							aria-label="Open note: {result.title}"
						>
							<strong>{result.title}</strong>
							<p>{result.body.substring(0, 100)}...</p>
						</button>
					</li>
				{/each}
			</ul>
		</div>
	{/if}

	<div class="stats">
		<p>{$graphStore.nodes.length} nodes</p>
		<p>{$graphStore.edges.length} edges</p>
	</div>
</aside>

<style>
	.sidebar {
		background-color: var(--bg-secondary);
		border-right: 1px solid var(--border-color);
		display: flex;
		flex-direction: column;
		overflow-y: auto;
		padding: 1rem;
	}

	.sidebar-header {
		display: flex;
		justify-content: space-between;
		align-items: center;
		margin-bottom: 1rem;
	}

	.sidebar-header h1 {
		font-size: 1.25rem;
		font-weight: 600;
	}

	.search-section {
		margin-bottom: 1rem;
	}

	.search-section input {
		width: 100%;
	}

	.search-results {
		flex: 1;
		overflow-y: auto;
	}

	.search-results h2 {
		font-size: 0.875rem;
		text-transform: uppercase;
		color: var(--text-secondary);
		margin-bottom: 0.5rem;
	}

	.search-results ul {
		list-style: none;
		padding: 0;
	}

	.result-item {
		width: 100%;
		text-align: left;
		padding: 0.75rem;
		margin-bottom: 0.5rem;
		border-radius: 4px;
		background-color: var(--bg-primary);
		border: 1px solid var(--border-color);
	}

	.result-item:hover,
	.result-item:focus {
		background-color: var(--bg-tertiary);
		outline: 2px solid var(--accent-color);
		outline-offset: -2px;
	}

	.result-item strong {
		display: block;
		margin-bottom: 0.25rem;
	}

	.result-item p {
		font-size: 0.875rem;
		color: var(--text-secondary);
		margin: 0;
	}

	.stats {
		margin-top: auto;
		padding-top: 1rem;
		border-top: 1px solid var(--border-color);
		font-size: 0.875rem;
		color: var(--text-secondary);
	}

	.stats p {
		margin: 0.25rem 0;
	}
</style>
