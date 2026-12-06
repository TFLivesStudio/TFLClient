<script lang="ts">
	import { modalFocus } from '$lib/visual/modalFocus';
	import { AlertTriangle } from 'lucide-svelte';
	import { t } from '$lib/i18n/index.svelte';

	let {
		title,
		message,
		confirmLabel = t('confirmDialog.confirm'),
		danger = false,
		checkboxLabel,
		checked = $bindable(false),
		onConfirm,
		onCancel
	}: {
		title: string;
		message: string;
		confirmLabel?: string;
		danger?: boolean;
		/** Si se pasa, se muestra un checkbox extra (ej. "no volver a
		 * preguntarme") — el caller lee `checked` en `onConfirm`. */
		checkboxLabel?: string;
		checked?: boolean;
		onConfirm: (checked: boolean) => void;
		onCancel: () => void;
	} = $props();
</script>

<svelte:window onkeydown={(e) => e.key === 'Escape' && onCancel()} />

<div
	class="overlay"
	onclick={onCancel}
	onkeydown={(e) => e.key === 'Escape' && onCancel()}
	role="button"
	tabindex="-1"
>
	<div
		class="dialog"
		onclick={(e) => e.stopPropagation()}
		onkeydown={(e) => e.stopPropagation()}
		role="alertdialog"
		use:modalFocus={onCancel}
		aria-modal="true"
		tabindex="-1"
	>
		{#if danger}
			<div class="icon danger"><AlertTriangle size={20} /></div>
		{/if}
		<h3>{title}</h3>
		<p>{message}</p>
		{#if checkboxLabel}
			<label class="checkbox-row">
				<input type="checkbox" bind:checked />
				{checkboxLabel}
			</label>
		{/if}
		<div class="actions">
			<button data-pixel-control type="button" class="btn" onclick={onCancel}
				>{t('common.cancel')}</button
			>
			<button
				data-pixel-control
				type="button"
				class="btn"
				class:danger
				onclick={() => onConfirm(checked)}
			>
				{confirmLabel}
			</button>
		</div>
	</div>
</div>

<style>
	.overlay {
		position: fixed;
		inset: 0;
		background: var(--bg-overlay);
		display: flex;
		align-items: center;
		justify-content: center;
		z-index: 300;
	}

	.dialog {
		width: 320px;
		background: var(--bg-card);
		border: 1px solid var(--border);
		border-radius: var(--border-radius-lg);
		padding: 22px;
		box-shadow: var(--shadow-lg);
		text-align: center;
	}

	.icon {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 40px;
		height: 40px;
		border-radius: 50%;
		margin: 0 auto 12px;
	}

	.icon.danger {
		background: rgba(var(--color-error-rgb), 0.15);
		color: var(--color-error);
	}

	h3 {
		font-size: 0.95rem;
		margin-bottom: 6px;
	}

	p {
		font-size: 0.8rem;
		color: var(--text-secondary);
		margin-bottom: 18px;
	}

	.checkbox-row {
		display: flex;
		align-items: center;
		gap: 8px;
		margin: -6px 0 18px;
		font-size: 0.76rem;
		color: var(--text-secondary);
		text-align: left;
		cursor: pointer;
	}

	.checkbox-row input {
		flex-shrink: 0;
	}

	.actions {
		display: flex;
		gap: 8px;
	}

	.btn {
		flex: 1;
		padding: 9px;
		border-radius: var(--border-radius-sm);
		border: 1px solid var(--border);
		background: var(--bg-input);
		color: var(--text-primary);
		font-weight: 600;
		font-size: 0.8rem;
		cursor: pointer;
	}

	.btn.danger {
		background: var(--color-error);
		border-color: var(--color-error);
		color: #ffffff;
	}
</style>
