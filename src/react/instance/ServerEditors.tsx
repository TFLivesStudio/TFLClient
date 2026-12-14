import {
	useState,
	useEffect,
	useRef,
	useLayoutEffect,
	forwardRef,
	useImperativeHandle,
	type ReactNode
} from 'react';
import { createPortal } from 'react-dom';
import {
	Save,
	Folder,
	FileText,
	Trash2,
	ArrowLeft,
	FolderPlus,
	Loader2,
	AlertTriangle
} from 'lucide-react';
import {
	readInstanceTextFile,
	writeInstanceTextFile,
	listInstanceDir,
	deleteInstancePath,
	createInstanceDir
} from '$lib/api';
import type { InstanceData, FileEntry } from '$lib/types/types';
import { tr } from '$lib/i18n/experience';
import { t } from '$lib/i18n/index';
import { modalFocus } from '$lib/visual/modalFocus';
import './instance-panels.css';
export type LeaveGuard = { canLeave: () => boolean };
export function ConfirmDialog({
	title,
	message,
	confirmLabel,
	danger = false,
	checkboxLabel,
	checked = false,
	onChecked,
	onConfirm,
	onCancel,
	children
}: {
	title: string;
	message: string;
	confirmLabel: string;
	danger?: boolean;
	checkboxLabel?: string;
	checked?: boolean;
	onChecked?: (v: boolean) => void;
	onConfirm: () => void;
	onCancel: () => void;
	children?: ReactNode;
}) {
	const ref = useRef<HTMLDivElement>(null),
		cancel = useRef(onCancel);
	cancel.current = onCancel;
	useLayoutEffect(() => {
		if (!ref.current) return;
		const trap = modalFocus(ref.current, () => cancel.current());
		return () => trap.destroy();
	}, []);
	return createPortal(
		<div
			className="instance-modal-shade"
			onClick={(e) => {
				if (e.target === e.currentTarget) onCancel();
			}}
		>
			<div
				className="instance-confirm"
				ref={ref}
				role="alertdialog"
				aria-modal="true"
				aria-label={title}
			>
				<AlertTriangle size={23} className={danger ? 'danger' : ''} />
				<h3>{title}</h3>
				<p>{message}</p>
				{children}
				{checkboxLabel && (
					<label>
						<input
							type="checkbox"
							checked={checked}
							onChange={(e) => onChecked?.(e.target.checked)}
						/>
						{checkboxLabel}
					</label>
				)}
				<div className="instance-panel-actions">
					<button className="vr-control" onClick={onCancel}>
						{t('common.cancel')}
					</button>
					<button
						className={'vr-control ' + (danger ? 'danger' : 'primary')}
						data-pixel-control={danger ? 'danger' : 'primary'}
						onClick={onConfirm}
					>
						{confirmLabel}
					</button>
				</div>
			</div>
		</div>,
		document.body
	);
}
const defaults = {
	difficulty: 'easy',
	gamemode: 'survival',
	'view-distance': '10',
	'max-players': '20',
	pvp: 'true',
	'white-list': 'false'
};
type Property = keyof typeof defaults;
const keys = Object.keys(defaults) as Property[];
export const ServerProperties = forwardRef<LeaveGuard, { name: string; running: boolean }>(
	function ServerProperties({ name, running }, ref) {
		const [original, setOriginal] = useState<string | null>(null),
			[values, setValues] = useState({ ...defaults }),
			[initial, setInitial] = useState({ ...defaults }),
			[busy, setBusy] = useState(false),
			[message, setMessage] = useState(''),
			[error, setError] = useState(''),
			[reload, setReload] = useState(0);
		const changed = keys.filter((k) => values[k] !== initial[k]);
		const saveLock = useRef(false);
		useImperativeHandle(
			ref,
			() => ({
				canLeave: () =>
					!saveLock.current &&
					(!changed.length ||
						confirm(tr('¿Descartar los cambios sin guardar?', 'Discard unsaved changes?')))
			}),
			[changed.length]
		);
		useEffect(() => {
			let live = true;
			setOriginal(null);
			setError('');
			setMessage('');
			void readInstanceTextFile(name, 'server.properties')
				.then((text) => {
					if (!live) return;
					const loaded = { ...defaults };
					for (const key of keys) {
						const value = [
							...text.matchAll(new RegExp('^[ \\t]*' + key + '[ \\t]*[=:][ \\t]*(.*)$', 'gm'))
						]
							.at(-1)?.[1]
							?.trim();
						if (value !== undefined) loaded[key] = value;
					}
					setOriginal(text);
					setInitial(loaded);
					setValues({ ...loaded });
				})
				.catch((e) => {
					if (live) setError(String(e));
				});
			return () => {
				live = false;
			};
		}, [name, reload]);
		function change(key: Property, value: string) {
			setValues((v) => ({ ...v, [key]: value }));
		}
		async function save() {
			if (saveLock.current || running || original === null || !changed.length) return;
			saveLock.current = true;
			setBusy(true);
			setMessage('');
			setError('');
			try {
				const current = await readInstanceTextFile(name, 'server.properties');
				if (current !== original)
					throw new Error(
						tr(
							'El archivo cambió. Recárgalo antes de guardar.',
							'The file changed. Reload before saving.'
						)
					);
				let updated = current;
				const newline = current.includes('\r\n') ? '\r\n' : '\n';
				for (const key of changed) {
					const pattern = new RegExp('^[ \\t]*' + key + '[ \\t]*[=:].*$', 'gm'),
						line = key + '=' + values[key];
					if (updated.match(pattern)) updated = updated.replace(pattern, () => line);
					else updated += (updated.endsWith('\n') ? '' : newline) + line + newline;
				}
				await writeInstanceTextFile(name, 'server.properties', updated);
				setOriginal(updated);
				setInitial({ ...values });
				setMessage(tr('Cambios guardados.', 'Changes saved.'));
			} catch (e) {
				setError(String(e));
			} finally {
				saveLock.current = false;
				setBusy(false);
			}
		}
		const groups = [
			{
				key: 'difficulty',
				title: tr('Dificultad', 'Difficulty'),
				options: [
					['peaceful', tr('Pacífico', 'Peaceful')],
					['easy', tr('Fácil', 'Easy')],
					['normal', 'Normal'],
					['hard', tr('Difícil', 'Hard')]
				]
			},
			{
				key: 'gamemode',
				title: tr('Modo de juego', 'Game mode'),
				options: [
					['survival', tr('Supervivencia', 'Survival')],
					['creative', tr('Creativo', 'Creative')],
					['adventure', tr('Aventura', 'Adventure')],
					['spectator', tr('Espectador', 'Spectator')]
				]
			}
		] as const;
		return (
			<section className="properties react-instance-panel">
				<h3>server.properties</h3>
				{original !== null ? (
					<>
						<form
							onSubmit={(e) => {
								e.preventDefault();
								void save();
							}}
						>
							<fieldset disabled={running || busy}>
								{groups.map((g) => (
									<div key={g.key} className="setting-line">
										<span>{g.title}</span>
										<div className="property-options" role="group" aria-label={g.title}>
											{g.options.map(([value, label]) => (
												<button
													key={value}
													type="button"
													className="vr-control"
													aria-pressed={values[g.key] === value}
													onClick={() => change(g.key, value)}
												>
													{label}
												</button>
											))}
										</div>
									</div>
								))}
								{(
									[
										{
											key: 'view-distance',
											title: tr('Distancia de visión', 'View distance'),
											min: 2,
											max: 32
										},
										{
											key: 'max-players',
											title: tr('Máximo de jugadores', 'Player limit'),
											min: 1,
											max: 100
										}
									] as const
								).map((o) => (
									<div className="setting-line" key={o.key}>
										<span>{o.title}</span>
										<div className="number-setting">
											<input
												type="number"
												aria-label={o.title}
												min={o.min}
												max={o.key === 'view-distance' ? 32 : undefined}
												required
												value={values[o.key]}
												onChange={(e) => change(o.key, e.target.value)}
											/>
											<input
												type="range"
												aria-label={o.title}
												min={o.min}
												max={Math.max(o.max, Number(values[o.key]) || 0)}
												value={values[o.key]}
												onChange={(e) => change(o.key, e.target.value)}
											/>
										</div>
									</div>
								))}
								{(['pvp', 'white-list'] as const).map((k) => (
									<label className="setting-line" key={k}>
										{k === 'pvp' ? 'PvP' : tr('Lista blanca', 'Whitelist')}
										<input
											type="checkbox"
											checked={values[k] === 'true'}
											onChange={(e) => change(k, String(e.target.checked))}
										/>
									</label>
								))}
								<button className="vr-control primary" type="submit" disabled={!changed.length}>
									<Save size={14} />
									{t('serverFileManager.save')}
								</button>
							</fieldset>
						</form>
						{running && (
							<p>
								{tr(
									'Detén el servidor para editar el archivo.',
									'Stop the server to edit this file.'
								)}
							</p>
						)}
					</>
				) : !error ? (
					<p>{t('instanceDetail.loading')}</p>
				) : null}
				{error ? (
					<>
						<p role="alert">{error}</p>
						<button
							className="vr-control"
							onClick={() => {
								if (
									!changed.length ||
									confirm(tr('¿Descartar los cambios sin guardar?', 'Discard unsaved changes?'))
								)
									setReload((v) => v + 1);
							}}
						>
							{tr('Recargar', 'Reload')}
						</button>
					</>
				) : message && !changed.length ? (
					<p role="status">{message}</p>
				) : null}
			</section>
		);
	}
);
const join = (base: string, name: string) => (base ? base + '/' + name : name);
export function sizeLabel(bytes: number) {
	return bytes < 1024
		? bytes + ' B'
		: bytes < 1024 ** 2
			? (bytes / 1024).toFixed(0) + ' KB'
			: (bytes / 1024 ** 2).toFixed(1) + ' MB';
}
export const ServerFileManager = forwardRef<LeaveGuard, { instance: InstanceData }>(
	function ServerFileManager({ instance }, ref) {
		const [path, setPath] = useState(''),
			[entries, setEntries] = useState<FileEntry[]>([]),
			[loading, setLoading] = useState(true),
			[error, setError] = useState(''),
			[deleteName, setDeleteName] = useState<string | null>(null),
			[editingFile, setEditingFile] = useState<string | null>(null),
			[content, setContent] = useState(''),
			[original, setOriginal] = useState(''),
			[reading, setReading] = useState(false),
			[saving, setSaving] = useState(false),
			[editingError, setEditingError] = useState(''),
			[creating, setCreating] = useState(false);
		const pending = useRef(0),
			listing = useRef(0),
			saveLock = useRef(false),
			alive = useRef(false);
		const dirty = !!editingFile && content !== original;
		function canLeave() {
			return (
				!saveLock.current &&
				(!dirty || confirm(tr('¿Descartar los cambios sin guardar?', 'Discard unsaved changes?')))
			);
		}
		useImperativeHandle(ref, () => ({ canLeave }), [dirty]);
		function discard() {
			if (!canLeave()) return false;
			pending.current++;
			setReading(false);
			setEditingFile(null);
			setEditingError('');
			setDeleteName(null);
			return true;
		}
		function navigate(next: string) {
			if (discard()) setPath(next);
		}
		async function refresh() {
			const request = ++listing.current;
			setLoading(true);
			setError('');
			try {
				const result = await listInstanceDir(instance.name, path);
				if (alive.current && request === listing.current) setEntries(result);
			} catch (e) {
				if (alive.current && request === listing.current) {
					setEntries([]);
					setError(String(e));
				}
			} finally {
				if (alive.current && request === listing.current) setLoading(false);
			}
		}
		useEffect(() => {
			alive.current = true;
			void refresh();
			return () => {
				alive.current = false;
				listing.current++;
				pending.current++;
			};
		}, [instance.name, path]);
		async function openFile(name: string) {
			if (name === editingFile || !discard()) return;
			const seq = ++pending.current;
			setReading(true);
			try {
				const text = await readInstanceTextFile(instance.name, join(path, name));
				if (alive.current && seq === pending.current) {
					setOriginal(text);
					setContent(text);
					setEditingFile(name);
				}
			} catch (e) {
				if (alive.current && seq === pending.current) setEditingError(String(e));
			} finally {
				if (alive.current && seq === pending.current) setReading(false);
			}
		}
		async function saveFile() {
			if (!editingFile || saveLock.current || !dirty) return;
			saveLock.current = true;
			setSaving(true);
			setEditingError('');
			const target = join(path, editingFile),
				snapshot = content;
			try {
				if ((await readInstanceTextFile(instance.name, target)) !== original)
					throw new Error(
						tr(
							'El archivo cambió. Vuelve a abrirlo antes de guardar.',
							'File changed. Reopen before saving.'
						)
					);
				await writeInstanceTextFile(instance.name, target, snapshot);
				if (alive.current) {
					setOriginal(snapshot);
					void refresh();
				}
			} catch (e) {
				if (alive.current) setEditingError(String(e));
			} finally {
				saveLock.current = false;
				if (alive.current) setSaving(false);
			}
		}
		async function remove(name: string) {
			if (saveLock.current || reading || (name === editingFile && !discard())) return;
			setDeleteName(null);
			try {
				await deleteInstancePath(instance.name, join(path, name));
				await refresh();
			} catch (e) {
				setError(String(e));
			}
		}
		async function newFolder() {
			const name = prompt(t('serverFileManager.newFolderPrompt'));
			if (!name?.trim()) return;
			setCreating(true);
			try {
				await createInstanceDir(instance.name, join(path, name.trim()));
				await refresh();
			} catch (e) {
				setError(String(e));
			} finally {
				setCreating(false);
			}
		}
		const parts = path.split('/').filter(Boolean);
		return (
			<div className="file-workbench react-file-workbench">
				<div className="file-manager react-instance-panel">
					<div className="instance-panel-actions breadcrumbs">
						<button className="vr-control" onClick={() => navigate('')}>
							{instance.name}
						</button>
						{parts.map((p, i) => (
							<span key={i}>
								{' '}
								/{' '}
								<button
									className="vr-control"
									onClick={() => navigate(parts.slice(0, i + 1).join('/'))}
								>
									{p}
								</button>
							</span>
						))}
						<button className="vr-control" disabled={creating} onClick={() => void newFolder()}>
							{creating ? <Loader2 size={13} className="spin" /> : <FolderPlus size={13} />}{' '}
							{t('serverFileManager.newFolder')}
						</button>
					</div>
					{error && <p role="alert">{error}</p>}
					{path && (
						<button className="vr-control" onClick={() => navigate(parts.slice(0, -1).join('/'))}>
							<ArrowLeft size={14} />
							{t('serverFileManager.up')}
						</button>
					)}
					{loading ? (
						<p>{t('instanceDetail.loading')}</p>
					) : !entries.length ? (
						<p>{t('serverFileManager.empty')}</p>
					) : (
						<div className="entries">
							{entries.map((entry) => (
								<div className="instance-list-row" key={entry.name}>
									<button
										className="entry-main"
										aria-pressed={entry.name === editingFile}
										onClick={() =>
											entry.is_dir ? navigate(join(path, entry.name)) : void openFile(entry.name)
										}
									>
										{entry.is_dir ? <Folder size={15} /> : <FileText size={15} />}
										<span>{entry.name}</span>
										{!entry.is_dir && <small>{sizeLabel(entry.size_bytes)}</small>}
									</button>
									{deleteName === entry.name ? (
										<button
											className="vr-control danger"
											disabled={saving || reading}
											onClick={() => void remove(entry.name)}
										>
											{t('serverWorlds.confirmDelete')}
										</button>
									) : (
										<button
											className="vr-control danger"
											aria-label={t('contentManager.remove')}
											onClick={() => setDeleteName(entry.name)}
										>
											<Trash2 size={13} />
										</button>
									)}
								</div>
							))}
						</div>
					)}
				</div>
				<div className="editor react-instance-panel">
					{editingFile ? (
						<>
							<div className="instance-panel-actions">
								<strong>{editingFile}</strong>
								<button className="vr-control" disabled={saving} onClick={discard}>
									{t('common.cancel')}
								</button>
								<button
									className="vr-control primary"
									disabled={saving || !dirty}
									onClick={() => void saveFile()}
								>
									{saving ? <Loader2 size={13} className="spin" /> : <Save size={13} />}{' '}
									{t('serverFileManager.save')}
								</button>
							</div>
							{editingError && <p role="alert">{editingError}</p>}
							<textarea
								aria-label={editingFile}
								value={content}
								onChange={(e) => setContent(e.target.value)}
								spellCheck={false}
							/>
						</>
					) : editingError ? (
						<p role="alert">{editingError}</p>
					) : reading ? (
						<Loader2 size={18} className="spin" />
					) : (
						<>
							<FileText size={28} />
							<p>
								{tr('Selecciona un archivo de texto para editarlo.', 'Select a text file to edit.')}
							</p>
						</>
					)}
				</div>
			</div>
		);
	}
);
