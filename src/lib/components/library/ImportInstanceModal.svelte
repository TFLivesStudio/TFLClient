<script lang="ts">
	import { modalFocus } from '$lib/visual/modalFocus';
	import { onDestroy, onMount } from 'svelte';
	import type { ImportCandidate, InstanceData, MrpackPreview } from '$lib/types/types';
	import {
		detectImportableInstances,
		inspectMrpack,
		importMrpackFile,
		pickContentFiles
	} from '$lib/api';
	import { mrpackDropIntent } from '$lib/state/uiState.svelte';
	import { t } from '$lib/i18n/index.svelte';
	import { tr } from '$lib/i18n/experience';
	import { cancelInstanceImport, pickImportDirectory } from '$lib/api/importSources';
	import ImportSourceReview from './ImportSourceReview.svelte';
	import { experience } from '$lib/state/experience.svelte';
	import { Archive, Loader2, Download, FolderInput, PackageOpen } from 'lucide-svelte';

	let {
		onClose,
		onImported
	}: { onClose: () => void; onImported: (instance: InstanceData) => void } = $props();

	let candidates = $state<ImportCandidate[]>([]);
	let source = $state('');
	const sources = $derived([...new Set(candidates.map((c) => c.source))]);
	const filtered = $derived(candidates.filter((c) => !source || c.source === source));
	let loading = $state(true);
	let selectedPath = $state<string | null>(null);
	let importing = $state(false);
	let error = $state<string | null>(null);

	const SOURCE_LABEL: Record<string, string> = {
		prism: 'Prism Launcher',
		multimc: 'MultiMC',
		polymc: 'PolyMC',
		freesm: 'Freesm Launcher',
		curseforge: 'CurseForge',
		modrinth_app: 'Modrinth App'
	};

	// Importar un .mrpack suelto (exportado de Prism, de la app de Modrinth,
	// de CurseForge, o bajado de cualquier lado) — vista aparte de la lista
	// de arriba, que solo detecta instalaciones de OTROS launchers en el
	// equipo. Mismo modal porque las dos terminan en lo mismo: una
	// instancia nueva vía `onImported`.
	let view = $state<'list' | 'mrpack' | 'source'>('list');
	let mrpackPath = $state<string | null>(null);
	let mrpackPreview = $state<MrpackPreview | null>(null);
	let mrpackName = $state('');
	let mrpackBusy = $state<'pick' | 'inspect' | 'import' | null>(null);
	let mrpackError = $state<string | null>(null);
	let mrpackCancelling = $state(false);
	let mrpackRequest: string | undefined;
	onDestroy(() => {
		if (mrpackRequest) void cancelInstanceImport(mrpackRequest);
	});

	const LOADER_LABEL: Record<MrpackPreview['loader'], string> = {
		vanilla: 'Vanilla',
		fabric: 'Fabric',
		quilt: 'Quilt',
		forge: 'Forge',
		neoforge: 'NeoForge'
	};

	// Compartido entre elegir el archivo a mano (pickMrpack) y soltarlo
	// arrastrado sobre la ventana (ver mrpackDropIntent más abajo) — las dos
	// vías terminan en la misma vista de confirmación.
	async function inspectAndShow(path: string) {
		mrpackBusy = 'inspect';
		mrpackError = null;
		try {
			const preview = await inspectMrpack(path);
			mrpackPath = path;
			mrpackPreview = preview;
			mrpackName = preview.suggested_name;
			view = 'mrpack';
		} catch (e) {
			mrpackError = String(e);
		} finally {
			mrpackBusy = null;
		}
	}

	async function pickMrpack() {
		if (mrpackBusy) return;
		mrpackError = null;
		mrpackBusy = 'pick';
		try {
			const [path] = await pickContentFiles('mrpack', 'Modpack (.mrpack)');
			if (path) await inspectAndShow(path);
		} catch (error) {
			mrpackError = String(error);
		} finally {
			mrpackBusy = null;
		}
	}

	async function confirmMrpackImport() {
		const name = mrpackName.trim();
		if (!mrpackPath || !name || mrpackBusy) return;
		mrpackBusy = 'import';
		mrpackError = null;
		mrpackCancelling = false;
		mrpackRequest = crypto.randomUUID();
		try {
			const instance = await importMrpackFile(mrpackPath, name, mrpackRequest);
			mrpackRequest = undefined;
			onImported(instance);
		} catch (e) {
			mrpackError = String(e);
		} finally {
			mrpackRequest = undefined;
			mrpackBusy = null;
			mrpackCancelling = false;
		}
	}

	async function cancelMrpack() {
		if (!mrpackRequest || mrpackCancelling) return;
		mrpackCancelling = true;
		try {
			await cancelInstanceImport(mrpackRequest);
		} catch (error) {
			mrpackError = String(error);
			mrpackCancelling = false;
		}
	}

	function backToList() {
		if (mrpackBusy) return;
		view = 'list';
		mrpackPath = null;
		mrpackPreview = null;
		mrpackName = '';
		mrpackError = null;
	}

	// Si se soltó un .mrpack sobre la ventana (ver initDragDropListener) —
	// al abrir el modal o con el modal ya abierto en la lista — salta directo
	// a la vista de confirmación con ese archivo.
	$effect(() => {
		const path = mrpackDropIntent.path;
		if (!path) return;
		mrpackDropIntent.path = null;
		void inspectAndShow(path);
	});

	onMount(async () => {
		try {
			candidates = await detectImportableInstances();
		} catch (e) {
			error = String(e);
		} finally {
			loading = false;
		}
	});

	function select(c: ImportCandidate) {
		if (importing) return;
		selectedPath = c.path;
		view = 'source';
		error = null;
	}

	async function pickSource(directory: boolean) {
		error = null;
		try {
			const path = directory
				? await pickImportDirectory()
				: (await pickContentFiles('zip', 'MultiMC / TFL Server ZIP'))[0];
			if (path) {
				selectedPath = path;
				view = 'source';
			}
		} catch (e) {
			error = String(e);
		}
	}
</script>

<svelte:window
	onkeydown={(e) =>
		e.key === 'Escape' &&
		!importing &&
		!mrpackBusy &&
		(view === 'mrpack' ? backToList() : onClose())}
/>

<div
	class="overlay"
	onclick={() => !importing && !mrpackBusy && onClose()}
	onkeydown={(e) => e.key === 'Escape' && !importing && !mrpackBusy && onClose()}
	role="button"
	tabindex="-1"
>
	<div
		class="modal creation-import"
		onclick={(e) => e.stopPropagation()}
		onkeydown={(e) => e.stopPropagation()}
		role="dialog"
		use:modalFocus={() => {
			if (!importing && !mrpackBusy) {
				if (view === 'list') onClose();
				else backToList();
			}
		}}
		aria-modal="true"
		tabindex="-1"
	>
		<header class="creation-top">
			<h2>{t('importInstance.title')}</h2>
			<ol class="creation-steps">
				<li class:current={view === 'list'}>{tr('Origen', 'Source')}</li>
				<li class:current={view !== 'list' && !importing && mrpackBusy !== 'import'}>
					{tr('Revisar', 'Review')}
				</li>
				<li class:current={importing || mrpackBusy === 'import'}>{tr('Importar', 'Import')}</li>
			</ol>
			<button
				type="button"
				class="vr-control"
				disabled={importing || !!mrpackBusy}
				aria-label={t('settings.close')}
				onclick={onClose}>×</button
			>
		</header>
		{#if view === 'list'}
			{#if experience.mode === 'advanced'}<p class="subtitle">
					{t('importInstance.subtitle')}
				</p>{/if}

			{#if loading}
				<div class="state">
					<Loader2 size={16} class="spin" />
					{t('importInstance.searching')}
				</div>
			{:else if candidates.length === 0}
				<p class="empty">{t('importInstance.none')}</p>
			{:else}
				{#if sources.length > 1}
					<div class="creation-segment source-filters">
						<button type="button" aria-pressed={!source} onclick={() => (source = '')}
							>{tr('Todos', 'All')}</button
						>
						{#each sources as key (key)}
							<button type="button" aria-pressed={source === key} onclick={() => (source = key)}
								>{SOURCE_LABEL[key] ?? key}</button
							>
						{/each}
					</div>
				{/if}
				<div class="list">
					{#each filtered as c (c.path)}
						<button
							type="button"
							class="candidate"
							data-pixel-control
							class:selected={selectedPath === c.path}
							disabled={importing}
							onclick={() => select(c)}
						>
							<span class="c-main">
								<span class="c-name">{c.name}</span>
								<span class="c-meta">
									{c.mc_version ?? t('importInstance.unknownVersion')} · {c.loader} · {t(
										'importInstance.modCount',
										{
											count: c.mod_count
										}
									)}
								</span>
							</span>
							<span class="c-source">{SOURCE_LABEL[c.source] ?? c.source}</span>
						</button>
					{/each}
				</div>
			{/if}

			{#if error}<p class="error">{error}</p>{/if}

			<div class="import-sources">
				<button
					data-pixel-control
					type="button"
					class="mrpack-btn"
					disabled={importing}
					onclick={() => pickSource(true)}
					><FolderInput size={21} />{tr('Carpeta', 'Folder')}</button
				>
				<button
					data-pixel-control
					type="button"
					class="mrpack-btn"
					disabled={importing}
					onclick={() => pickSource(false)}><Archive size={21} />ZIP</button
				>

				<button
					data-pixel-control
					type="button"
					class="mrpack-btn"
					disabled={!!mrpackBusy}
					onclick={pickMrpack}
				>
					{#if mrpackBusy === 'pick' || mrpackBusy === 'inspect'}
						<Loader2 size={14} class="spin" />
					{:else}
						<PackageOpen size={21} />
					{/if}
					.mrpack
				</button>
			</div>
			{#if experience.mode === 'advanced'}
				<p class="hint">
					{tr(
						'Prism, MultiMC, PolyMC y Freesm comparten una familia de formato. Otros forks se inspeccionan por su estructura; los formatos desconocidos no se importan.',
						'Prism, MultiMC, PolyMC and Freesm share a format family. Other forks are inspected by structure; unknown formats are not imported.'
					)}
				</p>{/if}
			{#if mrpackError}<p class="error">{mrpackError}</p>{/if}

			<div class="actions">
				<button
					data-pixel-control
					type="button"
					class="secondary"
					disabled={importing}
					onclick={onClose}
				>
					{t('common.cancel')}
				</button>
			</div>
		{:else if view === 'source' && selectedPath}
			<ImportSourceReview
				path={selectedPath}
				{onImported}
				onBack={() => {
					view = 'list';
					selectedPath = null;
				}}
				onBusyChange={(busy) => (importing = busy)}
			/>
		{:else if mrpackPreview}
			<h2>{t('importInstance.mrpackPreviewTitle')}</h2>
			<p class="subtitle">
				{mrpackPreview.mc_version} · {LOADER_LABEL[mrpackPreview.loader]}
				{#if mrpackPreview.loader_version}
					{mrpackPreview.loader_version}
				{/if}
				· {t('importInstance.mrpackFileCount', { count: mrpackPreview.file_count })}
			</p>
			{#if mrpackPreview.summary}<p class="hint">{mrpackPreview.summary}</p>{/if}

			<label class="name-field">
				{t('importInstance.nameLabel')}
				<input
					type="text"
					bind:value={mrpackName}
					disabled={mrpackBusy === 'import'}
					maxlength="60"
				/>
			</label>
			<p class="hint">{t('importInstance.hint')}</p>

			{#if mrpackError}<p class="error">{mrpackError}</p>{/if}

			<div class="actions">
				<button
					data-pixel-control
					type="button"
					class="secondary"
					disabled={mrpackCancelling}
					onclick={mrpackBusy === 'import' ? cancelMrpack : backToList}
				>
					{mrpackBusy === 'import' ? tr('Cancelar importación', 'Cancel import') : t('common.back')}
				</button>
				<button
					data-pixel-control="primary"
					type="button"
					class="primary"
					disabled={!mrpackName.trim() || mrpackBusy === 'import'}
					onclick={confirmMrpackImport}
				>
					{#if mrpackCancelling}<Loader2 size={14} class="spin" />{tr('Cancelando…', 'Cancelling…')}
					{:else if mrpackBusy === 'import'}<Loader2 size={14} class="spin" />{t(
							'importInstance.mrpackImporting'
						)}{:else}<Download size={14} />{t('importInstance.mrpackConfirm')}{/if}
				</button>
			</div>
		{/if}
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
		z-index: 100;
	}

	.modal {
		width: min(920px, calc(100vw - 38px));
		height: min(620px, calc(100vh - 38px));
		max-height: calc(100vh - 38px);
		overflow-y: auto;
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
	}

	.subtitle {
		font-size: 0.8rem;
		color: var(--text-secondary);
		margin-bottom: 8px;
	}

	.state,
	.empty {
		display: flex;
		align-items: center;
		justify-content: center;
		flex: 1;
		gap: 8px;
		font-size: 0.8rem;
		color: var(--text-muted);
		margin: 8px 0;
	}

	.list {
		display: flex;
		flex-direction: column;
		gap: 6px;
		max-height: min(360px, 48vh);
		min-height: 110px;
		overflow-y: auto;
	}

	.candidate {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 12px;
		padding: 10px 12px;
		border-radius: var(--border-radius);
		border: 1px solid var(--border);
		background: var(--bg-input);
		color: var(--text-primary);
		text-align: left;
		cursor: pointer;
	}

	.candidate:hover:not(:disabled) {
		border-color: var(--accent);
	}

	.candidate.selected {
		border-color: var(--accent);
		background: color-mix(in srgb, var(--accent) 10%, var(--bg-input));
	}

	.candidate:disabled {
		opacity: 0.5;
		cursor: default;
	}

	.c-main {
		display: flex;
		flex-direction: column;
		gap: 2px;
		min-width: 0;
	}

	.c-name {
		font-size: 0.86rem;
		font-weight: 700;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.c-meta {
		font-size: 0.72rem;
		color: var(--text-secondary);
	}

	.c-source {
		flex-shrink: 0;
		font-size: 0.66rem;
		text-transform: uppercase;
		letter-spacing: 0.04em;
		color: var(--text-muted);
	}

	.source-filters {
		flex-wrap: wrap;
	}
	.source-filters button[aria-pressed='true'] {
		background: var(--accent);
		color: var(--accent-text);
	}
	.import-sources {
		display: grid;
		grid-template-columns: repeat(3, minmax(0, 1fr));
		gap: 8px;
		margin-top: auto;
		border-top: 1px solid var(--border);
		padding-top: 14px;
	}

	.import-sources .mrpack-btn {
		flex-direction: row;
		min-height: 40px;
		border-style: solid;
		background: var(--surface-card);
	}

	.import-sources .mrpack-btn :global(svg) {
		color: var(--accent);
	}

	.mrpack-btn {
		display: flex;
		align-items: center;
		justify-content: center;
		gap: 8px;
		padding: 10px 12px;
		border-radius: var(--border-radius);
		border: 1px dashed var(--border);
		background: var(--bg-input);
		color: var(--text-primary);
		font-size: 0.82rem;
		font-weight: 600;
		cursor: pointer;
	}

	.mrpack-btn:hover:not(:disabled) {
		border-color: var(--accent);
		color: var(--accent);
	}

	.mrpack-btn:disabled {
		opacity: 0.5;
		cursor: default;
	}

	.name-field {
		display: flex;
		flex-direction: column;
		gap: 4px;
		margin-top: 8px;
		font-size: 0.72rem;
		font-weight: 700;
		text-transform: uppercase;
		letter-spacing: 0.04em;
		color: var(--text-muted);
	}

	.name-field input {
		padding: 8px 10px;
		border-radius: var(--border-radius-sm);
		border: 1px solid var(--border);
		background: var(--bg-input);
		color: var(--text-primary);
		font-size: 0.86rem;
		text-transform: none;
		letter-spacing: 0;
		font-weight: 500;
	}

	.hint {
		font-size: 0.72rem;
		color: var(--text-muted);
		margin: 0;
	}

	.error {
		font-size: 0.76rem;
		color: var(--color-error);
		margin: 0;
	}

	.actions {
		display: flex;
		justify-content: flex-end;
		gap: 8px;
		margin-top: 12px;
	}

	.actions button {
		display: flex;
		align-items: center;
		gap: 6px;
		padding: 9px 16px;
		border-radius: var(--border-radius-sm);
		font-weight: 600;
		font-size: 0.82rem;
		cursor: pointer;
	}

	.secondary {
		border: 1px solid var(--border);
		background: var(--bg-input);
		color: var(--text-primary);
	}

	.primary {
		border: none;
		background: var(--accent);
		color: var(--accent-contrast, #fff);
	}

	.actions button:disabled {
		opacity: 0.55;
		cursor: default;
	}
</style>
