<script lang="ts">
	import { onMount, createEventDispatcher } from 'svelte';
	import { invoke } from '@tauri-apps/api/tauri';
	import { open } from '@tauri-apps/api/dialog';

	export let show = false;
	const dispatch = createEventDispatcher();

	let query = '';
	let selectedIndex = 0;

	interface Command {
		id: string;
		label: string;
		description: string;
		action: () => void;
	}

	const commands: Command[] = [
		{
			id: 'new-note',
			label: 'New Note',
			description: 'Create a new note',
			action: () => {
				console.log('Create new note');
				close();
			}
		},
		{
			id: 'import-file',
			label: 'Import File',
			description: 'Import a file into the knowledge graph',
			action: async () => {
				const selected = await open({
					multiple: false,
					filters: [
						{
							name: 'Documents',
							extensions: ['md', 'txt', 'html', 'pdf']
						}
					]
				});

				if (selected && typeof selected === 'string') {
					try {
						await invoke('import_file', {
							request: {
								file_path: selected,
								file_type: getFileType(selected)
							}
						});
					} catch (error) {
						console.error('Failed to import file:', error);
					}
				}
				close();
			}
		},
		{
			id: 'export-gexf',
			label: 'Export as GEXF',
			description: 'Export graph to GEXF format',
			action: async () => {
				try {
					const path = await open({
						directory: true
					});
					if (path && typeof path === 'string') {
						await invoke('export_graph', {
							format: 'gexf',
							outputPath: `${path}/graph.gexf`
						});
					}
				} catch (error) {
					console.error('Failed to export:', error);
				}
				close();
			}
		},
		{
			id: 'export-dot',
			label: 'Export as DOT',
			description: 'Export graph to DOT format',
			action: async () => {
				try {
					const path = await open({
						directory: true
					});
					if (path && typeof path === 'string') {
						await invoke('export_graph', {
							format: 'dot',
							outputPath: `${path}/graph.dot`
						});
					}
				} catch (error) {
					console.error('Failed to export:', error);
				}
				close();
			}
		}
	];

	$: filteredCommands = commands.filter(
		(cmd) =>
			cmd.label.toLowerCase().includes(query.toLowerCase()) ||
			cmd.description.toLowerCase().includes(query.toLowerCase())
	);

	function getFileType(path: string): string {
		const ext = path.split('.').pop()?.toLowerCase();
		if (ext === 'md') return 'markdown';
		if (ext === 'html') return 'html';
		if (ext === 'pdf') return 'pdf';
		return 'text';
	}

	function handleKeyDown(e: KeyboardEvent) {
		if (e.key === 'Escape') {
			close();
		} else if (e.key === 'ArrowDown') {
			e.preventDefault();
			selectedIndex = Math.min(selectedIndex + 1, filteredCommands.length - 1);
		} else if (e.key === 'ArrowUp') {
			e.preventDefault();
			selectedIndex = Math.max(selectedIndex - 1, 0);
		} else if (e.key === 'Enter') {
			e.preventDefault();
			if (filteredCommands[selectedIndex]) {
				filteredCommands[selectedIndex].action();
			}
		}
	}

	function close() {
		show = false;
	}

	onMount(() => {
		const input = document.querySelector('.command-input') as HTMLInputElement;
		input?.focus();
	});
</script>

{#if show}
	<div class="overlay" on:click={close} role="presentation">
		<div class="palette" on:click|stopPropagation role="dialog" aria-modal="true" aria-label="Command palette">
			<input
				type="text"
				class="command-input"
				placeholder="Type a command..."
				bind:value={query}
				on:keydown={handleKeyDown}
				aria-label="Command search"
			/>

			<ul class="command-list" role="listbox">
				{#each filteredCommands as command, i}
					<li
						class:selected={i === selectedIndex}
						on:click={() => command.action()}
						on:mouseenter={() => (selectedIndex = i)}
						role="option"
						aria-selected={i === selectedIndex}
					>
						<div class="command-label">{command.label}</div>
						<div class="command-description">{command.description}</div>
					</li>
				{/each}
			</ul>
		</div>
	</div>
{/if}

<style>
	.overlay {
		position: fixed;
		top: 0;
		left: 0;
		right: 0;
		bottom: 0;
		background-color: rgba(0, 0, 0, 0.5);
		display: flex;
		align-items: flex-start;
		justify-content: center;
		padding-top: 10vh;
		z-index: 1000;
	}

	.palette {
		background-color: var(--bg-primary);
		border: 1px solid var(--border-color);
		border-radius: 8px;
		width: 90%;
		max-width: 600px;
		box-shadow: 0 10px 40px rgba(0, 0, 0, 0.3);
		overflow: hidden;
	}

	.command-input {
		width: 100%;
		padding: 1rem;
		font-size: 1rem;
		border: none;
		border-bottom: 1px solid var(--border-color);
	}

	.command-list {
		list-style: none;
		padding: 0;
		margin: 0;
		max-height: 400px;
		overflow-y: auto;
	}

	.command-list li {
		padding: 0.75rem 1rem;
		cursor: pointer;
		transition: background-color 0.1s;
	}

	.command-list li:hover,
	.command-list li.selected {
		background-color: var(--bg-tertiary);
	}

	.command-label {
		font-weight: 600;
		margin-bottom: 0.25rem;
	}

	.command-description {
		font-size: 0.875rem;
		color: var(--text-secondary);
	}
</style>
