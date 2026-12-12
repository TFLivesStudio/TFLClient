import { useState, type CSSProperties } from 'react';
import {
	ChevronRight,
	Download,
	Folder,
	Globe,
	Grid2X2,
	List,
	MoreHorizontal,
	Plus,
	Search,
	Star,
	X
} from 'lucide-react';
import { useStore } from 'zustand';
import { instanceEdition, instanceDisplayName } from '$lib/selection-identity';
import { appState } from '$lib/state/state.svelte';
import { experience } from '$lib/state/experience.svelte';
import { orderByActivity } from '$lib/state/instanceOrder';
import { tr } from '$lib/i18n/experience';
import { selectInstance } from '$lib/state/instanceState.svelte';
import { openModal, openInstanceContextMenu } from '$lib/state/uiState.svelte';
import { gameSession } from '$lib/state/gameSession.svelte';
import { serverSessions } from '$lib/state/serverSessions.svelte';
import {
	visual,
	instanceVisual,
	setInstanceVisual,
	setVisual,
	addGroup,
	removeGroup
} from '$lib/visual/preferences.svelte';
import { vr } from '$lib/i18n/refresh';
import { i18nState } from '$lib/i18n/index.svelte';
import { Pagination, useCapacity } from './Pagination';
import { InstanceMark } from './InstanceMark';
import { LaunchControl } from './LaunchControl';
import { resolveBanner } from '$lib/visual/banners';
import type { InstanceData } from '$lib/types/types';
import { projectLegacyState } from './legacy.svelte';

function isRunning(instance: InstanceData) {
	return instance.server_type
		? serverSessions.running.has(instance.name)
		: gameSession.running.some((session) => session.name === instance.name);
}

const library = projectLegacyState(() => ({
	rows: orderByActivity(appState.instances, isRunning).map((instance) => ({
		instance,
		running: isRunning(instance),
		meta: { ...instanceVisual(instance.uuid) },
		name: instanceDisplayName(instance),
		edition: instanceEdition(instance),
		version: instance.mc_version,
		preparing: Boolean(instance.preparation),
		lastPlayed: instance.last_played,
		lastActivity: instance.last_activity ?? instance.last_played
	})),
	advanced: experience.mode === 'advanced',
	groups: visual.groups.slice(),
	grid: visual.libraryView === 'grid',
	locale: i18nState.locale
}));
const filters = ['all', 'recent', 'favorites'] as const;

export function LibraryView({ serversOnly = false }: { serversOnly?: boolean }) {
	const { rows, advanced, groups, grid, locale } = useStore(library, (store) => store.value);
	const [query, setQuery] = useState('');
	const [index, setIndex] = useState(0);
	const [filter, setFilter] = useState('all');
	const [groupName, setGroupName] = useState('');
	const [creating, setCreating] = useState(false);
	const selection = !advanced && filter.startsWith('group:') ? 'all' : filter;
	const candidates = rows.filter(({ instance }) => Boolean(instance.server_type) === serversOnly);
	const search = query.trim().toLocaleLowerCase(locale);
	const results = candidates.filter(
		({ name, edition, version, meta, lastActivity }) =>
			`${name} ${version} ${edition}`.toLocaleLowerCase(locale).includes(search) &&
			(selection === 'all' ||
				(selection === 'recent' && lastActivity > 0) ||
				(selection === 'favorites' && meta.favorite) ||
				(selection.startsWith('group:') && meta.group === selection.slice(6)))
	);

	const artGrid = advanced && grid;
	const { container, capacity, columns } = useCapacity(
		artGrid ? 324 : advanced ? 568 : 465,
		artGrid ? 126 : 68,
		8
	);
	const pages = Math.max(1, Math.ceil(results.length / capacity));
	const page = Math.min(index, pages - 1);
	const pageItems = results.slice(page * capacity, (page + 1) * capacity);

	const create = () => openModal(serversOnly ? 'createServer' : 'createChooser');
	const pageTitle = serversOnly ? vr('servers') : vr('library');

	return (
		<section
			className={`vr-page library-view tfl-workspace ${serversOnly ? 'deck-servers' : 'deck-library'}`}
			aria-labelledby={serversOnly ? undefined : 'library-heading'}
		>
			{!serversOnly && (
				<header className="tfl-workspace-heading">
					<h1 id="library-heading">{pageTitle}</h1>
				</header>
			)}
			<div className="tfl-workspace-actions" data-tfl-material="toolbar">
				<label className="library-search" data-search-control>
					<Search size={17} aria-hidden="true" />
					<input
						type="search"
						aria-label={vr('search')}
						placeholder={vr('search')}
						value={query}
						onChange={(event) => {
							setIndex(0);
							setQuery(event.currentTarget.value);
						}}
					/>
				</label>
				{advanced && (
					<div className="inline-flex gap-1">
						<button
							type="button"
							className="vr-control tfl-icon-button"
							aria-label={vr('list')}
							aria-pressed={!grid}
							onClick={() => setVisual('libraryView', 'list')}
						>
							<List size={17} />
						</button>
						<button
							type="button"
							className="vr-control tfl-icon-button"
							aria-label={vr('grid')}
							aria-pressed={grid}
							onClick={() => setVisual('libraryView', 'grid')}
						>
							<Grid2X2 size={17} />
						</button>
					</div>
				)}
				<button
					type="button"
					className="vr-control"
					onClick={() => openModal(serversOnly ? 'joinServer' : 'importInstance')}
				>
					{serversOnly ? <Globe size={16} /> : <Download size={16} />}
					{serversOnly ? tr('Conectarse', 'Join server') : tr('Importar', 'Import')}
				</button>
				{!serversOnly && (
					<button
						type="button"
						data-pixel-control="primary"
						className="vr-control primary"
						onClick={create}
					>
						<Plus size={17} />
						{vr('create')}
					</button>
				)}
			</div>
			<nav className="library-filters" aria-label={vr('groups')}>
				{filters.map((key) => (
					<button
						type="button"
						key={key}
						className="vr-control"
						aria-pressed={selection === key}
						onClick={() => {
							setIndex(0);
							setFilter(key);
						}}
					>
						{vr(key)}
					</button>
				))}
				{advanced &&
					groups.map((group) => (
						<div key={group} className="group-filter">
							<button
								type="button"
								className="vr-control"
								aria-pressed={selection === `group:${group}`}
								onClick={() => {
									setIndex(0);
									setFilter(`group:${group}`);
								}}
							>
								<Folder size={14} />
								{group}
							</button>
							<button
								type="button"
								className="delete-group"
								aria-label={`${vr('collectionDelete')}: ${group}`}
								onClick={() => {
									removeGroup(group);
									if (filter === `group:${group}`) setFilter('all');
								}}
							>
								<X size={13} />
							</button>
						</div>
					))}
				{advanced && (
					<button
						type="button"
						className="vr-control"
						aria-expanded={creating}
						onClick={() => setCreating(!creating)}
					>
						<Plus size={15} />
						{vr('newGroup')}
					</button>
				)}
			</nav>
			{advanced && creating && (
				<form
					className="group-form"
					onSubmit={(event) => {
						event.preventDefault();
						addGroup(groupName);
						setGroupName('');
						setCreating(false);
					}}
				>
					<input
						aria-label={vr('groupName')}
						placeholder={vr('groupName')}
						maxLength={40}
						value={groupName}
						onChange={(event) => setGroupName(event.currentTarget.value)}
					/>
					<button type="submit" className="vr-control" disabled={!groupName.trim()}>
						{vr('add')}
					</button>
				</form>
			)}
			<div className="paged-results" ref={container}>
				<div
					className={`library-items${artGrid ? ' grid' : ''}`}
					style={{ gridTemplateColumns: `repeat(${columns}, minmax(0, 1fr))` }}
				>
					{pageItems.map(
						({ instance, running, meta, name, edition, version, preparing, lastPlayed }) => {
							const banner = resolveBanner(version, meta.artwork);
							const status = preparing
								? tr('En preparación', 'Preparing')
								: running
									? vr('running')
									: instance.server_type
										? vr('stopped')
										: vr('ready');
							return (
								<article
									key={instance.uuid}
									className={`vr-library-row${running ? ' running' : ''}`}
									data-preparing={preparing || undefined}
									data-banner-source={banner.source}
									style={
										banner.thumbnail
											? ({ '--scene-thumb': `url("${banner.thumbnail}")` } as CSSProperties)
											: undefined
									}
								>
									<button
										type="button"
										className="instance-open"
										onClick={() => selectInstance(instance)}
									>
										<InstanceMark instance={instance} />
										<span className="instance-copy">
											<strong title={name}>{name}</strong>
											<span>
												{version} · {edition}
											</span>
										</span>
									</button>
									<div className="instance-session">
										<span className={`status${running ? ' online' : ''}`}>{status}</span>
										{advanced && (
											<small>
												{lastPlayed
													? new Date(lastPlayed * 1000).toLocaleDateString(locale)
													: vr('never')}
											</small>
										)}
									</div>
									{advanced && (
										<select
											aria-label={`${vr('group')}: ${name}`}
											value={meta.group}
											onChange={(event) =>
												setInstanceVisual(instance.uuid, { group: event.currentTarget.value })
											}
										>
											<option value="">{vr('ungrouped')}</option>
											{groups.map((group) => (
												<option key={group} value={group}>
													{group}
												</option>
											))}
										</select>
									)}
									<div className="row-actions">
										<button
											type="button"
											className="favorite"
											aria-label={`${vr('favorite')}: ${name}`}
											aria-pressed={meta.favorite}
											onClick={() => setInstanceVisual(instance.uuid, { favorite: !meta.favorite })}
										>
											<Star size={17} fill={meta.favorite ? 'currentColor' : 'none'} />
										</button>
										{instance.server_type ? (
											<button
												type="button"
												className="vr-control"
												onClick={() => selectInstance(instance)}
											>
												<ChevronRight size={16} />
												{vr('open')}
											</button>
										) : (
											<LaunchControl instance={instance} />
										)}
										<button
											type="button"
											className="favorite"
											aria-label={`${vr('more')}: ${name}`}
											onClick={(event) => {
												const anchor = event.currentTarget.getBoundingClientRect();
												openInstanceContextMenu(instance, anchor.right, anchor.bottom);
											}}
										>
											<MoreHorizontal size={18} />
										</button>
									</div>
								</article>
							);
						}
					)}
					{results.length === 0 && (
						<div className="library-empty">
							<Folder size={32} aria-hidden="true" />
							<h2>
								{serversOnly
									? tr('No hay servidores en esta vista', 'No servers in this view')
									: vr('empty')}
							</h2>
							{candidates.length > 0 ? (
								<button
									type="button"
									className="vr-control"
									onClick={() => {
										setQuery('');
										setFilter('all');
									}}
								>
									{tr('Restablecer filtros', 'Reset filters')}
								</button>
							) : (
								<button type="button" className="vr-control" onClick={create}>
									<Plus size={16} />
									{serversOnly ? tr('Crear servidor', 'Create server') : vr('create')}
								</button>
							)}
						</div>
					)}
				</div>
			</div>
			<Pagination page={page} pages={pages} total={results.length} change={setIndex} />
		</section>
	);
}
