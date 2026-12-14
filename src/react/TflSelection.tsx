import { useEffect, useLayoutEffect, useRef, useState } from 'react';
import { useStore } from 'zustand';
import {
	X,
	Download,
	Loader2,
	Check,
	Play,
	RefreshCw,
	ShieldCheck,
	Wrench,
	AlertTriangle,
	ShieldAlert
} from 'lucide-react';
import { modalFocus } from '$lib/visual/modalFocus';
import { instanceDisplayName, releaseLabel } from '$lib/selection-identity';
import { tr } from '$lib/i18n/experience';
import { clientDisplayName } from '$lib/selection-names';
import type { InstanceData } from '$lib/types/types';
import {
	getSelectionCatalog,
	installSelectionTarget,
	verifySelectionIntegrity,
	repairSelectionInstance,
	checkSelectionUpdate,
	type SelectionTarget,
	type SelectionIntegrityReport,
	type SelectionUpdateInfo
} from '$lib/api/tflSelection';
import { launchInstance } from '$lib/api';
import { downloadTasks } from '$lib/state/downloadState';
import { gameSession } from '$lib/state/gameSession';
import { addNotice } from '$lib/visual/notifications';
import { t, i18nState } from '$lib/i18n/index';
import { TflLogo } from './TflLogo';
import { projectState } from '$lib/state/observable';
import './selection-library.css';
const shared = projectState(() => ({
	tasks: Object.fromEntries(
		Object.entries(downloadTasks).map(([key, value]) => [key, { ...value }])
	),
	running: gameSession.running.map((r) => ({ ...r })),
	locale: i18nState.locale
}));
type Props = {
	instances: InstanceData[];
	embedded?: boolean;
	onClose: () => void;
	onInstanceCreated?: (instance: InstanceData) => void | Promise<void>;
};
export default function TflSelection({
	instances,
	embedded = false,
	onClose,
	onInstanceCreated
}: Props) {
	const { tasks, running } = useStore(shared, (s) => s.value);
	const [targets, setTargets] = useState<SelectionTarget[]>([]);
	const [targetId, setTargetId] = useState('');
	const [channel, setChannel] = useState('beta');
	const [loading, setLoading] = useState(true);
	const [catalogError, setCatalogError] = useState<string | null>(null);
	const [installError, setInstallError] = useState<string | null>(null);
	const [name, setName] = useState('');
	const [operation, setOperation] = useState<
		'install' | 'launch' | 'check' | 'verify' | 'repair' | null
	>(null);
	const [update, setUpdate] = useState<SelectionUpdateInfo | null>(null);
	const [upToDate, setUpToDate] = useState(false);
	const [report, setReport] = useState<SelectionIntegrityReport | null>(null);
	const [repaired, setRepaired] = useState(false);
	const busy = useRef(false),
		alive = useRef(false),
		catalogGeneration = useRef(0);
	const dialog = useRef<HTMLDivElement>(null),
		close = useRef(onClose);
	close.current = onClose;
	const activeTarget = targets.find((v) => v.targetId === targetId) ?? targets[0];
	const channels = activeTarget?.channels ?? [];
	const selectedChannel = channels.some((c) => c.channel === channel)
		? channel
		: (channels[0]?.channel ?? 'beta');
	const activePointer = channels.find((c) => c.channel === selectedChannel) ?? channels[0];
	const activeClientName = activeTarget
		? clientDisplayName(activeTarget.displayName, activeTarget.minecraftVersion)
		: 'TFL Client';
	const installed = instances.find(
		(i) =>
			i.selection?.target_id === activeTarget?.targetId && i.selection?.channel === selectedChannel
	);
	const isRunning = !!installed && running.some((r) => r.name === installed.name);
	const task = activeTarget ? tasks['selection:' + activeTarget.targetId] : null;
	const percent =
		task && task.bytesTotal > 0
			? Math.max(0, Math.min(100, Math.round((task.bytesCurrent / task.bytesTotal) * 100)))
			: 0;
	useLayoutEffect(() => {
		if (embedded || !dialog.current) return;
		const trap = modalFocus(dialog.current, () => {
			if (!busy.current) close.current();
		});
		return () => trap.destroy();
	}, [embedded]);
	async function loadCatalog(force = false) {
		const generation = ++catalogGeneration.current;
		setLoading(true);
		setCatalogError(null);
		try {
			const result = await getSelectionCatalog(force);
			if (!alive.current || generation !== catalogGeneration.current) return;
			setTargets(result);
			setTargetId((id) =>
				result.some((v) => v.targetId === id) ? id : (result[0]?.targetId ?? '')
			);
		} catch (e) {
			if (alive.current && generation === catalogGeneration.current) setCatalogError(String(e));
		} finally {
			if (alive.current && generation === catalogGeneration.current) setLoading(false);
		}
	}
	useEffect(() => {
		alive.current = true;
		void loadCatalog();
		return () => {
			alive.current = false;
			catalogGeneration.current++;
		};
	}, []);
	useEffect(() => {
		setUpdate(null);
		setReport(null);
		setUpToDate(false);
		setRepaired(false);
		setInstallError(null);
	}, [activeTarget?.targetId, selectedChannel, installed?.uuid]);
	function chooseTarget(id: string) {
		setTargetId(id);
		setChannel(targets.find((v) => v.targetId === id)?.channels[0]?.channel ?? 'beta');
	}
	async function perform(kind: NonNullable<typeof operation>) {
		if (busy.current || !activeTarget || (kind !== 'install' && !installed)) return;
		if (kind === 'install' && activeTarget.support.state !== 'supported') return;
		if (isRunning && ['install', 'launch', 'repair'].includes(kind)) return;
		busy.current = true;
		setOperation(kind);
		setInstallError(null);
		try {
			if (kind === 'install') {
				const created = await installSelectionTarget(
					installed?.name ?? (name.trim() || activeClientName),
					activeTarget.targetId,
					selectedChannel
				);
				await onInstanceCreated?.(created);
				if (alive.current) {
					setUpdate(null);
					setUpToDate(false);
				}
				addNotice({
					kind: 'success',
					title: 'finished',
					message: tr('Cliente instalado. Ya puedes jugar.', 'Client installed. You can play now.')
				});
			} else if (installed) {
				switch (kind) {
					case 'launch':
						await launchInstance(installed.name);
						onClose();
						break;
					case 'check': {
						setUpdate(null);
						setUpToDate(false);
						const info = await checkSelectionUpdate(installed.name);
						if (alive.current) {
							setUpdate(info ?? null);
							setUpToDate(!info);
						}
						break;
					}
					case 'verify': {
						setReport(null);
						const result = await verifySelectionIntegrity(installed.name);
						if (alive.current) setReport(result);
						break;
					}
					case 'repair': {
						setRepaired(false);
						await repairSelectionInstance(installed.name);
						if (alive.current) {
							setRepaired(true);
							setReport(null);
						}
						addNotice({
							kind: 'success',
							title: 'finished',
							message: tr(
								'Instancia reparada: archivos oficiales restaurados.',
								'Instance repaired: official files restored.'
							)
						});
						break;
					}
				}
			}
		} catch (e) {
			const message =
				kind === 'install' ? t('selectionLibrary.installError', { error: String(e) }) : String(e);
			if (alive.current) setInstallError(message);
			addNotice({ kind: 'error', title: 'failed', message });
		} finally {
			busy.current = false;
			if (alive.current) setOperation(null);
		}
	}
	const body = (
		<>
			<div className="panel-header">
				<div className="title-row">
					<TflLogo width={20} height={20} />
					<h2>TFL Selection</h2>
				</div>
				{!embedded && (
					<button
						type="button"
						className="close-btn"
						disabled={!!operation}
						onClick={onClose}
						aria-label={t('settings.close')}
					>
						<X size={16} />
					</button>
				)}
			</div>
			<div className="selection-hero">
				<div className="hero-mark">
					<TflLogo width={32} height={32} />
				</div>
				<div className="hero-text">
					<span className="eyebrow">{t('selectionLibrary.title')}</span>
					<p className="subtitle">{t('selectionLibrary.description')}</p>
				</div>
			</div>
			{loading ? (
				<div className="loading-state" role="status">
					<Loader2 size={24} className="spin" />
					<span>
						{tr('Verificando catálogo firmado con Ed25519…', 'Verifying Ed25519-signed catalog…')}
					</span>
				</div>
			) : catalogError ? (
				<div className="error-banner" role="alert">
					<AlertTriangle size={18} />
					<div>
						<strong>
							{tr(
								'No se pudo cargar el catálogo de TFL Selection',
								'Could not load the TFL Selection catalog'
							)}
						</strong>
						<p>{catalogError}</p>
					</div>
					<button
						data-pixel-control
						type="button"
						className="retry-btn"
						onClick={() => void loadCatalog(true)}
					>
						<RefreshCw size={14} />
						{tr('Reintentar', 'Retry')}
					</button>
				</div>
			) : !activeTarget ? (
				<div className="empty-state">
					<p>{t('selectionLibrary.empty')}</p>
				</div>
			) : (
				<>
					{targets.length > 1 && (
						<label className="form-row">
							{tr('Cliente', 'Client')}
							<select
								value={activeTarget.targetId}
								disabled={!!operation}
								onChange={(e) => chooseTarget(e.currentTarget.value)}
							>
								{targets.map((target) => (
									<option key={target.targetId} value={target.targetId}>
										{clientDisplayName(target.displayName, target.minecraftVersion)}
									</option>
								))}
							</select>
						</label>
					)}
					<div className="target-card">
						<div className="target-header">
							<div className="target-identity">
								<div className="target-icon">
									<img src="/images/tfl.svg" width={36} height={36} alt="" />
								</div>
								<div>
									<div className="target-title-row">
										<h3 className="target-title">{activeClientName}</h3>
										{activePointer && (
											<span className="badge badge-channel">
												{releaseLabel(activePointer.release, selectedChannel)}
											</span>
										)}
									</div>
									<p className="target-summary">
										{tr(
											'Un cliente mantenido por TFLives, con actualizaciones y reparación integradas.',
											'A client maintained by TFLives, with integrated updates and repair.'
										)}
									</p>
								</div>
							</div>
						</div>
						<div className="specs-grid">
							<div className="spec-pill">
								<span className="spec-label">Minecraft</span>
								<span className="spec-value">{activeTarget.minecraftVersion}</span>
							</div>
							<div className="spec-pill">
								<span className="spec-label">{tr('Seguridad', 'Security')}</span>
								<span className="spec-value">Ed25519 + SHA-256</span>
							</div>
						</div>
						<label className="form-row" htmlFor="channel-select">
							{tr('Canal oficial', 'Official channel')}
							<select
								id="channel-select"
								value={selectedChannel}
								disabled={!!operation}
								onChange={(e) => setChannel(e.currentTarget.value)}
							>
								{channels.map((c) => (
									<option key={c.channel} value={c.channel}>
										{c.channel.toUpperCase()} • v{c.release}
									</option>
								))}
							</select>
						</label>
						<div className="target-main-action">
							{installed ? (
								<div className="installed-panel">
									<p>
										{installed.selection
											? releaseLabel(installed.selection.release, installed.selection.channel)
											: ''}
									</p>
									<code>{installed.selection?.release}</code>
									<div className="installed-header">
										<div className="status-indicator">
											<span className="status-dot" />
											<span>
												{tr('Instalada como', 'Installed as')}{' '}
												<strong>{instanceDisplayName(installed)}</strong>
											</span>
										</div>
										{isRunning && (
											<span className="badge badge-running">{tr('En ejecución', 'Running')}</span>
										)}
									</div>
									<div className="actions-row">
										<button
											data-pixel-control="primary"
											type="button"
											className="primary-btn play-btn"
											disabled={isRunning || !!operation}
											onClick={() => void perform('launch')}
										>
											<Play size={16} />
											<span>
												{isRunning ? tr('Ejecutándose', 'Running') : tr('Jugar ahora', 'Play now')}
											</span>
										</button>
										<button
											data-pixel-control
											type="button"
											className="secondary-btn"
											disabled={!!operation}
											onClick={() => void perform('check')}
										>
											<RefreshCw size={14} className={operation === 'check' ? 'spin' : ''} />
											<span>{tr('Actualizaciones', 'Updates')}</span>
										</button>
										<button
											data-pixel-control
											type="button"
											className="secondary-btn"
											disabled={!!operation}
											onClick={() => void perform('verify')}
										>
											<ShieldCheck size={14} className={operation === 'verify' ? 'spin' : ''} />
											<span>{tr('Verificar', 'Verify')}</span>
										</button>
										<button
											data-pixel-control
											type="button"
											className="secondary-btn"
											disabled={!!operation || isRunning}
											onClick={() => void perform('repair')}
										>
											<Wrench size={14} className={operation === 'repair' ? 'spin' : ''} />
											<span>{tr('Reparar', 'Repair')}</span>
										</button>
									</div>
									{upToDate && (
										<div className="notice-box notice-success">
											<Check size={15} />
											<span>
												{tr(
													'Tu instancia está al día con la última versión oficial.',
													'Your instance is up to date with the latest official release.'
												)}
											</span>
										</div>
									)}
									{update && (
										<div className="notice-box notice-info">
											<AlertTriangle size={15} />
											<span>
												{tr('Nueva versión disponible:', 'New release available:')} v
												{update.latest_release} ({tr('actual:', 'current:')} v
												{update.current_release}).
											</span>
											<button
												data-pixel-control
												type="button"
												className="btn-sm"
												disabled={
													!!operation || isRunning || activeTarget.support.state !== 'supported'
												}
												onClick={() => void perform('install')}
											>
												{tr('Actualizar', 'Update')}
											</button>
										</div>
									)}
									{report && (
										<div
											className={
												'notice-box ' + (report.is_valid ? 'notice-success' : 'notice-warning')
											}
										>
											{report.is_valid ? (
												<>
													<Check size={15} />
													<span>
														{tr(
															'Los archivos del cliente coinciden con la versión oficial.',
															'Client files match the official release.'
														)}
													</span>
												</>
											) : (
												<>
													<ShieldAlert size={15} />
													<strong>
														{tr(
															'El cliente necesita reparación. Tus archivos personales se conservan.',
															'The client needs repair. Your personal files are preserved.'
														)}
													</strong>
													<button
														data-pixel-control
														type="button"
														className="btn-sm"
														disabled={!!operation || isRunning}
														onClick={() => void perform('repair')}
													>
														{tr('Reparar ahora', 'Repair now')}
													</button>
												</>
											)}
										</div>
									)}
									{repaired && (
										<div className="notice-box notice-success">
											<Check size={15} />
											<span>
												{tr(
													'Instancia reparada exitosamente. Tus configuraciones y mundos siguen intactos.',
													'Instance repaired successfully. Your settings and worlds are intact.'
												)}
											</span>
										</div>
									)}
								</div>
							) : (
								<div className="install-form">
									<label className="form-row" htmlFor="instance-name-input">
										{tr('Nombre de la instancia', 'Instance name')}
										<input
											id="instance-name-input"
											value={name}
											placeholder={activeClientName}
											disabled={!!operation}
											onChange={(e) => setName(e.currentTarget.value)}
										/>
									</label>
									{activeTarget.support.state === 'launcher-update-required' && (
										<div className="notice-box notice-warning">
											<AlertTriangle size={15} />
											<span>
												{tr(
													'Actualiza TFL Client para instalar esta versión:',
													'Update TFL Client to install this release:'
												)}{' '}
												{activeTarget.support.reason}.
											</span>
										</div>
									)}
									<button
										data-pixel-control="primary"
										type="button"
										className="primary-btn install-btn"
										disabled={!!operation || activeTarget.support.state !== 'supported'}
										onClick={() => void perform('install')}
									>
										{operation === 'install' ? (
											<>
												<Loader2 size={16} className="spin" />
												<span>{t('selectionLibrary.installing', { name: activeClientName })}</span>
											</>
										) : (
											<>
												<Download size={16} />
												<span>{t('selectionLibrary.install', { name: activeClientName })}</span>
											</>
										)}
									</button>
								</div>
							)}
							{installError && (
								<div className="notice-box notice-warning" role="alert">
									<AlertTriangle size={15} />
									<span>{installError}</span>
								</div>
							)}
							{task && (
								<div className="progress-box">
									<div className="progress-header">
										<span className="progress-stage">
											{tr('Instalando cliente', 'Installing client')}
										</span>
									</div>
									<div
										className="progress-bar-bg"
										role="progressbar"
										aria-valuemin={0}
										aria-valuemax={100}
										aria-valuenow={task.bytesTotal > 0 ? percent : undefined}
									>
										<div className="progress-bar-fill" style={{ width: percent + '%' }} />
									</div>
									<div className="progress-footer">
										<span className="current-file">
											{tr('Preparando el cliente oficial', 'Preparing official client')}
										</span>
										<span className="bytes-info">
											{(task.bytesCurrent / 1048576).toFixed(1)} /{' '}
											{(task.bytesTotal / 1048576).toFixed(1)} MB
										</span>
									</div>
								</div>
							)}
						</div>
					</div>
				</>
			)}
		</>
	);
	return (
		<div className="react-selection">
			{embedded ? (
				<div className="panel embedded">{body}</div>
			) : (
				<div
					className="overlay"
					role="presentation"
					onClick={(e) => {
						if (e.target === e.currentTarget && !busy.current) onClose();
					}}
				>
					<div
						ref={dialog}
						className="panel"
						role="dialog"
						aria-modal="true"
						aria-label="TFL Selection"
						tabIndex={-1}
					>
						{body}
					</div>
				</div>
			)}
		</div>
	);
}
