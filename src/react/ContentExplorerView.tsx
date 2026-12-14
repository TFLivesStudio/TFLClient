import { serverModLoader, supportsServerPlugins } from '$lib/state/contentExplorer';
import { useEffect, useLayoutEffect, useRef, useState } from 'react';
import { useStore } from 'zustand';
import { X, Search, Check, Filter, Loader2, ArrowLeft, Download } from 'lucide-react';
import { modalFocus } from '$lib/visual/modalFocus';
import type { InstanceData, SortIndex } from '$lib/types/types';
import type { ContentExplorerKind } from '$lib/state/uiState';
import {
	createContentExplorer,
	errorMessageKey,
	type ContentExplorer
} from '$lib/state/contentExplorer';
import { favoriteMods, toggleFavoriteMod } from '$lib/state/modFavorites';
import { viewport, SIDEBAR_FORCE_COMPACT_WIDTH } from '$lib/state/viewport';
import {
	getInstalledModsInfo,
	getInstalledShadersInfo,
	getInstalledResourcepacksInfo,
	getInstalledPluginsInfo
} from '$lib/api/content';
import { getInstanceModpacks } from '$lib/api/modpacks';
import { t, i18nState } from '$lib/i18n/index';
import { projectState } from '$lib/state/observable';
import { ProjectDetailView } from './ProjectDetailView';
import { ContentResultRow } from './ContentResultRow';
import { Pagination } from './Pagination';
import { useModrinthCategories, VerticalCategories } from './ProviderCategories';
import './content-explorer.css';
const KIND_NOUN: Record<ContentExplorerKind, string> = {
	mod: 'mods',
	shader: 'shaders',
	resourcepack: 'resource packs',
	plugin: 'plugins',
	modpack: 'modpacks'
};

const favoritesState = projectState(() => ({
	items: favoriteMods.map((m) => ({ ...m })),
	locale: i18nState.locale
}));
const sorts = ['relevance', 'downloads', 'follows', 'newest', 'updated'] as const;
type Props = { instance: InstanceData; kind: ContentExplorerKind; onClose: () => void };
function kinds(instance: InstanceData): ContentExplorerKind[] {
	if (instance.server_type)
		return serverModLoader(instance) ? ['mod'] : supportsServerPlugins(instance) ? ['plugin'] : [];
	return instance.loader === 'vanilla'
		? ['shader', 'resourcepack']
		: ['mod', 'shader', 'resourcepack'];
}
async function installedIds(instance: InstanceData, kind: ContentExplorerKind) {
	if (kind === 'modpack')
		return new Set((await getInstanceModpacks(instance.name)).map((p) => p.project_id));
	const fn =
		kind === 'mod'
			? getInstalledModsInfo
			: kind === 'shader'
				? getInstalledShadersInfo
				: kind === 'plugin'
					? getInstalledPluginsInfo
					: getInstalledResourcepacksInfo;
	return new Set(
		(await fn(instance.name)).map((i) => i.project_id).filter((p): p is string => !!p)
	);
}
export default function ContentExplorerView({ instance, kind, onClose }: Props) {
	const available = kinds(instance);
	const [activeKind, setKind] = useState<ContentExplorerKind>(() =>
		available.includes(kind) ? kind : (available[0] ?? kind)
	);
	const [controllers, setControllers] = useState<Map<ContentExplorerKind, ContentExplorer>>(
		() => new Map()
	);
	const context = useRef(instance);
	context.current = instance;
	const dialog = useRef<HTMLDivElement>(null),
		close = useRef(onClose);
	close.current = onClose;
	useLayoutEffect(() => {
		if (!dialog.current) return;
		const trap = modalFocus(dialog.current, () => close.current());
		return () => trap.destroy();
	}, []);
	useEffect(() => {
		const cache = new Map<ContentExplorerKind, ContentExplorer>();
		for (const k of available) {
			const e = createContentExplorer(() => ({ instance: context.current, kind: k }));
			cache.set(k, e);
		}
		setControllers(cache);
		return () => {
			for (const e of cache.values()) e.dispose();
		};
	}, [instance.uuid, instance.name, instance.mc_version, instance.loader, instance.server_type]);
	const initialized = useRef(new WeakSet<ContentExplorer>());
	useEffect(() => {
		const e = controllers.get(activeKind);
		if (e && !initialized.current.has(e)) {
			initialized.current.add(e);
			e.init();
		}
	}, [controllers, activeKind]);
	const controller = controllers.get(activeKind);
	return (
		<div className="react-content-explorer">
			<div className="overlay">
				<div
					ref={dialog}
					className="panel"
					role="dialog"
					aria-modal="true"
					tabIndex={-1}
					aria-label={t('contentExplorer.title', {
						noun: KIND_NOUN[activeKind],
						instance: instance.name
					})}
				>
					<header className="panel-header">
						<div className="header-info">
							<h2>
								{t('contentExplorer.title', {
									noun: KIND_NOUN[activeKind],
									instance: instance.name
								})}
							</h2>
							<span className="subtitle">
								{t('contentExplorer.subtitle', {
									mcVersion: instance.mc_version,
									loader: instance.server_type ?? instance.loader
								})}
							</span>
						</div>
						<button type="button" className="back-btn" onClick={onClose}>
							<ArrowLeft size={14} />
							{t('contentExplorer.back')}
						</button>
						<button
							type="button"
							className="close-btn"
							onClick={onClose}
							aria-label={t('ui.close')}
						>
							<X size={16} />
						</button>
					</header>
					{available.length > 1 && (
						<div className="kind-tabs">
							{available.map((k) => (
								<button
									key={k}
									type="button"
									className={'kind-tab' + (activeKind === k ? ' active' : '')}
									aria-pressed={activeKind === k}
									onClick={() => setKind(k)}
								>
									{KIND_NOUN[k]}
								</button>
							))}
						</div>
					)}
					{controller ? (
						<ExplorerPane
							key={activeKind}
							instance={instance}
							kind={activeKind}
							explorer={controller}
						/>
					) : (
						<p role="status">
							{available.length ? (
								<Loader2 size={16} className="spin" />
							) : (
								t('contentManager.noResults')
							)}
						</p>
					)}
				</div>
			</div>
		</div>
	);
}
export function ExplorerPane({
	instance,
	kind,
	explorer,
	onInstalled
}: {
	instance: InstanceData;
	kind: ContentExplorerKind;
	explorer: ContentExplorer;
	onInstalled?: () => Promise<void>;
}) {
	const s = useStore(explorer.store);
	const groups = useModrinthCategories(kind);
	const { items: favorites } = useStore(favoritesState, (x) => x.value);
	const [installed, setInstalled] = useState<Set<string>>(new Set()),
		[categoriesOpen, setCategoriesOpen] = useState(false),
		[collapsed, setCollapsed] = useState(() => viewport.width < SIDEBAR_FORCE_COMPACT_WIDTH);
	const dropdown = useRef<HTMLDivElement>(null),
		generation = useRef(0);
	async function refresh() {
		const id = ++generation.current;
		try {
			const ids = await installedIds(instance, kind);
			if (id === generation.current) setInstalled(ids);
		} catch {
			if (id === generation.current) setInstalled(new Set());
		}
	}
	useEffect(() => {
		void refresh();
		return () => {
			generation.current++;
		};
	}, [instance.name, kind]);
	useEffect(() => {
		if (!categoriesOpen) return;
		const click = (e: MouseEvent) => {
			if (!dropdown.current?.contains(e.target as Node)) setCategoriesOpen(false);
		};
		window.addEventListener('click', click);
		return () => window.removeEventListener('click', click);
	}, [categoriesOpen]);
	async function install(id: string, version?: string) {
		if (!version && installed.has(id)) return;
		if (
			kind === 'modpack' &&
			installed.size > 0 &&
			!window.confirm(t('modpacksPanel.overwriteWarningMessage'))
		)
			return;
		await explorer.install(id, version, async () => {
			await refresh();
			await onInstalled?.();
		});
	}
	const hasQuery = !!s.query.trim();
	if (s.detailProjectId)
		return (
			<ProjectDetailView
				kind={kind}
				projectId={s.detailProjectId}
				hit={s.detailHit}
				detail={s.detail}
				loading={s.detailLoading}
				error={s.detailError}
				installed={installed.has(s.detailProjectId)}
				installing={s.pendingIds.includes(s.detailProjectId)}
				onBack={() => explorer.closeDetail()}
				onInstall={(v) => void install(s.detailProjectId!, v)}
				loadVersions={(id) => explorer.getVersionsFor(id)}
			/>
		);
	return (
		<>
			<div className="toolbar">
				<div className="search-row" data-search-control>
					{s.loading ? (
						<Loader2 size={14} className="spin search-icon" />
					) : (
						<Search size={14} className="search-icon" />
					)}
					<input
						value={s.query}
						onChange={(e) => explorer.setQuery(e.currentTarget.value)}
						aria-label={t('contentManager.searchPlaceholder', { noun: KIND_NOUN[kind] })}
						placeholder={t('contentManager.searchPlaceholder', { noun: KIND_NOUN[kind] })}
					/>
				</div>
				<button
					type="button"
					className="filters-toggle"
					aria-expanded={!collapsed}
					onClick={() => setCollapsed((v) => !v)}
				>
					<Filter size={13} />
					{t('contentExplorer.filters')}
				</button>
				<select
					value={s.sortIndex}
					disabled={s.loading}
					aria-label={t('sort.label')}
					onChange={(e) => explorer.setSort(e.currentTarget.value as SortIndex)}
				>
					{sorts
						.filter((x) => x !== 'relevance' || hasQuery)
						.map((x) => (
							<option key={x} value={x}>
								{t(('sort.' + x) as Parameters<typeof t>[0])}
							</option>
						))}
				</select>
			</div>
			<div className={'browse-layout' + (collapsed ? ' collapsed' : '')}>
				{!collapsed && (
					<VerticalCategories
						groups={groups}
						selected={s.selectedCategories}
						onToggle={(cat) => explorer.toggleCategory(cat)}
						onClear={() => explorer.clearCategories()}
					/>
				)}
				<div className="results-area">
					{s.errorKind && (
						<p className="error" role="alert">
							{t(errorMessageKey(s.errorKind))}
							<button
								data-pixel-control
								type="button"
								className="retry-btn"
								onClick={() => explorer.setQuery(s.query)}
							>
								{t('contentManager.retry')}
							</button>
						</p>
					)}
					{s.installError && (
						<p className="error" role="alert">
							{s.installError}
						</p>
					)}
					{kind === 'mod' && !instance.server_type && !hasQuery && favorites.length > 0 && (
						<div className="results">
							<span className="section-label">{t('contentManager.favorites')}</span>
							{favorites.map((mod) => (
								<div className="favorite-card" key={mod.projectId}>
									{mod.iconUrl ? (
										<img src={mod.iconUrl} alt={mod.title} />
									) : (
										<div className="favorite-icon-fallback" />
									)}
									<span className="favorite-title">{mod.title}</span>
									<button
										data-pixel-control="primary"
										type="button"
										className="install-btn"
										disabled={installed.has(mod.projectId) || s.pendingIds.includes(mod.projectId)}
										aria-label={mod.title}
										onClick={() => void install(mod.projectId)}
									>
										{installed.has(mod.projectId) ? (
											<Check size={14} />
										) : s.pendingIds.includes(mod.projectId) ? (
											<Loader2 size={14} className="spin" />
										) : (
											<Download size={14} />
										)}
									</button>
								</div>
							))}
						</div>
					)}
					{!s.loading && !s.errorKind && !s.results.length ? (
						<p className="hint">{t('contentManager.noResults')}</p>
					) : (
						<div className="results">
							{s.results.map((item) => (
								<ContentResultRow
									key={item.project_id}
									item={item}
									installed={installed.has(item.project_id)}
									installing={s.pendingIds.includes(item.project_id)}
									showFavorite={kind === 'mod'}
									isFavorite={favorites.some((f) => f.projectId === item.project_id)}
									hasVersions={kind !== 'modpack'}
									quickInstall={kind !== 'modpack'}
									versionsOpen={s.openVersionsFor === item.project_id}
									versionOptions={s.versionOptions}
									loadingVersions={s.loadingVersions}
									onInstall={(v) => void install(item.project_id, v)}
									onToggleFavorite={() =>
										toggleFavoriteMod({
											projectId: item.project_id,
											title: item.title,
											iconUrl: item.icon_url
										})
									}
									onToggleVersions={() => void explorer.toggleVersions(item.project_id)}
									onOpenDetail={() => void explorer.openDetail(item.project_id, item)}
								/>
							))}
						</div>
					)}
					{s.totalHits > explorer.limit && (
						<Pagination
							page={Math.floor(s.offset / explorer.limit)}
							pages={Math.ceil(s.totalHits / explorer.limit)}
							total={s.totalHits}
							change={(n) => {
								if (n > Math.floor(s.offset / explorer.limit)) explorer.goToNextPage();
								else explorer.goToPrevPage();
							}}
						/>
					)}
				</div>
			</div>
		</>
	);
}
