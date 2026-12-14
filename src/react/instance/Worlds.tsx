import { useEffect, useState, useRef } from 'react';
import {
	Globe,
	Archive,
	ArrowLeft,
	Pencil,
	Trash2,
	RefreshCw,
	Upload,
	Search,
	Download
} from 'lucide-react';
import type { InstanceData } from '$lib/types/types';
import {
	listInstanceWorlds,
	renameInstanceWorld,
	deleteInstanceWorld,
	backupInstanceWorld,
	listInstanceWorldBackups,
	restoreInstanceWorld,
	listWorldDatapacks,
	installWorldDatapack,
	changeWorldDatapack,
	searchWorldDatapacks,
	downloadWorldDatapack,
	type ManagedWorld,
	type ManagedWorldBackup,
	type WorldDatapack,
	type DatapackHit
} from '$lib/api/worlds';
import { pickContentFiles } from '$lib/api/system';
import { i18nState } from '$lib/i18n/index';
import { tr } from '$lib/i18n/experience';
import { ConfirmDialog } from './ServerEditors';
import './instance-panels.css';
const size = (n: number | null) =>
	n === null
		? tr('Tamaño no disponible', 'Size unavailable')
		: n >= 1024 ** 3
			? (n / 1024 ** 3).toFixed(2) + ' GiB'
			: (n / 1024 ** 2).toFixed(1) + ' MiB';
type Ask = {
	title: string;
	message: string;
	label: string;
	action: () => Promise<unknown>;
	success: string;
};
export function ServerWorlds({
	instance,
	running,
	advanced
}: {
	instance: InstanceData;
	running: boolean;
	advanced: boolean;
}) {
	const [worlds, setWorlds] = useState<ManagedWorld[]>([]),
		[selected, setSelected] = useState<ManagedWorld | null>(null),
		[backups, setBackups] = useState<ManagedWorldBackup[]>([]),
		[packs, setPacks] = useState<WorldDatapack[]>([]),
		[loading, setLoading] = useState(true),
		[busy, setBusy] = useState(false),
		[error, setError] = useState(''),
		[message, setMessage] = useState(''),
		[rename, setRename] = useState(false),
		[draft, setDraft] = useState(''),
		[query, setQuery] = useState(''),
		[results, setResults] = useState<DatapackHit[]>([]),
		[searched, setSearched] = useState(false),
		[searching, setSearching] = useState(false),
		[ask, setAsk] = useState<Ask | null>(null);
	const request = useRef(0),
		searchRequest = useRef(0),
		lock = useRef(false),
		runningRef = useRef(running);
	runningRef.current = running;
	async function refresh(name?: string) {
		const token = ++request.current;
		searchRequest.current++;
		setLoading(true);
		setError('');
		try {
			const list = await listInstanceWorlds(instance.name);
			if (token !== request.current) return;
			setWorlds(list);
			const current = list.find((w) => w.name === name) ?? null;
			setSelected(current);
			if (current) {
				const res = await Promise.allSettled([
					listInstanceWorldBackups(instance.name, current.name),
					listWorldDatapacks(instance.name, current.name)
				]);
				if (token !== request.current) return;
				setBackups(res[0].status === 'fulfilled' ? res[0].value : []);
				setPacks(res[1].status === 'fulfilled' ? res[1].value : []);
				setError(
					res
						.filter((r) => r.status === 'rejected')
						.map((r) => String((r as PromiseRejectedResult).reason))
						.join(' · ')
				);
			}
		} catch (e) {
			if (token === request.current) setError(String(e));
		} finally {
			if (token === request.current) setLoading(false);
		}
	}
	useEffect(() => {
		void refresh();
		return () => {
			request.current++;
			searchRequest.current++;
		};
	}, [instance.name]);
	async function perform(action: () => Promise<unknown>, success: string) {
		if (lock.current || runningRef.current) return;
		lock.current = true;
		setBusy(true);
		setError('');
		setMessage('');
		try {
			await action();
			setMessage(success);
			await refresh(selected?.name);
		} catch (e) {
			setError(String(e));
		} finally {
			lock.current = false;
			setBusy(false);
		}
	}
	function details(w: ManagedWorld) {
		setRename(false);
		setQuery('');
		setResults([]);
		setSearched(false);
		setSearching(false);
		setBackups([]);
		setPacks([]);
		setSelected(w);
		void refresh(w.name);
	}
	async function search() {
		if (!selected || searching) return;
		const token = ++searchRequest.current;
		setSearching(true);
		setError('');
		try {
			const hits = await searchWorldDatapacks(instance.name, selected.name, query);
			if (token === searchRequest.current) {
				setResults(hits);
				setSearched(true);
			}
		} catch (e) {
			if (token === searchRequest.current) setError(String(e));
		} finally {
			if (token === searchRequest.current) setSearching(false);
		}
	}
	const disabled = running || busy,
		world = selected;
	const confirmAction = (
		title: string,
		message: string,
		label: string,
		action: () => Promise<unknown>,
		success: string
	) => setAsk({ title, message, label, action, success });
	return (
		<section className="react-instance-panel" aria-busy={busy || loading}>
			<div className="instance-panel-actions">
				{world ? (
					<button
						className="vr-control"
						disabled={busy}
						onClick={() => {
							setSelected(null);
							void refresh();
						}}
					>
						<ArrowLeft size={16} />
					</button>
				) : (
					<Globe size={20} />
				)}
				<strong>{world?.display_name ?? tr('Mundos', 'Worlds')}</strong>
				<button
					className="vr-control"
					disabled={busy || loading}
					onClick={() => void refresh(world?.name)}
				>
					<RefreshCw size={15} />
				</button>
			</div>
			{running && (
				<p role="status">
					{tr(
						'Detén la instancia antes de modificar o respaldar sus mundos.',
						'Stop the instance before modifying or backing up worlds.'
					)}
				</p>
			)}
			{message && <p role="status">{message}</p>}
			{error && <p role="alert">{error}</p>}
			{loading ? (
				<p>{tr('Leyendo los mundos…', 'Reading worlds…')}</p>
			) : !world ? (
				<>
					{worlds.length ? (
						worlds.map((w) => (
							<button
								className="vr-control instance-list-row"
								key={w.name}
								onClick={() => details(w)}
							>
								<Globe size={18} />
								<span className="overview-grow">
									<strong>{w.display_name}</strong>
									<small>
										{w.name} · {w.version ?? '—'} · {size(w.size_bytes)}
									</small>
									{w.metadata_error && <small>{w.metadata_error}</small>}
								</span>
								{w.missing
									? tr('Recuperar', 'Recover')
									: w.server_primary
										? tr('Principal', 'Primary')
										: null}
							</button>
						))
					) : (
						<p>
							{tr(
								'Aún no hay mundos. Se mostrarán al generar un mundo en Minecraft.',
								'No worlds yet. They will appear after generating a world in Minecraft.'
							)}
						</p>
					)}
				</>
			) : (
				<>
					<p>
						{world.name} · {world.version ?? '—'} · {size(world.size_bytes)}{' '}
						{world.server_primary && tr('· Mundo principal', '· Primary world')}
					</p>
					{world.missing && (
						<p>
							{tr(
								'Mundo eliminado. Selecciona un respaldo para recuperarlo.',
								'World deleted. Select a backup to recover it.'
							)}
						</p>
					)}
					{world.metadata_error && <p>{world.metadata_error}</p>}
					{advanced && world.dimensions.length > 0 && (
						<p>
							{world.dimensions.join(', ')} · DataVersion: {world.data_version ?? '—'}
						</p>
					)}
					{!world.missing && (
						<>
							<div className="instance-panel-actions">
								<button
									className="vr-control"
									disabled={disabled || !!world.metadata_error}
									onClick={() => {
										setDraft(world.display_name);
										setRename(!rename);
									}}
								>
									<Pencil size={14} />
									{tr('Renombrar', 'Rename')}
								</button>
								<button
									className="vr-control"
									disabled={disabled}
									onClick={() =>
										void perform(
											() => backupInstanceWorld(instance.name, world.name),
											tr('Respaldo creado y verificado.', 'Backup created and verified.')
										)
									}
								>
									<Archive size={14} />
									{tr('Respaldar', 'Back up')}
								</button>
								<button
									className="vr-control danger"
									disabled={disabled}
									onClick={() =>
										confirmAction(
											tr('Eliminar mundo', 'Delete world'),
											tr(
												'Se creará un respaldo verificado antes de eliminar el mundo.',
												'A verified backup is created before deleting the world.'
											),
											tr('Eliminar', 'Delete'),
											() => deleteInstanceWorld(instance.name, world.name),
											tr(
												'Mundo eliminado. Respaldo conservado.',
												'World deleted. Backup preserved.'
											)
										)
									}
								>
									<Trash2 size={14} />
									{tr('Eliminar', 'Delete')}
								</button>
							</div>
							{rename && (
								<form
									className="instance-panel-actions"
									onSubmit={(e) => {
										e.preventDefault();
										setRename(false);
										void perform(
											() => renameInstanceWorld(instance.name, world.name, draft),
											tr('Nombre actualizado.', 'Name updated.')
										);
									}}
								>
									<input
										value={draft}
										onChange={(e) => setDraft(e.target.value)}
										maxLength={128}
										required
									/>
									<button className="vr-control primary" disabled={disabled || !draft.trim()}>
										{tr('Guardar', 'Save')}
									</button>
									<button type="button" className="vr-control" onClick={() => setRename(false)}>
										{tr('Cancelar', 'Cancel')}
									</button>
								</form>
							)}
							<h3>Datapacks</h3>
							<p>
								{tr(
									'Se aplican al abrir este mundo. Comprueba la compatibilidad.',
									'They apply when opening this world. Check compatibility.'
								)}
							</p>
							<button
								className="vr-control"
								disabled={disabled}
								onClick={() =>
									void (async () => {
										try {
											const files = await pickContentFiles('zip', 'Datapack ZIP');
											if (files.length)
												await perform(
													async () => {
														for (const file of files)
															await installWorldDatapack(instance.name, world.name, file);
													},
													tr('Datapack instalado.', 'Datapack installed.')
												);
										} catch (e) {
											setError(String(e));
										}
									})()
								}
							>
								<Upload size={14} />
								{tr('Añadir ZIP', 'Add ZIP')}
							</button>
							{packs.map((p) => (
								<div className="instance-list-row" key={p.enabled + ':' + p.id}>
									<span className="overview-grow">
										<strong>{p.id}</strong>
										<small>
											{p.enabled ? tr('Habilitado', 'Enabled') : tr('Deshabilitado', 'Disabled')} ·{' '}
											{tr('Formato', 'Format')}{' '}
											{p.pack_format ?? (p.min_format ? JSON.stringify(p.min_format) : '—')} ·{' '}
											{p.compatibility}
											{p.error && ' · ' + p.error}
										</small>
									</span>
									<button
										className="vr-control"
										disabled={disabled}
										onClick={() =>
											void perform(
												() =>
													changeWorldDatapack(instance.name, world.name, p.id, p.enabled, false),
												tr('Estado actualizado.', 'Status updated.')
											)
										}
									>
										{p.enabled ? tr('Deshabilitar', 'Disable') : tr('Habilitar', 'Enable')}
									</button>
									<button
										className="vr-control danger"
										disabled={disabled}
										onClick={() =>
											confirmAction(
												tr('Eliminar datapack', 'Delete datapack'),
												p.id,
												tr('Eliminar', 'Delete'),
												() => changeWorldDatapack(instance.name, world.name, p.id, p.enabled, true),
												tr('Datapack eliminado.', 'Datapack deleted.')
											)
										}
									>
										<Trash2 size={14} />
									</button>
								</div>
							))}
							<form
								className="instance-panel-actions"
								onSubmit={(e) => {
									e.preventDefault();
									void search();
								}}
							>
								<input
									value={query}
									onChange={(e) => setQuery(e.target.value)}
									maxLength={200}
									placeholder={tr('Buscar datapacks en Modrinth', 'Search Modrinth datapacks')}
								/>
								<button className="vr-control" disabled={searching || !world.version}>
									<Search size={14} />
									{tr('Buscar', 'Search')}
								</button>
							</form>
							{searching ? (
								<p>{tr('Buscando…', 'Searching…')}</p>
							) : searched && !results.length ? (
								<p>{tr('Sin resultados compatibles.', 'No compatible results.')}</p>
							) : (
								results.map((h) => (
									<div className="instance-list-row" key={h.project_id}>
										<span className="overview-grow">
											<strong>{h.title}</strong>
											<small>
												{h.description} · {h.author}
											</small>
										</span>
										<button
											className="vr-control"
											disabled={disabled}
											onClick={() =>
												confirmAction(
													tr('Instalar datapack', 'Install datapack'),
													h.title + ' · Minecraft ' + world.version,
													tr('Descargar e instalar', 'Download and install'),
													() => downloadWorldDatapack(instance.name, world.name, h.project_id),
													tr('Datapack instalado.', 'Datapack installed.')
												)
											}
										>
											<Download size={14} />
											{tr('Instalar', 'Install')}
										</button>
									</div>
								))
							)}
						</>
					)}
					<h3>{tr('Respaldos de este mundo', 'Backups of this world')}</h3>
					<p>
						{tr(
							'La restauración verifica el ZIP y conserva el estado actual.',
							'Restore verifies the ZIP and preserves current state.'
						)}
					</p>
					{!backups.length ? (
						<p>{tr('Sin respaldos.', 'No backups.')}</p>
					) : (
						backups.map((b) => (
							<div className="instance-list-row" key={b.id}>
								<span className="overview-grow">
									<strong>{new Date(b.created_at * 1000).toLocaleString(i18nState.locale)}</strong>
									<small>
										{size(b.size_bytes)} {advanced && ' · SHA-256 ' + b.sha256.slice(0, 16) + '…'}
									</small>
								</span>
								<button
									className="vr-control"
									disabled={disabled}
									onClick={() =>
										confirmAction(
											tr('Restaurar mundo', 'Restore world'),
											tr(
												'Se reemplazará el mundo por el respaldo elegido. Antes se guardará su estado actual.',
												'The selected backup will replace the world. Its current state is backed up first.'
											),
											tr('Restaurar', 'Restore'),
											() => restoreInstanceWorld(instance.name, world.name, b.id),
											tr('Mundo restaurado.', 'World restored.')
										)
									}
								>
									{tr('Restaurar', 'Restore')}
								</button>
							</div>
						))
					)}
				</>
			)}
			{ask && (
				<ConfirmDialog
					title={ask.title}
					message={ask.message}
					confirmLabel={ask.label}
					danger
					onCancel={() => setAsk(null)}
					onConfirm={() => {
						const a = ask;
						setAsk(null);
						void perform(a.action, a.success);
					}}
				/>
			)}
		</section>
	);
}
