import { useEffect, useState, useRef, useLayoutEffect, Fragment, type CSSProperties } from 'react';
import { createPortal } from 'react-dom';
import { useStore } from 'zustand';
import { convertFileSrc, invoke } from '@tauri-apps/api/core';
import { Image as NativeImage } from '@tauri-apps/api/image';
import { writeImage } from '@tauri-apps/plugin-clipboard-manager';
import {
	Archive,
	RotateCcw,
	Trash2,
	FolderOpen,
	ImageOff,
	Copy,
	Check,
	X,
	Upload,
	Search,
	ShieldCheck,
	RefreshCw,
	Wrench,
	Star,
	Cpu,
	MemoryStick,
	Terminal,
	Network,
	History,
	ChartNoAxesColumn
} from 'lucide-react';
import type {
	InstanceData,
	WorldBackup,
	ScreenshotInfo,
	ActivityEntry,
	ServerConnectionInfo,
	ServerStatus
} from '$lib/types/types';
import {
	getWorldBackups,
	createWorldBackup,
	restoreWorldBackup,
	deleteWorldBackup,
	getInstanceScreenshots,
	deleteScreenshot,
	openScreenshotsFolder,
	pickImageFile,
	setInstanceIcon
} from '$lib/api';
import { getRecentActivity } from '$lib/api/activity';
import { getConsoleMetrics } from '$lib/api/instances';
import { pingServer } from '$lib/api/servers';
import {
	checkSelectionUpdate,
	verifySelectionIntegrity,
	repairSelectionInstance,
	installSelectionTarget,
	type SelectionUpdateInfo
} from '$lib/api/tflSelection';
import { instanceDisplayName, releaseLabel } from '$lib/selection-identity';
import { tr } from '$lib/i18n/experience';
import { t, i18nState } from '$lib/i18n/index';
import { vr } from '$lib/i18n/refresh';
import {
	instanceVisual,
	setInstanceVisual,
	visual,
	preferenceStatus
} from '$lib/visual/preferences';
import { normalized } from '$lib/settings/catalog';
import { modalFocus } from '$lib/visual/modalFocus';
import { appendSample, sampleStats, chartPath, type Sample } from '$lib/console/model';
import { projectState } from '$lib/state/observable';
import { ConfirmDialog } from './ServerEditors';
import './overview-panels.css';
const date = (seconds: number) =>
	new Date(seconds * 1000).toLocaleString(i18nState.locale, {
		dateStyle: 'medium',
		timeStyle: 'short'
	});
const bytes = (n: number) =>
	n < 1048576 ? Math.max(1, Math.round(n / 1024)) + ' KB' : (n / 1048576).toFixed(1) + ' MB';
export function WorldBackups({ instance }: { instance: InstanceData }) {
	const [items, setItems] = useState<WorldBackup[]>([]),
		[loading, setLoading] = useState(true),
		[busy, setBusy] = useState(false),
		[message, setMessage] = useState(''),
		[error, setError] = useState(''),
		[ask, setAsk] = useState<{ item: WorldBackup; restore: boolean } | null>(null);
	async function refresh() {
		try {
			setItems(await getWorldBackups(instance.name));
		} catch (e) {
			setError(String(e));
		} finally {
			setLoading(false);
		}
	}
	useEffect(() => {
		void refresh();
	}, [instance.name]);
	async function run(action: () => Promise<void>) {
		if (busy) return;
		setBusy(true);
		setError('');
		setMessage('');
		try {
			await action();
			await refresh();
		} catch (e) {
			setError(String(e));
		} finally {
			setBusy(false);
		}
	}
	return (
		<section className="react-instance-panel">
			<div className="instance-panel-actions">
				<strong>{t('worldBackups.title')}</strong>
				<button
					className="vr-control primary"
					disabled={busy}
					onClick={() =>
						void run(async () => {
							setMessage(
								(await createWorldBackup(instance.name))
									? t('worldBackups.created')
									: t('worldBackups.noWorlds')
							);
						})
					}
				>
					<Archive size={15} />
					{t('worldBackups.create')}
				</button>
			</div>
			<p>{t('worldBackups.hint')}</p>
			{loading ? (
				<p>{t('instanceDetail.loading')}</p>
			) : !items.length ? (
				<p>{t('worldBackups.empty')}</p>
			) : (
				items.map((b) => (
					<div className="instance-list-row" key={b.id}>
						<div className="overview-grow">
							<strong>{date(b.created_at)}</strong>
							<small>{bytes(b.size_bytes)}</small>
						</div>
						<button
							className="vr-control"
							disabled={busy}
							onClick={() => setAsk({ item: b, restore: true })}
						>
							<RotateCcw size={13} />
							{t('worldBackups.restore')}
						</button>
						<button
							className="vr-control danger"
							disabled={busy}
							aria-label={t('worldBackups.delete')}
							onClick={() => setAsk({ item: b, restore: false })}
						>
							<Trash2 size={13} />
						</button>
					</div>
				))
			)}
			{message && <p role="status">{message}</p>}
			{error && <p role="alert">{error}</p>}
			{ask && (
				<ConfirmDialog
					title={ask.restore ? t('worldBackups.restoreTitle') : t('worldBackups.delete')}
					message={
						ask.restore
							? t('worldBackups.restoreMessage', { date: date(ask.item.created_at) })
							: ask.item.id
					}
					confirmLabel={ask.restore ? t('worldBackups.restore') : t('worldBackups.delete')}
					danger
					onCancel={() => setAsk(null)}
					onConfirm={() => {
						const a = ask;
						setAsk(null);
						void run(async () => {
							if (a.restore) {
								await restoreWorldBackup(instance.name, a.item.id);
								setMessage(t('worldBackups.restored'));
							} else await deleteWorldBackup(instance.name, a.item.id);
						});
					}}
				/>
			)}
		</section>
	);
}
export function ScreenshotsPanel({ instance }: { instance: InstanceData }) {
	const [shots, setShots] = useState<ScreenshotInfo[]>([]),
		[loading, setLoading] = useState(true),
		[error, setError] = useState(''),
		[preview, setPreview] = useState<ScreenshotInfo | null>(null),
		[copied, setCopied] = useState(''),
		[zoom, setZoom] = useState(1);
	const timer = useRef<ReturnType<typeof setTimeout> | undefined>(undefined),
		dialog = useRef<HTMLDivElement>(null);
	useEffect(() => {
		let live = true;
		setLoading(true);
		void getInstanceScreenshots(instance.name)
			.then((v) => {
				if (live) setShots(v);
			})
			.catch((e) => {
				if (live) setError(String(e));
			})
			.finally(() => {
				if (live) setLoading(false);
			});
		return () => {
			live = false;
			clearTimeout(timer.current);
		};
	}, [instance.name]);
	useLayoutEffect(() => {
		if (!preview || !dialog.current) return;
		const trap = modalFocus(dialog.current, () => setPreview(null));
		return () => trap.destroy();
	}, [preview]);
	async function copy(shot: ScreenshotInfo) {
		try {
			await writeImage(await NativeImage.fromPath(shot.path));
			setCopied(shot.filename);
			clearTimeout(timer.current);
			timer.current = setTimeout(() => setCopied(''), 1500);
		} catch (e) {
			setError(String(e));
		}
	}
	async function remove(shot: ScreenshotInfo) {
		try {
			await deleteScreenshot(instance.name, shot.filename);
			setShots((v) => v.filter((s) => s.filename !== shot.filename));
			if (preview?.filename === shot.filename) setPreview(null);
		} catch (e) {
			setError(String(e));
		}
	}
	return (
		<section className="react-instance-panel">
			<div className="instance-panel-actions">
				<p className="overview-grow">{t('screenshotsPanel.hint')}</p>
				<button
					className="vr-control"
					onClick={() =>
						void openScreenshotsFolder(instance.name).catch((e) => setError(String(e)))
					}
				>
					<FolderOpen size={14} />
					{t('screenshotsPanel.openFolder')}
				</button>
			</div>
			{error && <p role="alert">{error}</p>}
			{loading ? (
				<p>{t('instanceDetail.loading')}</p>
			) : !shots.length ? (
				<p>
					<ImageOff size={22} />
					{t('screenshotsPanel.empty')}
				</p>
			) : (
				<div className="screenshot-grid">
					{shots.map((s) => (
						<article key={s.filename}>
							<button
								className="screenshot-preview"
								onClick={() => {
									setZoom(1);
									setPreview(s);
								}}
							>
								<img src={convertFileSrc(s.path)} alt={s.filename} loading="lazy" />
							</button>
							<div className="instance-panel-actions">
								<small className="overview-grow">{new Date(s.modified_ms).toLocaleString()}</small>
								<button
									className="vr-control"
									aria-label={t('screenshotsPanel.copyImage')}
									onClick={() => void copy(s)}
								>
									{copied === s.filename ? <Check size={13} /> : <Copy size={13} />}
								</button>
								<button
									className="vr-control danger"
									aria-label={t('screenshotsPanel.delete')}
									onClick={() => void remove(s)}
								>
									<Trash2 size={13} />
								</button>
							</div>
						</article>
					))}
				</div>
			)}
			{preview &&
				createPortal(
					<div
						className="instance-modal-shade screenshot-lightbox"
						onClick={(e) => {
							if (e.target === e.currentTarget) setPreview(null);
						}}
					>
						<div
							ref={dialog}
							role="dialog"
							aria-modal="true"
							aria-label={preview.filename}
							tabIndex={-1}
						>
							<div className="instance-panel-actions">
								<strong>{preview.filename}</strong>
								<button className="vr-control" onClick={() => void copy(preview)}>
									{copied === preview.filename ? <Check size={16} /> : <Copy size={16} />}
								</button>
								<button
									className="vr-control"
									onClick={() => setPreview(null)}
									aria-label={t('settings.close')}
								>
									<X size={16} />
								</button>
							</div>
							<div
								className="screenshot-frame"
								onWheel={(e) => setZoom((v) => Math.max(1, Math.min(4, v - e.deltaY * 0.0015)))}
							>
								<img
									src={convertFileSrc(preview.path)}
									alt={preview.filename}
									style={{ transform: 'scale(' + zoom + ')' }}
								/>
							</div>
						</div>
					</div>,
					document.body
				)}
		</section>
	);
}
export function ManagedClientPanel({
	instance,
	running,
	onUpdated
}: {
	instance: InstanceData;
	running: boolean;
	onUpdated: (v: InstanceData) => void;
}) {
	const [busy, setBusy] = useState(false),
		[message, setMessage] = useState(''),
		[error, setError] = useState(''),
		[update, setUpdate] = useState<SelectionUpdateInfo | null>(null);
	async function run(action: () => Promise<void>) {
		if (busy) return;
		setBusy(true);
		setMessage('');
		setError('');
		try {
			await action();
		} catch (e) {
			setError(String(e));
		} finally {
			setBusy(false);
		}
	}
	const sel = instance.selection;
	if (!sel) return null;
	return (
		<section className="react-instance-panel">
			<h3>
				<ShieldCheck size={18} /> {instanceDisplayName(instance)}
			</h3>
			<p>
				TFL Selection · Minecraft {instance.mc_version} · {releaseLabel(sel.release, sel.channel)} ·{' '}
				{running ? tr('En ejecución', 'Running') : tr('Instalado', 'Installed')}
			</p>
			<div className="instance-panel-actions">
				<button
					className="vr-control"
					disabled={busy}
					onClick={() =>
						void run(async () => {
							const u = await checkSelectionUpdate(instance.name);
							setUpdate(u);
							if (!u) setMessage(tr('Tu cliente está al día.', 'Your client is up to date.'));
						})
					}
				>
					<RefreshCw size={15} />
					{tr('Buscar actualizaciones', 'Check for updates')}
				</button>
				<button
					className="vr-control"
					disabled={busy || running}
					onClick={() =>
						void run(async () =>
							setMessage(
								(await verifySelectionIntegrity(instance.name)).is_valid
									? tr('Integridad verificada.', 'Integrity verified.')
									: tr('El cliente necesita reparación.', 'The client needs repair.')
							)
						)
					}
				>
					<ShieldCheck size={15} />
					{tr('Verificar', 'Verify')}
				</button>
				<button
					className="vr-control"
					disabled={busy || running}
					onClick={() =>
						void run(async () => {
							await repairSelectionInstance(instance.name);
							setMessage(
								tr(
									'Cliente reparado. Tus mundos y opciones se conservan.',
									'Client repaired. Your worlds and settings are preserved.'
								)
							);
						})
					}
				>
					<Wrench size={15} />
					{tr('Reparar', 'Repair')}
				</button>
			</div>
			{update && (
				<div className="instance-panel-actions">
					<span>{releaseLabel(update.latest_release, update.channel)}</span>
					<button
						className="vr-control primary"
						disabled={busy || running}
						onClick={() =>
							void run(async () => {
								onUpdated(
									await installSelectionTarget(instance.name, update.target_id, update.channel)
								);
								setUpdate(null);
								setMessage(tr('Cliente actualizado.', 'Client updated.'));
							})
						}
					>
						{tr('Actualizar cliente', 'Update client')}
					</button>
				</div>
			)}
			<a
				href={
					'https://github.com/TFLivesStudio/TFLClientSelection/releases/tag/selection-' +
					encodeURIComponent(sel.target_id) +
					'-v' +
					encodeURIComponent(sel.release)
				}
				target="_blank"
				rel="noreferrer"
			>
				{tr('Código, licencias y documentación', 'Source, licenses and documentation')} ↗
			</a>
			{busy && <p role="status">{tr('Procesando…', 'Working…')}</p>}
			{message && <p role="status">{message}</p>}
			{error && <p role="alert">{error}</p>}
		</section>
	);
}
const appearance = projectState(() => ({
	instances: { ...visual.instances },
	groups: [...visual.groups],
	error: preferenceStatus.error
}));
export function InstanceAppearance({ id }: { id: string }) {
	const state = useStore(appearance, (s) => s.value),
		meta = instanceVisual(id);
	return (
		<section className="react-instance-panel">
			<div className="instance-panel-actions">
				<strong>{tr('Organización', 'Organization')}</strong>
				<button
					className="vr-control"
					aria-pressed={meta.favorite}
					onClick={() => setInstanceVisual(id, { favorite: !meta.favorite })}
				>
					<Star size={15} />
					{vr('favorite')}
				</button>
			</div>
			<label>
				{vr('group')}{' '}
				<select
					value={meta.group}
					onChange={(e) => setInstanceVisual(id, { group: e.target.value })}
				>
					<option value="">{vr('ungrouped')}</option>
					{state.groups.map((g) => (
						<option key={g}>{g}</option>
					))}
				</select>
			</label>
			{state.error && <p role="alert">{vr('saveError')}</p>}
		</section>
	);
}
export function ClientOverview({
	instance,
	loader,
	playTime,
	last,
	running
}: {
	instance: InstanceData;
	loader: string;
	playTime: string;
	last: string;
	running: boolean;
}) {
	const name = instance.name;
	const [sessions, setSessions] = useState<ActivityEntry[]>([]),
		[failed, setFailed] = useState(false);
	useEffect(() => {
		let live = true;
		setSessions([]);
		setFailed(false);
		void getRecentActivity()
			.then((v) => {
				if (live) setSessions(v.filter((e) => e.instance_name === name));
			})
			.catch(() => {
				if (live) setFailed(true);
			});
		return () => {
			live = false;
		};
	}, [name]);
	const days = Array.from({ length: 7 }, (_, i) =>
			new Date(2024, 0, 1 + i).toLocaleDateString(i18nState.locale, { weekday: 'short' })
		),
		counts = Array<number>(168).fill(0);
	for (const e of sessions) {
		const start = new Date((e.ended_at - e.duration_secs) * 1000);
		counts[((start.getDay() + 6) % 7) * 24 + start.getHours()]++;
	}
	const peak = Math.max(1, ...counts);

	const duration = (n: number) =>
		n >= 3600
			? Math.floor(n / 3600) + 'h ' + Math.floor((n % 3600) / 60) + 'm'
			: Math.floor(n / 60) + 'm';
	const fact = (label: string, value: string) => (
		<div className="overview-fact">
			<small>{label}</small>
			<strong>{value}</strong>
		</div>
	);
	return (
		<div className="overview-summary reference-overview">
			<section className="react-instance-panel overview-install">
				<h2>{instanceDisplayName(instance)}</h2>
				<div className="overview-dates">
					<span>
						<History size={14} />
						{tr('Última partida', 'Last played')}: {last}
					</span>
					<span>{running ? vr('running') : vr('stopped')}</span>
				</div>
				<div className="overview-fact-grid">
					{fact(tr('Versión de Minecraft', 'Minecraft version'), instance.mc_version)}
					{fact(tr('Cargador', 'Loader'), loader)}
					{fact(
						tr('Memoria', 'Memory'),
						instance.max_memory ? instance.max_memory + ' MB' : tr('Global', 'Global')
					)}
				</div>
			</section>
			<section className="react-instance-panel overview-time">
				<h3>
					<History size={15} />
					{tr('Tiempo de juego', 'Play time')}
				</h3>
				<strong className="overview-big">{playTime}</strong>
				<div className="overview-fact-grid">
					{fact(
						tr('Promedio', 'Average'),
						sessions.length
							? duration(sessions.reduce((n, v) => n + v.duration_secs, 0) / sessions.length)
							: '—'
					)}
					{fact(
						tr('Más larga', 'Longest'),
						sessions.length ? duration(Math.max(...sessions.map((v) => v.duration_secs))) : '—'
					)}
				</div>
			</section>
			<section className="react-instance-panel overview-recent">
				<h3>
					<History size={15} />
					{tr('Sesiones recientes', 'Recent sessions')}
				</h3>
				{sessions.length ? (
					[...sessions]
						.sort((a, b) => b.ended_at - a.ended_at)
						.slice(0, 5)
						.map((v) => (
							<div className="instance-list-row" key={v.id}>
								<span className="overview-grow" title={date(v.ended_at)}>
									{date(v.ended_at)}
								</span>
								<strong>{duration(v.duration_secs)}</strong>
							</div>
						))
				) : (
					<p>
						{failed
							? tr('No se pudo leer el historial.', 'Could not load history.')
							: tr('Sin sesiones registradas.', 'No recorded sessions.')}
					</p>
				)}
			</section>
			<section className="react-instance-panel overview-heat">
				<h3>
					<ChartNoAxesColumn size={15} />
					{tr('Mapa de actividad', 'Activity heatmap')}
				</h3>
				<div className="activity-map">
					<span />
					{Array.from({ length: 24 }, (_, h) => (
						<span key={h}>{h % 2 ? '' : String(h).padStart(2, '0')}</span>
					))}
					{days.map((day, i) => (
						<Fragment key={i}>
							<span>{day}</span>
							{counts.slice(i * 24, i * 24 + 24).map((n, h) => (
								<i
									key={h}
									style={{ '--intensity': n ? 30 + (70 * n) / peak + '%' : '0%' } as CSSProperties}
									title={day + ' ' + h + ':00 · ' + n}
								/>
							))}
						</Fragment>
					))}
				</div>
			</section>
			<section className="react-instance-panel overview-session-info">
				<h3>
					<History size={15} />
					{tr('Actividad registrada', 'Recorded activity')}
				</h3>
				<div className="overview-fact-grid">
					{fact(tr('Sesiones', 'Sessions'), String(sessions.length))}
					{fact(
						tr('Tiempo registrado', 'Recorded time'),
						duration(sessions.reduce((n, v) => n + v.duration_secs, 0))
					)}
				</div>
				<p>
					{tr(
						'El historial actual no registra servidores visitados.',
						'The current history does not record visited servers.'
					)}
				</p>
			</section>
		</div>
	);
}
export function ServerDashboard({
	instance,
	running,
	connection,
	onConsole
}: {
	instance: InstanceData;
	running: boolean;
	connection: ServerConnectionInfo | null;
	onConsole: () => void;
}) {
	const [history, setHistory] = useState<Sample[]>([]),
		[visible, setVisible] = useState(!document.hidden),
		[seconds, setSeconds] = useState(60),
		[live, setLive] = useState<ServerStatus | null>(null);
	useEffect(() => {
		const f = () => setVisible(!document.hidden);
		document.addEventListener('visibilitychange', f);
		return () => document.removeEventListener('visibilitychange', f);
	}, []);
	useEffect(() => {
		if (!running) {
			setHistory([]);
			return;
		}
		if (!visible) return;
		let active = true,
			timer: ReturnType<typeof setTimeout>;
		async function sample() {
			const r = await getConsoleMetrics(instance.name).catch(() => null);
			if (!active) return;
			setHistory((h) => appendSample(h, sampleStats(r)));
			timer = setTimeout(sample, 2000);
		}
		void sample();
		return () => {
			active = false;
			clearTimeout(timer);
		};
	}, [instance.name, running, visible]);
	useEffect(() => {
		const port = connection?.port,
			lan = connection?.local_ip;
		setLive(null);
		if (!running || !visible || !port) return;
		let active = true,
			timer: ReturnType<typeof setTimeout>;
		async function poll() {
			try {
				let s = await pingServer('127.0.0.1:' + port);
				if (active && !s.online && lan && lan !== '127.0.0.1')
					s = await pingServer(lan + ':' + port);
				if (active) setLive(s.online ? s : null);
			} catch {
				if (active) setLive(null);
			} finally {
				if (active) timer = setTimeout(poll, 15000);
			}
		}
		void poll();
		return () => {
			active = false;
			clearTimeout(timer);
		};
	}, [connection?.port, connection?.local_ip, running, visible]);
	const latest = history.at(-1),
		metrics = [
			{
				key: 'cpu',
				title: tr('Procesador', 'Processor'),
				Icon: Cpu,
				value: latest?.total,
				unit: '%',
				ceiling: 100
			},
			{
				key: 'ram',
				title: tr('Memoria', 'Memory'),
				Icon: MemoryStick,
				value: latest?.ram,
				unit: ' MB',
				ceiling: Math.max(instance.max_memory ?? 1024, ...history.map((s) => s.ram ?? 0))
			}
		] as const;
	return (
		<section className="react-instance-panel">
			<div className="overview-facts">
				<div>
					<small>{vr('status')}</small>
					<strong>{running ? vr('running') : vr('stopped')}</strong>
				</div>
				<div>
					<small>{vr('server')}</small>
					<strong>
						{instance.server_type} · {instance.mc_version}
					</strong>
				</div>
				<div>
					<small>
						<Network size={13} /> LAN
					</small>
					<strong>
						{connection?.local_ip ? connection.local_ip + ':' + connection.port : '—'}
					</strong>
				</div>
				<div>
					<small>{tr('Jugadores', 'Players')}</small>
					<strong>
						{live?.players_online != null && live.players_max != null
							? live.players_online + ' / ' + live.players_max
							: tr('Sin datos', 'No data')}
					</strong>
				</div>
			</div>
			<div className="overview-columns">
				{metrics.map((m) => (
					<section key={m.key} className="react-instance-panel">
						<h3>
							<m.Icon size={16} /> {m.title} ·{' '}
							{m.value == null ? '—' : m.value.toFixed(m.key === 'cpu' ? 1 : 0) + m.unit}
						</h3>
						<div className="overview-plot">
							{latest && m.value != null ? (
								<svg viewBox="0 0 400 100" preserveAspectRatio="none">
									<path
										d={chartPath(history, m.key, 'total', latest.time, seconds, m.ceiling)}
										fill="none"
										vectorEffect="non-scaling-stroke"
										stroke="currentColor"
										strokeWidth={2}
									/>
								</svg>
							) : (
								<p>
									{running
										? tr('Esperando datos…', 'Waiting for data…')
										: tr('Servidor detenido', 'Server stopped')}
								</p>
							)}
						</div>
					</section>
				))}
			</div>
			<div className="instance-panel-actions">
				<button className="vr-control" onClick={onConsole}>
					<Terminal size={16} />
					{vr('console')}
				</button>
				{[30, 60, 180].map((v) => (
					<button
						className="vr-control"
						key={v}
						aria-pressed={seconds === v}
						onClick={() => setSeconds(v)}
					>
						{v} s
					</button>
				))}
			</div>
		</section>
	);
}
type IconPreset = { id: string; data_url: string };
export function InstanceIconPicker({
	instanceName,
	onClose,
	onChanged
}: {
	instanceName: string;
	onClose: () => void;
	onChanged: () => void;
}) {
	const [presets, setPresets] = useState<IconPreset[]>([]),
		[loading, setLoading] = useState(true),
		[query, setQuery] = useState(''),
		[category, setCategory] = useState('all'),
		[selected, setSelected] = useState<IconPreset | null>(null),
		[busy, setBusy] = useState(false),
		[error, setError] = useState('');
	const dialog = useRef<HTMLDivElement>(null),
		close = useRef(onClose);
	close.current = onClose;
	useLayoutEffect(() => {
		if (!dialog.current) return;
		const trap = modalFocus(dialog.current, () => close.current());
		return () => trap.destroy();
	}, []);
	useEffect(() => {
		let live = true;
		void invoke<IconPreset[]>('list_instance_icon_presets')
			.then((v) => {
				if (live) setPresets(v);
			})
			.catch((e) => {
				if (live) setError(String(e));
			})
			.finally(() => {
				if (live) setLoading(false);
			});
		return () => {
			live = false;
		};
	}, []);
	const categories = [
		['all', tr('Todos', 'All')],
		['nature', tr('Naturaleza', 'Nature')],
		['biome', tr('Paisajes', 'Landscapes')],
		['artifact', tr('Artefactos', 'Artifacts')],
		['creature', tr('Criaturas', 'Creatures')],
		['sigil', tr('Emblemas', 'Emblems')],
		['gear', tr('Equipo', 'Gear')],
		['legacy', tr('Clásicos', 'Legacy')]
	];
	const label = (id: string) =>
		id.replace(/^(mob|place|nature|biome|artifact|creature|sigil|gear)-/, '').replace(/[_-]/g, ' ');
	const filtered = presets.filter(
		(p) =>
			(category === 'all' ||
				(/^(nature|biome|artifact|creature|sigil|gear)-/.exec(p.id)?.[1] ?? 'legacy') ===
					category) &&
			normalized(label(p.id)).includes(normalized(query))
	);
	async function choose(upload: boolean) {
		if (busy) return;
		setBusy(true);
		setError('');
		try {
			if (upload) {
				const source = await pickImageFile();
				if (!source) return;
				await setInstanceIcon(instanceName, source);
			} else if (selected)
				await invoke('set_instance_icon_from_preset', {
					name: instanceName,
					presetId: selected.id
				});
			else return;
			onChanged();
			onClose();
		} catch (e) {
			setError(String(e));
		} finally {
			setBusy(false);
		}
	}
	return createPortal(
		<div className="instance-modal-shade">
			<div
				className="react-instance-panel icon-picker"
				ref={dialog}
				role="dialog"
				aria-modal="true"
				tabIndex={-1}
			>
				<div className="instance-panel-actions">
					<strong>{t('instanceIconPicker.title')}</strong>
					<button className="vr-control" onClick={onClose}>
						<X size={16} />
					</button>
				</div>
				<button className="vr-control" disabled={busy} onClick={() => void choose(true)}>
					<Upload size={15} />
					{t('instanceIconPicker.uploadOwn')}
				</button>
				{error && <p role="alert">{error}</p>}
				{loading ? (
					<p>{t('instanceDetail.loading')}</p>
				) : (
					<>
						<label>
							<Search size={14} />
							<input
								type="search"
								value={query}
								onChange={(e) => setQuery(e.target.value)}
								placeholder={tr('Buscar iconos…', 'Search icons…')}
							/>
						</label>
						<div className="instance-panel-actions">
							{categories.map(([id, title]) => (
								<button
									className="vr-control"
									key={id}
									aria-pressed={category === id}
									onClick={() => setCategory(id)}
								>
									{title}
								</button>
							))}
						</div>
						{selected && (
							<div className="instance-panel-actions">
								<img className="icon-preview" src={selected.data_url} alt="" />
								<strong>{label(selected.id)}</strong>
								<button
									className="vr-control primary"
									disabled={busy}
									onClick={() => void choose(false)}
								>
									<Check size={15} />
									{tr('Aplicar', 'Apply')}
								</button>
							</div>
						)}
						<div className="preset-grid">
							{filtered.map((p) => (
								<button
									key={p.id}
									className="vr-control"
									aria-pressed={selected?.id === p.id}
									aria-label={label(p.id)}
									onClick={() => setSelected(p)}
								>
									<img src={p.data_url} alt="" loading="lazy" />
								</button>
							))}
						</div>
					</>
				)}
			</div>
		</div>,
		document.body
	);
}
