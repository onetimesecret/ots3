<script lang="ts">
	import { onMount, createEventDispatcher } from 'svelte';
	import { graphStore } from '$stores/graph';
	import type { GraphData } from '$stores/graph';
	import * as d3 from 'd3-force';

	const dispatch = createEventDispatcher();

	let canvas: HTMLCanvasElement;
	let ctx: CanvasRenderingContext2D;
	let width = 800;
	let height = 600;
	let transform = { x: 0, y: 0, k: 1 };
	let isDragging = false;
	let dragStart = { x: 0, y: 0 };

	interface GraphNode extends d3.SimulationNodeDatum {
		id: string;
		title: string;
		type?: string;
		radius: number;
	}

	interface GraphLink extends d3.SimulationLinkDatum<GraphNode> {
		label: string;
		weight: number;
	}

	let nodes: GraphNode[] = [];
	let links: GraphLink[] = [];
	let simulation: d3.Simulation<GraphNode, GraphLink>;
	let selectedNodeIndex = 0;
	let focusRingVisible = false;

	$: {
		updateGraph($graphStore);
	}

	function updateGraph(data: GraphData) {
		nodes = data.nodes.map((n) => ({
			id: n.id,
			title: n.title,
			type: 'concept',
			radius: 8
		}));

		links = data.edges.map((e) => ({
			source: e.src,
			target: e.dst,
			label: e.label,
			weight: e.weight
		}));

		if (simulation) {
			simulation.nodes(nodes);
			simulation.force('link', d3.forceLink<GraphNode, GraphLink>(links).id((d) => d.id));
			simulation.alpha(1).restart();
		}
	}

	onMount(() => {
		ctx = canvas.getContext('2d')!;
		resize();

		simulation = d3
			.forceSimulation<GraphNode>(nodes)
			.force('charge', d3.forceManyBody().strength(-300))
			.force('center', d3.forceCenter(width / 2, height / 2))
			.force('link', d3.forceLink<GraphNode, GraphLink>(links).id((d) => d.id).distance(100))
			.force('collision', d3.forceCollide().radius(20))
			.on('tick', render);

		window.addEventListener('resize', resize);

		return () => {
			window.removeEventListener('resize', resize);
			simulation.stop();
		};
	});

	function resize() {
		width = canvas.clientWidth;
		height = canvas.clientHeight;
		canvas.width = width * window.devicePixelRatio;
		canvas.height = height * window.devicePixelRatio;
		ctx.scale(window.devicePixelRatio, window.devicePixelRatio);
		render();
	}

	function render() {
		if (!ctx) return;

		ctx.clearRect(0, 0, width, height);
		ctx.save();

		// Apply transform
		ctx.translate(transform.x, transform.y);
		ctx.scale(transform.k, transform.k);

		// Draw edges
		ctx.strokeStyle = getComputedStyle(document.documentElement).getPropertyValue('--edge-color');
		ctx.lineWidth = 1;
		links.forEach((link) => {
			const source = link.source as GraphNode;
			const target = link.target as GraphNode;
			if (!source.x || !source.y || !target.x || !target.y) return;

			ctx.beginPath();
			ctx.moveTo(source.x, source.y);
			ctx.lineTo(target.x, target.y);
			ctx.stroke();
		});

		// Draw nodes
		nodes.forEach((node, index) => {
			if (!node.x || !node.y) return;

			const color = getNodeColor(node.type || 'default');
			ctx.fillStyle = color;
			ctx.beginPath();
			ctx.arc(node.x, node.y, node.radius, 0, 2 * Math.PI);
			ctx.fill();

			// Draw focus ring if this node is selected via keyboard
			if (focusRingVisible && index === selectedNodeIndex) {
				ctx.strokeStyle = getComputedStyle(document.documentElement).getPropertyValue('--accent-color');
				ctx.lineWidth = 3;
				ctx.beginPath();
				ctx.arc(node.x, node.y, node.radius + 4, 0, 2 * Math.PI);
				ctx.stroke();
				ctx.lineWidth = 1;
			}

			// Draw label
			ctx.fillStyle = getComputedStyle(document.documentElement).getPropertyValue('--text-primary');
			ctx.font = '12px sans-serif';
			ctx.textAlign = 'center';
			ctx.fillText(node.title, node.x, node.y + node.radius + 12);
		});

		ctx.restore();
	}

	function getNodeColor(type: string): string {
		const colors: Record<string, string> = {
			person: getComputedStyle(document.documentElement).getPropertyValue('--node-person'),
			place: getComputedStyle(document.documentElement).getPropertyValue('--node-place'),
			concept: getComputedStyle(document.documentElement).getPropertyValue('--node-concept'),
			default: getComputedStyle(document.documentElement).getPropertyValue('--node-default')
		};
		return colors[type] || colors.default;
	}

	function handleMouseDown(e: MouseEvent) {
		isDragging = true;
		dragStart = { x: e.clientX - transform.x, y: e.clientY - transform.y };
	}

	function handleMouseMove(e: MouseEvent) {
		if (!isDragging) return;
		transform.x = e.clientX - dragStart.x;
		transform.y = e.clientY - dragStart.y;
		render();
	}

	function handleMouseUp() {
		isDragging = false;
	}

	function handleWheel(e: WheelEvent) {
		e.preventDefault();
		const delta = e.deltaY > 0 ? 0.9 : 1.1;
		transform.k = Math.max(0.1, Math.min(5, transform.k * delta));
		render();
	}

	function handleClick(e: MouseEvent) {
		const rect = canvas.getBoundingClientRect();
		const x = (e.clientX - rect.left - transform.x) / transform.k;
		const y = (e.clientY - rect.top - transform.y) / transform.k;

		// Find clicked node
		const clickedNode = nodes.find((node) => {
			if (!node.x || !node.y) return false;
			const dx = node.x - x;
			const dy = node.y - y;
			return Math.sqrt(dx * dx + dy * dy) <= node.radius;
		});

		if (clickedNode) {
			selectedNodeIndex = nodes.indexOf(clickedNode);
			dispatch('nodeSelect', clickedNode.id);
		}
	}

	function handleKeyDown(e: KeyboardEvent) {
		const PAN_SPEED = 20;
		const ZOOM_SPEED = 0.1;

		switch (e.key) {
			// Arrow keys for panning
			case 'ArrowUp':
				e.preventDefault();
				transform.y += PAN_SPEED;
				render();
				break;
			case 'ArrowDown':
				e.preventDefault();
				transform.y -= PAN_SPEED;
				render();
				break;
			case 'ArrowLeft':
				e.preventDefault();
				transform.x += PAN_SPEED;
				render();
				break;
			case 'ArrowRight':
				e.preventDefault();
				transform.x -= PAN_SPEED;
				render();
				break;

			// +/= for zoom in
			case '+':
			case '=':
				e.preventDefault();
				transform.k = Math.min(5, transform.k + ZOOM_SPEED);
				render();
				break;

			// - for zoom out
			case '-':
				e.preventDefault();
				transform.k = Math.max(0.1, transform.k - ZOOM_SPEED);
				render();
				break;

			// Tab for node navigation
			case 'Tab':
				if (nodes.length > 0) {
					e.preventDefault();
					if (e.shiftKey) {
						selectedNodeIndex = (selectedNodeIndex - 1 + nodes.length) % nodes.length;
					} else {
						selectedNodeIndex = (selectedNodeIndex + 1) % nodes.length;
					}
					focusRingVisible = true;
					render();
				}
				break;

			// Enter to select node
			case 'Enter':
			case ' ':
				e.preventDefault();
				if (nodes[selectedNodeIndex]) {
					dispatch('nodeSelect', nodes[selectedNodeIndex].id);
				}
				break;
		}
	}

	function handleFocus() {
		focusRingVisible = true;
		render();
	}

	function handleBlur() {
		focusRingVisible = false;
		render();
	}
</script>

<canvas
	bind:this={canvas}
	class="graph-canvas"
	on:mousedown={handleMouseDown}
	on:mousemove={handleMouseMove}
	on:mouseup={handleMouseUp}
	on:mouseleave={handleMouseUp}
	on:wheel={handleWheel}
	on:click={handleClick}
	on:keydown={handleKeyDown}
	on:focus={handleFocus}
	on:blur={handleBlur}
	tabindex="0"
	role="application"
	aria-label="Knowledge graph visualization. Use arrow keys to pan, +/- to zoom, Tab to cycle through nodes, and Enter to select."
/>

<style>
	.graph-canvas {
		width: 100%;
		height: 100%;
		cursor: grab;
		background-color: var(--bg-primary);
	}

	.graph-canvas:active {
		cursor: grabbing;
	}
</style>
