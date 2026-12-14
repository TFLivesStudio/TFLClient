import { useEffect, useLayoutEffect, useRef, useState } from 'react';
import { useStore } from 'zustand';
import { Archive, Loader2, Download, FolderInput, PackageOpen } from 'lucide-react';
import { modalFocus } from '$lib/visual/modalFocus';
import type { ImportCandidate, InstanceData, MrpackPreview } from '$lib/types/types';
import {
	detectImportableInstances,
	inspectMrpack,
	importMrpackFile,
	pickContentFiles
} from '$lib/api';
import { mrpackDropIntent } from '$lib/state/uiState';
import { t } from '$lib/i18n/index';
import { tr } from '$lib/i18n/experience';
import { cancelInstanceImport, pickImportDirectory } from '$lib/api/importSources';
import { experience } from '$lib/state/experience';
import { projectState } from '$lib/state/observable';
import { ImportSourceReview } from './ImportSourceReview';
import './import-instance.css';

const sourceLabels: Record<string, string> = {
	prism: 'Prism Launcher',
	multimc: 'MultiMC',
	polymc: 'PolyMC',
	freesm: 'Freesm Launcher',
	curseforge: 'CurseForge',
	modrinth_app: 'Modrinth App'
};
const loaderLabels: Record<MrpackPreview['loader'], string> = {
	vanilla: 'Vanilla',
	fabric: 'Fabric',
	quilt: 'Quilt',
	forge: 'Forge',
	neoforge: 'NeoForge'
};
const shared = projectState(() => ({
	path: mrpackDropIntent.path,
	advanced: experience.mode === 'advanced'
}));
type Props = { onClose: () => void; onImported: (instance: InstanceData) => void | Promise<void> };
export default function ImportInstance({ onClose, onImported }: Props) {
	const { path: dropped, advanced } = useStore(shared, (s) => s.value);
	const [candidates, setCandidates] = useState<ImportCandidate[]>([]);
	const [source, setSource] = useState('');
	const [loading, setLoading] = useState(true);
	const [path, setPath] = useState<string | null>(null);
	const [importing, setImporting] = useState(false);
	const [error, setError] = useState<string | null>(null);
	const [view, setView] = useState<'list' | 'mrpack' | 'source'>('list');
	const [mrpackPath, setMrpackPath] = useState<string | null>(null);
	const [preview, setPreview] = useState<MrpackPreview | null>(null);
	const [name, setName] = useState('');
	const [busy, setBusy] = useState<'pick' | 'inspect' | 'import' | null>(null);
	const [mrpackError, setMrpackError] = useState<string | null>(null);
	const [cancelling, setCancelling] = useState(false);
	const request = useRef<string | null>(null),
		alive = useRef(false);
	const operation = useRef(false),
		dialog = useRef<HTMLDivElement>(null);
	const close = useRef(() => {});
	const sources = [...new Set(candidates.map((c) => c.source))];
	const filtered = candidates.filter((c) => !source || c.source === source);
	function back() {
		if (operation.current || importing) return;
		setView('list');
		setPath(null);
		setMrpackPath(null);
		setPreview(null);
		setName('');
		setMrpackError(null);
	}
	close.current = () => {
		if (!importing && !operation.current) {
			if (view === 'list') onClose();
			else back();
		}
	};
	useLayoutEffect(() => {
		if (!dialog.current) return;
		const trap = modalFocus(dialog.current, () => close.current());
		return () => trap.destroy();
	}, []);
	useEffect(() => {
		alive.current = true;
		let active = true;
		void detectImportableInstances()
			.then((v) => {
				if (active) setCandidates(v);
			})
			.catch((e) => {
				if (active) setError(String(e));
			})
			.finally(() => {
				if (active) setLoading(false);
			});
		return () => {
			active = false;
			alive.current = false;
			if (request.current) void cancelInstanceImport(request.current).catch(console.error);
		};
	}, []);
	async function inspect(path: string) {
		setBusy('inspect');
		setMrpackError(null);
		try {
			const p = await inspectMrpack(path);
			if (alive.current) {
				setMrpackPath(path);
				setPreview(p);
				setName(p.suggested_name);
				setView('mrpack');
			}
		} catch (e) {
			if (alive.current) setMrpackError(String(e));
		}
	}
	async function withOperation(action: () => Promise<void>, kind: 'pick' | 'inspect') {
		if (operation.current) return;
		operation.current = true;
		setBusy(kind);
		setMrpackError(null);
		try {
			await action();
		} catch (e) {
			if (alive.current) setMrpackError(String(e));
		} finally {
			operation.current = false;
			if (alive.current) setBusy(null);
		}
	}
	useEffect(() => {
		if (!dropped || importing || busy || operation.current) return;
		mrpackDropIntent.path = null;
		void withOperation(() => inspect(dropped), 'inspect');
	}, [dropped, importing, busy]);
	async function pickMrpack() {
		await withOperation(async () => {
			const [p] = await pickContentFiles('mrpack', 'Modpack (.mrpack)');
			if (p) await inspect(p);
		}, 'pick');
	}
	async function pickSource(directory: boolean) {
		if (operation.current) return;
		await withOperation(async () => {
			const p = directory
				? await pickImportDirectory()
				: (await pickContentFiles('zip', 'MultiMC / TFL Server ZIP'))[0];
			if (p && alive.current) {
				setPath(p);
				setView('source');
			}
		}, 'pick');
	}
	async function confirm() {
		if (!mrpackPath || !name.trim() || operation.current) return;
		operation.current = true;
		setBusy('import');
		setMrpackError(null);
		setCancelling(false);
		const id = crypto.randomUUID();
		request.current = id;
		try {
			const instance = await importMrpackFile(mrpackPath, name.trim(), id);
			request.current = null;
			if (alive.current) await onImported(instance);
		} catch (e) {
			if (alive.current) setMrpackError(String(e));
		} finally {
			request.current = null;
			operation.current = false;
			if (alive.current) {
				setBusy(null);
				setCancelling(false);
			}
		}
	}
	async function cancel() {
		if (!request.current || cancelling) return;
		setCancelling(true);
		try {
			await cancelInstanceImport(request.current);
		} catch (e) {
			if (alive.current) {
				setMrpackError(String(e));
				setCancelling(false);
			}
		}
	}
	const locked = importing || !!busy;
	return (
		<div className="react-import-instance">
			<div
				className="overlay"
				role="presentation"
				onClick={(e) => {
					if (e.target === e.currentTarget && !locked) onClose();
				}}
			>
				<div
					ref={dialog}
					className="modal creation-import"
					role="dialog"
					aria-modal="true"
					aria-label={t('importInstance.title')}
					tabIndex={-1}
				>
					<header className="creation-top">
						<h2>{t('importInstance.title')}</h2>
						<ol className="creation-steps">
							<li className={view === 'list' ? 'current' : undefined}>{tr('Origen', 'Source')}</li>
							<li
								className={
									view !== 'list' && !importing && busy !== 'import' ? 'current' : undefined
								}
							>
								{tr('Revisar', 'Review')}
							</li>
							<li className={importing || busy === 'import' ? 'current' : undefined}>
								{tr('Importar', 'Import')}
							</li>
						</ol>
						<button
							type="button"
							className="vr-control"
							disabled={locked}
							aria-label={t('settings.close')}
							onClick={onClose}
						>
							×
						</button>
					</header>
					{view === 'list' ? (
						<>
							{advanced && <p className="subtitle">{t('importInstance.subtitle')}</p>}
							{loading ? (
								<div className="state" role="status">
									<Loader2 size={16} className="spin" />
									{t('importInstance.searching')}
								</div>
							) : !candidates.length ? (
								<p className="empty">{t('importInstance.none')}</p>
							) : (
								<>
									{sources.length > 1 && (
										<div className="creation-segment source-filters">
											<button type="button" aria-pressed={!source} onClick={() => setSource('')}>
												{tr('Todos', 'All')}
											</button>
											{sources.map((s) => (
												<button
													type="button"
													key={s}
													aria-pressed={source === s}
													onClick={() => setSource(s)}
												>
													{sourceLabels[s] ?? s}
												</button>
											))}
										</div>
									)}
									<div className="list">
										{filtered.map((c) => (
											<button
												type="button"
												key={c.path}
												className={'candidate' + (path === c.path ? ' selected' : '')}
												data-pixel-control
												disabled={locked}
												onClick={() => {
													setPath(c.path);
													setView('source');
													setError(null);
												}}
											>
												<span className="c-main">
													<span className="c-name">{c.name}</span>
													<span className="c-meta">
														{c.mc_version ?? t('importInstance.unknownVersion')} · {c.loader} ·{' '}
														{t('importInstance.modCount', { count: c.mod_count })}
													</span>
												</span>
												<span className="c-source">{sourceLabels[c.source] ?? c.source}</span>
											</button>
										))}
									</div>
								</>
							)}
							{error && (
								<p className="error" role="alert">
									{error}
								</p>
							)}
							<div className="import-sources">
								<button
									data-pixel-control
									type="button"
									className="mrpack-btn"
									disabled={locked}
									onClick={() => void pickSource(true)}
								>
									<FolderInput size={21} />
									{tr('Carpeta', 'Folder')}
								</button>
								<button
									data-pixel-control
									type="button"
									className="mrpack-btn"
									disabled={locked}
									onClick={() => void pickSource(false)}
								>
									<Archive size={21} />
									ZIP
								</button>
								<button
									data-pixel-control
									type="button"
									className="mrpack-btn"
									disabled={locked}
									onClick={() => void pickMrpack()}
								>
									{busy === 'pick' || busy === 'inspect' ? (
										<Loader2 size={14} className="spin" />
									) : (
										<PackageOpen size={21} />
									)}
									.mrpack
								</button>
							</div>
							{advanced && (
								<p className="hint">
									{tr(
										'Prism, MultiMC, PolyMC y Freesm comparten una familia de formato. Otros forks se inspeccionan por su estructura; los formatos desconocidos no se importan.',
										'Prism, MultiMC, PolyMC and Freesm share a format family. Other forks are inspected by structure; unknown formats are not imported.'
									)}
								</p>
							)}
							{mrpackError && (
								<p className="error" role="alert">
									{mrpackError}
								</p>
							)}
							<div className="actions">
								<button
									data-pixel-control
									type="button"
									className="secondary"
									disabled={locked}
									onClick={onClose}
								>
									{t('common.cancel')}
								</button>
							</div>
						</>
					) : view === 'source' && path ? (
						<ImportSourceReview
							key={path}
							path={path}
							advanced={advanced}
							onImported={onImported}
							onBack={back}
							onBusyChange={setImporting}
						/>
					) : (
						preview && (
							<>
								<h2>{t('importInstance.mrpackPreviewTitle')}</h2>
								<p className="subtitle">
									{preview.mc_version} · {loaderLabels[preview.loader]}{' '}
									{preview.loader_version ?? ''} ·{' '}
									{t('importInstance.mrpackFileCount', { count: preview.file_count })}
								</p>
								{preview.summary && <p className="hint">{preview.summary}</p>}
								<label className="name-field">
									{t('importInstance.nameLabel')}
									<input
										value={name}
										onChange={(e) => setName(e.currentTarget.value)}
										disabled={!!busy}
										maxLength={60}
									/>
								</label>
								<p className="hint">{t('importInstance.hint')}</p>
								{mrpackError && (
									<p className="error" role="alert">
										{mrpackError}
									</p>
								)}
								<div className="actions">
									<button
										data-pixel-control
										type="button"
										className="secondary"
										disabled={cancelling || (!!busy && busy !== 'import')}
										onClick={() => (busy === 'import' ? void cancel() : back())}
									>
										{busy === 'import'
											? tr('Cancelar importación', 'Cancel import')
											: t('common.back')}
									</button>
									<button
										data-pixel-control="primary"
										type="button"
										className="primary"
										disabled={!name.trim() || !!busy}
										onClick={() => void confirm()}
									>
										{cancelling ? (
											<>
												<Loader2 size={14} className="spin" />
												{tr('Cancelando…', 'Cancelling…')}
											</>
										) : busy === 'import' ? (
											<>
												<Loader2 size={14} className="spin" />
												{t('importInstance.mrpackImporting')}
											</>
										) : (
											<>
												<Download size={14} />
												{t('importInstance.mrpackConfirm')}
											</>
										)}
									</button>
								</div>
							</>
						)
					)}
				</div>
			</div>
		</div>
	);
}
