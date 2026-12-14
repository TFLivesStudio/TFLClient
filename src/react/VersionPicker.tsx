import { useEffect, useLayoutEffect, useRef, useState, type ReactNode } from 'react';
import { ArrowLeft, ArrowRight, Check, LayoutGrid, List, Loader2, Search, X } from 'lucide-react';
import { tr } from '$lib/i18n/experience';
import { t } from '$lib/i18n/index';
import { minecraftFamily, resolveBanner } from '$lib/visual/banners';
import { modalFocus } from '$lib/visual/modalFocus';
import './creation.css';

type Props = {
	title: string;
	versions: { id: string; release_time?: string }[];
	loading: boolean;
	error: string | null;
	busy: boolean;
	selection: string;
	version: string;
	onVersion: (v: string) => void;
	onClose: () => void;
	onBack?: () => void;
	onCreate: () => void;
	enabled: boolean;
	createLabel: string;
	grid?: boolean;
	filters?: ReactNode;
	engines: ReactNode;
	finish: ReactNode;
};
function formatDate(date: string) {
	const time = Date.parse(date);
	return Number.isNaN(time)
		? ''
		: new Date(time).toLocaleDateString(document.documentElement.lang || undefined, {
				month: 'short',
				year: 'numeric',
				timeZone: 'UTC'
			});
}
export function VersionPicker(p: Props) {
	const [query, setQuery] = useState('');
	const [layout, setLayout] = useState<'grid' | 'list' | null>(null);
	const [reviewing, setReviewing] = useState(false);
	const dialog = useRef<HTMLDivElement>(null);
	const latest = useRef(p);
	latest.current = p;
	const isGrid = layout ? layout === 'grid' : !!p.grid;
	const visible = p.versions.filter((v) => v.id.toLowerCase().includes(query.trim().toLowerCase()));
	const canContinue = !p.loading && visible.some((v) => v.id === p.version);
	const first = visible[0]?.id;
	useEffect(() => {
		if (!p.loading && first && !canContinue) p.onVersion(first);
	}, [p.loading, first, canContinue, p.onVersion]);
	useLayoutEffect(() => {
		if (!dialog.current) return;
		const trap = modalFocus(dialog.current, () => {
			if (!latest.current.busy) latest.current.onClose();
		});
		return () => trap.destroy();
	}, []);
	const grouped = new Map<string, string[]>();
	if (isGrid)
		for (const { id } of visible) {
			const family = minecraftFamily(id) ?? id;
			const ids = grouped.get(family) ?? [];
			ids.push(id);
			grouped.set(family, ids);
		}
	const requestClose = () => {
		if (!p.busy) p.onClose();
	};
	return (
		<div className="creation-shade">
			<button
				type="button"
				className="creation-dismiss"
				tabIndex={-1}
				aria-label={t('settings.close')}
				onClick={requestClose}
			/>
			<div
				ref={dialog}
				className="creation-wizard"
				role="dialog"
				aria-modal="true"
				aria-label={p.title}
			>
				<header className="creation-top">
					<h2>{p.title}</h2>
					<ol className="creation-steps">
						{p.onBack && <li className="complete">{tr('Tipo', 'Type')}</li>}
						<li className={reviewing ? 'complete' : 'current'}>{tr('Versión', 'Version')}</li>
						<li className={reviewing ? 'current' : undefined}>{tr('Configuración', 'Setup')}</li>
					</ol>
					<button
						type="button"
						className="vr-control"
						aria-label={t('settings.close')}
						onClick={requestClose}
						disabled={p.busy}
					>
						<X size={16} />
					</button>
				</header>
				{reviewing ? (
					<div className="creation-review">
						<div className="creation-form">
							<div className="creation-summary">
								<img src={resolveBanner(p.version).thumbnail ?? undefined} alt="" />
								<strong>
									{p.selection} · {p.version}
								</strong>
								<button
									type="button"
									className="vr-control"
									disabled={p.busy}
									onClick={() => setReviewing(false)}
								>
									{tr('Cambiar', 'Change')}
								</button>
							</div>
							{p.finish}
						</div>
					</div>
				) : (
					<>
						<div className="creation-tools">
							<label data-search-control className="creation-search">
								<Search size={16} />
								<input
									type="search"
									value={query}
									onChange={(e) => setQuery(e.currentTarget.value)}
									placeholder={tr('Buscar versión…', 'Search versions…')}
									aria-label={tr('Buscar versión', 'Search versions')}
								/>
							</label>
							{p.filters}
							<div className="creation-segment">
								<button
									type="button"
									aria-label={tr('Cuadrícula', 'Grid')}
									aria-pressed={isGrid}
									onClick={() => setLayout('grid')}
								>
									<LayoutGrid size={16} />
								</button>
								<button
									type="button"
									aria-label={tr('Lista', 'List')}
									aria-pressed={!isGrid}
									onClick={() => setLayout('list')}
								>
									<List size={16} />
								</button>
							</div>
						</div>
						<div className="creation-scroll">
							{p.loading ? (
								<p role="status">
									<Loader2 size={18} className="spin" />
									{t('createInstance.loadingVersions')}
								</p>
							) : !visible.length ? (
								<p role="status">
									{tr('No hay versiones que coincidan.', 'No matching versions.')}
								</p>
							) : isGrid ? (
								<div className="creation-gallery">
									{[...grouped].map(([family, ids]) => (
										<article
											key={family}
											className={ids.includes(p.version) ? 'chosen' : undefined}
										>
											<button
												type="button"
												className="creation-cover"
												aria-pressed={ids.includes(p.version)}
												onClick={() => p.onVersion(ids[0])}
											>
												<img
													src={resolveBanner(ids[0]).thumbnail ?? undefined}
													alt=""
													loading="lazy"
												/>
												<strong>{family}</strong>
											</button>
											{(ids.length > 1 || ids[0] !== family) && (
												<div className="creation-patches">
													{ids.map((id) => (
														<button
															type="button"
															key={id}
															aria-pressed={p.version === id}
															onClick={() => p.onVersion(id)}
														>
															{id}
														</button>
													))}
												</div>
											)}
										</article>
									))}
								</div>
							) : (
								<div className="creation-list">
									{visible.map((v) => (
										<button
											key={v.id}
											type="button"
											aria-pressed={p.version === v.id}
											onClick={() => p.onVersion(v.id)}
										>
											<strong>{v.id}</strong>
											{v.release_time && <small>{formatDate(v.release_time)}</small>}
											{p.version === v.id && <Check size={16} />}
										</button>
									))}
								</div>
							)}
						</div>
					</>
				)}
				{p.error && (
					<p className="creation-error" role="alert">
						{p.error}
					</p>
				)}
				<footer className="creation-actions">
					<button
						type="button"
						className="vr-control"
						disabled={p.busy}
						onClick={() => (reviewing ? setReviewing(false) : (p.onBack ?? p.onClose)())}
					>
						<ArrowLeft size={15} />
						{reviewing || p.onBack ? t('common.back') : t('common.cancel')}
					</button>
					{!reviewing ? (
						<>
							<div className="creation-segment creation-engines">{p.engines}</div>
							<button
								type="button"
								className="vr-control primary"
								disabled={!canContinue}
								onClick={() => setReviewing(true)}
							>
								{tr('Siguiente', 'Next')}
								<ArrowRight size={15} />
							</button>
						</>
					) : (
						<button
							type="button"
							className="vr-control primary"
							disabled={p.busy || !p.enabled || !canContinue}
							onClick={p.onCreate}
						>
							{p.busy ? <Loader2 size={16} className="spin" /> : <Check size={16} />}
							{p.createLabel}
						</button>
					)}
				</footer>
			</div>
		</div>
	);
}
