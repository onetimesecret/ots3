<script lang="ts">
	import { onMount } from 'svelte';
	import GraphView from '$components/GraphView.svelte';
	import Sidebar from '$components/Sidebar.svelte';
	import NoteEditor from '$components/NoteEditor.svelte';
	import { graphStore } from '$stores/graph';
	import { selectedNodeStore } from '$stores/selectedNode';

	let sidebarWidth = 300;
	let showEditor = false;

	onMount(async () => {
		// Load initial graph data
		await graphStore.loadGraph();
	});

	function handleNodeSelect(nodeId: string) {
		selectedNodeStore.set(nodeId);
		showEditor = true;
	}

	function handleNewNote() {
		selectedNodeStore.set(null);
		showEditor = true;
	}
</script>

<div class="container">
	<Sidebar width={sidebarWidth} on:newNote={handleNewNote} />
	<main class="main-content">
		<GraphView on:nodeSelect={(e) => handleNodeSelect(e.detail)} />
	</main>
	{#if showEditor}
		<div class="editor-panel">
			<NoteEditor on:close={() => (showEditor = false)} />
		</div>
	{/if}
</div>

<style>
	.container {
		display: flex;
		height: 100vh;
		overflow: hidden;
	}

	.main-content {
		flex: 1;
		position: relative;
		overflow: hidden;
	}

	.editor-panel {
		width: 400px;
		border-left: 1px solid var(--border-color);
		background-color: var(--bg-secondary);
		overflow-y: auto;
	}
</style>
