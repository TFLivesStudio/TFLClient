import { useEffect, useRef, useState } from 'react';
import { Search, Download, ExternalLink, Package, KeyRound } from 'lucide-react';
import { invoke } from '$lib/api/invoke';
import { pickContentFiles } from '$lib/api/system';
import { openContentProjectLink } from '$lib/api/content';
import type { InstanceData } from '$lib/types/types';
import { tr } from '$lib/i18n/experience';
import { VerticalCategories, type CategoryGroup } from '../ProviderCategories';
type Hit = {
	id: number;
	title: string;
	description: string;
	icon_url: string | null;
	downloads: number;
	slug: string;
};
type File = {
	id: number;
	name: string;
	filename: string;
	direct: boolean;
	manual?: boolean;
	installed_id?: number | null;
	reason: string | null;
};
type Page = { hits: Hit[]; total: number };
export function CurseForgeBrowse({
	instance,
	onInstalled
}: {
	instance: InstanceData;
	onInstalled: () => Promise<void>;
}) {
	const [query, setQuery] = useState(''),
		[offset, setOffset] = useState(0),
		[data, setData] = useState<Page>({ hits: [], total: 0 }),
		[error, setError] = useState(''),
		[loading, setLoading] = useState(false),
		[key, setKey] = useState(''),
		[revision, setRevision] = useState(0),
		[open, setOpen] = useState<number | null>(null),
		[versions, setVersions] = useState<File[]>([]),
		[choice, setChoice] = useState<number | null>(null),
		[busy, setBusy] = useState(false),
		[fileError, setFileError] = useState(''),
		[message, setMessage] = useState(''),
		[manual, setManual] = useState<{ hit: Hit; file: File } | null>(null);
	const [categories, setCategories] = useState<CategoryGroup[]>([]),
		[category, setCategory] = useState('');
	useEffect(() => {
		let active = true;
		void invoke<{ id: number; name: string }[]>('get_curseforge_categories')
			.then((rows) => {
				if (active)
					setCategories([
						{
							label: 'Categories',
							items: rows.map((row) => ({ id: String(row.id), name: row.name }))
						}
					]);
			})
			.catch(() => {
				if (active) setCategories([]);
			});
		return () => {
			active = false;
		};
	}, [revision]);
	const request = useRef(0),
		fileRequest = useRef(0),
		lock = useRef(false);
	useEffect(() => {
		const token = ++request.current;
		setLoading(true);
		setError('');
		setData({ hits: [], total: 0 });
		setOpen(null);
		setManual(null);
		fileRequest.current++;
		const timer = setTimeout(() => {
			void invoke<Page>('search_curseforge_mods', {
				query,
				offset,
				mcVersion: instance.mc_version,
				loader: instance.loader,
				categoryId: category ? Number(category) : null
			})
				.then((v) => {
					if (token === request.current) setData(v);
				})
				.catch((e) => {
					if (token === request.current) setError(String(e));
				})
				.finally(() => {
					if (token === request.current) setLoading(false);
				});
		}, 250);
		return () => {
			clearTimeout(timer);
			request.current++;
			fileRequest.current++;
		};
	}, [query, offset, revision, instance.name, instance.mc_version, instance.loader, category]);
	async function load(id: number) {
		const token = ++fileRequest.current;
		setManual(null);
		setOpen(id);
		setVersions([]);
		setChoice(null);
		setFileError('');
		setMessage('');
		try {
			const v = await invoke<File[]>('get_curseforge_mod_files', {
				instanceName: instance.name,
				projectId: id
			});
			if (token === fileRequest.current) {
				setVersions(v);
				setChoice(
					v.find((f) => f.id === f.installed_id)?.id ??
						v.find((f) => f.direct || f.manual)?.id ??
						v[0]?.id ??
						null
				);
			}
		} catch (e) {
			if (token === fileRequest.current) setFileError(String(e));
		}
	}
	async function install(id: number) {
		if (!choice || lock.current) return;
		lock.current = true;
		setBusy(true);
		setFileError('');
		try {
			await invoke('install_curseforge_mod', {
				instanceName: instance.name,
				projectId: id,
				fileId: choice,
				replaceFileId: versions.find((f) => f.id === choice)?.installed_id ?? null
			});
			await onInstalled();
			await load(id);
			setMessage(tr('Mod instalado.', 'Mod installed.'));
		} catch (e) {
			setFileError(String(e));
		} finally {
			lock.current = false;
			setBusy(false);
		}
	}
	async function importManual() {
		if (!manual || lock.current) return;
		lock.current = true;
		setBusy(true);
		setFileError('');
		try {
			const paths = await pickContentFiles('jar', 'Minecraft mod (.jar)');
			if (!paths.length) return;
			if (paths.length !== 1)
				throw new Error(tr('Selecciona un único archivo JAR.', 'Select exactly one JAR file.'));
			await invoke('import_curseforge_mod', {
				instanceName: instance.name,
				projectId: manual.hit.id,
				fileId: manual.file.id,
				replaceFileId: manual.file.installed_id ?? null,
				path: paths[0]
			});
			await onInstalled();
			await load(manual.hit.id);
			setManual(null);
			setMessage(tr('Mod instalado.', 'Mod installed.'));
		} catch (e) {
			setFileError(String(e));
		} finally {
			lock.current = false;
			setBusy(false);
		}
	}
	function openLink(hit: Hit, file?: number) {
		void openContentProjectLink(
			'https://www.curseforge.com/minecraft/mc-mods/' +
				encodeURIComponent(hit.slug) +
				(file ? '/files/' + file : '')
		).catch((e) => setFileError(String(e)));
	}
	const needsKey =
		error.includes('CURSEFORGE_KEY_REQUIRED') || error.includes('rejected the API key');
	return (
		<div className="curse-browse">
			<div className="instance-panel-actions">
				<label className="installed-search">
					<Search size={15} />
					<input
						aria-label={tr('Buscar mods', 'Search mods')}
						placeholder={tr('Buscar mods…', 'Search mods…')}
						value={query}
						onChange={(e) => {
							setQuery(e.target.value);
							setOffset(0);
						}}
					/>
				</label>
			</div>
			{needsKey ? (
				<section className="react-instance-panel">
					<h3>
						<KeyRound size={16} /> CurseForge API
					</h3>
					<p>
						{tr(
							'Necesitas una clave autorizada de CurseForge. Se conserva solo durante esta sesión.',
							'An authorized CurseForge API key is required. It is held only for this session.'
						)}
					</p>
					<form
						className="instance-panel-actions"
						onSubmit={(e) => {
							e.preventDefault();
							void invoke('set_curseforge_session_key', { key })
								.then(() => {
									setKey('');
									setRevision((n) => n + 1);
								})
								.catch((e) => setFileError(String(e)));
						}}
					>
						<input
							type="password"
							autoComplete="off"
							aria-label="CurseForge API key"
							value={key}
							onChange={(e) => setKey(e.target.value)}
						/>
						<button className="vr-control primary" disabled={!key.trim()} type="submit">
							{tr('Conectar', 'Connect')}
						</button>
					</form>
					<p>
						{tr(
							'Sin clave puedes descargar archivos desde la web e importarlos en Instalados.',
							'Without a key you can download files from the website and import them from Installed.'
						)}
					</p>
					<button
						className="vr-control"
						onClick={() =>
							void openContentProjectLink(
								'https://www.curseforge.com/minecraft/search?class=mc-mods'
							).catch((e) => setFileError(String(e)))
						}
					>
						<ExternalLink size={14} />
						{tr('Explorar en CurseForge', 'Browse CurseForge website')}
					</button>
					<button
						className="vr-control"
						onClick={() =>
							void openContentProjectLink(
								'https://support.curseforge.com/support/solutions/articles/9000208346-about-the-curseforge-api-and-how-to-apply-for-a-key'
							).catch((e) => setFileError(String(e)))
						}
					>
						{tr('Solicitar clave', 'Apply for a key')}
					</button>
				</section>
			) : (
				<div className="browse-layout">
					<VerticalCategories
						groups={categories}
						selected={new Set(category ? [category] : [])}
						onToggle={(id) => {
							setCategory((v) => (v === id ? '' : id));
							setOffset(0);
						}}
						onClear={() => {
							setCategory('');
							setOffset(0);
						}}
					/>
					<div className="curse-results-area">
						{error ? (
							<p role="alert">
								{error}{' '}
								<button className="vr-control" onClick={() => setRevision((n) => n + 1)}>
									{tr('Reintentar', 'Retry')}
								</button>
							</p>
						) : loading ? (
							<p role="status">{tr('Buscando…', 'Searching…')}</p>
						) : !data.hits.length ? (
							<p>{tr('No hay resultados compatibles.', 'No compatible results.')}</p>
						) : (
							<div className="curse-results">
								{data.hits.map((hit) => {
									const selected =
										open === hit.id ? versions.find((f) => f.id === choice) : undefined;
									return (
										<article className="curse-result" key={hit.id}>
											{hit.icon_url ? <img src={hit.icon_url} alt="" /> : <Package size={34} />}
											<div>
												<strong>{hit.title}</strong>
												<small>
													{' '}
													·{' '}
													{Intl.NumberFormat(undefined, { notation: 'compact' }).format(
														hit.downloads
													)}
												</small>
												<p>{hit.description}</p>
												{open === hit.id &&
													(versions.length ? (
														<>
															<select
																aria-label={tr('Versión', 'Version')}
																disabled={busy}
																value={choice ?? ''}
																onChange={(e) => {
																	setChoice(Number(e.target.value));
																	setManual(null);
																}}
															>
																{versions.map((f) => (
																	<option key={f.id} value={f.id}>
																		{f.name}
																	</option>
																))}
															</select>
															{selected?.installed_id && selected.id !== selected.installed_id && (
																<p>
																	{tr(
																		'Se reemplazará el archivo instalado',
																		'This will replace installed file'
																	)}{' '}
																	#{selected.installed_id}.
																</p>
															)}
															{selected?.reason && <p>{selected.reason}</p>}
														</>
													) : (
														<p>
															{tr(
																'Sin versiones disponibles o consultando…',
																'No versions available or loading…'
															)}
														</p>
													))}
											</div>
											<div className="curse-actions">
												<button
													className="vr-control"
													disabled={busy}
													onClick={() => void load(hit.id)}
												>
													{tr('Versiones', 'Versions')}
												</button>
												<button
													className="vr-control"
													aria-label={tr('Abrir proyecto', 'Open project')}
													onClick={() => openLink(hit, selected?.id)}
												>
													<ExternalLink size={14} />
												</button>
												{selected?.manual ? (
													<button
														className="vr-control"
														disabled={busy}
														onClick={() => {
															setFileError('');
															setManual({ hit, file: selected });
														}}
													>
														<ExternalLink size={14} />
														{tr('Descarga manual', 'Manual download')}
													</button>
												) : (
													open === hit.id && (
														<button
															className="vr-control primary"
															disabled={busy || !selected?.direct}
															onClick={() => void install(hit.id)}
														>
															<Download size={14} />
															{selected?.installed_id
																? tr('Reemplazar', 'Replace')
																: tr('Instalar', 'Install')}
														</button>
													)
												)}
											</div>
										</article>
									);
								})}
							</div>
						)}
						{data.total > 20 && (
							<div className="instance-panel-actions">
								<button
									className="vr-control"
									disabled={!offset || loading}
									onClick={() => setOffset((n) => Math.max(0, n - 20))}
								>
									{tr('Anterior', 'Previous')}
								</button>
								<span>
									{offset + 1}–{Math.min(offset + 20, data.total)} / {data.total}
								</span>
								<button
									className="vr-control"
									disabled={offset + 20 >= data.total || offset >= 9940 || loading}
									onClick={() => setOffset((n) => n + 20)}
								>
									{tr('Siguiente', 'Next')}
								</button>
							</div>
						)}
					</div>
				</div>
			)}
			{manual && (
				<section
					className="react-instance-panel curse-manual"
					role="region"
					aria-label={tr('Descarga manual', 'Manual download')}
				>
					<h3>{tr('Descarga manual requerida', 'Manual download required')}</h3>
					<p>
						{tr(
							'Descarga el archivo desde CurseForge. TFLClient verificará su tamaño y SHA-1 antes de instalarlo.',
							'Download the file on CurseForge. TFLClient verifies its size and SHA-1 before installing.'
						)}
					</p>
					<strong>
						{manual.hit.title} — {manual.file.name}
					</strong>
					<code>{manual.file.filename}</code>
					<div className="instance-panel-actions">
						<button className="vr-control" disabled={busy} onClick={() => setManual(null)}>
							{tr('Cancelar', 'Cancel')}
						</button>
						<button className="vr-control" onClick={() => openLink(manual.hit, manual.file.id)}>
							<ExternalLink size={14} />
							{tr('Abrir CurseForge', 'Open CurseForge')}
						</button>
						<button
							className="vr-control primary"
							disabled={busy}
							onClick={() => void importManual()}
						>
							{manual.file.installed_id
								? tr('Seleccionar y reemplazar', 'Select and replace')
								: tr('Seleccionar archivo', 'Select file')}
						</button>
					</div>
				</section>
			)}
			{fileError && <p role="alert">{fileError}</p>}
			{message && <p role="status">{message}</p>}
		</div>
	);
}
