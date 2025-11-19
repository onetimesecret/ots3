<script lang="ts">
	import { toastStore } from '$stores/toast';
	import { fly } from 'svelte/transition';

	function getToastColor(type: string) {
		switch (type) {
			case 'success':
				return 'var(--success-color)';
			case 'error':
				return 'var(--danger-color)';
			case 'warning':
				return 'var(--accent-color)';
			case 'info':
			default:
				return 'var(--accent-color)';
		}
	}

	function getToastIcon(type: string) {
		switch (type) {
			case 'success':
				return '✓';
			case 'error':
				return '✕';
			case 'warning':
				return '⚠';
			case 'info':
			default:
				return 'ℹ';
		}
	}
</script>

<div class="toast-container" role="region" aria-label="Notifications" aria-live="polite">
	{#each $toastStore as toast (toast.id)}
		<div
			class="toast toast-{toast.type}"
			transition:fly={{ y: -20, duration: 300 }}
			style="border-left-color: {getToastColor(toast.type)}"
		>
			<span class="toast-icon" aria-hidden="true">{getToastIcon(toast.type)}</span>
			<span class="toast-message">{toast.message}</span>
			<button
				class="toast-close"
				on:click={() => toastStore.dismiss(toast.id)}
				aria-label="Dismiss notification"
			>
				×
			</button>
		</div>
	{/each}
</div>

<style>
	.toast-container {
		position: fixed;
		top: 1rem;
		right: 1rem;
		z-index: 9999;
		display: flex;
		flex-direction: column;
		gap: 0.5rem;
		pointer-events: none;
	}

	.toast {
		display: flex;
		align-items: center;
		gap: 0.75rem;
		padding: 1rem;
		background-color: var(--bg-primary);
		border: 1px solid var(--border-color);
		border-left: 4px solid;
		border-radius: 4px;
		box-shadow: 0 4px 12px rgba(0, 0, 0, 0.15);
		min-width: 300px;
		max-width: 500px;
		pointer-events: auto;
	}

	.toast-icon {
		font-size: 1.25rem;
		font-weight: bold;
		flex-shrink: 0;
	}

	.toast-message {
		flex: 1;
		color: var(--text-primary);
		font-size: 0.875rem;
	}

	.toast-close {
		background: none;
		border: none;
		color: var(--text-secondary);
		font-size: 1.5rem;
		line-height: 1;
		padding: 0;
		cursor: pointer;
		flex-shrink: 0;
		width: 24px;
		height: 24px;
		display: flex;
		align-items: center;
		justify-content: center;
		border-radius: 4px;
	}

	.toast-close:hover {
		background-color: var(--bg-tertiary);
		color: var(--text-primary);
	}

	.toast-close:focus {
		outline: 2px solid var(--accent-color);
		outline-offset: 2px;
	}
</style>
