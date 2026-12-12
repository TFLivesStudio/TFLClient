<script lang="ts">
	import {
		isSelectionInstance,
		instanceDisplayName,
		instanceEdition,
		selectionFallbackIcon
	} from '$lib/selection-identity';
	import ManagedClientPanel from './ManagedClientPanel.svelte';
	import { resolveBanner } from '$lib/visual/banners';
	import InstanceAppearance from '$lib/components/refresh/InstanceAppearance.svelte';
	import ServerDashboard from '$lib/components/refresh/ServerDashboard.svelte';
	import { acceptServerEula, exportServer } from '$lib/api/servers';
	import { invoke } from '$lib/api/invoke';
	import { openModal } from '$lib/state/uiState.svelte';
	import { tr } from '$lib/i18n/experience';
	import { experience } from '$lib/state/experience.svelte';
	import { instanceVisual } from '$lib/visual/preferences.svelte';

	import InstanceActivity from './InstanceActivity.svelte';
	import ServerProperties from './ServerProperties.svelte';
	import { vr } from '$lib/i18n/refresh';

	import { onMount, onDestroy } from 'svelte';
	import { convertFileSrc } from '@tauri-apps/api/core';
	import { writeText } from '@tauri-apps/plugin-clipboard-manager';
	import type { InstanceData, ServerConnectionInfo } from '$lib/types/types';
	import {
		launchInstance,
		deleteInstance,
		renameInstance,
		duplicateInstance,
		exportInstanceAsMrpack,
		verifyInstanceIntegrity,
		updateInstanceMemory,
		getRecommendedRamForInstance,
		openInstanceFolder,
		getInstanceMods,
		getInstanceIconPath,
		launchServer,
		stopServer,
		getServerConnectionInfo,
		playitIsLinked,
		playitStartClaim,
		playitPollClaim,
		playitOpenClaimUrl,
		createInstanceShortcut,
		patchSettings
	} from '$lib/api';
	import { gameSession } from '$lib/state/gameSession.svelte';
	import { serverSessions } from '$lib/state/serverSessions.svelte';
	import { appState } from '$lib/state/state.svelte';
	import { bumpInstanceIcon } from '$lib/state/instanceState.svelte';
	import { multiInstanceWarningKind } from '$lib/state/launch';
	import { t } from '$lib/i18n/index.svelte';
	import { verifySelectionIntegrity } from '$lib/api/tflSelection';
	import ModsPanel from './ModsPanel.svelte';
	import ShadersPanel from './ShadersPanel.svelte';
	import ModpacksPanel from './ModpacksPanel.svelte';
	import ResourcePacksPanel from './ResourcePacksPanel.svelte';
	import ScreenshotsPanel from './ScreenshotsPanel.svelte';
	import PluginsPanel from './PluginsPanel.svelte';
	import ServerWorlds from './ServerWorlds.svelte';
	import WorldBackups from './WorldBackups.svelte';
	import ServerFileManager from './ServerFileManager.svelte';
	import ServerConsole from './ServerConsole.svelte';
	import ConfirmDialog from '$lib/components/ui/ConfirmDialog.svelte';
	import InstanceIconPicker from './InstanceIconPicker.svelte';
	import {
		Play,
		Square,
		Loader2,
		Pencil,
		Trash2,
		Check,
		X,
		Package,
		Blocks,
		Clock,
		Timer,
		FolderOpen,
		Puzzle,
		ImagePlus,
		LayoutDashboard,
		Archive,
		Globe,
		Images,
		Layers,
		Terminal,
		Sparkles,
		Settings2,
		Boxes,
		Cpu,
		Ellipsis,
		ChevronRight,
		Copy,
		FileOutput,
		ShieldCheck,
		Rocket
	} from 'lucide-svelte';

	type TabKey =
		| 'details'
		| 'settings'
		| 'mods'
		| 'shaders'
		| 'resourcepacks'
		| 'modpacks'
		| 'screenshots'
		| 'plugins'
		| 'worlds'
		| 'files'
		| 'console'
		| 'backups';

	let {
		instance,
		onChanged,
		initialTab
	}: {
		instance: InstanceData;
		onChanged: (instance: InstanceData | null) => void;
		/** Pestaña con la que abrir — la usa el menú contextual de la barra
		 * lateral ("Ir a Mods" salta directo en vez de abrir en Detalles).
		 * String suelto (no `TabKey`) porque lo pasa +page.svelte, que no
		 * tiene ese tipo interno — se valida acá nomás. */
		initialTab?: string;
	} = $props();

	let launching = $state(false);
	let showTools = $state(false);
	// Ya no bloquea abrir esta instancia si hay OTRA corriendo — antes el
	// launcher permitía una sola a la vez, ahora se avisa (con "no volver a
	// preguntarme" opcional) y se deja seguir si el usuario confirma. Ver
	// `handlePlay`/`multiInstanceWarningKind` más abajo.
	const otherRunning = $derived(gameSession.running.filter((r) => r.name !== instance.name));
	const isServer = $derived(!!instance.server_type);
	const managed = $derived(isSelectionInstance(instance));
	const supportsPlugins = $derived(
		instance.server_type === 'paper' || instance.server_type === 'purpur'
	);
	const preparation = $derived(instance.preparation ?? null);
	const advanced = $derived(experience.mode === 'advanced');
	const shaderCompatible = $derived(!managed || instance.selection?.shader_support === true);
	const banner = $derived(
		resolveBanner(instance.mc_version, instanceVisual(instance.uuid).artwork)
	);
	const serverRunning = $derived(serverSessions.running.has(instance.name));
	let error = $state<string | null>(null);
	const availableTabs = $derived([
		{ id: 'details', label: tr('Resumen', 'Overview'), icon: LayoutDashboard },
		{ id: 'mods', label: t('instanceDetail.tabs.mods'), icon: Puzzle, hidden: isServer || managed },
		{
			id: 'resourcepacks',
			label: t('instanceDetail.tabs.resourcePacks'),
			icon: Layers,
			hidden: isServer
		},
		{
			id: 'shaders',
			label: t('instanceDetail.tabs.shaders'),
			icon: Sparkles,
			hidden: isServer || !shaderCompatible
		},
		{
			id: 'modpacks',
			label: t('instanceDetail.tabs.modpacks'),
			icon: Boxes,
			hidden: isServer || managed
		},
		{ id: 'worlds', label: t('serverInstance.tabWorlds'), icon: Globe },
		{
			id: 'screenshots',
			label: t('instanceDetail.tabs.screenshots'),
			icon: Images,
			hidden: isServer
		},
		{ id: 'backups', label: tr('Copias', 'Backups'), icon: Archive },
		{
			id: 'console',
			label: isServer ? t('serverInstance.tabConsole') : tr('Registro', 'Logs'),
			icon: Terminal
		},
		{
			id: 'plugins',
			label: t('serverInstance.tabPlugins'),
			icon: Puzzle,
			hidden: !supportsPlugins || managed
		},
		{
			id: 'files',
			label: t('serverInstance.tabFiles'),
			icon: FolderOpen,
			hidden: !isServer || managed
		},
		{ id: 'settings', label: tr('Configuración', 'Settings'), icon: Settings2 }
	] as const);
	const tabs = $derived(availableTabs.filter((item) => !('hidden' in item && item.hidden)));
	let tab = $state<TabKey>('details');
	let content: HTMLDivElement;
	let fileEditor = $state<ReturnType<typeof ServerFileManager>>();
	let propertyEditor = $state<ReturnType<typeof ServerProperties>>();
	onMount(() => {
		tab = tabs.find((item) => item.id === initialTab)?.id ?? 'details';
	});
	$effect(() => {
		if (!tabs.some((item) => item.id === tab)) tab = 'details';
	});
	function changeTab(next: TabKey) {
		if (next !== tab && (fileEditor?.canLeave() === false || propertyEditor?.canLeave() === false))
			return;
		tab = next;
		showTools = false;
		content.scrollTop = 0;
	}
	let showDeleteConfirm = $state(false);
	let editingName = $state(false);
	let nameDraft = $derived(instance.name);
	let ramRecommended = $state<number | null>(null);
	let modCount = $state<number | null>(null);
	let iconUrl = $state<string | null>(null);
	let showIconPicker = $state(false);

	async function loadIcon() {
		const path = await getInstanceIconPath(instance.name);
		// El ícono siempre se guarda como "icon.png" — el path no cambia
		// aunque el CONTENIDO sí (subir uno nuevo, elegir otro preset), así
		// que el WebView lo sirve cacheado y no se ve el cambio. Cache-bust
		// con un timestamp en el query string.
		iconUrl = path ? `${convertFileSrc(path)}?t=${Date.now()}` : null;
	}

	onMount(() => {
		loadRamHint();
		loadModCount();
		loadIcon();
		if (instance.server_type) {
			loadConnectionInfo();
			playitIsLinked().then((v) => (playitLinked = v));
		}
	});
	onDestroy(() => stopPlayitPolling());

	let connectionInfo = $state<ServerConnectionInfo | null>(null);
	let copiedConnection = $state(false);
	async function loadConnectionInfo() {
		try {
			connectionInfo = await getServerConnectionInfo(instance.name);
		} catch {
			// sin IP local disponible (ej. sin red) — se oculta la sección
		}
	}
	function bestConnectionAddress(): string | null {
		if (!connectionInfo) return null;
		if (connectionInfo.tunnel_address) return connectionInfo.tunnel_address;
		if (connectionInfo.public_ip) return `${connectionInfo.public_ip}:${connectionInfo.port}`;
		if (connectionInfo.local_ip) return `${connectionInfo.local_ip}:${connectionInfo.port}`;
		return null;
	}
	async function copyConnectionAddress() {
		const address = bestConnectionAddress();
		if (!address) return;
		await writeText(address);
		copiedConnection = true;
		setTimeout(() => (copiedConnection = false), 1500);
	}

	// playit.gg — vinculación opcional, una sola vez. Con esto vinculado la
	// dirección de conexión anda siempre, sin depender de UPnP ni del router.
	let playitLinked = $state<boolean | null>(null);
	let playitLinking = $state(false);
	let playitPollTimer: ReturnType<typeof setInterval> | undefined;
	function stopPlayitPolling() {
		if (playitPollTimer) clearInterval(playitPollTimer);
		playitPollTimer = undefined;
	}
	async function startPlayitLink() {
		playitLinking = true;
		const claim = await playitStartClaim();
		await playitOpenClaimUrl(claim.code);
		stopPlayitPolling();
		playitPollTimer = setInterval(async () => {
			const status = await playitPollClaim(claim.code).catch(() => 'error');
			if (status === 'accepted') {
				stopPlayitPolling();
				playitLinking = false;
				playitLinked = true;
				if (serverRunning) loadConnectionInfo();
			} else if (status === 'rejected' || status === 'error') {
				stopPlayitPolling();
				playitLinking = false;
			}
		}, 2000);
	}

	// server.properties (con el puerto real) recién existe después del
	// primer arranque — se refresca la info de conexión apenas el server
	// pasa a estar corriendo, así el puerto que se muestra es el real y no
	// el default de 25565 asumido antes de que exista el archivo.
	let wasServerRunning = $state(false);
	$effect(() => {
		if (serverRunning && !wasServerRunning) loadConnectionInfo();
		wasServerRunning = serverRunning;
	});

	const SERVER_META: Record<string, { label: string; color: string }> = {
		vanilla: { label: 'Vanilla', color: 'var(--loader-vanilla)' },
		paper: { label: 'Paper', color: '#3b82f6' },
		purpur: { label: 'Purpur', color: '#8b5cf6' }
	};
	const serverMeta = $derived(instance.server_type ? SERVER_META[instance.server_type] : null);

	const LOADER_META: Record<string, { label: string; color: string }> = {
		vanilla: { label: 'Vanilla', color: 'var(--loader-vanilla)' },
		fabric: { label: 'Fabric', color: 'var(--loader-fabric)' },
		forge: { label: 'Forge', color: 'var(--loader-forge)' },
		neoforge: { label: 'NeoForge', color: 'var(--loader-neoforge)' },
		quilt: { label: 'Quilt', color: 'var(--loader-quilt)' },
		'ornithe-gen2': { label: 'Ornithe Gen2', color: 'var(--loader-ornithe-gen2)' }
	};
	// Instancia con loader sin entrada en LOADER_META/SERVER_META (no debería
	// pasar — ver test abajo — pero si pasa, undefined.color tiraba abajo
	// TODO el render de InstanceDetail: el panel quedaba trabado mostrando
	// la instancia anterior, porque Svelte nunca llegaba a montar la nueva.
	const loaderMeta = $derived(
		serverMeta ?? LOADER_META[instance.loader] ?? { label: instance.loader, color: '#8a8f98' }
	);

	const playTimeLabel = $derived.by(() => {
		const secs = instance.play_time_secs ?? 0;
		if (secs < 60) return null;
		const h = Math.floor(secs / 3600);
		const m = Math.floor((secs % 3600) / 60);
		return h > 0
			? t('instanceDetail.playTimeHours', { h, m })
			: t('instanceDetail.playTimeMinutes', { m });
	});

	const lastPlayedLabel = $derived.by(() => {
		if (!instance.last_played) return t('instanceDetail.neverPlayed');
		const diffMs = Date.now() - instance.last_played * 1000;
		const days = Math.floor(diffMs / 86_400_000);
		if (days <= 0) return t('instanceDetail.playedToday');
		if (days === 1) return t('instanceDetail.playedYesterday');
		return t('instanceDetail.playedDaysAgo', { days });
	});

	let showMultiInstanceConfirm = $state(false);
	let multiInstanceDontAskAgain = $state(false);

	async function handlePlay() {
		const kind = multiInstanceWarningKind(otherRunning, appState.currentUser?.uuid);
		if (kind && appState.settings?.multi_instance_warning_dismissed !== true) {
			showMultiInstanceConfirm = true;
			return;
		}
		await doLaunch();
	}

	async function confirmMultiInstance() {
		showMultiInstanceConfirm = false;
		if (multiInstanceDontAskAgain && appState.settings) {
			try {
				await patchSettings({ multi_instance_warning_dismissed: true });
				appState.settings.multi_instance_warning_dismissed = true;
			} catch {
				// si falla guardar la preferencia, no vale la pena bloquear el
				// lanzamiento por eso — se va a volver a preguntar la próxima.
			}
		}
		await doLaunch();
	}

	async function doLaunch() {
		launching = true;
		error = null;
		try {
			await launchInstance(instance.name);
		} catch (e) {
			error = String(e);
		} finally {
			launching = false;
		}
	}

	let serverToggling = $state(false);
	let showEula = $state(false);
	let backingUp = $state(false);
	let backupPath = $state('');
	async function backupInstance() {
		error = null;
		backupPath = '';
		backingUp = true;
		try {
			backupPath = await invoke<string>('backup_instance', { name: instance.name });
		} catch (e) {
			error = String(e);
		} finally {
			backingUp = false;
		}
	}
	async function acceptEula() {
		showEula = false;
		try {
			await acceptServerEula(instance.name);
			await handleServerToggle();
		} catch (e) {
			error = String(e);
		}
	}
	async function handleServerToggle() {
		if (preparation) {
			openModal('activities');
			return;
		}
		serverToggling = true;
		error = null;
		try {
			if (serverRunning) await stopServer(instance.name);
			else await launchServer(instance.name);
		} catch (e) {
			if (String(e).includes('EULA_REQUIRED')) showEula = true;
			else error = String(e);
		} finally {
			serverToggling = false;
		}
	}

	async function confirmRename() {
		const trimmed = nameDraft.trim();
		if (!trimmed || trimmed === instance.name) {
			editingName = false;
			nameDraft = instance.name;
			return;
		}
		try {
			const updated = await renameInstance(instance.name, trimmed);
			editingName = false;
			onChanged(updated);
		} catch (e) {
			error = String(e);
		}
	}

	async function handleDelete() {
		showDeleteConfirm = false;
		try {
			await deleteInstance(instance.name);
			onChanged(null);
		} catch (e) {
			error = String(e);
		}
	}

	async function loadRamHint() {
		if (ramRecommended !== null) return;
		try {
			const r = await getRecommendedRamForInstance(instance.name);
			ramRecommended = r.recommended_max_mb;
		} catch {
			// silencioso — solo es una sugerencia
		}
	}

	let duplicating = $state(false);
	async function handleDuplicate() {
		duplicating = true;
		error = null;
		try {
			const copy = await duplicateInstance(instance.name);
			onChanged(copy);
		} catch (e) {
			error = String(e);
		} finally {
			duplicating = false;
		}
	}

	let exporting = $state(false);
	let exportedPath = $state<string | null>(null);
	async function handleExport() {
		exporting = true;
		error = null;
		exportedPath = null;
		try {
			exportedPath = await (isServer
				? exportServer(instance.name)
				: exportInstanceAsMrpack(instance.name));
		} catch (e) {
			error = String(e);
		} finally {
			exporting = false;
		}
	}

	let verifying = $state(false);
	let integrityIssues = $state<string[] | null>(null);
	async function handleVerifyIntegrity() {
		verifying = true;
		error = null;
		integrityIssues = null;
		try {
			// Los clientes instalados desde TFL Selection no usan el tracking de mods
			// genérico (`verify_instance_integrity` mira manifiestos que esta
			// instancia nunca tiene) — tienen su propio lockfile firmado, así
			// que acá se verifica contra ese en vez de siempre devolver "sin
			// problemas" aunque falte algo.
			if (managed) {
				const report = await verifySelectionIntegrity(instance.name);
				integrityIssues = report.is_valid ? [] : ['Client repair required'];
			} else {
				integrityIssues = await verifyInstanceIntegrity(instance.name);
			}
		} catch (e) {
			error = String(e);
		} finally {
			verifying = false;
		}
	}

	async function loadModCount() {
		if (instance.loader === 'vanilla' || managed) return;
		try {
			modCount = (await getInstanceMods(instance.name)).length;
		} catch {
			modCount = 0;
		}
	}

	async function setMemory(min: number | null, max: number | null) {
		try {
			const updated = await updateInstanceMemory(instance.name, min, max);
			onChanged(updated);
		} catch (e) {
			error = String(e);
		}
	}

	async function handleOpenFolder() {
		try {
			await openInstanceFolder(instance.name);
		} catch (e) {
			error = String(e);
		}
	}

	let creatingShortcut = $state(false);
	let shortcutStatus = $state<string | null>(null);
	async function handleCreateShortcut() {
		creatingShortcut = true;
		try {
			await createInstanceShortcut(instance.name);
			shortcutStatus = t('instanceDetail.shortcutCreated');
		} catch (e) {
			error = String(e);
		} finally {
			creatingShortcut = false;
			setTimeout(() => (shortcutStatus = null), 3000);
		}
	}
</script>

<div class="instance-detail vr-tools" class:server-detail={isServer}>
	<div
		class="hero"
		class:with-art={!!banner.url}
		style={`--instance-art:url("${banner.url}");--instance-art-position:${banner.position}`}
	>
		<button
			type="button"
			class="hero-icon"
			data-instance-artwork={instance.uuid}
			style="--loader-color: {loaderMeta.color}"
			onclick={() => {
				if (!managed) showIconPicker = true;
			}}
			aria-label={t('instanceDetail.changeIcon')}
		>
			{#if iconUrl || selectionFallbackIcon(instance.selection)}
				<img
					src={iconUrl ?? selectionFallbackIcon(instance.selection)!}
					alt=""
					class="hero-icon-img"
				/>
			{:else}
				{instance.name.charAt(0).toUpperCase()}
			{/if}
			{#if !managed}<span class="hero-icon-edit">
					<ImagePlus size={14} />
				</span>{/if}
		</button>

		<div class="hero-info">
			{#if editingName}
				<div class="name-edit">
					<input
						type="text"
						bind:value={nameDraft}
						onkeydown={(e) => {
							if (e.key === 'Enter') confirmRename();
							if (e.key === 'Escape') {
								editingName = false;
								nameDraft = instance.name;
							}
						}}
						{@attach (el) => el.focus()}
					/>
					<button
						data-pixel-control
						type="button"
						class="icon-btn"
						onclick={confirmRename}
						aria-label={t('settings.ram.save')}
					>
						<Check size={15} />
					</button>
					<button
						data-pixel-control
						type="button"
						class="icon-btn"
						onclick={() => {
							editingName = false;
							nameDraft = instance.name;
						}}
						aria-label={t('common.cancel')}
					>
						<X size={15} />
					</button>
				</div>
			{:else}
				<div class="name-row">
					<h2 title={instanceDisplayName(instance)}>{instanceDisplayName(instance)}</h2>
					<button
						data-pixel-control
						type="button"
						class="icon-btn"
						onclick={() => (editingName = true)}
						aria-label={t('instanceDetail.rename')}
					>
						<Pencil size={13} />
					</button>
				</div>
				{#if exportedPath}
					<p class="hint">{t('instanceDetail.exported', { path: exportedPath })}</p>
				{/if}
				{#if backupPath}<p class="hint" role="status">
						{tr('Respaldo creado', 'Backup created')} · {backupPath}
					</p>{/if}
				{#if integrityIssues !== null}
					{#if integrityIssues.length === 0}
						<p class="hint">{t('instanceDetail.integrityOk')}</p>
					{:else}
						<p class="error">
							{t('instanceDetail.integrityMissing', {
								count: integrityIssues.length,
								plural: integrityIssues.length === 1 ? '' : 's',
								list: integrityIssues.join(', ')
							})}
						</p>
					{/if}
				{/if}
			{/if}

			<div class="stat-chips">
				{#if isServer}
					<span class="stat-chip" class:online={serverRunning}
						>{serverRunning ? vr('running') : vr('stopped')}</span
					>
				{/if}
				<span class="stat-chip"><Package size={12} />{instance.mc_version}</span>
				<span class="loader-badge" style="--loader-color: {loaderMeta.color}">
					{managed ? instanceEdition(instance) : loaderMeta.label}
				</span>
				{#if instance.max_memory}
					<span class="stat-chip"><Cpu size={12} /> {instance.max_memory} MB</span>
				{/if}
			</div>
		</div>

		{#if isServer}
			<button
				type="button"
				class="play-btn"
				class:stop-btn={serverRunning}
				disabled={serverToggling}
				onclick={handleServerToggle}
			>
				{#if serverToggling}
					<Loader2 size={16} class="spin" />
					{serverRunning ? t('serverInstance.stopping') : t('serverInstance.starting')}
				{:else if serverRunning}
					<Square size={16} fill="currentColor" />
					{t('serverInstance.stop')}
				{:else}
					<Play size={16} fill="currentColor" />
					{t('serverInstance.start')}
				{/if}
			</button>
		{:else}
			<button type="button" class="play-btn" disabled={launching} onclick={handlePlay}>
				{#if launching}
					<Loader2 size={16} class="spin" />
					{t('instanceDetail.preparing')}
				{:else}
					<Play size={16} fill="currentColor" />
					{t('instanceDetail.play')}
				{/if}
			</button>
		{/if}
		<button
			class="vr-control manage-trigger"
			type="button"
			aria-label={tr('Más acciones', 'More actions')}
			aria-expanded={showTools}
			onclick={() => (showTools = !showTools)}><Ellipsis size={18} /></button
		>
	</div>
	{#if showTools}
		<div class="manage-actions">
			{#if !managed}<button
					data-pixel-control
					type="button"
					class="icon-btn"
					disabled={duplicating}
					onclick={handleDuplicate}
					aria-label={t('instanceDetail.duplicate')}
					title={t('instanceDetail.duplicateTitle')}
				>
					{#if duplicating}<Loader2 size={13} class="spin" />{:else}<Copy size={13} />{/if}
					<span>{t('instanceDetail.duplicate')}</span></button
				>
				<button
					data-pixel-control
					type="button"
					class="icon-btn"
					disabled={exporting}
					onclick={handleExport}
					aria-label={isServer
						? tr('Exportar servidor', 'Export server')
						: t('instanceDetail.exportMrpack')}
					title={isServer
						? tr('Exportar servidor', 'Export server')
						: t('instanceDetail.exportMrpack')}
				>
					{#if exporting}<Loader2 size={13} class="spin" />{:else}<FileOutput size={13} />{/if}
					<span
						>{isServer
							? tr('Exportar servidor', 'Export server')
							: t('instanceDetail.exportMrpack')}</span
					></button
				>{/if}
			<button
				data-pixel-control
				type="button"
				class="icon-btn"
				disabled={verifying}
				onclick={handleVerifyIntegrity}
				aria-label={t('instanceDetail.verifyIntegrity')}
				title={t('instanceDetail.verifyIntegrity')}
			>
				{#if verifying}<Loader2 size={13} class="spin" />{:else}<ShieldCheck size={13} />{/if}
				<span>{t('instanceDetail.verifyIntegrity')}</span></button
			>
			<button
				data-pixel-control="danger"
				type="button"
				class="icon-btn danger"
				onclick={() => (showDeleteConfirm = true)}
				aria-label={t('instanceDetail.delete')}
			>
				<Trash2 size={13} />
				<span>{t('instanceDetail.delete')}</span></button
			>
		</div>
	{/if}

	{#if otherRunning.length > 0}
		<p class="hint">
			{t('instanceDetail.otherInstanceRunning', {
				names: otherRunning.map((r) => r.name).join(', ')
			})}
		</p>
	{/if}

	{#if error}
		<p class="error">{error}</p>
	{/if}

	<div class="detail-workspace">
		<nav class="tabs" aria-label={vr('technical')}>
			{#each tabs as item (item.id)}
				{@const Icon = item.icon}
				<button
					class="tab-btn"
					type="button"
					class:active={tab === item.id}
					aria-label={item.label}
					title={item.label}
					aria-current={tab === item.id ? 'page' : undefined}
					onclick={() => changeTab(item.id)}
				>
					<Icon size={15} /><span>{item.label}</span>
				</button>
			{/each}
		</nav>
		<div class="tab-content" bind:this={content}>
			{#if tab === 'details'}
				{#if managed}<ManagedClientPanel
						{instance}
						running={gameSession.running.some((r) => r.name === instance.name)}
						onUpdated={onChanged}
					/>{/if}
				{#if !isServer}
					<div class="instance-overview">
						<section class="ram-section">
							<h3><Blocks size={16} />{tr('Instalación', 'Installation')}</h3>
							<strong>{instanceDisplayName(instance)}</strong>
							<p>
								Minecraft {instance.mc_version} · {managed
									? instanceEdition(instance)
									: loaderMeta.label}
								{#if !managed && instance.loader_version}
									{instance.loader_version}{/if}
							</p>
						</section>
						<section class="ram-section">
							<h3><Timer size={16} />{tr('Tiempo de juego', 'Play time')}</h3>
							<strong>{playTimeLabel ?? tr('Menos de 1 min', 'Under 1 min')}</strong>
							<p>
								{gameSession.running.some((item) => item.name === instance.name)
									? vr('running')
									: vr('stopped')}
							</p>
						</section>
						<section class="ram-section">
							<h3><Clock size={16} />{tr('Última partida', 'Last played')}</h3>
							<strong>{lastPlayedLabel}</strong>
							{#if instance.last_played}<p>
									{new Date(instance.last_played * 1000).toLocaleString()}
								</p>{/if}
						</section>
					</div>
					<InstanceActivity name={instance.name} />
				{/if}
				{#if isServer}
					<ServerDashboard
						{instance}
						running={serverRunning}
						connection={connectionInfo}
						onConsole={() => changeTab('console')}
						onFiles={() => changeTab('files')}
					/>
					<p class="hint">
						{tr(
							'La exportación portable incluye el servidor, los plugins JAR y propiedades filtradas. Para conservar mundos y ajustes de plugins, crea un respaldo completo de la instancia.',
							'Portable export includes the server, plugin JARs and filtered properties. To keep worlds and plugin settings, create a full instance backup.'
						)}
					</p>
					<section class="connection-section">
						<span class="section-label">{t('serverInstance.connectionLabel')}</span>
						<button
							type="button"
							class="vr-control"
							onclick={() => openModal('serverConnectionInfo')}
						>
							{tr('Cómo conectarse', 'How to connect')}
						</button>
						{#if connectionInfo?.tunnel_address}
							<div class="connection-row">
								<code class="connection-address">{connectionInfo.tunnel_address}</code>
								<button
									data-pixel-control
									type="button"
									class="icon-btn"
									onclick={copyConnectionAddress}
									aria-label={t('common.copy')}
								>
									{#if copiedConnection}<Check size={13} />{:else}<Copy size={13} />{/if}
								</button>
							</div>
							<p class="hint">{t('serverInstance.connectionTunnelReady')}</p>
						{:else if connectionInfo?.public_ip}
							<div class="connection-row">
								<code class="connection-address"
									>{connectionInfo.public_ip}:{connectionInfo.port}</code
								>
								<button
									data-pixel-control
									type="button"
									class="icon-btn"
									onclick={copyConnectionAddress}
									aria-label={t('common.copy')}
								>
									{#if copiedConnection}<Check size={13} />{:else}<Copy size={13} />{/if}
								</button>
							</div>
							{#if connectionInfo.port_forwarded}
								<p class="hint">{t('serverInstance.connectionPublicReady')}</p>
							{:else}
								<p class="hint">
									{t('serverInstance.connectionPublicManual', { port: connectionInfo.port })}
								</p>
							{/if}
							{#if connectionInfo.local_ip}
								<p class="hint">
									{t('serverInstance.connectionLanFallback', {
										address: `${connectionInfo.local_ip}:${connectionInfo.port}`
									})}
								</p>
							{/if}
						{:else if connectionInfo?.local_ip}
							<div class="connection-row">
								<code class="connection-address"
									>{connectionInfo.local_ip}:{connectionInfo.port}</code
								>
								<button
									data-pixel-control
									type="button"
									class="icon-btn"
									onclick={copyConnectionAddress}
									aria-label={t('common.copy')}
								>
									{#if copiedConnection}<Check size={13} />{:else}<Copy size={13} />{/if}
								</button>
							</div>
							<p class="hint">{t('serverInstance.connectionLanHint')}</p>
						{:else}
							<p class="hint">{t('serverInstance.connectionUnavailable')}</p>
						{/if}

						{#if playitLinked === false && !connectionInfo?.tunnel_address && !connectionInfo?.port_forwarded}
							<div class="playit-prompt">
								<p class="hint">{t('serverInstance.playitPitch')}</p>
								<button
									data-pixel-control
									type="button"
									class="playit-link-btn"
									onclick={startPlayitLink}
									disabled={playitLinking}
								>
									{#if playitLinking}
										<Loader2 size={14} class="spin" />
										{t('serverInstance.playitLinking')}
									{:else}
										{t('serverInstance.playitLinkButton')}
									{/if}
								</button>
							</div>
						{/if}
					</section>
				{/if}
				<div class="quick-actions">
					{#if supportsPlugins}
						<button type="button" class="quick-card" onclick={() => changeTab('plugins')}>
							<div class="quick-icon"><Puzzle size={16} /></div>
							<div class="quick-text">
								<span class="quick-title">{t('serverInstance.tabPlugins')}</span>
								<span class="quick-sub">
									{instance.server_type === 'vanilla'
										? t('pluginsPanel.vanillaHint')
										: instance.server_build}
								</span>
							</div>
							<ChevronRight size={14} class="quick-arrow" />
						</button>
					{:else if !managed && !isServer}
						<button type="button" class="quick-card" onclick={() => changeTab('mods')}>
							<div class="quick-icon"><Puzzle size={16} /></div>
							<div class="quick-text">
								<span class="quick-title">{t('instanceDetail.tabs.mods')}</span>
								<span class="quick-sub">
									{instance.loader === 'vanilla'
										? t('instanceDetail.modsNotSupportedVanilla')
										: modCount === null
											? t('instanceDetail.loading')
											: t('instanceDetail.modsInstalledCount', { count: modCount })}
								</span>
							</div>
							<ChevronRight size={14} class="quick-arrow" />
						</button>
					{/if}

					<button type="button" class="quick-card" onclick={handleOpenFolder}>
						<div class="quick-icon"><FolderOpen size={16} /></div>
						<div class="quick-text">
							<span class="quick-title">{t('instanceDetail.folder')}</span>
							<span class="quick-sub">{t('instanceDetail.instanceFiles')}</span>
						</div>
						<ChevronRight size={14} class="quick-arrow" />
					</button>

					{#if !isServer}
						<button
							type="button"
							class="quick-card"
							onclick={handleCreateShortcut}
							disabled={creatingShortcut}
						>
							<div class="quick-icon">
								{#if creatingShortcut}<Loader2 size={16} class="spin" />{:else}<Rocket
										size={16}
									/>{/if}
							</div>
							<div class="quick-text">
								<span class="quick-title">{t('instanceDetail.createShortcut')}</span>
								<span class="quick-sub"
									>{shortcutStatus ?? t('instanceDetail.createShortcutHint')}</span
								>
							</div>
							<ChevronRight size={14} class="quick-arrow" />
						</button>
					{/if}
				</div>

				{#if preparation}<p role="status" class="hint">
						{tr(
							'Instancia en preparación. Consulta Actividades para ver el estado.',
							'Instance is being prepared. Check Activities for its status.'
						)}
					</p>
					<button type="button" class="vr-control" onclick={() => openModal('activities')}
						>{tr('Ver Actividades', 'View Activities')}</button
					>{/if}
			{:else if tab === 'settings'}
				<div class="instance-settings">
					{#if !isServer}
						<nav aria-label={tr('Ajustes de instancia', 'Instance settings')}>
							{#each [{ key: 'general', label: 'General' }, { key: 'version', label: tr('Versiones', 'Versions') }, ...(advanced ? [{ key: 'memory', label: tr('Memoria', 'Memory') }] : []), { key: 'appearance', label: tr('Apariencia', 'Appearance') }] as link (link.key)}
								<button
									type="button"
									onclick={() =>
										content
											?.querySelector('[data-instance-section="' + link.key + '"]')
											?.scrollIntoView({ block: 'start' })}>{link.label}</button
								>
							{/each}
						</nav>
					{/if}
					<div class="instance-settings-body">
						<div class="settings-grid">
							<section class="ram-section instance-configuration" data-instance-section="general">
								<h3>{tr('General', 'General')}</h3>
								<dl>
									<div>
										<dt>{tr('Nombre', 'Name')}</dt>
										<dd>
											<button type="button" class="vr-control" onclick={() => (editingName = true)}
												>{instanceDisplayName(instance)} <Pencil size={13} /></button
											>
										</dd>
									</div>
									<div data-instance-section="version">
										<dt>Minecraft</dt>
										<dd>{instance.mc_version}</dd>
									</div>
									<div>
										<dt>{isServer ? tr('Servidor', 'Server') : 'Loader'}</dt>
										<dd>
											{managed ? instanceEdition(instance) : loaderMeta.label}
											{#if !managed && instance.loader_version && !isServer}
												· {instance.loader_version}{/if}
										</dd>
									</div>
									<div>
										<dt>{tr('Archivos', 'Files')}</dt>
										<dd>
											<button type="button" class="vr-control" onclick={handleOpenFolder}
												><FolderOpen size={14} />{t('instanceDetail.folder')}</button
											>
										</dd>
									</div>
								</dl>
							</section>
							{#if isServer}<ServerProperties
									bind:this={propertyEditor}
									name={instance.name}
									running={serverRunning}
								/>{/if}
							{#if advanced}<section class="ram-section" data-instance-section="memory">
									<span class="section-label">{t('instanceDetail.ram.sectionLabel')}</span>
									<p class="hint">
										{t('instanceDetail.ram.hint', {
											recommended: ramRecommended
												? t('instanceDetail.ram.recommendedSuffix', { mb: ramRecommended })
												: ''
										})}
									</p>
									<div class="ram-row">
										<label>
											{t('settings.ram.min')}
											<input
												type="number"
												value={instance.min_memory ?? ''}
												placeholder={t('instanceDetail.ram.globalPlaceholder')}
												min="512"
												step="256"
												onchange={(e) => {
													const v = e.currentTarget.valueAsNumber;
													setMemory(Number.isNaN(v) ? null : v, instance.max_memory);
												}}
											/>
										</label>
										<label>
											{t('settings.ram.max')}
											<input
												type="number"
												value={instance.max_memory ?? ''}
												placeholder={t('instanceDetail.ram.globalPlaceholder')}
												min="512"
												step="256"
												onchange={(e) => {
													const v = e.currentTarget.valueAsNumber;
													setMemory(instance.min_memory, Number.isNaN(v) ? null : v);
												}}
											/>
										</label>
									</div>
								</section>{/if}
						</div>
						<div data-instance-section="appearance"><InstanceAppearance id={instance.uuid} /></div>
					</div>
				</div>
			{:else if tab === 'backups'}
				<section class="ram-section backup-actions">
					<div>
						<h3>{tr('Respaldo de la instancia', 'Instance backup')}</h3>
						<p class="hint">
							{tr(
								'Guarda una copia privada de la instancia y sus archivos locales.',
								'Keep a private copy of this instance and its local files.'
							)}
						</p>
					</div>
					<button
						type="button"
						class="vr-control"
						disabled={backingUp ||
							!!preparation ||
							serverRunning ||
							gameSession.running.some((r) => r.name === instance.name)}
						onclick={backupInstance}
						>{backingUp
							? tr('Creando respaldo…', 'Creating backup…')
							: tr('Crear respaldo de instancia', 'Back up instance')}</button
					>
				</section>
				{#if !isServer}
					<WorldBackups {instance} />
				{:else}
					<button
						type="button"
						class="quick-card backup-worlds"
						onclick={() => changeTab('worlds')}
					>
						<Globe size={19} />
						<span class="quick-text">
							<strong>{tr('Copias por mundo', 'Per-world backups')}</strong>
							<span
								>{tr(
									'Elige un mundo para consultar o restaurar sus copias.',
									'Choose a world to browse or restore its backups.'
								)}</span
							>
						</span>
						<ChevronRight size={15} />
					</button>
				{/if}
			{:else if tab === 'mods' && !managed}
				<ModsPanel {instance} />
			{:else if tab === 'shaders' && shaderCompatible}
				<ShadersPanel {instance} />
			{:else if tab === 'resourcepacks'}
				<ResourcePacksPanel {instance} />
			{:else if tab === 'modpacks' && !managed}
				<ModpacksPanel {instance} />
			{:else if tab === 'screenshots'}
				<ScreenshotsPanel {instance} />
			{:else if tab === 'plugins'}
				<PluginsPanel {instance} />
			{:else if tab === 'worlds'}
				<ServerWorlds {instance} />
			{:else if tab === 'files'}
				<ServerFileManager bind:this={fileEditor} {instance} />
			{:else if tab === 'console'}
				<ServerConsole {instance} />
			{/if}
		</div>
	</div>
</div>

{#if showEula}
	<ConfirmDialog
		title={tr('EULA de Minecraft', 'Minecraft EULA')}
		message={tr(
			'Lee los términos en minecraft.net/eula. Acepta solo si estás de acuerdo en cumplirlos para este servidor.',
			'Read the terms at minecraft.net/eula. Accept only if you agree to follow them for this server.'
		)}
		confirmLabel={tr('Acepto la EULA', 'I accept the EULA')}
		onConfirm={acceptEula}
		onCancel={() => (showEula = false)}
	/>
{/if}

{#if showDeleteConfirm}
	<ConfirmDialog
		title={t('instanceDetail.deleteTitle')}
		message={t('instanceDetail.deleteMessage', { name: instance.name })}
		confirmLabel={t('instanceDetail.delete')}
		danger
		onConfirm={handleDelete}
		onCancel={() => (showDeleteConfirm = false)}
	/>
{/if}

{#if showMultiInstanceConfirm}
	<ConfirmDialog
		title={t('instanceDetail.multiInstanceTitle')}
		message={multiInstanceWarningKind(otherRunning, appState.currentUser?.uuid) === 'same-account'
			? t('instanceDetail.multiInstanceSameAccount')
			: t('instanceDetail.multiInstanceDifferentAccount')}
		confirmLabel={t('instanceDetail.multiInstanceProceed')}
		checkboxLabel={t('instanceDetail.multiInstanceDontAskAgain')}
		bind:checked={multiInstanceDontAskAgain}
		onConfirm={confirmMultiInstance}
		onCancel={() => (showMultiInstanceConfirm = false)}
	/>
{/if}

{#if showIconPicker}
	<InstanceIconPicker
		instanceName={instance.name}
		onClose={() => (showIconPicker = false)}
		onChanged={() => {
			bumpInstanceIcon(instance.name);
			loadIcon();
		}}
	/>
{/if}

<style>
	.instance-overview {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(min(220px, 100%), 1fr));
		gap: 12px;
	}
	.instance-configuration dl {
		display: grid;
		gap: 6px;
		margin-top: 8px;
	}
	.instance-configuration dl div {
		display: flex;
		flex-wrap: wrap;
		justify-content: space-between;
		gap: 8px 16px;
		padding: 8px 0;
		border-top: 1px solid var(--border);
	}
	.instance-configuration dd {
		margin: 0;
		overflow-wrap: anywhere;
	}

	.instance-detail {
		display: flex;
		flex-direction: column;
		gap: 10px;
		height: 100%;
		padding: clamp(10px, 1.25vw, 20px);
		overflow: hidden;
		background: var(--surface-workspace);
		border: 1px solid var(--border);
		border-radius: var(--border-radius);
	}
	.tab-content {
		min-height: 0;
		min-width: 0;
		overflow: auto;
		scrollbar-gutter: stable;
		padding: 0 5px 8px 0;
	}
	.hero {
		position: relative;
		display: flex;
		align-items: center;
		gap: 20px;
		padding: 22px 24px;
		border-radius: var(--border-radius-lg);
		border: 1px solid var(--border);
		background:
			radial-gradient(
				ellipse 500px 220px at 0% 0%,
				color-mix(in srgb, var(--loader-color) 14%, transparent),
				transparent 70%
			),
			var(--bg-card);
		overflow: hidden;
		/* Sin esto, cuando el contenido de .tab-content (ej. la lista de
		   mods) crece, flexbox intenta ACHICAR este bloque en vez de
		   dejarlo fijo — flex-shrink:0 lo deja con altura fija siempre. */
		flex-shrink: 0;
	}

	.hero-icon {
		position: relative;
		flex-shrink: 0;
		width: 72px;
		height: 72px;
		padding: 0;
		border-radius: var(--border-radius-lg);
		display: flex;
		align-items: center;
		justify-content: center;
		font-size: 1.8rem;
		font-weight: 800;
		font-family: inherit;
		color: var(--loader-color);
		background: color-mix(in srgb, var(--loader-color) 20%, transparent);
		border: 1px solid color-mix(in srgb, var(--loader-color) 45%, transparent);
		box-shadow: 0 0 0 4px color-mix(in srgb, var(--loader-color) 8%, transparent);
		cursor: pointer;
		overflow: hidden;
	}

	.hero-icon:disabled {
		cursor: not-allowed;
	}

	.hero-icon-img {
		position: absolute;
		inset: 0;
		width: 100%;
		height: 100%;
		object-fit: cover;
	}

	.hero-icon-edit {
		position: absolute;
		inset: 0;
		display: flex;
		align-items: center;
		justify-content: center;
		background: rgba(0, 0, 0, 0.55);
		color: #ffffff;
		opacity: 0;
		transition: opacity 0.12s;
	}

	.hero-icon:hover .hero-icon-edit,
	.hero-icon:focus-visible .hero-icon-edit {
		opacity: 1;
	}

	.hero-info {
		flex: 1;
		min-width: 0;
		display: flex;
		flex-direction: column;
		gap: 8px;
	}

	.name-row {
		display: flex;
		align-items: center;
		gap: 6px;
	}

	.name-row h2 {
		font-size: var(--text-2xl);
	}

	.name-edit {
		display: flex;
		align-items: center;
		gap: 6px;
	}

	.name-edit input {
		font-size: var(--text-xl);
		font-weight: 700;
		padding: 4px 8px;
		border-radius: var(--border-radius-sm);
		border: 1px solid var(--accent);
		background: var(--bg-input);
		color: var(--text-primary);
	}

	.icon-btn {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 24px;
		height: 24px;
		border-radius: var(--border-radius-sm);
		border: none;
		background: transparent;
		color: var(--text-muted);
		cursor: pointer;
	}

	.icon-btn:hover {
		color: var(--text-primary);
		background: rgba(255, 255, 255, 0.06);
	}

	.icon-btn.danger:hover {
		color: var(--color-error);
	}

	.stat-chips {
		display: flex;
		align-items: center;
		flex-wrap: wrap;
		gap: 6px;
	}

	.loader-badge {
		font-size: 0.65rem;
		font-weight: 700;
		text-transform: uppercase;
		letter-spacing: 0.4px;
		padding: 3px 8px;
		border-radius: 999px;
		color: var(--loader-color);
		background: color-mix(in srgb, var(--loader-color) 16%, transparent);
	}

	.stat-chip {
		display: inline-flex;
		align-items: center;
		gap: 4px;
		font-size: 0.74rem;
		color: var(--text-secondary);
		background: var(--bg-card);
		border: 1px solid var(--border);
		padding: 3px 9px;
		border-radius: 999px;
	}

	.play-btn {
		flex-shrink: 0;
		display: inline-flex;
		align-items: center;
		gap: 9px;
		background: linear-gradient(155deg, var(--accent-hover), var(--accent));
		color: var(--accent-text);
		border: none;
		padding: 15px 32px;
		border-radius: var(--border-radius);
		font-weight: 800;
		font-size: 0.9rem;
		text-transform: uppercase;
		letter-spacing: 0.5px;
		cursor: pointer;
		box-shadow:
			var(--shadow-md),
			0 0 24px color-mix(in srgb, var(--accent) 35%, transparent);
		transition:
			transform 0.12s ease,
			box-shadow 0.12s ease;
	}

	.play-btn.stop-btn {
		background: linear-gradient(
			155deg,
			var(--color-error),
			color-mix(in srgb, var(--color-error) 80%, black)
		);
		box-shadow:
			var(--shadow-md),
			0 0 24px color-mix(in srgb, var(--color-error) 35%, transparent);
	}

	.play-btn:hover:not(:disabled) {
		transform: translateY(-2px);
		box-shadow:
			var(--shadow-lg),
			0 0 32px color-mix(in srgb, var(--accent) 45%, transparent);
	}

	.play-btn:disabled {
		opacity: 0.7;
		cursor: not-allowed;
	}

	.error {
		color: var(--color-error);
		font-size: 0.82rem;
	}

	.quick-actions {
		display: grid;
		grid-template-columns: repeat(2, 1fr);
		gap: 10px;
		flex-shrink: 0;
	}

	.quick-card {
		display: flex;
		align-items: center;
		gap: 10px;
		padding: 12px 14px;
		border-radius: var(--border-radius);
		border: 1px solid var(--border);
		background: var(--bg-card);
		color: var(--text-primary);
		cursor: pointer;
		text-align: left;
		transition:
			border-color 0.15s,
			transform 0.12s;
	}

	.quick-card:hover {
		border-color: var(--accent);
		transform: translateY(-1px);
	}

	.quick-icon {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 32px;
		height: 32px;
		flex-shrink: 0;
		border-radius: var(--border-radius-sm);
		background: color-mix(in srgb, var(--accent) 16%, transparent);
		color: var(--accent);
	}

	.quick-text {
		flex: 1;
		min-width: 0;
		display: flex;
		flex-direction: column;
	}

	.quick-title {
		font-size: 0.82rem;
		font-weight: 700;
	}

	.quick-sub {
		font-size: 0.7rem;
		color: var(--text-muted);
		white-space: nowrap;
		overflow: hidden;
		text-overflow: ellipsis;
	}

	.quick-card :global(.quick-arrow) {
		color: var(--text-muted);
		flex-shrink: 0;
	}

	.tabs {
		display: flex;
		gap: 4px;
		flex-shrink: 0;
		border-bottom: 1px solid var(--border);
		overflow-x: auto;
		scrollbar-width: none;
	}

	.tabs::-webkit-scrollbar {
		display: none;
	}

	.tab-btn {
		padding: 8px 4px;
		background: transparent;
		border: none;
		border-bottom: 2px solid transparent;
		color: var(--text-secondary);
		font-size: 0.8rem;
		font-weight: 600;
		cursor: pointer;
		margin-right: 16px;
		white-space: nowrap;
		flex-shrink: 0;
	}

	.tab-btn.active {
		color: var(--text-primary);
		border-bottom-color: var(--accent);
	}

	.ram-section {
		background: var(--bg-card);
		border: 1px solid var(--border);
		border-radius: var(--border-radius);
		padding: 16px;
	}

	.connection-section {
		background: var(--bg-card);
		border: 1px solid var(--border);
		border-radius: var(--border-radius);
		padding: 16px;
		margin-bottom: 14px;
		display: flex;
		flex-direction: column;
		gap: 4px;
	}

	.connection-row {
		display: flex;
		align-items: center;
		gap: 8px;
		margin: 4px 0 2px;
	}

	.connection-address {
		padding: 6px 12px;
		border-radius: var(--border-radius-sm);
		background: var(--bg-input);
		font-family: ui-monospace, 'SF Mono', 'Cascadia Code', monospace;
		font-size: 0.88rem;
		font-weight: 600;
		-webkit-user-select: text;
		user-select: text;
	}

	.section-label {
		display: block;
		font-size: 0.68rem;
		font-weight: 700;
		letter-spacing: 0.5px;
		text-transform: uppercase;
		color: var(--text-muted);
	}

	.hint {
		font-size: 0.72rem;
		color: var(--text-muted);
		margin-top: 4px;
		margin-bottom: 12px;
	}

	.playit-prompt {
		border-top: 1px solid var(--border);
		padding-top: 10px;
		margin-top: 2px;
	}

	.playit-link-btn {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		padding: 6px 12px;
		border-radius: var(--border-radius-sm);
		border: 1px solid var(--border);
		background: var(--bg-input);
		color: var(--text-primary);
		font-size: 0.78rem;
		font-weight: 600;
		cursor: pointer;
	}

	.playit-link-btn:hover:not(:disabled) {
		border-color: var(--accent);
		color: var(--accent);
	}

	.playit-link-btn:disabled {
		opacity: 0.6;
		cursor: default;
	}

	.ram-row {
		display: flex;
		gap: 12px;
	}

	.ram-row label {
		flex: 1;
		display: flex;
		flex-direction: column;
		gap: 4px;
		font-size: 0.72rem;
		color: var(--text-secondary);
	}

	.ram-row input {
		padding: 8px 10px;
		border-radius: var(--border-radius-sm);
		border: 1px solid var(--border);
		background: var(--bg-input);
		color: var(--text-primary);
		font-size: 0.85rem;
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

	.instance-detail .hero {
		min-height: 0;
		padding: 14px 18px;
		gap: 14px;
		background: linear-gradient(
			112deg,
			color-mix(in srgb, var(--accent) 16%, var(--surface-card)),
			var(--surface-card) 70%
		);
	}
	.instance-detail .hero::after {
		content: none;
	}
	.instance-detail .hero.with-art {
		background-image:
			linear-gradient(95deg, #101625f7, #081424ad 55%, #14172b96), var(--instance-art);
		background-size: cover;
		background-position: var(--instance-art-position, center);
		color: white;
	}
	.hero.with-art h2,
	.hero.with-art .icon-btn {
		color: white;
	}
	.hero.with-art .stat-chip,
	.hero.with-art .loader-badge {
		color: #eef5ff;
		background: #0c1220c7;
		border: 1px solid #ffffff35;
	}
	.hero.with-art .stat-chip.online {
		color: #7cf3bd;
	}
	.hero-info h2 {
		font-size: clamp(18px, 1.9vw, 26px);
		letter-spacing: -0.02em;
		white-space: nowrap;
		overflow: hidden;
		text-overflow: ellipsis;
	}
	.name-edit input {
		min-width: 0;
		width: min(100%, 340px);
	}
	.hero .hero-icon {
		width: 56px;
		height: 56px;
	}
	.hero .play-btn {
		padding: 10px 24px;
		font-size: 14px;
		text-transform: none;
		letter-spacing: normal;
	}
	.manage-trigger {
		min-height: 36px;
	}
	.manage-actions {
		display: flex;
		flex-wrap: wrap;
		gap: 6px;
	}
	.manage-actions .icon-btn {
		gap: 6px;
		width: auto;
		height: auto;
		padding: 8px 12px;
		background: var(--surface-interactive);
		color: var(--text-primary);
		font-size: var(--text-small);
	}
	.manage-actions .danger {
		color: var(--color-error);
		margin-left: auto;
	}
	:global(html[data-theme]) .instance-detail .detail-workspace {
		padding: 0;
		background: transparent;
	}
	.detail-workspace {
		display: grid;
		grid-template-columns: minmax(0, 1fr);
		grid-template-rows: auto minmax(0, 1fr);
		gap: 14px;
		flex: 1;
		min-height: 0;
		min-width: 0;
	}
	.detail-workspace .tabs {
		padding: 5px;
		gap: 4px;
		background: var(--bg-input);
		border: 1px solid var(--border);
		border-radius: var(--border-radius-sm);
		flex-wrap: wrap;
	}
	.detail-workspace .tab-btn {
		display: inline-flex;
		flex: 1 0 auto;
		align-items: center;
		justify-content: center;
		gap: 6px;
		padding: 8px;
		margin: 0;
		border: 1px solid transparent;
		border-radius: var(--border-radius-sm);
		font-size: 12px;
	}
	.detail-workspace .tab-btn:hover,
	.manage-actions .icon-btn:hover {
		background: var(--surface-interactive);
		border-color: var(--accent);
	}
	.instance-detail .detail-workspace .tab-btn.active {
		background: var(--accent);
		color: var(--accent-text);
		border-color: var(--accent);
	}
	.instance-overview {
		grid-template-columns: minmax(0, 1.4fr) repeat(2, minmax(0, 1fr));
		margin-block: 0 12px;
	}
	.instance-overview h3,
	.ram-section h3 {
		display: flex;
		align-items: center;
		gap: 8px;
		font-size: 14px;
		color: var(--text-secondary);
	}
	.instance-overview strong {
		display: block;
		font-size: clamp(18px, 1.6vw, 24px);
		margin-block: 18px 8px;
		overflow-wrap: anywhere;
	}
	.instance-overview p,
	.instance-configuration dl,
	.backup-worlds span span {
		font-size: var(--text-small);
		color: var(--text-secondary);
	}
	.quick-actions {
		grid-template-columns: repeat(auto-fit, minmax(min(210px, 100%), 1fr));
	}
	.quick-card {
		min-width: 0;
	}
	.settings-grid {
		display: grid;
		gap: 12px;
		grid-template-columns: repeat(auto-fit, minmax(min(365px, 100%), 1fr));
	}
	.settings-grid .ram-section {
		min-width: 0;
	}
	.settings-grid .ram-row {
		flex-wrap: wrap;
	}
	.settings-grid .ram-row :is(input, label) {
		min-width: 0;
	}
	.settings-grid .ram-row input {
		width: 100%;
	}
	.instance-configuration dl div {
		align-items: center;
	}
	.instance-configuration dd {
		max-width: 100%;
	}
	.instance-configuration dd button {
		max-width: 100%;
		white-space: normal;
	}
	.backup-actions {
		display: flex;
		justify-content: space-between;
		align-items: center;
		flex-wrap: wrap;
		gap: 12px;
		margin-bottom: 12px;
	}
	.backup-actions .hint {
		margin-bottom: 0;
	}
	.backup-worlds {
		width: 100%;
	}
	:global(html[data-visual='pixel'])
		.instance-detail
		:is(.stat-chip, .loader-badge, .tabs, .connection-section) {
		border-radius: 0;
		clip-path: var(--pixel-cut);
	}
	@media (max-width: 980px) {
		.detail-workspace .tab-btn:not(.active) span {
			display: none;
		}
		.hero .play-btn {
			padding: 10px 14px;
		}
		.instance-detail .hero {
			padding: 10px;
			gap: 10px;
		}
		.hero .hero-icon {
			width: 48px;
			height: 48px;
		}
	}
</style>
