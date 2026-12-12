<script lang="ts">
	import { modalFocus } from '$lib/visual/modalFocus';
	import { onMount } from 'svelte';
	import { getAvailableVersions, createInstance } from '$lib/api';
	import type { InstanceData, MinecraftVersion, Loader } from '$lib/types/types';
	import { Loader2 } from 'lucide-svelte';
	import { tr } from '$lib/i18n/experience';
	import { t } from '$lib/i18n/index.svelte';

	let {
		embedded = false,
		onClose,
		onCreated
	}: {
		embedded?: boolean;
		onClose: () => void;
		onCreated: (instance: InstanceData) => void;
	} = $props();

	const LOADERS: { id: Loader; label: string; color: string }[] = [
		{ id: 'vanilla', label: 'Vanilla', color: 'var(--loader-vanilla)' },
		{ id: 'fabric', label: 'Fabric', color: 'var(--loader-fabric)' },
		{ id: 'forge', label: 'Forge', color: 'var(--loader-forge)' },
		{ id: 'neoforge', label: 'NeoForge', color: 'var(--loader-neoforge)' },
		{ id: 'quilt', label: 'Quilt', color: 'var(--loader-quilt)' }
	];

	let name = $state('');
	let allVersions = $state<MinecraftVersion[]>([]);
	let selectedVersion = $state('');
	let selectedLoader = $state<Loader>('vanilla');
	let loadingVersions = $state(true);
	let creating = $state(false);
	let error = $state<string | null>(null);

	// Snapshots, pre-releases y release candidates vienen todas mezcladas
	// bajo type !== "release" en el manifest de Mojang — no tiene sentido
	// subdividirlas en más filtros, un solo toggle alcanza. Solo aplica a
	// Vanilla: los loaders raramente sueltan build para versiones que
	// todavía ni son release.
	let showExperimental = $state(false);
	let versionQuery = $state('');
	const versions = $derived(
		selectedLoader === 'vanilla' && showExperimental
			? allVersions
			: allVersions.filter((v) => v.type === 'release')
	);

	const visibleVersions = $derived(versions.filter(({ id }) => id.includes(versionQuery.trim())));

	$effect(() => {
		if (versions.length > 0 && !versions.some((v) => v.id === selectedVersion)) {
			selectedVersion = versions[0].id;
		}
	});

	onMount(async () => {
		try {
			allVersions = await getAvailableVersions();
			selectedVersion = allVersions.find((v) => v.type === 'release')?.id ?? '';
		} catch (e) {
			error = String(e);
		} finally {
			loadingVersions = false;
		}
	});

	async function handleCreate() {
		if (!name.trim() || !selectedVersion || creating) return;
		creating = true;
		error = null;
		try {
			const instance = await createInstance(name.trim(), selectedVersion, selectedLoader);
			onCreated(instance);
		} catch (e) {
			error = String(e);
		} finally {
			creating = false;
		}
	}
</script>

{#snippet content()}
	<h2>{t('createInstance.title')}</h2>

	<label for="instance-name">{t('createInstance.nameLabel')}</label>
	<input
		id="instance-name"
		type="text"
		bind:value={name}
		placeholder={t('createInstance.namePlaceholder')}
		autocomplete="off"
	/>

	<label for="instance-version">{t('createInstance.versionLabel')}</label>
	{#if loadingVersions}
		<div class="loading">
			<Loader2 size={16} class="spin" />
			{t('createInstance.loadingVersions')}
		</div>
	{:else}
		{#if embedded}
			<input
				type="search"
				id="instance-version"
				bind:value={versionQuery}
				placeholder={tr('Buscar versión…', 'Search versions…')}
			/>
			{#if visibleVersions.length}
				<select
					class="version-list"
					aria-label={t('createInstance.versionLabel')}
					bind:value={selectedVersion}
					size="6"
				>
					{#each visibleVersions as v (v.id)}
						<option value={v.id}>{v.id}</option>
					{/each}
				</select>
			{:else}
				<p class="hint">{tr('No hay versiones que coincidan.', 'No matching versions.')}</p>
			{/if}
		{:else}
			<select id="instance-version" bind:value={selectedVersion}>
				{#each versions as v (v.id)}
					<option value={v.id}>{v.id}</option>
				{/each}
			</select>
		{/if}
	{/if}

	{#if selectedLoader === 'vanilla'}
		<label class="checkbox-row">
			<input type="checkbox" bind:checked={showExperimental} />
			{t('createInstance.experimentalToggle')}
		</label>
	{/if}

	<label for="instance-loader">{t('createInstance.loaderLabel')}</label>
	<div class="loader-grid" id="instance-loader">
		{#each LOADERS as l (l.id)}
			<button
				data-pixel-control
				type="button"
				class="loader-btn"
				class:active={selectedLoader === l.id}
				style="--loader-color: {l.color}"
				onclick={() => (selectedLoader = l.id)}
			>
				<span class="loader-dot"></span>
				{l.label}
			</button>
		{/each}
	</div>

	<p class="hint">{t('createInstance.loaderHint')}</p>

	{#if error}
		<p class="error">{error}</p>
	{/if}

	<div class="actions">
		<button data-pixel-control type="button" class="btn" onclick={onClose}
			>{t('common.cancel')}</button
		>
		<button
			data-pixel-control="primary"
			type="button"
			class="btn primary"
			disabled={creating ||
				!name.trim() ||
				!selectedVersion ||
				(embedded && !visibleVersions.some((v) => v.id === selectedVersion))}
			onclick={handleCreate}
		>
			{#if creating}<Loader2 size={16} class="spin" />{/if}
			{t('createInstance.create')}
		</button>
	</div>
{/snippet}

<svelte:window onkeydown={(e) => !embedded && e.key === 'Escape' && onClose()} />

{#if embedded}
	<div class="modal embedded">{@render content()}</div>
{:else}
	<div
		class="overlay"
		onclick={onClose}
		onkeydown={(e) => e.key === 'Escape' && onClose()}
		role="button"
		tabindex="-1"
	>
		<div
			class="modal"
			onclick={(e) => e.stopPropagation()}
			onkeydown={(e) => e.stopPropagation()}
			role="dialog"
			use:modalFocus={onClose}
			aria-modal="true"
			tabindex="-1"
		>
			{@render content()}
		</div>
	</div>
{/if}

<style>
	.version-list {
		display: block;
		width: 100%;
		margin-top: 8px;
		padding: 4px;
		background: var(--bg-input);
		color: var(--text-primary);
		border: 1px solid var(--border);
		border-radius: var(--border-radius-sm);
	}
	.version-list option {
		padding: 4px 8px;
	}

	.modal.embedded {
		width: 100%;
		max-width: none;
		max-height: none;
		box-shadow: none;
		border: 0;
		background: transparent;
	}

	.overlay {
		position: fixed;
		inset: 0;
		background: var(--bg-overlay);
		display: flex;
		align-items: center;
		justify-content: center;
		z-index: 100;
	}

	.modal {
		width: 420px;
		background: var(--bg-card);
		border: 1px solid var(--border);
		border-radius: var(--border-radius-lg);
		padding: 24px;
		display: flex;
		flex-direction: column;
		gap: 8px;
		box-shadow: var(--shadow-lg);
	}

	.modal h2 {
		font-size: var(--text-lg);
		margin-bottom: 8px;
	}

	label {
		font-size: 0.75rem;
		color: var(--text-secondary);
		margin-top: 8px;
	}

	input,
	select {
		padding: 10px 12px;
		border-radius: var(--border-radius-sm);
		border: 1px solid var(--border);
		background: var(--bg-input);
		color: var(--text-primary);
		font-size: 0.88rem;
	}

	.loader-grid {
		display: grid;
		grid-template-columns: repeat(5, 1fr);
		gap: 6px;
	}

	.loader-btn {
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 5px;
		padding: 10px 4px;
		border-radius: var(--border-radius-sm);
		border: 1px solid var(--border);
		background: var(--bg-input);
		color: var(--text-secondary);
		font-size: 0.72rem;
		font-weight: 600;
		cursor: pointer;
		transition:
			background 0.15s,
			border-color 0.15s,
			color 0.15s;
	}

	.loader-dot {
		width: 8px;
		height: 8px;
		border-radius: 50%;
		background: var(--loader-color);
		opacity: 0.55;
		transition: opacity 0.15s;
	}

	.loader-btn:hover {
		border-color: var(--loader-color);
	}

	.loader-btn.active {
		background: color-mix(in srgb, var(--loader-color) 16%, var(--bg-input));
		border-color: var(--loader-color);
		color: var(--text-primary);
	}

	.loader-btn.active .loader-dot {
		opacity: 1;
	}

	.hint {
		font-size: 0.7rem;
		color: var(--text-muted);
		margin-top: 4px;
	}

	.checkbox-row {
		display: flex;
		align-items: center;
		gap: 7px;
		margin-top: 10px;
		font-size: 0.74rem;
		color: var(--text-secondary);
		cursor: pointer;
	}

	.checkbox-row input {
		padding: 0;
		width: 14px;
		height: 14px;
		flex-shrink: 0;
		cursor: pointer;
	}

	.error {
		font-size: 0.75rem;
		color: var(--color-error);
	}

	.loading {
		display: flex;
		align-items: center;
		gap: 8px;
		font-size: 0.8rem;
		color: var(--text-secondary);
	}

	.actions {
		display: flex;
		gap: 8px;
		margin-top: 16px;
	}

	.btn {
		flex: 1;
		display: inline-flex;
		align-items: center;
		justify-content: center;
		gap: 6px;
		padding: 10px;
		border-radius: var(--border-radius-sm);
		border: 1px solid var(--border);
		background: var(--bg-input);
		color: var(--text-primary);
		font-weight: 600;
		font-size: 0.82rem;
		cursor: pointer;
	}

	.btn.primary {
		background: var(--accent);
		color: var(--accent-text);
		border-color: var(--accent);
	}

	.btn:disabled {
		opacity: 0.6;
		cursor: not-allowed;
	}

	:global(.spin) {
		animation: tfl-spin 0.8s linear infinite;
	}

	@keyframes tfl-spin {
		from {
			transform: rotate(0deg);
		}
		to {
			transform: rotate(360deg);
		}
	}
</style>
