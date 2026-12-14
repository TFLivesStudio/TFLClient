import { useState, useEffect, useRef, useMemo } from 'react';
import {
	FolderOpen,
	Search,
	Upload,
	Trash2,
	RefreshCw,
	Undo2,
	Eraser,
	AlertTriangle,
	FileText,
	Package
} from 'lucide-react';
import type {
	InstanceData,
	InstalledModInfo,
	ModUpdateAvailable,
	ModRollbackInfo,
	InstalledModpack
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
	addLocalPluginFiles,
	installShader,
	updateCommunityModpack,
	getInstanceModpacks,
	checkModpackUpdates,
	removeModpack
} from '$lib/api';
import { createContentExplorer } from '$lib/state/contentExplorer';
import { type ContentExplorerKind } from '$lib/state/uiState';
import { t, type TranslationKey } from '$lib/i18n/index';
import { tr } from '$lib/i18n/experience';
import { invoke } from '$lib/api/invoke';
import { ExplorerPane } from '../ContentExplorerView';
import './instance-panels.css';
import './content-panels.css';
import { CurseForgeBrowse } from './CurseForgeBrowse';
type Kind = Exclude<ContentExplorerKind, 'modpack'>;
const ext = { mod: 'jar', plugin: 'jar', shader: 'zip', resourcepack: 'zip' };
const nouns = { mod: 'mod', shader: 'shader', resourcepack: 'resource pack', plugin: 'plugin' };
function InlineExplorer({
	instance,
	kind,
	onInstalled
}: {
	instance: InstanceData;
	kind: ContentExplorerKind;
	onInstalled: () => Promise<void>;
}) {
	const controller = useMemo(
		() => createContentExplorer(() => ({ instance, kind })),
		[instance.name, instance.mc_version, instance.loader, instance.server_type, kind]
	);
	useEffect(() => {
		controller.init();
		return () => controller.dispose();
	}, [controller]);
	return (
		<div className="react-content-explorer inline-explorer">
			<ExplorerPane
				instance={instance}
				kind={kind}
				explorer={controller}
				onInstalled={onInstalled}
			/>
		</div>
	);
}
export function ContentManager({
	instance,
	kind,
	refreshSignal = 0
}: {
	instance: InstanceData;
	kind: Kind;
	refreshSignal?: number;
}) {
	const [tab, setTab] = useState<'manage' | 'download'>('manage'),
		[provider, setProvider] = useState<'modrinth' | 'curseforge'>('modrinth'),
		[selectMode, setSelectMode] = useState(false),
		[items, setItems] = useState<InstalledModInfo[]>([]),
		[query, setQuery] = useState(''),
		[categories, setCategories] = useState<Set<string>>(new Set()),
		[selected, setSelected] = useState<Set<string>>(new Set()),
		[updates, setUpdates] = useState<ModUpdateAvailable[]>([]),
		[dupes, setDupes] = useState<string[][]>([]),
		[rollback, setRollback] = useState<ModRollbackInfo | null>(null),
		[busy, setBusy] = useState(false),
		[error, setError] = useState(''),
		[message, setMessage] = useState(''),
		[change, setChange] = useState<{ id: string; text: string } | null>(null);
	const generation = useRef(0),
		changeToken = useRef(0),
		lock = useRef(false);
	const info = () =>
		({
			mod: getInstalledModsInfo,
			shader: getInstalledShadersInfo,
			resourcepack: getInstalledResourcepacksInfo,
			plugin: getInstalledPluginsInfo
		})[kind](instance.name);
	const remove = (file: string) =>
		({
			mod: removeMod,
			shader: removeShader,
			resourcepack: removeResourcepack,
			plugin: removePlugin
		})[kind](instance.name, file);
	const add = (paths: string[]) =>
		({
			mod: addLocalModFiles,
			shader: addLocalShaderFiles,
			resourcepack: addLocalResourcepackFiles,
			plugin: addLocalPluginFiles
		})[kind](instance.name, paths);
	async function refresh() {
		const token = ++generation.current;
		try {
			const list = await info();
			if (token !== generation.current) return;
			setItems(list);
			setSelected((s) => new Set([...s].filter((f) => list.some((i) => i.filename === f))));
			if (kind === 'mod') {
				const results = await Promise.allSettled([
					checkModUpdates(instance.name),
					findDuplicateMods(instance.name),
					getModRollbackInfo(instance.name)
				]);
				if (token !== generation.current) return;
				setUpdates(results[0].status === 'fulfilled' ? results[0].value : []);
				setDupes(results[1].status === 'fulfilled' ? results[1].value : []);
				setRollback(results[2].status === 'fulfilled' ? results[2].value : null);
			}
		} catch (e) {
			if (token === generation.current) setError(String(e));
		}
	}
	useEffect(() => {
		setCategories(new Set());
		setSelected(new Set());
		void refresh();
		return () => {
			generation.current++;
			changeToken.current++;
		};
	}, [instance.name, kind, refreshSignal]);
	async function run(action: () => Promise<unknown>) {
		if (lock.current) return;
		lock.current = true;
		setBusy(true);
		setError('');
		setMessage('');
		try {
			await action();
		} catch (e) {
			setError(String(e));
		} finally {
			lock.current = false;
			setBusy(false);
		}
	}
	const allCats = [...new Set(items.flatMap((i) => i.categories ?? []))].sort(),
		q = query.trim().toLowerCase(),
		filtered = items.filter(
			(i) =>
				(!q || i.filename.toLowerCase().includes(q) || (i.title ?? '').toLowerCase().includes(q)) &&
				(!categories.size || (i.categories ?? []).some((c) => categories.has(c)))
		);
	function toggle(value: string, values: Set<string>, set: (s: Set<string>) => void) {
		const next = new Set(values);
		if (next.has(value)) next.delete(value);
		else next.add(value);
		set(next);
	}
	async function changelog(u: ModUpdateAvailable) {
		const token = ++changeToken.current;
		if (change?.id === u.new_version_id) {
			setChange(null);
			return;
		}
		setChange({ id: u.new_version_id, text: tr('Cargando…', 'Loading…') });
		try {
			const text =
				(await getModVersionChangelog(u.new_version_id)) || t('contentManager.noChangelogNotes');
			if (token === changeToken.current) setChange({ id: u.new_version_id, text });
		} catch (e) {
			if (token === changeToken.current)
				setChange({
					id: u.new_version_id,
					text: t('contentManager.changelogLoadFailed', { error: String(e) })
				});
		}
	}
	return (
		<section className="content-workspace" data-content-tab={tab} data-provider={provider}>
			{instance.server_type === 'folia' && (
				<p className="hint">
					{tr(
						'Usa solo plugins que declaren compatibilidad con Folia.',
						'Only use plugins that declare Folia support.'
					)}
				</p>
			)}
			{instance.server_type && kind === 'mod' && (
				<p className="hint">
					{tr(
						'Comprueba que los archivos locales sean compatibles con el servidor.',
						'Check local files for server compatibility.'
					)}
				</p>
			)}
			<div className="instance-panel-actions content-tab-strip">
				<button
					className="vr-control"
					aria-pressed={tab === 'manage'}
					onClick={() => setTab('manage')}
				>
					{tr('Instalados', 'Installed')}
				</button>
				<button
					className="vr-control"
					aria-pressed={tab === 'download'}
					onClick={() => setTab('download')}
				>
					{tr('Explorar', 'Browse')}
				</button>
				{tab === 'download' && (
					<div className="content-providers">
						<button
							className="vr-control"
							aria-pressed={provider === 'modrinth'}
							onClick={() => setProvider('modrinth')}
						>
							Modrinth
						</button>
						{kind === 'mod' && !instance.server_type && (
							<button
								className="vr-control"
								aria-pressed={provider === 'curseforge'}
								onClick={() => setProvider('curseforge')}
							>
								CurseForge
							</button>
						)}
					</div>
				)}
			</div>
			{tab === 'download' ? (
				kind === 'mod' && !instance.server_type && provider === 'curseforge' ? (
					<CurseForgeBrowse instance={instance} onInstalled={refresh} />
				) : (
					<InlineExplorer instance={instance} kind={kind} onInstalled={refresh} />
				)
			) : (
				<>
					<label className="instance-panel-actions installed-search">
						<Search size={15} />
						<input
							className="overview-grow"
							type="search"
							value={query}
							onChange={(e) => {
								setQuery(e.target.value);
								setSelected(new Set());
							}}
							placeholder={tr('Buscar instalados…', 'Search installed…')}
						/>
					</label>
					{allCats.length > 1 && (
						<div className="instance-panel-actions">
							{allCats.map((c) => (
								<button
									className="vr-control"
									key={c}
									aria-pressed={categories.has(c)}
									onClick={() => {
										toggle(c, categories, setCategories);
										setSelected(new Set());
									}}
								>
									{c}
								</button>
							))}
						</div>
					)}
					<div className="instance-panel-actions installed-toolbar">
						<button
							className="vr-control"
							disabled={busy}
							onClick={() =>
								void run(() => invoke('open_content_folder', { instanceName: instance.name, kind }))
							}
						>
							<FolderOpen size={14} />
							{tr('Abrir carpeta', 'Open folder')}
						</button>
						<button
							className="vr-control"
							onClick={() => {
								setSelectMode((v) => !v);
								setSelected(new Set());
							}}
						>
							{tr('Seleccionar', 'Select')}
						</button>
						{selectMode && (
							<button
								className="vr-control"
								disabled={!filtered.length}
								onClick={() =>
									setSelected(
										selected.size === filtered.length
											? new Set()
											: new Set(filtered.map((i) => i.filename))
									)
								}
							>
								{selected.size === filtered.length && filtered.length
									? t('contentManager.selectNone')
									: t('contentManager.selectAll')}
							</button>
						)}
						<button
							className="vr-control"
							disabled={busy}
							onClick={() =>
								void run(async () => {
									const paths = await pickContentFiles(
										ext[kind],
										nouns[kind] + ' (.' + ext[kind] + ')'
									);
									if (!paths.length) return;
									const added = await add(paths);
									await refresh();
									if (added < paths.length)
										setError(t('contentManager.partialLocalAdd', { added, total: paths.length }));
								})
							}
						>
							<Upload size={14} />
							{t('contentManager.addByFile')}
						</button>
						{kind === 'mod' && (
							<button
								className="vr-control"
								disabled={busy}
								onClick={() =>
									void run(async () => {
										const fresh = await checkModUpdates(instance.name);
										setUpdates(fresh);
										if (
											!(selected.size ? fresh.filter((u) => selected.has(u.filename)) : fresh)
												.length
										)
											setMessage(t('contentManager.allUpToDate'));
									})
								}
							>
								<RefreshCw size={14} />
								{t('contentManager.checkUpdates')}
							</button>
						)}
						{selectMode && (
							<button
								className="vr-control danger"
								disabled={busy || !selected.size}
								onClick={() =>
									void run(async () => {
										const targets = [...selected];
										const res = await Promise.allSettled(targets.map(remove));
										const failed = targets.filter((_, i) => res[i].status === 'rejected');
										setSelected(new Set(failed));
										if (failed.length)
											setError(
												t('contentManager.removeFailedPartial', {
													failed: failed.length,
													total: targets.length,
													names: failed.join(', ')
												})
											);
										await refresh();
									})
								}
							>
								<Trash2 size={14} />
								{t('contentManager.remove')} ({selected.size})
							</button>
						)}
					</div>
					{dupes.length > 0 && (
						<div className="instance-panel-actions">
							<AlertTriangle size={16} />
							<p>
								{t('contentManager.duplicateWarning', {
									list: dupes.map((g) => g.join(' + ')).join(' · ')
								})}
							</p>
							<button
								className="vr-control"
								disabled={busy}
								onClick={() =>
									void run(async () => {
										setMessage(
											t('contentManager.duplicatesCleaned', {
												count: await removeDuplicateMods(instance.name)
											})
										);
										await refresh();
									})
								}
							>
								<Eraser size={14} />
								{t('contentManager.cleanDuplicates')}
							</button>
						</div>
					)}
					{rollback && (
						<button
							className="vr-control"
							disabled={busy}
							onClick={() =>
								void run(async () => {
									setMessage(
										t('contentManager.rolledBack', {
											count: await rollbackModUpdate(instance.name)
										})
									);
									await refresh();
								})
							}
						>
							<Undo2 size={14} />
							{t('contentManager.rollbackButton', { count: rollback.count })}
						</button>
					)}
					{updates.length > 0 && (
						<button
							className="vr-control primary"
							disabled={busy}
							onClick={() =>
								void run(async () => {
									await updateAllMods(instance.name);
									await refresh();
								})
							}
						>
							{t('contentManager.updateAll')} ({updates.length})
						</button>
					)}
					{!filtered.length ? (
						<p>
							{items.length
								? t('contentManager.noneMatchCategories', { kind: nouns[kind] })
								: t('contentManager.notInstalledYet', { kind: nouns[kind] })}
						</p>
					) : (
						<div className="installed-grid">
							{filtered.map((i) => {
								const u = updates.find((v) => v.filename === i.filename);
								return (
									<div className="installed-entry" key={i.filename}>
										<div className="instance-list-row">
											{selectMode && (
												<input
													type="checkbox"
													checked={selected.has(i.filename)}
													aria-label={t('contentManager.select')}
													onChange={() => toggle(i.filename, selected, setSelected)}
												/>
											)}{' '}
											{i.icon_url ? (
												<img className="installed-content-icon" src={i.icon_url} alt="" />
											) : (
												<span className="installed-content-icon fallback">
													<Package size={25} />
												</span>
											)}
											<span className="overview-grow">
												<strong title={i.title ?? i.filename}>{i.title ?? i.filename}</strong>
												<small title={i.filename}>{i.filename}</small>
												{i.disabled && <small>{t('contentManager.disabledTag')}</small>}
											</span>
											{u && (
												<button className="vr-control" onClick={() => void changelog(u)}>
													<FileText size={13} />
													{t('contentManager.changelogButton')}
												</button>
											)}
											{(kind === 'mod' || kind === 'plugin') && (
												<button
													className="vr-control"
													disabled={busy}
													role="switch"
													aria-checked={!i.disabled}
													aria-label={
														i.disabled ? t('contentManager.enable') : t('contentManager.disable')
													}
													onClick={() =>
														void run(async () => {
															await (kind === 'plugin' ? setPluginEnabled : setModEnabled)(
																instance.name,
																i.filename,
																i.disabled
															);
															await refresh();
														})
													}
												>
													<span className="content-switch" data-enabled={!i.disabled}>
														<i />
													</span>
												</button>
											)}
											<button
												className="vr-control danger"
												disabled={busy}
												aria-label={t('contentManager.remove')}
												onClick={() =>
													void run(async () => {
														await remove(i.filename);
														await refresh();
													})
												}
											>
												<Trash2 size={14} />
											</button>
										</div>
										{u && change?.id === u.new_version_id && (
											<pre className="changelog-text">{change.text}</pre>
										)}
									</div>
								);
							})}
						</div>
					)}
				</>
			)}
			{busy && <p role="status">{tr('Procesando…', 'Working…')}</p>}
			{message && <p role="status">{message}</p>}
			{error && <p role="alert">{error}</p>}
		</section>
	);
}
export function ShadersPanel({ instance }: { instance: InstanceData }) {
	const [refresh, setRefresh] = useState(0),
		[busy, setBusy] = useState(false),
		[error, setError] = useState('');
	const presets: { label: TranslationKey; id: string }[] = [
		{ label: 'shadersPanel.presetLow', id: 'izsIPI7a' },
		{ label: 'shadersPanel.presetMedium', id: 'HVnmMxH1' },
		{ label: 'shadersPanel.presetHigh', id: 'R6NEzAwj' }
	];
	async function install(id: string) {
		if (busy) return;
		setBusy(true);
		setError('');
		try {
			await installShader(instance.name, id, instance.mc_version);
			setRefresh((v) => v + 1);
		} catch (e) {
			setError(String(e));
		} finally {
			setBusy(false);
		}
	}
	return (
		<div className="overview-grow">
			<ContentManager instance={instance} kind="shader" refreshSignal={refresh} />
			<details className="shader-presets">
				<summary>{tr('Preajustes gráficos', 'Graphics presets')}</summary>
				<section className="react-instance-panel">
					<div className="instance-panel-actions">
						{presets.map((p) => (
							<button
								className="vr-control"
								key={p.id}
								disabled={busy}
								onClick={() => void install(p.id)}
							>
								{t(p.label)}
							</button>
						))}
					</div>
					{error && <p role="alert">{error}</p>}
				</section>
			</details>
		</div>
	);
}
export function ModpacksPanel({ instance }: { instance: InstanceData }) {
	const [items, setItems] = useState<InstalledModpack[]>([]),
		[updates, setUpdates] = useState<Record<string, string>>({}),
		[busy, setBusy] = useState(false),
		[error, setError] = useState('');
	async function refresh() {
		try {
			setItems(await getInstanceModpacks(instance.name));
			setUpdates(
				Object.fromEntries(
					(await checkModpackUpdates(instance.name).catch(() => [])).map((u) => [
						u.version_id,
						u.new_mrpack_url
					])
				)
			);
		} catch (e) {
			setError(String(e));
		}
	}
	useEffect(() => {
		if (instance.loader !== 'vanilla') void refresh();
	}, [instance.name]);
	async function run(action: () => Promise<unknown>) {
		if (busy) return;
		setBusy(true);
		setError('');
		try {
			await action();
			await refresh();
		} catch (e) {
			setError(String(e));
		} finally {
			setBusy(false);
		}
	}
	if (instance.loader === 'vanilla') return <p>{t('modpacksPanel.vanillaNotSupported')}</p>;
	return (
		<section className="react-instance-panel">
			<p>{t('modpacksPanel.hint')}</p>
			{items.map((p) => (
				<div className="instance-list-row" key={p.version_id}>
					<Package size={15} />
					<span className="overview-grow">
						<strong>{p.title}</strong>
						<small>
							{p.file_count} {tr('archivos', 'files')}
						</small>
					</span>
					{updates[p.version_id] && (
						<button
							className="vr-control"
							disabled={busy}
							onClick={() =>
								void run(() =>
									updateCommunityModpack(
										instance.name,
										p.version_id,
										p.project_id,
										updates[p.version_id]
									)
								)
							}
						>
							{t('modpacksPanel.update')}
						</button>
					)}
					<button
						className="vr-control danger"
						disabled={busy}
						onClick={() => void run(() => removeModpack(instance.name, p.version_id))}
					>
						<Trash2 size={14} />
					</button>
				</div>
			))}
			{error && <p role="alert">{error}</p>}
			<InlineExplorer instance={instance} kind="modpack" onInstalled={refresh} />
		</section>
	);
}
