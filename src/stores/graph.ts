import { writable } from 'svelte/store';
import { invoke } from '@tauri-apps/api/tauri';

export interface Node {
	id: string;
	title: string;
	body: string;
	hash: string;
	created_at: string;
}

export interface Edge {
	src: string;
	dst: string;
	label: string;
	weight: number;
}

export interface GraphData {
	nodes: Node[];
	edges: Edge[];
}

function createGraphStore() {
	const { subscribe, set, update } = writable<GraphData>({
		nodes: [],
		edges: []
	});

	return {
		subscribe,
		loadGraph: async () => {
			try {
				const data = await invoke<GraphData>('get_graph');
				set(data);
			} catch (error) {
				console.error('Failed to load graph:', error);
			}
		},
		addNode: async (title: string, body: string) => {
			try {
				const node = await invoke<Node>('add_node', { title, body });
				update((state) => ({
					...state,
					nodes: [...state.nodes, node]
				}));
				return node;
			} catch (error) {
				console.error('Failed to add node:', error);
				throw error;
			}
		},
		addEdge: async (src: string, dst: string, label: string, weight: number) => {
			try {
				const edge = await invoke<Edge>('add_edge', { src, dst, label, weight });
				update((state) => ({
					...state,
					edges: [...state.edges, edge]
				}));
				return edge;
			} catch (error) {
				console.error('Failed to add edge:', error);
				throw error;
			}
		},
		searchNodes: async (query: string, limit = 20) => {
			try {
				return await invoke<any[]>('search_nodes', { query, limit });
			} catch (error) {
				console.error('Failed to search nodes:', error);
				return [];
			}
		}
	};
}

export const graphStore = createGraphStore();
