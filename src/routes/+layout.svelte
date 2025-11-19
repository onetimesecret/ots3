<script lang="ts">
	import { onMount } from 'svelte';
	import CommandPalette from '$components/CommandPalette.svelte';
	import Toast from '$components/Toast.svelte';
	import '../app.css';

	let showCommandPalette = false;

	onMount(() => {
		// Register keyboard shortcuts
		const handleKeyDown = (e: KeyboardEvent) => {
			// Ctrl+K or Cmd+K for command palette
			if ((e.ctrlKey || e.metaKey) && e.key === 'k') {
				e.preventDefault();
				showCommandPalette = !showCommandPalette;
			}
		};

		window.addEventListener('keydown', handleKeyDown);

		return () => {
			window.removeEventListener('keydown', handleKeyDown);
		};
	});
</script>

<div class="app">
	<slot />
	{#if showCommandPalette}
		<CommandPalette bind:show={showCommandPalette} />
	{/if}
	<Toast />
</div>

<style>
	.app {
		display: flex;
		flex-direction: column;
		min-height: 100vh;
		background-color: var(--bg-primary);
		color: var(--text-primary);
	}

	:global(body) {
		margin: 0;
		padding: 0;
		font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, Oxygen, Ubuntu,
			Cantarell, 'Open Sans', 'Helvetica Neue', sans-serif;
	}

	:global(*) {
		box-sizing: border-box;
	}
</style>
