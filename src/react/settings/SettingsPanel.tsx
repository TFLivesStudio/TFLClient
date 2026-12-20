import { useEffect, useLayoutEffect, useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import { useStore } from 'zustand';
import {
	FolderOpen,
	Copy,
	Layers,
	GitBranch,
	CloudDownload,
	Globe2,
	X,
	Check,
	Trash2,
	Plus,
	Gamepad2,
	Loader2,
	SlidersHorizontal,
	Users,
	Palette,
	WandSparkles,
	Download,
	RefreshCw,
	Terminal,
	Search,
	AlertTriangle
} from 'lucide-react';
import { writeText } from '@tauri-apps/plugin-clipboard-manager';
import {
	getSystemStatus,
	patchSettings,
	getRecommendedRam,
	getJavaStatus,
	getUserList,
	switchUser,
	removeUser,
	addOfflineAccount,
	getCurrentUser,
	accountSessionStatuses
} from '$lib/api';
import { authText, authError } from '$lib/i18n/auth';
import { tr } from '$lib/i18n/experience';
import {
	PAGES,
	searchSettings,
	setting,
	isSettingVisible,
	type SettingId,
	type SettingsPage
} from '$lib/settings/catalog';
import { settingsIntent, openModal } from '$lib/state/uiState';
import { navigate } from '$lib/visual/navigation';
import { modalFocus } from '$lib/visual/modalFocus';
import { appState } from '$lib/state/state';
import {
	updateState,
	checkForUpdates,
	downloadUpdate,
	installDownloadedUpdate,
	retryUpdate
} from '$lib/state/updateState';
import { canStartCheck, progressPercent } from '$lib/state/updateMachine';
import { t, i18nState } from '$lib/i18n/index';
import { experience, experienceStatus, setExperienceMode } from '$lib/state/experience';
import { settingsSaveStatus } from '$lib/state/settingsSave';
import type { MinecraftUser, JavaStatus, Settings } from '$lib/types/types';
import { formatVersion } from '$lib/version';
import { projectState } from '$lib/state/observable';
import { MicrosoftSignIn } from '../MicrosoftSignIn';
import { ConsoleSettings } from '../console/ConsoleSettings';
import { SettingGroup } from '../console/SettingGroup';
import { BackgroundSettings } from '../backgrounds/BackgroundSettings';
import WakeSlider from '../controls/WakeSlider';
import { LanguagePicker, AppearanceSettings, LaunchSettings } from './PreferenceLeaves';
import { AddonSettings, IntegrationsSettings } from './Extensions';
import './settings-panel.css';
const shared = projectState(() => ({
	settings: appState.settings ? { ...appState.settings } : null,
	currentUser: appState.currentUser,
	mode: experience.mode,
	saving: experienceStatus.saving,
	experienceError: experienceStatus.error,
	saveError: settingsSaveStatus.error,
	pending: settingsSaveStatus.pending,
	update: { ...updateState },
	intent: settingsIntent.target,
	locale: i18nState.locale
}));
const icons = {
	general: SlidersHorizontal,
	appearance: Palette,
	scenes: WandSparkles,
	game: Gamepad2,
	accounts: Users,
	console: Terminal,
	integrations: WandSparkles,
	addons: Plus,
	updates: RefreshCw
};
function readPreference(key: string, fallback: string) {
	try {
		return localStorage.getItem(key) ?? fallback;
	} catch {
		return fallback;
	}
}
function applyPreference(key: string, attribute: string, value: string, defaultValue: string) {
	localStorage.setItem(key, value);
	if (value === defaultValue) document.documentElement.removeAttribute(attribute);
	else document.documentElement.setAttribute(attribute, value);
}
function BetaConfirmation({
	onConfirm,
	onCancel
}: {
	onConfirm: () => void;
	onCancel: () => void;
}) {
	const ref = useRef<HTMLDivElement>(null),
		cancelRef = useRef(onCancel);
	cancelRef.current = onCancel;
	useLayoutEffect(() => {
		if (!ref.current) return;
		const focus = modalFocus(ref.current, () => cancelRef.current());
		return () => focus.destroy();
	}, []);
	return createPortal(
		<div
			className="react-settings-confirm"
			onClick={(e) => {
				if (e.target === e.currentTarget) onCancel();
			}}
		>
			<div
				ref={ref}
				role="alertdialog"
				aria-modal="true"
				aria-labelledby="beta-warning-title"
				className="react-settings-confirm-card"
			>
				<AlertTriangle size={24} />
				<h3 id="beta-warning-title">{t('settings.updates.betaWarningTitle')}</h3>
				<p>{t('settings.updates.betaWarningMessage')}</p>
				<div className="choice-row">
					<button className="vr-control" onClick={onCancel}>
						{t('common.cancel')}
					</button>
					<button className="vr-control primary" data-pixel-control="primary" onClick={onConfirm}>
						{t('settings.updates.betaWarningConfirm')}
					</button>
				</div>
			</div>
		</div>,
		document.body
	);
}
export default function SettingsPanel({
	onClose,
	workspace = false
}: {
	onClose: () => void;
	workspace?: boolean;
}) {
	const s = useStore(shared, (x) => x.value),
		advanced = s.mode === 'advanced',
		settings = s.settings,
		update = s.update;
	const [tab, setTab] = useState<SettingsPage>('general'),
		[query, setQuery] = useState(''),
		[returnQuery, setReturnQuery] = useState(''),
		[highlighted, setHighlighted] = useState<SettingId | null>(null);
	const [instancesPath, setInstancesPath] = useState(''),
		[pathMessage, setPathMessage] = useState(''),
		[settingsError, setError] = useState(''),
		[ramMessage, setRamMessage] = useState('');
	const [surface, setSurface] = useState(() => readPreference('tfl-surface', 'obsidian')),
		[font, setFont] = useState(() => readPreference('tfl-font', 'system')),
		[density, setDensity] = useState(() => readPreference('tfl-density', 'comfortable')),
		[cards, setCards] = useState(() => readPreference('tfl-card-style', 'rich'));
	const [ramTotal, setRamTotal] = useState<number | null>(null),
		[minRam, setMinRam] = useState(settings?.min_memory ?? 1024),
		[maxRam, setMaxRam] = useState(settings?.max_memory ?? 2048),
		[savingRam, setSavingRam] = useState(false);
	const [users, setUsers] = useState<MinecraftUser[]>([]),
		[newOfflineName, setNewOfflineName] = useState(''),
		[accountBusy, setAccountBusy] = useState(false),
		[showMicrosoft, setShowMicrosoft] = useState(false),
		[reauthUuid, setReauthUuid] = useState<string | undefined>(),
		[sessionStates, setSessionStates] = useState<Record<string, string>>({}),
		[javaStatuses, setJavaStatuses] = useState<JavaStatus[]>([]),
		[betaWarning, setBetaWarning] = useState(false);
	const panel = useRef<HTMLDivElement>(null),
		body = useRef<HTMLDivElement>(null),
		closeRef = useRef(onClose),
		alive = useRef(false),
		accountLock = useRef(false),
		ramTimer = useRef<ReturnType<typeof setTimeout> | undefined>(undefined),
		ram = useRef({ min: minRam, max: maxRam }),
		highlightTimer = useRef<ReturnType<typeof setTimeout> | undefined>(undefined);
	closeRef.current = onClose;
	useLayoutEffect(() => {
		if (workspace || !panel.current) return;
		const trap = modalFocus(panel.current, () => closeRef.current());
		return () => trap.destroy();
	}, [workspace]);
	useEffect(() => {
		alive.current = true;
		void getSystemStatus()
			.then((v) => {
				if (alive.current) setInstancesPath(v.instances_dir);
			})
			.catch(() => {});
		void getRecommendedRam()
			.then((v) => {
				if (alive.current) setRamTotal(v.total_mb);
			})
			.catch(() => {});
		return () => {
			alive.current = false;
			clearTimeout(highlightTimer.current);
			if (ramTimer.current) void saveRam();
		};
	}, []);
	useEffect(() => {
		if (!advanced && tab === 'updates') setTab('general');
	}, [advanced, tab]);
	const page = PAGES.find((p) => p.id === tab)!;
	const pages = PAGES.filter((p) => advanced || p.id !== 'updates');
	const results = searchSettings(query, tr).filter((x) => isSettingVisible(x.id, s.mode));
	function selectTab(next: SettingsPage) {
		setTab(next);
		body.current?.scrollTo(0, 0);
	}
	function jump(id: SettingId) {
		setReturnQuery((q) => query || q);
		setQuery('');
		selectTab(setting(id).page);
		setHighlighted(id);
		clearTimeout(highlightTimer.current);
		highlightTimer.current = setTimeout(() => setHighlighted(null), 3500);
	}
	useEffect(() => {
		if (s.intent) {
			const target = s.intent;
			settingsIntent.target = null;
			jump(target);
		}
	}, [s.intent]);
	useEffect(() => {
		if (!highlighted) return;
		let current: HTMLElement | null = null;
		let attempts = 0;
		let timer: ReturnType<typeof setTimeout>;
		const find = () => {
			current =
				body.current?.querySelector<HTMLElement>('[data-setting="' + highlighted + '"]') ?? null;
			if (current) {
				current.setAttribute('data-highlighted', '');
				current.scrollIntoView({ block: 'start', behavior: 'instant' });
				current.focus({ preventScroll: true });
			} else if (attempts++ < 8) timer = setTimeout(find, 40);
		};
		timer = setTimeout(find, 0);
		return () => {
			clearTimeout(timer);
			current?.removeAttribute('data-highlighted');
		};
	}, [highlighted, tab]);
	async function loadAccounts() {
		try {
			const next = await getUserList(),
				states = await accountSessionStatuses();
			if (alive.current) {
				setUsers(next);
				setSessionStates(Object.fromEntries((states || []).map((v) => [v.uuid, v.state])));
			}
		} catch (e) {
			if (alive.current) setError(String(e));
		}
	}
	async function loadJava() {
		try {
			const next = await getJavaStatus();
			if (alive.current) setJavaStatuses(next);
		} catch (e) {
			if (alive.current) setError(String(e));
		}
	}
	useEffect(() => {
		if (tab === 'accounts') void loadAccounts();
		if (tab === 'game') void loadJava();
	}, [tab]);
	async function copyPath() {
		try {
			await writeText(instancesPath);
			setPathMessage(tr('Ruta copiada', 'Path copied'));
		} catch {
			setPathMessage(tr('No se pudo copiar la ruta', 'Could not copy path'));
		}
	}
	async function savePatch(patch: Partial<Settings>) {
		if (!appState.settings) return false;
		try {
			await patchSettings(patch);
			setError('');
			return true;
		} catch (e) {
			setError(String(e));
			return false;
		}
	}
	async function setTheme(theme: 'dark' | 'light') {
		if (await savePatch({ theme })) {
			localStorage.setItem('tfl-theme', theme);
			document.documentElement.setAttribute('data-theme', theme);
		}
	}
	function changeSurface(id: string) {
		if (id === 'oled' && appState.settings?.theme === 'light') return;
		setSurface(id);
		applyPreference('tfl-surface', 'data-surface', id, 'obsidian');
	}
	function changeFont(id: string) {
		setFont(id);
		applyPreference('tfl-font', 'data-font', id, 'system');
	}
	function changeDensity(id: string) {
		setDensity(id);
		applyPreference('tfl-density', 'data-density', id, 'comfortable');
	}
	function changeCards(id: string) {
		setCards(id);
		applyPreference('tfl-card-style', 'data-card-style', id, 'rich');
	}
	const checkUpdate = () =>
		void checkForUpdates({
			userInitiated: true,
			autoDownload: appState.settings?.auto_updates === true
		});
	function toggleBeta() {
		if (!appState.settings) return;
		if (!appState.settings.beta_updates) setBetaWarning(true);
		else void savePatch({ beta_updates: false });
	}
	async function confirmBeta() {
		setBetaWarning(false);
		if (await savePatch({ beta_updates: true })) checkUpdate();
	}
	const toggleAuto = () => void savePatch({ auto_updates: !appState.settings?.auto_updates });
	const toggleMulti = () =>
		void savePatch({
			multi_instance_warning_dismissed: !appState.settings?.multi_instance_warning_dismissed
		});
	async function saveRam() {
		clearTimeout(ramTimer.current);
		ramTimer.current = undefined;
		const { min, max } = ram.current;
		if (!appState.settings) return;
		if (
			!Number.isInteger(min) ||
			!Number.isInteger(max) ||
			min < 512 ||
			max < min ||
			max > 1048576
		) {
			setError(
				tr(
					'Usa valores enteros: mínimo 512 MB y máximo igual o mayor al mínimo.',
					'Use whole numbers: minimum 512 MB and maximum at least the minimum.'
				)
			);
			return;
		}
		setSavingRam(true);
		setError('');
		setRamMessage('');
		try {
			await patchSettings({ min_memory: min, max_memory: max });
			if (alive.current) setRamMessage(tr('Memoria guardada', 'Memory saved'));
		} catch (e) {
			if (alive.current) setError(String(e));
		} finally {
			if (alive.current) setSavingRam(false);
		}
	}
	function changeRam(which: 'min' | 'max', v: number) {
		ram.current[which] = v;
		if (which === 'min') setMinRam(v);
		else setMaxRam(v);
		if (!advanced) {
			clearTimeout(ramTimer.current);
			ramTimer.current = setTimeout(() => void saveRam(), 450);
		}
	}
	async function accountAction(fn: () => Promise<void>) {
		if (accountLock.current) return;
		accountLock.current = true;
		setAccountBusy(true);
		setError('');
		try {
			await fn();
			await loadAccounts();
		} catch (e) {
			setError(authError(String(e)));
		} finally {
			accountLock.current = false;
			setAccountBusy(false);
		}
	}
	const showAuth = (uuid?: string) => {
		setReauthUuid(uuid);
		setShowMicrosoft(true);
	};
	const toggle = (label: string, value: boolean, action: () => void) => (
		<button
			type="button"
			className="preference-switch"
			role="switch"
			aria-label={label}
			aria-checked={value}
			onClick={action}
		>
			<i />
		</button>
	);
	const updatePercent = progressPercent(update);
	const contents = (
		<>
			<div className="panel-header">
				<h2>{t('settings.title')}</h2>
				<div className="settings-mode">
					<span>{formatVersion(__APP_VERSION__)}</span>
					<button
						type="button"
						className="preference-switch"
						role="switch"
						aria-checked={advanced}
						disabled={s.saving}
						onClick={() => void setExperienceMode(advanced ? 'simple' : 'advanced')}
					>
						{tr('Modo avanzado', 'Advanced mode')}
						<i />
					</button>
				</div>
				{!workspace && (
					<button className="close-btn" aria-label={t('settings.close')} onClick={onClose}>
						<X size={16} />
					</button>
				)}
			</div>
			<nav className="panel-tabs" aria-label={t('settings.title')}>
				<label className="settings-search" data-search-control>
					<Search size={14} />
					<input
						type="search"
						value={query}
						onChange={(e) => setQuery(e.target.value)}
						placeholder={tr('Buscar…', 'Search…')}
						aria-label={tr('Buscar ajustes', 'Search settings')}
					/>
				</label>
				{pages.map((p) => {
					const Icon = icons[p.id];
					return (
						<button
							key={p.id}
							type="button"
							className={'ptab' + (tab === p.id && !query.trim() ? ' active' : '')}
							aria-current={tab === p.id && !query.trim() ? 'page' : undefined}
							onClick={() => {
								setQuery('');
								setReturnQuery('');
								selectTab(p.id);
							}}
						>
							<Icon size={16} />
							{tr(p.label[0], p.label[1])}
						</button>
					);
				})}
			</nav>
			<div
				ref={body}
				className={'panel-body' + (tab === 'scenes' && !query.trim() ? ' background-body' : '')}
			>
				{s.experienceError || s.saveError ? (
					<p role="alert">{s.experienceError || s.saveError}</p>
				) : s.pending ? (
					<p role="status" className="hint">
						{tr('Guardando…', 'Saving…')}
					</p>
				) : null}
				{query.trim() ? (
					<>
						<header className="settings-page-heading">
							<h3>{tr('Resultados de búsqueda', 'Search results')}</h3>
							<p>
								{results.length} ·{' '}
								{tr(
									'Cada resultado abre la opción exacta.',
									'Each result opens the exact setting.'
								)}
							</p>
						</header>
						<div className="settings-results">
							{results.length ? (
								results.map((r) => (
									<button className="settings-result" key={r.id} onClick={() => jump(r.id)}>
										<small>
											{tr(
												PAGES.find((p) => p.id === r.page)!.label[0],
												PAGES.find((p) => p.id === r.page)!.label[1]
											)}
										</small>
										<strong>{tr(r.label[0], r.label[1])}</strong>
										<span>{tr('Abrir opción', 'Open setting')} →</span>
									</button>
								))
							) : (
								<p role="status">
									{tr(
										'No encontramos esa opción. Prueba «memoria», «fondo» o «colores».',
										'No matching option. Try “memory”, “background” or “colors”.'
									)}
								</p>
							)}
						</div>
					</>
				) : (
					<>
						{returnQuery && (
							<button
								className="return-search"
								onClick={() => {
									setQuery(returnQuery);
									setReturnQuery('');
								}}
							>
								← {tr('Volver a resultados', 'Back to results')} · {returnQuery}
							</button>
						)}
						<header className="settings-page-heading">
							<h3>{tr(page.label[0], page.label[1])}</h3>
							{advanced && <p>{tr(page.description[0], page.description[1])}</p>}
						</header>
						{tab === 'general' && (
							<>
								<SettingGroup id="language" hideHeading>
									<div className="preference-row language-preference">
										<Globe2 size={18} />
										<strong>{tr('Idioma del launcher', 'Launcher language')}</strong>
										<LanguagePicker />
									</div>
								</SettingGroup>
								{instancesPath && (
									<>
										<div className="preference-row">
											<FolderOpen size={18} />
											<strong>{tr('Carpeta de instancias', 'Instances folder')}</strong>
											<div className="preference-value">
												<code title={instancesPath}>{instancesPath}</code>
												<button
													className="vr-control"
													aria-label={tr('Copiar ruta', 'Copy path')}
													onClick={() => void copyPath()}
												>
													<Copy size={14} />
												</button>
											</div>
										</div>
										{pathMessage && <small role="status">{pathMessage}</small>}
									</>
								)}
								<div className="preference-row">
									<Layers size={18} />
									<div>
										<strong>{tr('Instancias simultáneas', 'Concurrent instances')}</strong>
										<p>
											{tr(
												'Pedir confirmación al abrir otra instancia con la misma cuenta.',
												'Ask before opening another instance with the same account.'
											)}
										</p>
									</div>
									{toggle(
										t('settings.multiInstance.label'),
										!settings?.multi_instance_warning_dismissed,
										toggleMulti
									)}
								</div>
								{advanced && (
									<>
										<div className="preference-row">
											<GitBranch size={18} />
											<div>
												<strong>{tr('Canal de actualizaciones', 'Update channel')}</strong>
												<p>{t('settings.updates.betaHint')}</p>
											</div>
											<div className="preference-value">
												{[false, true].map((beta) => (
													<button
														className="vr-control"
														key={String(beta)}
														aria-pressed={!!settings?.beta_updates === beta}
														onClick={() => {
															if (!!settings?.beta_updates !== beta) toggleBeta();
														}}
													>
														{beta ? 'Beta' : tr('Estable', 'Stable')}
													</button>
												))}
											</div>
										</div>
										<div className="preference-row">
											<CloudDownload size={18} />
											<div>
												<strong>{tr('Descarga automática', 'Automatic download')}</strong>
												<p>
													{tr(
														'Descargar las actualizaciones disponibles en segundo plano.',
														'Download available updates in the background.'
													)}
												</p>
											</div>
											{toggle(
												tr('Descarga automática', 'Automatic download'),
												!!settings?.auto_updates,
												toggleAuto
											)}
										</div>
									</>
								)}
							</>
						)}
						{tab === 'appearance' && (
							<AppearanceSettings
								onTheme={setTheme}
								onSurface={changeSurface}
								onFont={changeFont}
								onDensity={changeDensity}
								onCards={changeCards}
								font={font}
								surface={surface}
								density={density}
								cards={cards}
							/>
						)}
						{tab === 'scenes' && (
							<div className="library-host">
								<BackgroundSettings
									activeTab={
										highlighted === 'background-animated'
											? 'animated'
											: highlighted === 'background-static'
												? 'static'
												: undefined
									}
								/>
							</div>
						)}
						{tab === 'addons' && <AddonSettings />}
						{tab === 'game' && (
							<>
								<SettingGroup id="ram">
									<section>
										<span className="section-label">
											{t('settings.ram.label')}
											{ramTotal && (
												<span className="ram-total">
													{t('settings.ram.detected', { gb: Math.round(ramTotal / 1024) })}
												</span>
											)}
										</span>
										<div className="ram-row">
											<label>
												{t('settings.ram.min')}
												<input
													type="number"
													value={Number.isNaN(minRam) ? '' : minRam}
													min={512}
													step={256}
													onChange={(e) => changeRam('min', e.target.valueAsNumber)}
												/>
											</label>
											<label>
												{t('settings.ram.max')}
												<input
													type="number"
													value={Number.isNaN(maxRam) ? '' : maxRam}
													min={512}
													step={256}
													onChange={(e) => changeRam('max', e.target.valueAsNumber)}
												/>
											</label>
										</div>
										{advanced && (
											<p className="hint">
												{tr(
													'La RAM residente del sistema también necesita espacio. Los ajustes de cada instancia pueden reemplazar estos valores.',
													'Leave memory available for the operating system. Individual instance settings can override these values.'
												)}
											</p>
										)}
										<div className="ram-wake">
											<WakeSlider
												value={maxRam || 512}
												max={Math.max(ramTotal ?? 16384, maxRam || 512)}
												min={512}
												step={256}
												ariaLabel={tr('Límite máximo (MB)', 'Maximum limit (MB)')}
												height={32}
												restHeight={8}
												fillColor="var(--accent)"
												trackColor="var(--border)"
												crestColor="var(--text-accent)"
												showValue
												formatValue={(mb) => mb + ' MB'}
												onChange={(v) => changeRam('max', v)}
											/>
										</div>
										{ramMessage && (
											<p role="status" className="hint">
												{ramMessage}
											</p>
										)}
										{advanced && (
											<button
												className="save-btn"
												disabled={savingRam}
												onClick={() => void saveRam()}
											>
												<Check size={13} />
												{t('settings.ram.save')}
											</button>
										)}
									</section>
								</SettingGroup>
								<SettingGroup id="multi-instance" hint={t('settings.multiInstance.hint')}>
									<span className="section-label">{t('settings.multiInstance.label')}</span>
									<button
										className={
											'choice auto-update-toggle' +
											(!settings?.multi_instance_warning_dismissed ? ' active' : '')
										}
										onClick={toggleMulti}
									>
										{settings?.multi_instance_warning_dismissed
											? t('settings.multiInstance.off')
											: t('settings.multiInstance.on')}
									</button>
								</SettingGroup>
								<LaunchSettings statuses={javaStatuses} onSaved={loadJava} />
							</>
						)}
						{tab === 'accounts' && (
							<>
								<SettingGroup id="accounts">
									<section>
										<span className="section-label">{t('settings.accounts.saved')}</span>
										<div className="accounts-list">
											{users.map((u) => (
												<div
													key={u.uuid}
													className={
														'account-row' + (s.currentUser?.uuid === u.uuid ? ' active' : '')
													}
												>
													<div className="account-info">
														<span className="account-name">{u.username}</span>
														<span className="account-type">
															{u.user_type === 'Cracked'
																? tr('Cuenta offline', 'Offline account')
																: u.user_type}
															{u.user_type === 'Microsoft'
																? ' · ' +
																	(sessionStates[u.uuid] === 'memory'
																		? authText('Sesión temporal', 'Temporary session')
																		: sessionStates[u.uuid] === 'protected'
																			? authText('Sesión protegida', 'Protected session')
																			: authText('Revisar sesión', 'Review session'))
																: ''}
														</span>
													</div>
													{u.user_type === 'Microsoft' && (
														<button
															className="mini-btn"
															disabled={accountBusy || showMicrosoft}
															onClick={() => showAuth(u.uuid)}
														>
															{authText('Renovar sesión', 'Sign in again')}
														</button>
													)}
													{s.currentUser?.uuid !== u.uuid ? (
														<button
															className="mini-btn"
															disabled={accountBusy}
															onClick={() =>
																void accountAction(async () => {
																	appState.currentUser = await switchUser(u.uuid);
																})
															}
														>
															{t('settings.accounts.use')}
														</button>
													) : (
														<span className="active-tag">{t('settings.accounts.active')}</span>
													)}
													<button
														className="mini-icon-btn"
														disabled={accountBusy}
														aria-label={t('settings.accounts.remove')}
														onClick={() =>
															void accountAction(async () => {
																await removeUser(u.uuid);
																appState.currentUser = await getCurrentUser();
															})
														}
													>
														<Trash2 size={13} />
													</button>
												</div>
											))}
										</div>
									</section>
								</SettingGroup>
								<SettingGroup id="account-microsoft">
									<span className="section-label">{t('settings.accounts.addMicrosoft')}</span>
									{showMicrosoft ? (
										<MicrosoftSignIn
											key={reauthUuid ?? 'new'}
											expectedUuid={reauthUuid}
											onDone={async (u) => {
												appState.currentUser = u;
												setShowMicrosoft(false);
												await loadAccounts();
											}}
											onCancel={() => setShowMicrosoft(false)}
										/>
									) : (
										<button className="mini-btn ms-btn" onClick={() => showAuth()}>
											<Gamepad2 size={16} />
											{t('settings.accounts.startMicrosoft')}
										</button>
									)}
								</SettingGroup>
								<SettingGroup id="account-offline">
									<span className="section-label">{t('settings.accounts.addOffline')}</span>
									<form
										className="add-account-row"
										onSubmit={(e) => {
											e.preventDefault();
											if (newOfflineName.trim())
												void accountAction(async () => {
													await addOfflineAccount(newOfflineName.trim());
													setNewOfflineName('');
												});
										}}
									>
										<input
											value={newOfflineName}
											onChange={(e) => setNewOfflineName(e.target.value)}
											placeholder={t('onboarding.usernameLabel')}
											maxLength={16}
										/>
										<button
											className="mini-btn"
											type="submit"
											disabled={accountBusy || !newOfflineName.trim()}
											aria-label={t('settings.accounts.addOffline')}
										>
											<Plus size={13} />
										</button>
									</form>
									{advanced && <p className="hint">{t('onboarding.offlineHint')}</p>}
								</SettingGroup>
								<SettingGroup
									id="account-skin"
									hint={tr(
										'Abre el estudio para ver la skin de tu cuenta activa y gestionar las opciones disponibles.',
										'Open the studio to view your active account skin and manage available options.'
									)}
								>
									<button
										className="save-btn"
										onClick={() => {
											if (workspace) navigate('studio');
											else {
												onClose();
												openModal('skinManager');
											}
										}}
									>
										{tr('Abrir estudio de skins', 'Open skin studio')}
									</button>
								</SettingGroup>
							</>
						)}
						{tab === 'console' && <ConsoleSettings />}
						{tab === 'integrations' && <IntegrationsSettings />}
						{tab === 'updates' && (
							<SettingGroup id="updates" hint={t('settings.updates.hint')}>
								<section>
									<span className="section-label">{t('settings.updates.label')}</span>
									<div className="update-toggles">
										<button
											className={
												'choice auto-update-toggle' + (settings?.auto_updates ? ' active' : '')
											}
											onClick={toggleAuto}
										>
											{settings?.auto_updates
												? t('settings.updates.autoEnabled')
												: t('settings.updates.autoDisabled')}
										</button>
										<button
											className={
												'choice auto-update-toggle' + (settings?.beta_updates ? ' active' : '')
											}
											onClick={toggleBeta}
										>
											{settings?.beta_updates
												? t('settings.updates.betaEnabled')
												: t('settings.updates.betaDisabled')}
										</button>
									</div>
									<p className="hint">{t('settings.updates.betaHint')}</p>
									<p className="hint">
										{t('settings.updates.currentVersion', {
											version: formatVersion(__APP_VERSION__)
										})}
									</p>
									<button
										className="save-btn"
										disabled={!canStartCheck(update)}
										onClick={checkUpdate}
									>
										{update.phase === 'checking' ? (
											<Loader2 size={13} className="spin" />
										) : (
											<RefreshCw size={13} />
										)}{' '}
										{t('settings.updates.check')}
									</button>
									{update.phase === 'none' && update.upToDate && (
										<p className="hint">{t('settings.updates.upToDate')}</p>
									)}
									{update.phase === 'available' && (
										<>
											<p className="hint">
												{t('settings.updates.available', {
													version: formatVersion(update.version ?? '')
												})}
											</p>
											<button className="save-btn" onClick={() => void downloadUpdate()}>
												<Download size={13} />
												{t('settings.updates.download')}
											</button>
										</>
									)}
									{update.phase === 'downloading' && (
										<p className="hint">
											{updatePercent === null
												? t('settings.updates.downloadingUnknown')
												: t('settings.updates.downloading', { percent: updatePercent })}
										</p>
									)}
									{update.phase === 'downloaded' && (
										<>
											<p className="hint">
												{t('settings.updates.ready', {
													version: formatVersion(update.version ?? '')
												})}
											</p>
											<button className="save-btn" onClick={() => void installDownloadedUpdate()}>
												<RefreshCw size={13} />
												{t('settings.updates.restart')}
											</button>
										</>
									)}
									{update.phase === 'installing' && (
										<p className="hint">{t('settings.updates.installing')}</p>
									)}
									{update.phase === 'error' && update.error && (
										<>
											<p className="error">{update.error.message}</p>
											<button className="save-btn" onClick={() => void retryUpdate()}>
												<RefreshCw size={13} />
												{t('settings.updates.retry')}
											</button>
										</>
									)}
								</section>
							</SettingGroup>
						)}
						{settingsError && (
							<p className="error" role="alert">
								{settingsError}
							</p>
						)}
					</>
				)}
			</div>
		</>
	);
	return (
		<div className="react-settings-host">
			{workspace ? (
				<section
					className="panel settings-refresh workspace-panel"
					aria-label={t('settings.title')}
				>
					{contents}
				</section>
			) : (
				<div
					className="overlay"
					onClick={(e) => {
						if (e.target === e.currentTarget) onClose();
					}}
				>
					<div
						ref={panel}
						className="panel settings-refresh"
						role="dialog"
						aria-modal="true"
						aria-label={t('settings.title')}
						tabIndex={-1}
					>
						{contents}
					</div>
				</div>
			)}
			{betaWarning && (
				<BetaConfirmation
					onConfirm={() => void confirmBeta()}
					onCancel={() => setBetaWarning(false)}
				/>
			)}
		</div>
	);
}
