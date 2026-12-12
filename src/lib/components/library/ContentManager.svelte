<script lang="ts">
	import { untrack } from 'svelte';
	import type {
		InstanceData,
		InstalledModInfo,
		ModUpdateAvailable,
		ModRollbackInfo
	} from '$lib/types/types';
	import {
		getInstalledModsInfo,
		checkModUpdates,
		updateAllMods,
		getModVersionChangelog,
		findDuplicateMods,
		removeDuplicateMods,
		setModEnabled,
		setPluginEnabled,
		getModRollbackInfo,
		rollbackModUpdate,
		removeMod,
		getInstalledShadersInfo,
		removeShader,
		getInstalledResourcepacksInfo,
		removeResourcepack,
		getInstalledPluginsInfo,
		removePlugin,
		pickContentFiles,
		addLocalModFiles,
		addLocalShaderFiles,
		addLocalResourcepackFiles,
		addLocalPluginFiles
	} from '$lib/api';
	import { favoriteMods, isFavoriteMod, toggleFavoriteMod } from '$lib/state/modFavorites.svelte';
	import { createContentExplorer, errorMessageKey } from '$lib/state/contentExplorer.svelte';
	import { openContentExplorer } from '$lib/state/uiState.svelte';
	import { tr } from '$lib/i18n/experience';
	import { t } from '$lib/i18n/index.svelte';
	import {
		Search,
		Download,
		Trash2,
		Loader2,
		RefreshCw,
		AlertTriangle,
		FileText,
		Upload,
		Check,
		ChevronDown,
		Power,
		Undo2,
		Eraser,
		Maximize2
	} from 'lucide-svelte';
	import Pagination from '$lib/components/ui/Pagination.svelte';
	import SortSelect from '$lib/components/ui/SortSelect.svelte';
	import ContentResultRow from './ContentResultRow.svelte';
	import ProjectDetailView from './ProjectDetailView.svelte';

	type Kind = 'mod' | 'shader' | 'resourcepack' | 'plugin';

	let {
		instance,
		kind,
		refreshSignal = 0
	}: { instance: InstanceData; kind: Kind; refreshSignal?: number } = $props();

	// Categorías reales de Modrinth por tipo de proyecto (GET /v2/tag/category)
	// — se usan como filtro en la pestaña Descargar.
	const CATEGORIES: Record<Kind, string[]> = {
		mod: [
			'adventure',
			'cursed',
			'decoration',
			'economy',
			'equipment',
			'food',
			'game-mechanics',
			'library',
			'magic',
			'management',
			'minigame',
			'mobs',
			'optimization',
			'social',
			'storage',
			'technology',
			'transportation',
			'utility',
			'worldgen'
		],
		resourcepack: [
			'audio',
			'blocks',
			'combat',
			'decoration',
			'cursed',
			'equipment',
			'entities',
			'environment',
			'fonts',
			'gui',
			'items',
			'locale',
			'models',
			'modded',
			'realistic',
			'simplistic',
			'themed',
			'tweaks',
			'utility',
			'vanilla-like'
		],
		shader: [
			'atmosphere',
			'bloom',
			'cartoon',
			'colored-lighting',
			'cursed',
			'fantasy',
			'foliage',
			'high',
			'low',
			'medium',
			'path-tracing',
			'pbr',
			'potato',
			'realistic',
			'reflections',
			'screenshot',
			'semi-realistic',
			'shadows',
			'vanilla-like'
		],
		// Modrinth trata plugins como un sub-tipo de mod (mismo taxonomy de
		// categorías, confirmado contra la API real) — se reusa la misma
		// lista en vez de mantener una copia aparte.
		plugin: [
			'adventure',
			'cursed',
			'decoration',
			'economy',
			'equipment',
			'food',
			'game-mechanics',
			'library',
			'magic',
			'management',
			'minigame',
			'mobs',
			'optimization',
			'social',
			'storage',
			'technology',
			'transportation',
			'utility',
			'worldgen'
		]
	};

	const EXTENSION: Record<Kind, string> = {
		mod: 'jar',
		shader: 'zip',
		resourcepack: 'zip',
		plugin: 'jar'
	};
	const FILTER_LABEL: Record<Kind, string> = {
		mod: 'Mod (.jar)',
		shader: 'Shader pack (.zip)',
		resourcepack: 'Resource pack (.zip)',
		plugin: 'Plugin (.jar)'
	};
	const NOUN: Record<Kind, string> = {
		mod: 'mods',
		shader: 'shaders',
		resourcepack: 'resource packs',
		plugin: 'plugins'
	};
	const SINGULAR_NOUN: Record<Kind, string> = {
		mod: 'mod',
		shader: 'shader',
		resourcepack: 'resource pack',
		plugin: 'plugin'
	};

	function apiInstalledInfo() {
		if (kind === 'mod') return getInstalledModsInfo(instance.name);
		if (kind === 'shader') return getInstalledShadersInfo(instance.name);
		if (kind === 'plugin') return getInstalledPluginsInfo(instance.name);
		return getInstalledResourcepacksInfo(instance.name);
	}
	function apiRemove(filename: string) {
		if (kind === 'mod') return removeMod(instance.name, filename);
		if (kind === 'shader') return removeShader(instance.name, filename);
		if (kind === 'plugin') return removePlugin(instance.name, filename);
		return removeResourcepack(instance.name, filename);
	}
	function apiAddLocal(paths: string[]) {
		if (kind === 'mod') return addLocalModFiles(instance.name, paths);
		if (kind === 'shader') return addLocalShaderFiles(instance.name, paths);
		if (kind === 'plugin') return addLocalPluginFiles(instance.name, paths);
		return addLocalResourcepackFiles(instance.name, paths);
	}

	let subtab = $state<'manage' | 'download'>('manage');

	// ── Gestionar ──────────────────────────────────────────────────────
	let installed = $state<InstalledModInfo[]>([]);
	let manageSelectedCategories = $state<Set<string>>(new Set());
	let manageCategoriesOpen = $state(false);
	let manageCategoryDropdownEl = $state<HTMLDivElement | undefined>(undefined);

	// Solo las categorías que de verdad aparecen entre lo instalado — a
	// diferencia de Descargar, acá no tiene sentido ofrecer las ~19
	// categorías completas de Modrinth cuando el mod instalado puede ser
	// de solo 2 o 3 distintas.
	const manageAvailableCategories = $derived(
		[...new Set(installed.flatMap((i) => i.categories))].sort()
	);

	let installedQuery = $state('');
	const installedFiltered = $derived.by(() => {
		const query = installedQuery.trim().toLowerCase();
		return installed.filter(
			(item) =>
				(!query ||
					(item.title ?? '').toLowerCase().includes(query) ||
					item.filename.toLowerCase().includes(query)) &&
				(!manageSelectedCategories.size ||
					item.categories.some((category) => manageSelectedCategories.has(category)))
		);
	});

	function toggleManageCategory(cat: string) {
		const next = new Set(manageSelectedCategories);
		if (next.has(cat)) next.delete(cat);
		else next.add(cat);
		manageSelectedCategories = next;
		selected = new Set();
	}

	let selected = $state<Set<string>>(new Set());
	let updates = $state<ModUpdateAvailable[]>([]);
	let duplicateGroups = $state<string[][]>([]);
	let updateMsg = $state<string | null>(null);
	let checkingUpdates = $state(false);
	let updatingAll = $state(false);
	let addingLocal = $state(false);
	let removingSelected = $state(false);
	let manageError = $state<string | null>(null);
	let rollbackInfo = $state<ModRollbackInfo | null>(null);
	let rollingBack = $state(false);
	let cleaningDuplicates = $state(false);
	let togglingFile = $state<string | null>(null);
	// Desactivar sin borrar solo existe para lo que se carga desde un .jar
	// suelto: mods de cliente y plugins de servidor.
	const supportsToggle = $derived(kind === 'mod' || kind === 'plugin');
	let changelogFor = $state<string | null>(null);
	let changelogText = $state<string | null>(null);
	let loadingChangelog = $state(false);

	let refreshToken = 0;
	async function refreshInstalled() {
		const token = ++refreshToken;
		const freshInstalled = await apiInstalledInfo();
		if (token !== refreshToken) return; // una llamada más nueva ya ganó
		installed = freshInstalled;
		const stillThere = new Set(installed.map((i) => i.filename));
		selected = new Set([...selected].filter((f) => stillThere.has(f)));
		if (kind === 'mod') {
			try {
				const freshUpdates = await checkModUpdates(instance.name);
				if (token === refreshToken) updates = freshUpdates;
			} catch {
				if (token === refreshToken) updates = [];
			}
			try {
				const freshDupes = await findDuplicateMods(instance.name);
				if (token === refreshToken) duplicateGroups = freshDupes;
			} catch {
				if (token === refreshToken) duplicateGroups = [];
			}
			try {
				const freshRollback = await getModRollbackInfo(instance.name);
				if (token === refreshToken) rollbackInfo = freshRollback;
			} catch {
				if (token === refreshToken) rollbackInfo = null;
			}
		}
	}

	$effect(() => {
		void instance.name;
		void kind;
		void refreshSignal;
		manageSelectedCategories = new Set();
		refreshInstalled();
	});

	function toggleSelect(filename: string) {
		const next = new Set(selected);
		if (next.has(filename)) next.delete(filename);
		else next.add(filename);
		selected = next;
	}

	function toggleSelectAll() {
		selected =
			selected.size === installedFiltered.length
				? new Set()
				: new Set(installedFiltered.map((i) => i.filename));
	}

	async function handleRemoveSelected() {
		if (selected.size === 0) return;
		removingSelected = true;
		manageError = null;
		// Antes esto era un `for...of` que cortaba entero en el primer error
		// — si el tercero de cinco fallaba, ni se refrescaba la lista ni se
		// soltaba la selección, dejando la UI mostrando como "instalados y
		// seleccionados" un par de archivos que ya se habían borrado de
		// verdad. Ahora se intenta con todos, se refresca siempre, y solo
		// quedan seleccionados los que de verdad fallaron (para reintentar).
		const targets = [...selected];
		const results = await Promise.allSettled(targets.map((filename) => apiRemove(filename)));
		const failed = targets.filter((_, i) => results[i].status === 'rejected');
		selected = new Set(failed);
		if (failed.length > 0) {
			manageError = t('contentManager.removeFailedPartial', {
				failed: failed.length,
				total: targets.length,
				names: failed.join(', ')
			});
		}
		await refreshInstalled();
		removingSelected = false;
	}

	async function handleCheckUpdatesSelected() {
		checkingUpdates = true;
		updateMsg = null;
		manageError = null;
		try {
			const fresh = await checkModUpdates(instance.name);
			updates = fresh;
			const relevant = selected.size > 0 ? fresh.filter((u) => selected.has(u.filename)) : fresh;
			updateMsg = relevant.length === 0 ? t('contentManager.allUpToDate') : null;
		} catch (e) {
			manageError = String(e);
		} finally {
			checkingUpdates = false;
		}
	}

	async function handleUpdateAll() {
		updatingAll = true;
		manageError = null;
		try {
			await updateAllMods(instance.name);
			await refreshInstalled();
		} catch (e) {
			manageError = String(e);
		} finally {
			updatingAll = false;
		}
	}

	async function handleCleanDuplicates() {
		cleaningDuplicates = true;
		manageError = null;
		updateMsg = null;
		try {
			const removed = await removeDuplicateMods(instance.name);
			updateMsg = t('contentManager.duplicatesCleaned', { count: removed });
			await refreshInstalled();
		} catch (e) {
			manageError = String(e);
		} finally {
			cleaningDuplicates = false;
		}
	}

	async function handleToggleEnabled(item: InstalledModInfo) {
		togglingFile = item.filename;
		manageError = null;
		try {
			if (kind === 'plugin') await setPluginEnabled(instance.name, item.filename, item.disabled);
			else await setModEnabled(instance.name, item.filename, item.disabled);
			await refreshInstalled();
		} catch (e) {
			manageError = String(e);
		} finally {
			togglingFile = null;
		}
	}

	async function handleRollback() {
		rollingBack = true;
		manageError = null;
		updateMsg = null;
		try {
			const restored = await rollbackModUpdate(instance.name);
			updateMsg = t('contentManager.rolledBack', { count: restored });
			await refreshInstalled();
		} catch (e) {
			manageError = String(e);
		} finally {
			rollingBack = false;
		}
	}

	async function handleRemoveOne(filename: string) {
		manageError = null;
		try {
			await apiRemove(filename);
			await refreshInstalled();
		} catch (e) {
			manageError = String(e);
		}
	}

	let changelogToken = 0;
	async function toggleChangelog(update: ModUpdateAvailable) {
		if (changelogFor === update.new_version_id) {
			changelogFor = null;
			changelogText = null;
			return;
		}
		changelogFor = update.new_version_id;
		changelogText = null;
		loadingChangelog = true;
		const token = ++changelogToken;
		try {
			const text =
				(await getModVersionChangelog(update.new_version_id)) ||
				t('contentManager.noChangelogNotes');
			if (token === changelogToken) changelogText = text;
		} catch (e) {
			if (token === changelogToken)
				changelogText = t('contentManager.changelogLoadFailed', { error: String(e) });
		} finally {
			if (token === changelogToken) loadingChangelog = false;
		}
	}

	async function handleAddLocal() {
		addingLocal = true;
		manageError = null;
		try {
			const paths = await pickContentFiles(EXTENSION[kind], FILTER_LABEL[kind]);
			if (paths.length === 0) return;
			const added = await apiAddLocal(paths);
			await refreshInstalled();
			// El backend sigue de largo con lo que sí puede copiar — si algo
			// no matcheaba la extensión esperada o falló al copiar, antes no
			// había ningún aviso de que faltó algo de lo elegido.
			if (added < paths.length) {
				manageError = t('contentManager.partialLocalAdd', { added, total: paths.length });
			}
		} catch (e) {
			manageError = String(e);
		} finally {
			addingLocal = false;
		}
	}

	// ── Descargar ──────────────────────────────────────────────────────
	// Búsqueda/paginación/orden/instalación vive en el composable
	// compartido (ver contentExplorer.svelte.ts) — la vista amplia
	// (ContentExplorerView.svelte) usa exactamente el mismo, así no hay
	// dos implementaciones de la misma lógica de búsqueda.
	const explorer = createContentExplorer(() => ({ instance, kind }));
	let categoriesOpen = $state(false);
	let categoryDropdownEl = $state<HTMLDivElement | undefined>(undefined);

	function handleWindowClick(e: MouseEvent) {
		if (categoriesOpen && categoryDropdownEl && !categoryDropdownEl.contains(e.target as Node)) {
			categoriesOpen = false;
		}
		if (
			manageCategoriesOpen &&
			manageCategoryDropdownEl &&
			!manageCategoryDropdownEl.contains(e.target as Node)
		) {
			manageCategoriesOpen = false;
		}
	}

	// Modrinth usa slugs kebab-case como valor real del filtro (ej.
	// "game-mechanics") — esto solo arma la etiqueta legible para mostrar.
	function categoryLabel(cat: string): string {
		const words = cat.split('-');
		return words.map((w) => w[0].toUpperCase() + w.slice(1)).join(' ');
	}

	// Solo busca mientras la pestaña Descargar está abierta (no gasta red
	// de fondo si el usuario nunca la abre) — se dispara igual con query
	// vacío, es lo que trae el listado "populares" por defecto.
	$effect(() => {
		if (subtab !== 'download') return;
		void instance.name;
		void kind;
		untrack(() => explorer.resetForNewContext());
	});

	const installedProjectIds = $derived(
		new Set(installed.map((i) => i.project_id).filter((p): p is string => !!p))
	);

	async function handleInstall(projectId: string, versionId?: string) {
		if (!versionId && installedProjectIds.has(projectId)) return;
		await explorer.install(projectId, versionId, refreshInstalled);
	}
</script>

<svelte:window onclick={handleWindowClick} />

<div class="content-manager">
	<div class="subtabs">
		<button
			data-pixel-control
			type="button"
			class="subtab"
			class:active={subtab === 'manage'}
			onclick={() => (subtab = 'manage')}
		>
			{t('contentManager.manageTab')}
			{#if installed.length > 0}<span class="count">{installed.length}</span>{/if}
		</button>
		<button
			data-pixel-control
			type="button"
			class="subtab"
			class:active={subtab === 'download'}
			onclick={() => (subtab = 'download')}
		>
			{t('contentManager.downloadTab')}
		</button>
		{#if subtab === 'manage'}
			<div class="search-row installed-search" data-search-control>
				<Search size={14} class="search-icon" />
				<input
					type="search"
					value={installedQuery}
					oninput={(e) => {
						installedQuery = e.currentTarget.value;
						selected = new Set();
					}}
					aria-label={tr('Buscar instalados', 'Search installed')}
					placeholder={tr('Buscar instalados…', 'Search installed…')}
				/>
			</div>
		{/if}
	</div>

	{#if subtab === 'manage'}
		{#if manageAvailableCategories.length > 1}
			<div class="category-dropdown" bind:this={manageCategoryDropdownEl}>
				<button
					data-pixel-control
					type="button"
					class="category-trigger"
					class:active={manageSelectedCategories.size > 0}
					onclick={() => (manageCategoriesOpen = !manageCategoriesOpen)}
				>
					{t('contentManager.categories')}{manageSelectedCategories.size > 0
						? ` (${manageSelectedCategories.size})`
						: ''}
					<ChevronDown size={13} />
				</button>
				{#if manageCategoriesOpen}
					<div class="category-panel">
						{#each manageAvailableCategories as cat (cat)}
							<button
								data-pixel-control
								type="button"
								class="category-option"
								class:active={manageSelectedCategories.has(cat)}
								onclick={() => toggleManageCategory(cat)}
							>
								{#if manageSelectedCategories.has(cat)}<Check size={12} />{:else}<span
										class="option-spacer"
									></span>{/if}
								{categoryLabel(cat)}
							</button>
						{/each}
					</div>
				{/if}
			</div>
		{/if}
		<div class="manage-toolbar">
			<button
				data-pixel-control
				type="button"
				class="tool-btn"
				onclick={toggleSelectAll}
				disabled={installedFiltered.length === 0}
			>
				{selected.size === installedFiltered.length && installedFiltered.length > 0
					? t('contentManager.selectNone')
					: t('contentManager.selectAll')}
			</button>
			<button
				data-pixel-control
				type="button"
				class="tool-btn"
				disabled={addingLocal}
				onclick={handleAddLocal}
			>
				{#if addingLocal}<Loader2 size={13} class="spin" />{:else}<Upload size={13} />{/if}
				{t('contentManager.addByFile')}
			</button>
			{#if kind === 'mod'}
				<button
					data-pixel-control
					type="button"
					class="tool-btn"
					disabled={checkingUpdates}
					onclick={handleCheckUpdatesSelected}
				>
					{#if checkingUpdates}<Loader2 size={13} class="spin" />{:else}<RefreshCw size={13} />{/if}
					{t('contentManager.checkUpdates')}{selected.size > 0 ? ` (${selected.size})` : ''}
				</button>
			{/if}
			<button
				data-pixel-control="danger"
				type="button"
				class="tool-btn danger"
				disabled={selected.size === 0 || removingSelected}
				onclick={handleRemoveSelected}
			>
				{#if removingSelected}<Loader2 size={13} class="spin" />{:else}<Trash2 size={13} />{/if}
				{t('contentManager.remove')}{selected.size > 0 ? ` (${selected.size})` : ''}
			</button>
		</div>
		{#if updateMsg}<p class="hint">{updateMsg}</p>{/if}
		{#if manageError}<p class="error">{manageError}</p>{/if}

		{#if duplicateGroups.length > 0}
			<div class="duplicate-warning">
				<AlertTriangle size={13} />
				<span>
					{duplicateGroups.length === 1
						? t('contentManager.duplicateOne')
						: t('contentManager.duplicateMany', { count: duplicateGroups.length })}
					{t('contentManager.duplicateWarning', {
						list: duplicateGroups.map((g) => g.join(' + ')).join(' · ')
					})}
				</span>
				<button
					type="button"
					class="dup-action"
					disabled={cleaningDuplicates}
					onclick={handleCleanDuplicates}
				>
					{#if cleaningDuplicates}<Loader2 size={12} class="spin" />{:else}<Eraser size={12} />{/if}
					{t('contentManager.cleanDuplicates')}
				</button>
			</div>
		{/if}

		{#if kind === 'mod' && rollbackInfo}
			<button
				type="button"
				class="update-all-btn rollback-btn"
				disabled={rollingBack}
				title={t('contentManager.rollbackHint')}
				onclick={handleRollback}
			>
				{#if rollingBack}<Loader2 size={12} class="spin" />{:else}<Undo2 size={12} />{/if}
				{t('contentManager.rollbackButton', { count: rollbackInfo.count })}
			</button>
		{/if}

		{#if updates.length > 0}
			<button type="button" class="update-all-btn" disabled={updatingAll} onclick={handleUpdateAll}>
				{#if updatingAll}<Loader2 size={12} class="spin" />{:else}<RefreshCw size={12} />{/if}
				{t('contentManager.updateAll')} ({updates.length})
			</button>
		{/if}

		{#if installed.length === 0}
			<p class="hint">{t('contentManager.notInstalledYet', { kind: SINGULAR_NOUN[kind] })}</p>
		{:else if installedFiltered.length === 0}
			<p class="hint">{t('contentManager.noneMatchCategories', { kind: SINGULAR_NOUN[kind] })}</p>
		{:else}
			<div class="installed">
				{#each installedFiltered as item (item.filename)}
					{@const update = updates.find((u) => u.filename === item.filename)}
					<div class="installed-row" class:disabled={item.disabled}>
						<button
							type="button"
							class="checkbox"
							class:checked={selected.has(item.filename)}
							onclick={() => toggleSelect(item.filename)}
							aria-label={t('contentManager.select')}
						>
							{#if selected.has(item.filename)}<Check size={11} />{/if}
						</button>
						{#if item.icon_url}
							<img class="installed-icon" src={item.icon_url} alt="" />
						{:else}
							<div class="installed-icon installed-icon-fallback"></div>
						{/if}
						<span class="filename">{item.title ?? item.filename}</span>
						{#if item.disabled}<span class="disabled-tag">{t('contentManager.disabledTag')}</span
							>{/if}
						{#if update}
							<button
								type="button"
								class="changelog-toggle"
								onclick={() => toggleChangelog(update)}
							>
								<FileText size={11} />
								{t('contentManager.changelogButton')}
							</button>
						{/if}
						{#if supportsToggle}
							<button
								data-pixel-control
								type="button"
								class="icon-btn toggle-btn"
								class:off={item.disabled}
								disabled={togglingFile === item.filename}
								onclick={() => handleToggleEnabled(item)}
								title={item.disabled ? t('contentManager.enable') : t('contentManager.disable')}
								aria-label={item.disabled
									? t('contentManager.enable')
									: t('contentManager.disable')}
							>
								<Power size={13} />
							</button>
						{/if}
						<button
							data-pixel-control
							type="button"
							class="icon-btn"
							onclick={() => handleRemoveOne(item.filename)}
							aria-label={t('contentManager.remove')}
						>
							<Trash2 size={13} />
						</button>
					</div>
					{#if update && changelogFor === update.new_version_id}
						<div class="changelog-box">
							{#if loadingChangelog}<Loader2 size={13} class="spin" />{:else}<p>
									{changelogText}
								</p>{/if}
						</div>
					{/if}
				{/each}
			</div>
		{/if}
	{:else if explorer.detailProjectId}
		<ProjectDetailView
			{kind}
			projectId={explorer.detailProjectId}
			hit={explorer.detailHit}
			detail={explorer.detail}
			loading={explorer.detailLoading}
			error={explorer.detailError}
			onBack={() => explorer.closeDetail()}
			onInstall={(versionId) => handleInstall(explorer.detailProjectId!, versionId)}
			installing={!!explorer.detailProjectId &&
				explorer.pendingIds.includes(explorer.detailProjectId)}
			installed={installedProjectIds.has(explorer.detailProjectId)}
			loadVersions={(id) => explorer.getVersionsFor(id)}
		/>
	{:else}
		<div class="download-toolbar">
			<div class="category-dropdown" bind:this={categoryDropdownEl}>
				<button
					data-pixel-control
					type="button"
					class="category-trigger"
					class:active={explorer.selectedCategories.size > 0}
					onclick={() => (categoriesOpen = !categoriesOpen)}
				>
					{t('contentManager.categories')}{explorer.selectedCategories.size > 0
						? ` (${explorer.selectedCategories.size})`
						: ''}
					<ChevronDown size={13} />
				</button>
				{#if categoriesOpen}
					<div class="category-panel">
						{#each CATEGORIES[kind] as cat (cat)}
							<button
								data-pixel-control
								type="button"
								class="category-option"
								class:active={explorer.selectedCategories.has(cat)}
								onclick={() => explorer.toggleCategory(cat)}
							>
								{#if explorer.selectedCategories.has(cat)}<Check size={12} />{:else}<span
										class="option-spacer"
									></span>{/if}
								{categoryLabel(cat)}
							</button>
						{/each}
						{#if explorer.selectedCategories.size > 0}
							<button
								data-pixel-control
								type="button"
								class="category-option clear"
								onclick={() => explorer.clearCategories()}
							>
								{t('contentManager.clearCategories')}
							</button>
						{/if}
					</div>
				{/if}
			</div>
			<SortSelect
				value={explorer.sortIndex}
				hasQuery={explorer.hasQuery}
				disabled={explorer.loading}
				onchange={(v) => explorer.setSort(v)}
			/>
			<button
				data-pixel-control
				type="button"
				class="explore-wide-btn"
				onclick={() => openContentExplorer({ instance, kind })}
			>
				<Maximize2 size={13} />
				{t('contentManager.exploreWide')}
			</button>
		</div>

		<div class="search-row" data-search-control>
			{#if explorer.loading}
				<Loader2 size={14} class="spin search-icon" />
			{:else}
				<Search size={14} class="search-icon" />
			{/if}
			<input
				type="text"
				value={explorer.query}
				oninput={(e) => explorer.setQuery((e.target as HTMLInputElement).value)}
				aria-label={t('contentManager.searchPlaceholder', { noun: NOUN[kind] })}
				placeholder={t('contentManager.searchPlaceholder', { noun: NOUN[kind] })}
			/>
		</div>

		{#if explorer.errorKind}
			<p class="error">
				{t(errorMessageKey(explorer.errorKind))}
				<button
					data-pixel-control
					type="button"
					class="retry-btn"
					onclick={() => explorer.setQuery(explorer.query)}
				>
					{t('contentManager.retry')}
				</button>
			</p>
		{/if}

		{#if kind === 'mod' && !explorer.hasQuery && favoriteMods.length > 0}
			<div class="results">
				<span class="section-label">{t('contentManager.favorites')}</span>
				{#each favoriteMods as mod (mod.projectId)}
					<div class="mod-card anim-fade-in">
						{#if mod.iconUrl}<img src={mod.iconUrl} alt={mod.title} />{:else}<div
								class="mod-icon-fallback"
							></div>{/if}
						<div class="mod-info">
							<span class="mod-title">{mod.title}</span>
						</div>
						<button
							data-pixel-control="primary"
							type="button"
							class="install-btn"
							disabled={explorer.installingId === mod.projectId}
							onclick={() => handleInstall(mod.projectId)}
						>
							{#if explorer.installingId === mod.projectId}<Loader2
									size={14}
									class="spin"
								/>{:else}<Download size={14} />{/if}
						</button>
					</div>
				{/each}
			</div>
		{/if}

		{#if !explorer.loading && !explorer.errorKind && explorer.results.length === 0}
			<p class="hint">{t('contentManager.noResults')}</p>
		{:else}
			<div class="results">
				{#if explorer.results.length > 0}<span class="section-label"
						>{t('contentManager.results')}</span
					>{/if}
				{#each explorer.results as item (item.project_id)}
					<div class="result-group">
						<ContentResultRow
							{item}
							installed={installedProjectIds.has(item.project_id)}
							installing={explorer.pendingIds.includes(item.project_id)}
							showFavorite={kind === 'mod'}
							isFavorite={isFavoriteMod(item.project_id)}
							versionsOpen={explorer.openVersionsFor === item.project_id}
							versionOptions={explorer.versionOptions}
							loadingVersions={explorer.loadingVersions}
							onInstall={(versionId) => handleInstall(item.project_id, versionId)}
							onToggleFavorite={() =>
								toggleFavoriteMod({
									projectId: item.project_id,
									title: item.title,
									iconUrl: item.icon_url
								})}
							onToggleVersions={() => explorer.toggleVersions(item.project_id)}
							onOpenDetail={() => explorer.openDetail(item.project_id, item)}
						/>
					</div>
				{/each}
			</div>
			{#if explorer.totalHits > explorer.limit}
				<Pagination
					offset={explorer.offset}
					limit={explorer.limit}
					totalHits={explorer.totalHits}
					loading={explorer.loading}
					onPrev={() => explorer.goToPrevPage()}
					onNext={() => explorer.goToNextPage()}
				/>
			{/if}
		{/if}
	{/if}
</div>

<style>
	.content-manager {
		display: flex;
		flex-direction: column;
		gap: 14px;
	}

	.subtabs {
		display: flex;
		gap: 6px;
		border-bottom: 1px solid var(--border);
		padding-bottom: 8px;
	}

	.subtab {
		display: flex;
		align-items: center;
		gap: 6px;
		padding: 6px 12px;
		border-radius: var(--border-radius-sm);
		border: none;
		background: transparent;
		color: var(--text-muted);
		font-size: 0.8rem;
		font-weight: 700;
		cursor: pointer;
	}

	.subtab.active {
		background: color-mix(in srgb, var(--accent) 14%, transparent);
		color: var(--accent);
	}

	.subtab .count {
		font-size: 0.65rem;
		opacity: 0.8;
	}

	.manage-toolbar {
		display: flex;
		flex-wrap: wrap;
		gap: 8px;
	}

	.tool-btn {
		display: flex;
		align-items: center;
		gap: 6px;
		padding: 6px 10px;
		border-radius: var(--border-radius-sm);
		border: 1px solid var(--border);
		background: var(--bg-input);
		color: var(--text-primary);
		font-size: 0.72rem;
		font-weight: 600;
		cursor: pointer;
	}

	.tool-btn:disabled {
		opacity: 0.6;
		cursor: not-allowed;
	}

	.tool-btn.danger:not(:disabled):hover {
		border-color: var(--color-error);
		color: var(--color-error);
	}

	.hint {
		color: var(--text-secondary);
		font-size: 0.78rem;
	}

	.error {
		color: var(--color-error);
		font-size: 0.78rem;
	}

	.section-label {
		display: block;
		font-size: 0.68rem;
		font-weight: 700;
		letter-spacing: 0.5px;
		text-transform: uppercase;
		color: var(--text-muted);
		margin-bottom: 6px;
	}

	.duplicate-warning {
		display: flex;
		align-items: flex-start;
		gap: 8px;
		padding: 10px 12px;
		border-radius: var(--border-radius-sm);
		border: 1px solid color-mix(in srgb, var(--color-error) 40%, var(--border));
		background: color-mix(in srgb, var(--color-error) 12%, var(--bg-input));
		color: var(--color-error);
		font-size: 0.74rem;
		line-height: 1.4;
	}

	.duplicate-warning :global(svg) {
		flex-shrink: 0;
		margin-top: 1px;
	}

	.duplicate-warning span {
		flex: 1;
	}

	.dup-action {
		display: flex;
		align-items: center;
		gap: 5px;
		flex-shrink: 0;
		padding: 4px 9px;
		border-radius: var(--border-radius-sm);
		border: 1px solid color-mix(in srgb, var(--color-error) 50%, var(--border));
		background: transparent;
		color: var(--color-error);
		font-size: 0.72rem;
		font-weight: 600;
		cursor: pointer;
	}

	.dup-action:hover:not(:disabled) {
		background: color-mix(in srgb, var(--color-error) 15%, transparent);
	}

	.dup-action:disabled {
		opacity: 0.6;
		cursor: default;
	}

	.update-all-btn {
		display: flex;
		align-items: center;
		gap: 5px;
		padding: 4px 9px;
		border-radius: var(--border-radius-sm);
		border: 1px solid var(--accent);
		background: color-mix(in srgb, var(--accent) 14%, var(--bg-input));
		color: var(--accent);
		font-size: 0.68rem;
		font-weight: 700;
		cursor: pointer;
		align-self: flex-start;
	}

	.update-all-btn:disabled {
		opacity: 0.6;
		cursor: not-allowed;
	}

	.checkbox {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 18px;
		height: 18px;
		flex-shrink: 0;
		border-radius: 4px;
		border: 1px solid var(--border);
		background: var(--bg-card);
		color: var(--accent);
		cursor: pointer;
		padding: 0;
	}

	.checkbox.checked {
		background: color-mix(in srgb, var(--accent) 20%, var(--bg-card));
		border-color: var(--accent);
	}

	.changelog-toggle {
		display: flex;
		align-items: center;
		gap: 4px;
		flex-shrink: 0;
		padding: 3px 7px;
		border-radius: var(--border-radius-sm);
		border: 1px solid var(--border);
		background: transparent;
		color: var(--text-muted);
		font-size: 0.64rem;
		cursor: pointer;
	}

	.changelog-box {
		padding: 8px 10px;
		margin: -2px 0 6px;
		border-radius: var(--border-radius-sm);
		background: var(--bg-card);
		border: 1px solid var(--border);
		font-size: 0.72rem;
		color: var(--text-secondary);
		white-space: pre-wrap;
		max-height: 140px;
		overflow-y: auto;
	}

	.installed-row {
		display: flex;
		align-items: center;
		gap: 8px;
		padding: 6px 10px;
		border-radius: var(--border-radius-sm);
		background: var(--bg-input);
		margin-bottom: 4px;
	}

	.installed-icon {
		width: 20px;
		height: 20px;
		border-radius: 4px;
		flex-shrink: 0;
		background: var(--bg-card);
		object-fit: cover;
	}

	.installed-icon-fallback {
		background: var(--bg-card);
		border: 1px solid var(--border);
	}

	.filename {
		flex: 1;
		min-width: 0;
		font-size: 0.76rem;
		color: var(--text-secondary);
		white-space: nowrap;
		overflow: hidden;
		text-overflow: ellipsis;
	}

	.icon-btn {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 22px;
		height: 22px;
		border-radius: var(--border-radius-sm);
		border: none;
		background: transparent;
		color: var(--text-muted);
		cursor: pointer;
	}

	.icon-btn:hover {
		color: var(--color-error);
	}

	.icon-btn.toggle-btn {
		color: var(--accent);
	}

	.icon-btn.toggle-btn:hover {
		color: var(--text-primary);
	}

	.icon-btn.toggle-btn.off {
		color: var(--text-muted);
	}

	.installed-row.disabled .filename,
	.installed-row.disabled .installed-icon {
		opacity: 0.45;
	}

	.disabled-tag {
		flex-shrink: 0;
		padding: 1px 6px;
		border-radius: 999px;
		border: 1px solid var(--border);
		color: var(--text-muted);
		font-size: 0.64rem;
		text-transform: uppercase;
		letter-spacing: 0.04em;
	}

	.category-dropdown {
		position: relative;
	}

	.category-trigger {
		display: flex;
		align-items: center;
		gap: 6px;
		padding: 5px 10px;
		border-radius: var(--border-radius-sm);
		border: 1px solid var(--border);
		background: var(--bg-input);
		color: var(--text-muted);
		font-size: 0.72rem;
		font-weight: 600;
		cursor: pointer;
	}

	.category-trigger.active {
		border-color: var(--accent);
		background: color-mix(in srgb, var(--accent) 16%, var(--bg-input));
		color: var(--accent);
	}

	.category-panel {
		position: absolute;
		top: calc(100% + 4px);
		left: 0;
		z-index: 20;
		display: grid;
		grid-template-columns: repeat(2, minmax(140px, 1fr));
		gap: 2px;
		max-height: 220px;
		overflow-y: auto;
		padding: 6px;
		border-radius: var(--border-radius-sm);
		border: 1px solid var(--border);
		background: var(--bg-card);
		box-shadow: 0 8px 24px rgba(0, 0, 0, 0.35);
	}

	.category-option {
		display: flex;
		align-items: center;
		gap: 6px;
		padding: 5px 8px;
		border-radius: var(--border-radius-sm);
		border: none;
		background: transparent;
		color: var(--text-secondary);
		font-size: 0.72rem;
		text-align: left;
		cursor: pointer;
		white-space: nowrap;
		overflow: hidden;
		text-overflow: ellipsis;
	}

	.category-option:hover {
		background: var(--bg-input);
	}

	.category-option.active {
		color: var(--accent);
		font-weight: 600;
	}

	.category-option :global(svg) {
		flex-shrink: 0;
		color: var(--accent);
	}

	.option-spacer {
		width: 12px;
		flex-shrink: 0;
	}

	.category-option.clear {
		justify-content: center;
		grid-column: 1 / -1;
		margin-top: 2px;
		border-top: 1px solid var(--border);
		border-radius: 0;
		color: var(--text-muted);
		font-weight: 600;
	}

	.download-toolbar {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 8px;
	}

	.download-toolbar :global(.tfl-field) {
		width: auto;
		min-width: 160px;
	}

	.explore-wide-btn {
		display: flex;
		align-items: center;
		gap: 6px;
		margin-left: auto;
		padding: 5px 10px;
		border-radius: var(--border-radius-sm);
		border: 1px solid var(--border);
		background: var(--bg-input);
		color: var(--text-secondary);
		font-size: 0.72rem;
		font-weight: 600;
		cursor: pointer;
	}

	.explore-wide-btn:hover {
		border-color: var(--accent);
		color: var(--accent);
	}

	.retry-btn {
		margin-left: 8px;
		padding: 2px 8px;
		border-radius: var(--border-radius-sm);
		border: 1px solid var(--color-error);
		background: transparent;
		color: var(--color-error);
		font-size: 0.68rem;
		font-weight: 600;
		cursor: pointer;
	}

	.search-row {
		position: relative;
		display: flex;
		align-items: center;
	}

	.search-row :global(.search-icon) {
		position: absolute;
		left: 12px;
		color: var(--text-muted);
		pointer-events: none;
	}

	.search-row input {
		width: 100%;
		padding: 9px 12px 9px 34px;
		border-radius: var(--border-radius-sm);
		border: 1px solid var(--border);
		background: var(--bg-input);
		color: var(--text-primary);
		font-size: 0.85rem;
	}

	.results {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(min(440px, 100%), 1fr));
		gap: 8px;
	}
	.results .section-label {
		grid-column: 1/-1;
	}
	.result-group {
		min-width: 0;
	}
	.subtabs .installed-search {
		width: min(42%, 390px);
		margin-left: auto;
		min-width: 0;
	}
	.manage-toolbar {
		flex-wrap: wrap;
	}
	:global(html[data-visual='pixel']) .results :global(.result-row) {
		border-radius: 0;
		clip-path: var(--pixel-cut);
		box-shadow:
			inset 0 1px var(--pixel-highlight),
			inset 0 -2px var(--pixel-shade);
	}

	.mod-card {
		display: flex;
		align-items: center;
		gap: 10px;
		padding: 10px;
		border-radius: var(--border-radius);
		border: 1px solid var(--border);
		background: var(--bg-card);
	}

	.mod-card img,
	.mod-icon-fallback {
		width: 36px;
		height: 36px;
		border-radius: var(--border-radius-sm);
		flex-shrink: 0;
		background: var(--bg-input);
	}

	.mod-info {
		flex: 1;
		min-width: 0;
	}

	.mod-title {
		font-size: 0.82rem;
		font-weight: 600;
	}

	.install-btn {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 32px;
		height: 32px;
		border-radius: var(--border-radius-sm);
		border: 1px solid var(--border);
		background: var(--bg-input);
		color: var(--text-primary);
		cursor: pointer;
		flex-shrink: 0;
	}

	.install-btn:disabled {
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
