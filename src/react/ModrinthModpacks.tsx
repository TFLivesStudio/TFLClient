import { useEffect, useLayoutEffect, useRef, useState } from 'react';
import { X, Search, Download, Loader2, Check, PackageOpen } from 'lucide-react';
import { modalFocus } from '$lib/visual/modalFocus';
import { tr } from '$lib/i18n/experience';
import { openModal } from '$lib/state/uiState';
import { searchModpacks, getModpackProjectDetail, installModpack } from '$lib/api/modpacks';
import { createInstance } from '$lib/api';
import type {
	ModSearchHit,
	SortIndex,
	InstanceData,
	Loader,
	ContentProjectDetail
} from '$lib/types/types';
import { getModVersions } from '$lib/api/content';
import { t } from '$lib/i18n/index';
import { ProjectDetailView } from './ProjectDetailView';
import { Pagination } from './Pagination';
import { useModrinthCategories, VerticalCategories } from './ProviderCategories';
import './modrinth-packs.css';
const sorts = ['relevance', 'downloads', 'follows', 'newest', 'updated'] as const;
const limit = 12;
function projectVersion(d: ContentProjectDetail) {
	const mc = d.game_versions[0] || '1.20.1';
	const raw = d.loaders[0]?.toLowerCase() || 'fabric';
	const loader: Loader = ['fabric', 'quilt', 'forge', 'neoforge'].includes(raw)
		? (raw as Loader)
		: 'fabric';
	return { mc, loader };
}
type Props = {
	embedded?: boolean;
	onClose: () => void;
	onInstanceCreated?: (i: InstanceData) => void | Promise<void>;
};
export default function ModrinthModpacks({ embedded = false, onClose, onInstanceCreated }: Props) {
	const [category, setCategory] = useState('');
	const groups = useModrinthCategories('modpack');
	const [query, setQuery] = useState('');
	const [debounced, setDebounced] = useState('');
	const [sort, setSort] = useState<SortIndex>('downloads');
	const [page, setPage] = useState(0);
	const [retry, setRetry] = useState(0);
	const [loading, setLoading] = useState(true);
	const [hits, setHits] = useState<ModSearchHit[]>([]);
	const [total, setTotal] = useState(0);
	const [error, setError] = useState<string | null>(null);
	const [selected, setSelected] = useState<ModSearchHit | null>(null);
	const [detail, setDetail] = useState<ContentProjectDetail | null>(null);
	const [detailLoading, setDetailLoading] = useState(false);
	const [detailError, setDetailError] = useState<string | null>(null);
	const [installing, setInstalling] = useState<string | null>(null);
	const [success, setSuccess] = useState<string | null>(null);
	const [installError, setInstallError] = useState<string | null>(null);
	const dialog = useRef<HTMLDivElement>(null),
		busy = useRef(false),
		alive = useRef(false),
		close = useRef(onClose);
	close.current = onClose;
	useEffect(() => {
		alive.current = true;
		return () => {
			alive.current = false;
		};
	}, []);
	useLayoutEffect(() => {
		if (embedded || !dialog.current) return;
		const trap = modalFocus(dialog.current, () => {
			if (!busy.current) close.current();
		});
		return () => trap.destroy();
	}, [embedded]);
	useEffect(() => {
		const timer = setTimeout(() => {
			setDebounced(query.trim());
			setPage(0);
			if (!query.trim()) setSort((s) => (s === 'relevance' ? 'downloads' : s));
		}, 300);
		return () => clearTimeout(timer);
	}, [query]);
	useEffect(() => {
		let active = true;
		setLoading(true);
		setError(null);
		void searchModpacks(
			debounced,
			'',
			'fabric',
			category ? [category] : [],
			page * limit,
			limit,
			sort
		)
			.then((r) => {
				if (active) {
					setHits(r.hits);
					setTotal(r.total_hits);
				}
			})
			.catch((e) => {
				if (active) {
					setError(String(e));
					setHits([]);
					setTotal(0);
				}
			})
			.finally(() => {
				if (active) setLoading(false);
			});
		return () => {
			active = false;
		};
	}, [debounced, category, page, sort, retry]);
	useEffect(() => {
		if (!selected) return;
		let active = true;
		setDetail(null);
		setDetailLoading(true);
		setDetailError(null);
		void getModpackProjectDetail(selected.project_id)
			.then((d) => {
				if (active) setDetail(d);
			})
			.catch((e) => {
				if (active) setDetailError(String(e));
			})
			.finally(() => {
				if (active) setDetailLoading(false);
			});
		return () => {
			active = false;
		};
	}, [selected?.project_id]);
	async function install(hit: ModSearchHit) {
		if (busy.current) return;
		busy.current = true;
		setInstalling(hit.project_id);
		setInstallError(null);
		try {
			const d =
				selected?.project_id === hit.project_id && detail
					? detail
					: await getModpackProjectDetail(hit.project_id);
			const { mc, loader } = projectVersion(d);
			const inst = await createInstance(hit.title.trim(), mc, loader);
			await installModpack(inst.name, hit.project_id, mc, loader);
			if (alive.current) setSuccess(hit.project_id);
			await onInstanceCreated?.(inst);
			onClose();
		} catch (e) {
			if (alive.current) setInstallError(String(e));
		} finally {
			busy.current = false;
			if (alive.current) setInstalling(null);
		}
	}
	const body = (
		<>
			<div className="panel-header">
				<div className="title-row">
					<PackageOpen size={20} className="header-icon" />
					<div>
						<h2>{tr('Modpacks de Modrinth', 'Modrinth modpacks')}</h2>
						<p className="subtitle">
							{tr(
								'Selecciona un pack para crear su instancia.',
								'Choose a pack to create an instance.'
							)}
						</p>
					</div>
				</div>
				{!embedded && (
					<button
						type="button"
						className="close-btn"
						disabled={!!installing}
						onClick={onClose}
						aria-label={t('settings.close')}
					>
						<X size={16} />
					</button>
				)}
			</div>
			{installError && (
				<div className="error-banner" role="alert">
					<span>{installError}</span>
					<button
						type="button"
						aria-label={t('settings.close')}
						onClick={() => setInstallError(null)}
					>
						<X size={14} />
					</button>
				</div>
			)}
			{selected ? (
				<ProjectDetailView
					kind="modpack"
					projectId={selected.project_id}
					hit={selected}
					detail={detail}
					loading={detailLoading}
					error={detailError}
					installed={success === selected.project_id}
					installing={!!installing}
					onBack={() => {
						if (!busy.current) setSelected(null);
					}}
					onInstall={() => void install(selected)}
					loadVersions={async (pid) => {
						if (!detail) return [];
						const { mc, loader } = projectVersion(detail);
						return getModVersions(pid, mc, loader);
					}}
				/>
			) : (
				<>
					<div className="search-bar">
						<div className="input-wrap" data-search-control>
							<Search size={16} className="search-icon" />
							<input
								type="text"
								aria-label={tr('Buscar modpacks en Modrinth', 'Search Modrinth modpacks')}
								placeholder={tr('Buscar modpacks en Modrinth…', 'Search Modrinth modpacks…')}
								value={query}
								onChange={(e) => setQuery(e.currentTarget.value)}
							/>
							{query && (
								<button
									type="button"
									className="clear-btn"
									aria-label={tr('Limpiar búsqueda', 'Clear search')}
									onClick={() => {
										setQuery('');
										setDebounced('');
										setPage(0);
										setSort((s) => (s === 'relevance' ? 'downloads' : s));
									}}
								>
									<X size={14} />
								</button>
							)}
						</div>
						<select
							value={sort}
							aria-label={t('sort.label')}
							onChange={(e) => {
								setSort(e.currentTarget.value as SortIndex);
								setPage(0);
							}}
						>
							{sorts
								.filter((s) => s !== 'relevance' || !!query.trim())
								.map((s) => (
									<option key={s} value={s}>
										{t(('sort.' + s) as Parameters<typeof t>[0])}
									</option>
								))}
						</select>
					</div>
					<div className="pack-browse-layout">
						<VerticalCategories
							groups={groups}
							selected={new Set(category ? [category] : [])}
							onToggle={(id) => {
								setCategory((v) => (v === id ? '' : id));
								setPage(0);
							}}
							onClear={() => {
								setCategory('');
								setPage(0);
							}}
						/>
						<div className="results-area">
							{loading ? (
								<div className="loading-state" role="status">
									<Loader2 size={24} className="spin" />
									<p>{tr('Buscando modpacks…', 'Searching modpacks…')}</p>
								</div>
							) : error ? (
								<div className="error-state" role="alert">
									<p>{error}</p>
									<button
										data-pixel-control
										type="button"
										className="retry-btn"
										onClick={() => setRetry((n) => n + 1)}
									>
										{tr('Reintentar', 'Retry')}
									</button>
								</div>
							) : !hits.length ? (
								<div className="empty-state">
									<p>{tr('No se encontraron modpacks coincidentes.', 'No matching modpacks.')}</p>
								</div>
							) : (
								<div className="hits-list">
									{hits.map((hit) => (
										<article key={hit.project_id} className="hit-card">
											{hit.icon_url ? (
												<img src={hit.icon_url} alt="" className="hit-icon" />
											) : (
												<div className="hit-icon-fallback">
													<PackageOpen size={22} />
												</div>
											)}
											<div className="hit-content">
												<div className="hit-title-row">
													<button
														type="button"
														className="hit-title-btn"
														onClick={() => setSelected(hit)}
													>
														{hit.title}
													</button>
													<span className="hit-author">{hit.author}</span>
												</div>
												<p className="hit-desc">{hit.description}</p>
												<div className="hit-meta">
													<span className="meta-tag downloads">
														<Download size={12} />
														{hit.downloads.toLocaleString()}
													</span>
													<span className="meta-tag">Modrinth</span>
												</div>
											</div>
											<div className="hit-actions">
												{success === hit.project_id ? (
													<button type="button" className="action-btn success" disabled>
														<Check size={16} />
														{tr('Instalado', 'Installed')}
													</button>
												) : installing === hit.project_id ? (
													<button type="button" className="action-btn installing" disabled>
														<Loader2 size={16} className="spin" />
														{tr('Instalando…', 'Installing…')}
													</button>
												) : (
													<button
														data-pixel-control="primary"
														type="button"
														className="action-btn primary"
														disabled={!!installing}
														onClick={() => void install(hit)}
													>
														<Download size={14} />
														{tr('Crear instancia', 'Create instance')}
													</button>
												)}
											</div>
										</article>
									))}
								</div>
							)}
						</div>
					</div>
					<div className="panel-footer">
						<button
							type="button"
							className="vr-control"
							disabled={!!installing}
							onClick={() => {
								onClose();
								openModal('createChooser');
							}}
						>
							{t('common.back')}
						</button>
						<Pagination
							page={page}
							pages={Math.max(1, Math.ceil(total / limit))}
							total={total}
							change={(n) => {
								if (!loading) setPage(n);
							}}
						/>
					</div>
				</>
			)}
		</>
	);
	return (
		<div className="react-modrinth-packs">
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
						aria-label={tr('Modpacks de Modrinth', 'Modrinth modpacks')}
					>
						{body}
					</div>
				</div>
			)}
		</div>
	);
}
