import { serverModLoader, supportsServerPlugins } from '$lib/state/contentExplorer';
import { useState, useEffect, useRef, type CSSProperties } from 'react';
import { useStore } from 'zustand';
import { convertFileSrc } from '@tauri-apps/api/core';
import { writeText } from '@tauri-apps/plugin-clipboard-manager';
import {
	Play,
	Square,
	Loader2,
	Trash2,
	Check,
	Package,
	FolderOpen,
	Puzzle,
	LayoutDashboard,
	Archive,
	Globe,
	Images,
	Layers,
	Terminal,
	Sparkles,
	Settings2,
	Cpu,
	ChevronRight,
	Copy,
	FileOutput,
	ShieldCheck,
	Rocket
} from 'lucide-react';
import type { InstanceData, ServerConnectionInfo } from '$lib/types/types';
import {
	isSelectionInstance,
	instanceDisplayName,
	instanceEdition,
	selectionFallbackIcon
} from '$lib/selection-identity';
import { resolveBanner } from '$lib/visual/banners';
import { acceptServerEula, exportServer } from '$lib/api/servers';
import { invoke } from '$lib/api/invoke';
import { openModal } from '$lib/state/uiState';
import { tr } from '$lib/i18n/experience';
import { experience } from '$lib/state/experience';
import { vr } from '$lib/i18n/refresh';
import { t, i18nState } from '$lib/i18n/index';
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
import { gameSession } from '$lib/state/gameSession';
import { serverSessions } from '$lib/state/serverSessions';
import { appState } from '$lib/state/state';
import { bumpInstanceIcon } from '$lib/state/instanceState';
import { multiInstanceWarningKind } from '$lib/state/launch';
import { verifySelectionIntegrity } from '$lib/api/tflSelection';
import { projectState } from '$lib/state/observable';
import { ServerConsole } from '../ServerConsole';
import {
	ServerProperties,
	ServerFileManager,
	ConfirmDialog,
	type LeaveGuard
} from './ServerEditors';
import {
	ManagedClientPanel,
	ClientOverview,
	InstanceAppearance,
	ServerDashboard,
	InstanceIconPicker,
	WorldBackups,
	ScreenshotsPanel
} from './OverviewPanels';
import { ServerWorlds } from './Worlds';
import { ContentManager, ShadersPanel } from './ContentPanels';
import './instance-detail.css';
import { InstanceServers } from './InstanceServers';
import { instanceEngineIcon, SERVER_ENGINES } from '../engineIcons';
import { EngineIcon } from '../EngineIcon';
const state = projectState(() => ({
	games: gameSession.running.map((r) => ({ ...r })),
	servers: [...serverSessions.running],
	mode: experience.mode,
	user: appState.currentUser?.uuid,
	dismissed: appState.settings?.multi_instance_warning_dismissed,
	locale: i18nState.locale
}));
type TabKey =
	| 'servers'
	| 'details'
	| 'settings'
	| 'mods'
	| 'shaders'
	| 'resourcepacks'
	| 'screenshots'
	| 'plugins'
	| 'worlds'
	| 'files'
	| 'console'
	| 'backups';
const loaders: Record<string, { label: string; color: string }> = {
	vanilla: { label: 'Vanilla', color: 'var(--loader-vanilla)' },
	fabric: { label: 'Fabric', color: 'var(--loader-fabric)' },
	forge: { label: 'Forge', color: 'var(--loader-forge)' },
	neoforge: { label: 'NeoForge', color: 'var(--loader-neoforge)' },
	quilt: { label: 'Quilt', color: 'var(--loader-quilt)' },
	'ornithe-gen2': { label: 'Ornithe Gen2', color: 'var(--loader-ornithe-gen2)' },
	paper: { label: 'Paper', color: '#3b82f6' },
	purpur: { label: 'Purpur', color: '#8b5cf6' }
};
type Ask = 'delete' | 'multi' | 'eula' | null;
export function InstanceDetail({
	instance,
	onChanged,
	initialTab
}: {
	instance: InstanceData;
	onChanged: (v: InstanceData | null) => void;
	initialTab?: string;
}) {
	const shared = useStore(state, (s) => s.value),
		isServer = !!instance.server_type,
		managed = isSelectionInstance(instance),
		supportsPlugins = supportsServerPlugins(instance),
		preparation = instance.preparation ?? null,
		advanced = shared.mode === 'advanced',
		shaderCompatible = !managed || instance.selection?.shader_support === true,
		serverRunning = shared.servers.includes(instance.name),
		running = serverRunning || shared.games.some((r) => r.name === instance.name),
		otherRunning = shared.games.filter((r) => r.name !== instance.name),
		banner = resolveBanner(instance.mc_version),
		loader = loaders[instance.server_type ?? instance.loader] ?? {
			label: SERVER_ENGINES.find((x) => x.id === instance.server_type)?.label ?? instance.loader,
			color: '#8a8f98'
		};
	const serverLoader = serverModLoader(instance);
	const supportsMods = !managed && (!isServer || !!serverLoader);
	const blockedContent = serverRunning || !!preparation;
	const blockedHint = (
		<p className="hint">
			{preparation
				? tr('Espera a que termine la preparación.', 'Wait for preparation to finish.')
				: tr(
						'Detén el servidor para gestionar su contenido.',
						'Stop the server to manage its content.'
					)}
		</p>
	);
	const tabs = (
		[
			{ id: 'details', label: tr('Resumen', 'Overview'), Icon: LayoutDashboard },
			{ id: 'mods', label: t('instanceDetail.tabs.mods'), Icon: Puzzle, hidden: !supportsMods },
			{
				id: 'resourcepacks',
				label: t('instanceDetail.tabs.resourcePacks'),
				Icon: Layers,
				hidden: isServer
			},
			{
				id: 'shaders',
				label: t('instanceDetail.tabs.shaders'),
				Icon: Sparkles,
				hidden: isServer || !shaderCompatible
			},
			{ id: 'servers', label: tr('Servidores', 'Servers'), Icon: Globe, hidden: isServer },
			{ id: 'worlds', label: t('serverInstance.tabWorlds'), Icon: Globe },
			{
				id: 'screenshots',
				label: t('instanceDetail.tabs.screenshots'),
				Icon: Images,
				hidden: isServer
			},
			{ id: 'backups', label: tr('Copias', 'Backups'), Icon: Archive },
			{
				id: 'console',
				label: isServer ? t('serverInstance.tabConsole') : tr('Registro', 'Logs'),
				Icon: Terminal
			},
			{
				id: 'plugins',
				label: t('serverInstance.tabPlugins'),
				Icon: Puzzle,
				hidden: !supportsPlugins || managed
			},
			{
				id: 'files',
				label: t('serverInstance.tabFiles'),
				Icon: FolderOpen,
				hidden: !isServer || managed
			},
			{ id: 'settings', label: tr('Configuración', 'Settings'), Icon: Settings2 }
		] as const
	).filter((v) => !('hidden' in v && v.hidden));
	const [tab, setTab] = useState<TabKey>(() =>
			['verify', 'export', 'shortcut'].includes(initialTab ?? '')
				? 'settings'
				: (tabs.find((v) => v.id === initialTab)?.id ?? 'details')
		),
		[busy, setBusy] = useState(''),
		[error, setError] = useState(''),
		[ask, setAsk] = useState<Ask>(initialTab === 'delete' ? 'delete' : null),
		[dontAsk, setDontAsk] = useState(false),
		[name, setName] = useState(instance.name),
		[ram, setRam] = useState<number | null>(null),
		[icon, setIcon] = useState<string | null>(null),
		[picker, setPicker] = useState(false),
		[connection, setConnection] = useState<ServerConnectionInfo | null>(null),
		[copied, setCopied] = useState(false),
		[linked, setLinked] = useState<boolean | null>(null),
		[linking, setLinking] = useState(false),
		[exported, setExported] = useState<string | null>(null),
		[backup, setBackup] = useState(''),
		[issues, setIssues] = useState<string[] | null>(null),
		[shortcut, setShortcut] = useState(''),
		[settingsQuery, setSettingsQuery] = useState(''),
		[settingsSection, setSettingsSection] = useState('general');
	const content = useRef<HTMLDivElement>(null),
		fileEditor = useRef<LeaveGuard>(null),
		propertyEditor = useRef<LeaveGuard>(null),
		lock = useRef(false),
		poll = useRef<ReturnType<typeof setTimeout> | undefined>(undefined),
		alive = useRef(true),
		copyTimer = useRef<ReturnType<typeof setTimeout> | undefined>(undefined),
		shortcutTimer = useRef<ReturnType<typeof setTimeout> | undefined>(undefined);
	function changeTab(next: TabKey) {
		if (!tabs.some((v) => v.id === next)) return;
		if (
			next !== tab &&
			(fileEditor.current?.canLeave() === false || propertyEditor.current?.canLeave() === false)
		)
			return;
		setTab(next);
		content.current?.scrollTo(0, 0);
	}
	useEffect(() => {
		if (!tabs.some((v) => v.id === tab)) setTab('details');
	}, [tab, managed, isServer, shaderCompatible, supportsPlugins, supportsMods]);
	async function loadIcon() {
		try {
			const p = await getInstanceIconPath(instance.name);
			if (alive.current) setIcon(p ? convertFileSrc(p) + '?t=' + Date.now() : null);
		} catch {
			if (alive.current) setIcon(null);
		}
	}
	async function loadConnection() {
		try {
			const info = await getServerConnectionInfo(instance.name);
			if (alive.current) setConnection(info);
		} catch {
			/* no network */
		}
	}
	useEffect(() => {
		alive.current = true;
		setName(instance.name);
		void loadIcon();
		void getRecommendedRamForInstance(instance.name)
			.then((r) => {
				if (alive.current) setRam(r.recommended_max_mb);
			})
			.catch(() => {});
		if (isServer) {
			void loadConnection();
			void playitIsLinked()
				.then((v) => {
					if (alive.current) setLinked(v);
				})
				.catch(() => {});
		}
		return () => {
			alive.current = false;
			clearTimeout(poll.current);
			clearTimeout(copyTimer.current);
			clearTimeout(shortcutTimer.current);
		};
	}, [instance.name]);
	useEffect(() => {
		if (serverRunning) void loadConnection();
	}, [serverRunning]);
	async function run(key: string, action: () => Promise<unknown>) {
		if (lock.current) return;
		lock.current = true;
		setBusy(key);
		setError('');
		try {
			await action();
		} catch (e) {
			setError(String(e));
		} finally {
			lock.current = false;
			setBusy('');
		}
	}
	// Menu commands reuse the same guarded operations as Settings.
	const contextAction = useRef(false);
	useEffect(() => {
		if (contextAction.current) return;
		contextAction.current = true;
		if (initialTab === 'verify')
			void run('verify', async () => {
				setIssues(null);
				setIssues(
					managed
						? (await verifySelectionIntegrity(instance.name)).is_valid
							? []
							: ['Client repair required']
						: await verifyInstanceIntegrity(instance.name)
				);
			});
		else if (initialTab === 'export' && !managed)
			void run('export', async () => {
				setExported(null);
				setExported(
					await (isServer ? exportServer(instance.name) : exportInstanceAsMrpack(instance.name))
				);
			});
		else if (initialTab === 'shortcut' && !isServer)
			void run('shortcut', async () => {
				await createInstanceShortcut(instance.name);
				setShortcut(t('instanceDetail.shortcutCreated'));
				shortcutTimer.current = setTimeout(() => setShortcut(''), 3000);
			});
	}, [initialTab]);
	const address =
		connection?.tunnel_address ??
		(connection?.public_ip
			? connection.public_ip + ':' + connection.port
			: connection?.local_ip
				? connection.local_ip + ':' + connection.port
				: null);
	async function copyConnection() {
		if (!address) return;
		try {
			await writeText(address);
			setCopied(true);
			clearTimeout(copyTimer.current);
			copyTimer.current = setTimeout(() => setCopied(false), 1500);
		} catch (e) {
			setError(String(e));
		}
	}
	async function startLink() {
		if (linking) return;
		setLinking(true);
		try {
			const claim = await playitStartClaim();
			await playitOpenClaimUrl(claim.code);
			async function check() {
				if (!alive.current) return;
				const status = await playitPollClaim(claim.code).catch(() => 'error');
				if (!alive.current) return;
				if (status === 'accepted') {
					setLinking(false);
					setLinked(true);
					void loadConnection();
				} else if (status === 'rejected' || status === 'error') {
					setLinking(false);
				} else poll.current = setTimeout(check, 2000);
			}
			poll.current = setTimeout(check, 2000);
		} catch (e) {
			setLinking(false);
			setError(String(e));
		}
	}
	async function toggleServer() {
		if (preparation) {
			openModal('activities');
			return;
		}
		await run('server', async () => {
			try {
				if (serverRunning) await stopServer(instance.name);
				else await launchServer(instance.name);
			} catch (e) {
				if (String(e).includes('EULA_REQUIRED')) setAsk('eula');
				else throw e;
			}
		});
	}
	function play() {
		if (multiInstanceWarningKind(otherRunning, shared.user) && shared.dismissed !== true) {
			setAsk('multi');
			return;
		}
		void run('play', () => launchInstance(instance.name));
	}
	async function rename() {
		const value = name.trim();
		if (!value || value === instance.name) {
			setName(instance.name);
			return;
		}
		await run('rename', async () => {
			onChanged(await renameInstance(instance.name, value));
		});
	}
	const seconds = instance.play_time_secs ?? 0,
		h = Math.floor(seconds / 3600),
		m = Math.floor((seconds % 3600) / 60),
		playTime =
			seconds < 60
				? tr('Menos de 1 min', 'Under 1 min')
				: h
					? t('instanceDetail.playTimeHours', { h, m })
					: t('instanceDetail.playTimeMinutes', { m }),
		days = instance.last_played
			? Math.floor((Date.now() - instance.last_played * 1000) / 86400000)
			: null,
		last =
			days === null
				? t('instanceDetail.neverPlayed')
				: days <= 0
					? t('instanceDetail.playedToday')
					: days === 1
						? t('instanceDetail.playedYesterday')
						: t('instanceDetail.playedDaysAgo', { days });
	const image = instanceEngineIcon(instance) ?? icon ?? selectionFallbackIcon(instance.selection),
		folder = () => void run('folder', () => openInstanceFolder(instance.name));
	function saveMemory(min: number | null, max: number | null) {
		void run('memory', async () => onChanged(await updateInstanceMemory(instance.name, min, max)));
	}
	const quick = (
		Icon: typeof FolderOpen,
		title: string,
		sub: string,
		action: () => void,
		disabled = false
	) => (
		<button type="button" className="quick-card" disabled={disabled} onClick={action}>
			<div className="quick-icon">
				<Icon size={16} />
			</div>
			<div className="quick-text">
				<span className="quick-title">{title}</span>
				<span className="quick-sub">{sub}</span>
			</div>
			<ChevronRight size={14} className="quick-arrow" />
		</button>
	);
	return (
		<div className="react-instance-scope">
			<div
				className={
					'instance-detail vr-tools reference-instance' + (isServer ? ' server-detail' : '')
				}
				style={{ '--loader-color': loader.color } as CSSProperties}
			>
				<div
					className="hero"
					style={
						{
							'--instance-art': banner.url ? 'url("' + banner.url + '")' : 'none',
							'--instance-art-position': banner.position
						} as CSSProperties
					}
				>
					<div className="hero-icon" aria-hidden="true">
						{instance.selection && image ? (
							<img src={image} alt="" className="hero-icon-img" />
						) : instanceEngineIcon(instance) ? (
							<EngineIcon id={instance.server_type ?? instance.loader} />
						) : image ? (
							<img src={image} alt="" className="hero-icon-img" />
						) : (
							instance.name.charAt(0).toUpperCase()
						)}
					</div>
					<div className="hero-info">
						<div className="name-row">
							<h2 title={instanceDisplayName(instance)}>{instanceDisplayName(instance)}</h2>
						</div>
						{exported && <p className="hint">{t('instanceDetail.exported', { path: exported })}</p>}
						{backup && (
							<p className="hint" role="status">
								{tr('Respaldo creado', 'Backup created')} · {backup}
							</p>
						)}
						{issues !== null && (
							<p role="status" className={issues.length ? 'error' : 'hint'}>
								{issues.length
									? t('instanceDetail.integrityMissing', {
											count: issues.length,
											plural: issues.length === 1 ? '' : 's',
											list: issues.join(', ')
										})
									: t('instanceDetail.integrityOk')}
							</p>
						)}
						<div className="stat-chips">
							{isServer && (
								<span className={'stat-chip' + (serverRunning ? ' online' : '')}>
									{serverRunning ? vr('running') : vr('stopped')}
								</span>
							)}
							<span className="stat-chip">
								<Package size={12} />
								{instance.mc_version}
							</span>
							<span className="loader-badge">
								{managed ? instanceEdition(instance) : loader.label}
							</span>
							{instance.max_memory && (
								<span className="stat-chip">
									<Cpu size={12} />
									{instance.max_memory} MB
								</span>
							)}
						</div>
					</div>
					{!managed && (
						<button
							className="vr-control instance-share"
							disabled={!!busy}
							onClick={() =>
								void run('export', async () => {
									setExported(null);
									setExported(
										await (isServer
											? exportServer(instance.name)
											: exportInstanceAsMrpack(instance.name))
									);
								})
							}
						>
							<FileOutput size={15} />
							{tr('Exportar', 'Export')}
						</button>
					)}
					<button
						className={'play-btn' + (serverRunning ? ' stop-btn' : '')}
						disabled={!!busy}
						onClick={() => (isServer ? void toggleServer() : play())}
					>
						{busy === 'play' || busy === 'server' ? (
							<Loader2 size={16} className="spin" />
						) : serverRunning ? (
							<Square size={16} fill="currentColor" />
						) : (
							<Play size={16} fill="currentColor" />
						)}
						{isServer
							? serverRunning
								? t('serverInstance.stop')
								: t('serverInstance.start')
							: busy === 'play'
								? t('instanceDetail.preparing')
								: t('instanceDetail.play')}
					</button>
				</div>

				{otherRunning.length > 0 && (
					<p className="hint">
						{t('instanceDetail.otherInstanceRunning', {
							names: otherRunning.map((r) => r.name).join(', ')
						})}
					</p>
				)}
				{error && (
					<p className="error" role="alert">
						{error}
					</p>
				)}
				<div className="detail-workspace">
					<nav className="tabs" aria-label={vr('technical')}>
						{tabs.map((v) => (
							<button
								className={'tab-btn' + (tab === v.id ? ' active' : '')}
								key={v.id}
								aria-current={tab === v.id ? 'page' : undefined}
								title={v.label}
								onClick={() => changeTab(v.id)}
							>
								<v.Icon size={15} />
								<span>{v.label}</span>
							</button>
						))}
					</nav>
					<div className="tab-content" ref={content}>
						{tab === 'details' && (
							<>
								{managed && (
									<ManagedClientPanel instance={instance} running={running} onUpdated={onChanged} />
								)}{' '}
								{!isServer ? (
									<>
										<ClientOverview
											instance={instance}
											loader={managed ? instanceEdition(instance) : loader.label}
											playTime={playTime}
											last={last}
											running={running}
										/>
									</>
								) : (
									<div className="server-overview-layout">
										<section className="connection-section">
											<span className="section-label">{t('serverInstance.connectionLabel')}</span>
											<button
												className="vr-control"
												onClick={() => openModal('serverConnectionInfo')}
											>
												{tr('Cómo conectarse', 'How to connect')}
											</button>
											{address ? (
												<>
													<div className="connection-row">
														<code className="connection-address">{address}</code>
														<button
															className="icon-btn"
															onClick={() => void copyConnection()}
															aria-label={t('common.copy')}
														>
															{copied ? <Check size={13} /> : <Copy size={13} />}
														</button>
													</div>
													<p className="hint">
														{connection?.tunnel_address
															? t('serverInstance.connectionTunnelReady')
															: connection?.public_ip
																? connection.port_forwarded
																	? t('serverInstance.connectionPublicReady')
																	: t('serverInstance.connectionPublicManual', {
																			port: connection.port
																		})
																: t('serverInstance.connectionLanHint')}
													</p>
													{connection?.public_ip &&
														connection.local_ip &&
														!connection.tunnel_address && (
															<p className="hint">
																{t('serverInstance.connectionLanFallback', {
																	address: connection.local_ip + ':' + connection.port
																})}
															</p>
														)}
												</>
											) : (
												<p className="hint">{t('serverInstance.connectionUnavailable')}</p>
											)}
											{linked === false &&
												!connection?.tunnel_address &&
												!connection?.port_forwarded && (
													<div className="playit-prompt">
														<p className="hint">{t('serverInstance.playitPitch')}</p>
														<button
															className="playit-link-btn"
															disabled={linking}
															onClick={() => void startLink()}
														>
															{linking
																? t('serverInstance.playitLinking')
																: t('serverInstance.playitLinkButton')}
														</button>
													</div>
												)}
										</section>
										<ServerDashboard
											instance={instance}
											running={serverRunning}
											connection={connection}
											onConsole={() => changeTab('console')}
										/>
									</div>
								)}
								{preparation && (
									<>
										<p role="status">
											{tr(
												'Instancia en preparación. Consulta Actividades.',
												'Instance is being prepared. Check Activities.'
											)}
										</p>
										<button className="vr-control" onClick={() => openModal('activities')}>
											{tr('Ver Actividades', 'View Activities')}
										</button>
									</>
								)}
							</>
						)}
						{tab === 'settings' && (
							<div className="instance-settings">
								<nav>
									<input
										type="search"
										aria-label={tr('Buscar ajustes', 'Search settings')}
										placeholder={tr('Buscar ajustes…', 'Search settings…')}
										value={settingsQuery}
										onChange={(e) => setSettingsQuery(e.target.value)}
									/>
									{[
										['general', 'General'],
										['version', tr('Versiones', 'Versioning')],
										['memory', tr('Lanzamiento', 'Launch')],
										['storage', tr('Almacenamiento', 'Storage')],
										['appearance', tr('Organización', 'Organization')],
										['manage', tr('Administrar', 'Manage')],
										...(isServer ? [['server', tr('Servidor', 'Server')]] : [])
									]
										.filter(([, label]) =>
											label.toLowerCase().includes(settingsQuery.toLowerCase())
										)
										.map(([id, label]) => (
											<button
												key={id}
												aria-current={settingsSection === id ? 'true' : undefined}
												onClick={() => {
													setSettingsSection(id);
													content.current
														?.querySelector('[data-instance-section="' + id + '"]')
														?.scrollIntoView({ block: 'start' });
												}}
											>
												{label}
											</button>
										))}
								</nav>
								<div className="instance-settings-body">
									<div data-instance-section="general">
										<h3 className="settings-section-title">General</h3>
										<section className="instance-setting-row">
											<div>
												<strong>{tr('Nombre de instancia', 'Instance Name')}</strong>
												<p>
													{tr(
														'Nombre visible de esta instancia',
														'The display name for this instance'
													)}
												</p>
											</div>
											<form
												onSubmit={(e) => {
													e.preventDefault();
													void rename();
												}}
											>
												<input
													aria-label={tr('Nombre de instancia', 'Instance Name')}
													maxLength={64}
													value={name}
													onChange={(e) => setName(e.target.value)}
												/>
												<button
													className="vr-control"
													disabled={!!busy || !name.trim() || name === instance.name}
													type="submit"
												>
													{tr('Guardar', 'Save')}
												</button>
											</form>
										</section>
									</div>
									<div data-instance-section="version">
										<h3 className="settings-section-title">{tr('Versiones', 'Versioning')}</h3>
										<section className="instance-setting-row">
											<div>
												<strong>{tr('Versión de Minecraft', 'Minecraft Version')}</strong>
												<p>{tr('Versión instalada', 'Installed version')}</p>
											</div>
											<code>{instance.mc_version}</code>
										</section>
										<section className="instance-setting-row">
											<div>
												<strong>
													{isServer
														? tr('Software del servidor', 'Server software')
														: tr('Cargador de mods', 'Mod loader')}
												</strong>
												<p>{tr('Cargador y versión instalados', 'Installed loader and version')}</p>
											</div>
											<code>
												{managed ? instanceEdition(instance) : loader.label}{' '}
												{!managed && !isServer && instance.loader_version}
											</code>
										</section>
									</div>
									<div data-instance-section="storage">
										<h3 className="settings-section-title">{tr('Almacenamiento', 'Storage')}</h3>
										<section className="instance-setting-row">
											<div>
												<strong>{t('instanceDetail.folder')}</strong>
												<p>{t('instanceDetail.instanceFiles')}</p>
											</div>
											<button className="vr-control" onClick={folder}>
												<FolderOpen size={14} />
												{tr('Abrir carpeta', 'Open folder')}
											</button>
										</section>
									</div>
									<section
										className="ram-section instance-management"
										data-instance-section="manage"
									>
										<h3>{tr('Administración', 'Management')}</h3>
										{isServer && (
											<p className="hint">
												{tr(
													'La exportación portable incluye el servidor, los plugins JAR y propiedades filtradas. Para conservar mundos y ajustes de plugins, crea un respaldo completo.',
													'Portable export includes server, plugin JARs and filtered properties. To preserve worlds and plugin settings, create a full backup.'
												)}
											</p>
										)}
										<div className="manage-actions">
											{!managed && (
												<>
													<button
														className="icon-btn"
														disabled={!!busy}
														onClick={() =>
															void run('duplicate', async () =>
																onChanged(await duplicateInstance(instance.name))
															)
														}
													>
														<Copy size={13} />
														<span>{t('instanceDetail.duplicate')}</span>
													</button>
													<button
														className="icon-btn"
														disabled={!!busy}
														onClick={() =>
															void run('export', async () => {
																setExported(null);
																setExported(
																	await (isServer
																		? exportServer(instance.name)
																		: exportInstanceAsMrpack(instance.name))
																);
															})
														}
													>
														<FileOutput size={13} />
														<span>
															{isServer
																? tr('Exportar servidor', 'Export server')
																: t('instanceDetail.exportMrpack')}
														</span>
													</button>
												</>
											)}
											<button
												className="icon-btn"
												disabled={!!busy}
												onClick={() =>
													void run('verify', async () => {
														setIssues(null);
														setIssues(
															managed
																? (await verifySelectionIntegrity(instance.name)).is_valid
																	? []
																	: ['Client repair required']
																: await verifyInstanceIntegrity(instance.name)
														);
													})
												}
											>
												<ShieldCheck size={13} />
												<span>{t('instanceDetail.verifyIntegrity')}</span>
											</button>
											<button
												className="icon-btn danger"
												disabled={!!busy}
												onClick={() => setAsk('delete')}
											>
												<Trash2 size={13} />
												<span>{t('instanceDetail.delete')}</span>
											</button>
										</div>
										{!isServer && (
											<button
												className="vr-control"
												disabled={!!busy}
												onClick={() =>
													void run('shortcut', async () => {
														await createInstanceShortcut(instance.name);
														setShortcut(t('instanceDetail.shortcutCreated'));
														shortcutTimer.current = setTimeout(() => setShortcut(''), 3000);
													})
												}
											>
												<Rocket size={15} />
												{t('instanceDetail.createShortcut')}
											</button>
										)}
										{shortcut && <p role="status">{shortcut}</p>}
									</section>
									{isServer && (
										<div data-instance-section="server">
											<ServerProperties
												ref={propertyEditor}
												name={instance.name}
												running={serverRunning}
											/>
										</div>
									)}{' '}
									{
										<section className="ram-section" data-instance-section="memory">
											<span className="section-label">{t('instanceDetail.ram.sectionLabel')}</span>
											<p className="hint">
												{t('instanceDetail.ram.hint', {
													recommended: ram
														? t('instanceDetail.ram.recommendedSuffix', { mb: ram })
														: ''
												})}
											</p>
											<div className="ram-row">
												<label>
													{t('settings.ram.min')}
													<input
														key={'min' + instance.min_memory}
														type="number"
														defaultValue={instance.min_memory ?? ''}
														placeholder={t('instanceDetail.ram.globalPlaceholder')}
														min={512}
														step={256}
														onBlur={(e) => {
															const v = Number.isNaN(e.target.valueAsNumber)
																? null
																: e.target.valueAsNumber;
															if (v !== instance.min_memory) saveMemory(v, instance.max_memory);
														}}
													/>
												</label>
												<label>
													{t('settings.ram.max')}
													<input
														key={'max' + instance.max_memory}
														type="number"
														defaultValue={instance.max_memory ?? ''}
														placeholder={t('instanceDetail.ram.globalPlaceholder')}
														min={512}
														step={256}
														onBlur={(e) => {
															const v = Number.isNaN(e.target.valueAsNumber)
																? null
																: e.target.valueAsNumber;
															if (v !== instance.max_memory) saveMemory(instance.min_memory, v);
														}}
													/>
												</label>
											</div>
										</section>
									}
									<div data-instance-section="appearance">
										<InstanceAppearance id={instance.uuid} />
									</div>
								</div>
							</div>
						)}
						{tab === 'backups' && (
							<>
								<section className="ram-section backup-actions">
									<div>
										<h3>{tr('Respaldo de la instancia', 'Instance backup')}</h3>
										<p>
											{tr(
												'Guarda una copia privada de la instancia y sus archivos locales.',
												'Keep a private copy of this instance and its local files.'
											)}
										</p>
									</div>
									<button
										className="vr-control"
										disabled={!!busy || !!preparation || running}
										onClick={() =>
											void run('backup', async () => {
												setBackup('');
												setBackup(await invoke<string>('backup_instance', { name: instance.name }));
											})
										}
									>
										{busy === 'backup'
											? tr('Creando respaldo…', 'Creating backup…')
											: tr('Crear respaldo de instancia', 'Back up instance')}
									</button>
								</section>
								{isServer ? (
									quick(
										Globe,
										tr('Copias por mundo', 'Per-world backups'),
										tr(
											'Consulta y restaura las copias de tus mundos.',
											'Browse and restore world backups.'
										),
										() => changeTab('worlds')
									)
								) : (
									<WorldBackups instance={instance} />
								)}
							</>
						)}
						{tab === 'mods' &&
							supportsMods &&
							(isServer && blockedContent ? (
								blockedHint
							) : !isServer && instance.loader === 'vanilla' ? (
								<p>{t('instanceDetail.modsNotSupportedVanilla')}</p>
							) : (
								<ContentManager key={instance.name} instance={instance} kind="mod" />
							))}
						{tab === 'shaders' && shaderCompatible && <ShadersPanel instance={instance} />}{' '}
						{tab === 'resourcepacks' && <ContentManager instance={instance} kind="resourcepack" />}{' '}
						{tab === 'screenshots' && <ScreenshotsPanel instance={instance} />}{' '}
						{tab === 'plugins' &&
							supportsPlugins &&
							!managed &&
							(blockedContent ? (
								blockedHint
							) : (
								<ContentManager key={instance.name} instance={instance} kind="plugin" />
							))}
						{tab === 'servers' && !isServer && <InstanceServers />}{' '}
						{tab === 'worlds' && (
							<ServerWorlds instance={instance} running={running} advanced={advanced} />
						)}{' '}
						{tab === 'files' && <ServerFileManager ref={fileEditor} instance={instance} />}{' '}
						{tab === 'console' && <ServerConsole instance={instance} />}
					</div>
				</div>
			</div>
			{ask === 'delete' && (
				<ConfirmDialog
					title={t('instanceDetail.deleteTitle')}
					message={t('instanceDetail.deleteMessage', { name: instance.name })}
					confirmLabel={t('instanceDetail.delete')}
					danger
					onCancel={() => setAsk(null)}
					onConfirm={() => {
						setAsk(null);
						void run('delete', async () => {
							await deleteInstance(instance.name);
							onChanged(null);
						});
					}}
				/>
			)}
			{ask === 'multi' && (
				<ConfirmDialog
					title={t('instanceDetail.multiInstanceTitle')}
					message={
						multiInstanceWarningKind(otherRunning, shared.user) === 'same-account'
							? t('instanceDetail.multiInstanceSameAccount')
							: t('instanceDetail.multiInstanceDifferentAccount')
					}
					confirmLabel={t('instanceDetail.multiInstanceProceed')}
					checkboxLabel={t('instanceDetail.multiInstanceDontAskAgain')}
					checked={dontAsk}
					onChecked={setDontAsk}
					onCancel={() => setAsk(null)}
					onConfirm={() => {
						setAsk(null);
						void run('play', async () => {
							if (dontAsk && appState.settings) {
								try {
									await patchSettings({ multi_instance_warning_dismissed: true });
									appState.settings.multi_instance_warning_dismissed = true;
								} catch {
									/* do not block launch */
								}
							}
							await launchInstance(instance.name);
						});
					}}
				/>
			)}
			{ask === 'eula' && (
				<ConfirmDialog
					title={tr('EULA de Minecraft', 'Minecraft EULA')}
					message={tr(
						'Lee los términos en minecraft.net/eula. Acepta solo si estás de acuerdo en cumplirlos para este servidor.',
						'Read the terms at minecraft.net/eula. Accept only if you agree to follow them for this server.'
					)}
					confirmLabel={tr('Acepto la EULA', 'I accept the EULA')}
					onCancel={() => setAsk(null)}
					onConfirm={() => {
						setAsk(null);
						void run('server', async () => {
							await acceptServerEula(instance.name);
							await launchServer(instance.name);
						});
					}}
				/>
			)}
			{picker && (
				<InstanceIconPicker
					instanceName={instance.name}
					onClose={() => setPicker(false)}
					onChanged={() => {
						bumpInstanceIcon(instance.name);
						void loadIcon();
					}}
				/>
			)}
		</div>
	);
}
