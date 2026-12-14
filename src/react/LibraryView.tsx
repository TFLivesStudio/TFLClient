import { useState } from 'react';
import {
	ChevronRight,
	Download,
	Folder,
	Globe,
	Plus,
	Search,
	ArrowDownWideNarrow,
	Pin
} from 'lucide-react';
import { useStore } from 'zustand';
import { instanceEdition, instanceDisplayName } from '$lib/selection-identity';
import { appState } from '$lib/state/state';
import { orderByActivity } from '$lib/state/instanceOrder';
import { tr } from '$lib/i18n/experience';
import { selectInstance } from '$lib/state/instanceState';
import { openModal } from '$lib/state/uiState';
import { gameSession } from '$lib/state/gameSession';
import { serverSessions } from '$lib/state/serverSessions';
import {
	visual,
	instanceVisual,
	setInstanceVisual,
	addGroup,
	removeGroup
} from '$lib/visual/preferences';
import { vr } from '$lib/i18n/refresh';
import { i18nState } from '$lib/i18n/index';
import { InstanceMark } from './InstanceMark';
import { LaunchControl } from './LaunchControl';
import { ContextMenu, type ContextMenuItem } from './ContextMenu';
import { buildInstanceContextMenuItems } from '$lib/app/instanceContextMenu';
import type { InstanceData } from '$lib/types/types';
import { projectState } from '$lib/state/observable';

function isRunning(instance: InstanceData) {
	return instance.server_type
		? serverSessions.running.has(instance.name)
		: gameSession.running.some((s) => s.name === instance.name);
}
const library = projectState(() => ({
	rows: orderByActivity(appState.instances, isRunning).map((instance) => ({
		instance,
		running: isRunning(instance),
		meta: { ...instanceVisual(instance.uuid) },
		name: instanceDisplayName(instance),
		edition: instanceEdition(instance),
		version: instance.mc_version
	})),
	groups: visual.groups.slice(),
	locale: i18nState.locale
}));
type Sort = 'recent' | 'oldest' | 'name' | 'name-desc';
type Menu = { x: number; y: number; items: ContextMenuItem[] };
export function LibraryView({ serversOnly = false }: { serversOnly?: boolean }) {
	const { rows, groups, locale } = useStore(library, (s) => s.value);
	const [query, setQuery] = useState('');
	const [sort, setSort] = useState<Sort>('recent');
	const [filter, setFilter] = useState('all');
	const [groupName, setGroupName] = useState('');
	const [creating, setCreating] = useState(false);
	const [groupTarget, setGroupTarget] = useState<string | null>(null);
	const [menu, setMenu] = useState<Menu | null>(null);
	const [launchError, setLaunchError] = useState('');
	const candidates = rows.filter(({ instance }) => Boolean(instance.server_type) === serversOnly);
	const selection =
		!filter.startsWith('group:') || groups.includes(filter.slice(6)) ? filter : 'all';
	const term = query.trim().toLocaleLowerCase(locale);
	const results = candidates
		.filter(
			({ name, edition, version, meta }) =>
				(name + ' ' + version + ' ' + edition).toLocaleLowerCase(locale).includes(term) &&
				(selection === 'all' ||
					(selection === 'favorites' && meta.favorite) ||
					(selection.startsWith('group:') && meta.group === selection.slice(6)))
		)
		.sort(
			(a, b) =>
				Number(b.meta.favorite) - Number(a.meta.favorite) ||
				(sort === 'name'
					? a.name.localeCompare(b.name, locale)
					: sort === 'name-desc'
						? b.name.localeCompare(a.name, locale)
						: sort === 'oldest'
							? a.instance.last_played - b.instance.last_played
							: b.instance.last_played - a.instance.last_played) ||
				a.instance.uuid.localeCompare(b.instance.uuid)
		);
	const create = () => openModal(serversOnly ? 'createServer' : 'createChooser');
	function newGroup(id: string | null = null) {
		setGroupTarget(id);
		setGroupName('');
		setCreating(true);
	}
	function openMenu(x: number, y: number, items: ContextMenuItem[]) {
		setMenu({ x, y, items });
	}
	function rowMenu(instance: InstanceData, x: number, y: number, article: HTMLElement) {
		openMenu(
			x,
			y,
			buildInstanceContextMenuItems(instance, {
				play: () => article.querySelector<HTMLButtonElement>('.row-actions > button')?.click(),
				newGroup: () => newGroup(instance.uuid)
			})
		);
	}
	return (
		<section
			className={
				'vr-page library-view tfl-workspace compact-library ' +
				(serversOnly ? 'deck-servers' : 'deck-library')
			}
			aria-label={serversOnly ? vr('servers') : vr('library')}
			onContextMenu={(e) => {
				if ((e.target as HTMLElement).closest('input,select,button,article,.react-context-menu'))
					return;
				e.preventDefault();
				openMenu(e.clientX, e.clientY, [
					{
						id: 'create',
						label: serversOnly
							? tr('Crear servidor', 'Create server')
							: tr('Crear instancia', 'Create instance'),
						icon: Plus,
						run: create
					},
					{ id: 'new-group', label: vr('newGroup'), icon: Folder, run: () => newGroup() }
				]);
			}}
		>
			<div className="library-toolbar" role="toolbar" aria-label={vr('library')}>
				<label className="library-search" data-search-control>
					<Search size={16} aria-hidden="true" />
					<input
						type="search"
						aria-label={vr('search')}
						placeholder={
							serversOnly
								? tr('Buscar servidores…', 'Search servers…')
								: tr('Buscar instancias…', 'Search instances…')
						}
						value={query}
						onChange={(e) => setQuery(e.target.value)}
					/>
				</label>
				<label className="library-sort">
					<ArrowDownWideNarrow size={15} aria-hidden="true" />
					<select
						aria-label={tr('Ordenar instancias', 'Sort instances')}
						value={sort}
						onChange={(e) => setSort(e.target.value as Sort)}
					>
						<option value="recent">
							{tr('Última partida (descendente)', 'Last Played (descending)')}
						</option>
						<option value="oldest">
							{tr('Última partida (ascendente)', 'Last Played (ascending)')}
						</option>
						<option value="name">{tr('Nombre (A–Z)', 'Name (A–Z)')}</option>
						<option value="name-desc">{tr('Nombre (Z–A)', 'Name (Z–A)')}</option>
					</select>
				</label>
				<button
					type="button"
					className="vr-control library-import"
					onClick={() => openModal(serversOnly ? 'joinServer' : 'importInstance')}
				>
					{serversOnly ? <Globe size={15} /> : <Download size={15} />}{' '}
					{serversOnly ? tr('Conectarse', 'Join server') : tr('Importar', 'Import')}
				</button>
				<button type="button" className="vr-control primary library-create" onClick={create}>
					<Plus size={16} />
					{serversOnly
						? tr('Crear servidor', 'Create server')
						: tr('Crear instancia', 'Create Instance')}
				</button>
			</div>
			{launchError && (
				<div className="library-message" role="alert">
					<span>{launchError}</span>
					<button type="button" onClick={() => setLaunchError('')}>
						{tr('Cerrar', 'Dismiss')}
					</button>
				</div>
			)}
			{(groups.length > 0 || candidates.some((r) => r.meta.favorite)) && (
				<nav className="library-groups" aria-label={vr('groups')}>
					<button type="button" aria-pressed={selection === 'all'} onClick={() => setFilter('all')}>
						{vr('all')}
					</button>
					<button
						type="button"
						aria-pressed={selection === 'favorites'}
						onClick={() => setFilter('favorites')}
					>
						<Pin size={13} />
						{vr('favorites')}
					</button>
					{groups.map((group) => (
						<button
							key={group}
							type="button"
							aria-pressed={selection === 'group:' + group}
							onClick={() => setFilter('group:' + group)}
							onDragOver={(e) => {
								if (e.dataTransfer.types.includes('application/x-tfl-instance')) {
									e.preventDefault();
									e.dataTransfer.dropEffect = 'move';
								}
							}}
							onDrop={(e) => {
								e.preventDefault();
								const id = e.dataTransfer.getData('application/x-tfl-instance');
								if (candidates.some((r) => r.instance.uuid === id))
									setInstanceVisual(id, { group });
							}}
							onContextMenu={(e) => {
								e.preventDefault();
								e.stopPropagation();
								openMenu(e.clientX, e.clientY, [
									{
										id: 'remove-group',
										label: vr('collectionDelete'),
										danger: true,
										run: () => {
											removeGroup(group);
											if (filter === 'group:' + group) setFilter('all');
										}
									}
								]);
							}}
						>
							<Folder size={14} />
							{group}
						</button>
					))}
				</nav>
			)}
			{creating && (
				<form
					className="group-form"
					onSubmit={(e) => {
						e.preventDefault();
						const name = groupName.trim().slice(0, 40);
						if (!name) return;
						addGroup(name);
						if (groupTarget && visual.groups.includes(name))
							setInstanceVisual(groupTarget, { group: name });
						setCreating(false);
					}}
				>
					<input
						autoFocus
						aria-label={vr('groupName')}
						placeholder={vr('groupName')}
						maxLength={40}
						value={groupName}
						onChange={(e) => setGroupName(e.target.value)}
					/>
					<button className="vr-control" disabled={!groupName.trim()} type="submit">
						{vr('add')}
					</button>
					<button className="vr-control" type="button" onClick={() => setCreating(false)}>
						{tr('Cancelar', 'Cancel')}
					</button>
				</form>
			)}
			<div className="library-scroll">
				<div className="library-items compact-items">
					{results.map(({ instance, running, meta, name, edition, version }) => (
						<article
							key={instance.uuid}
							className={'vr-library-row' + (running ? ' running' : '')}
							data-preparing={!!instance.preparation || undefined}
							draggable
							onDragStart={(e) => {
								e.dataTransfer.setData('application/x-tfl-instance', instance.uuid);
								e.dataTransfer.effectAllowed = 'move';
							}}
							onContextMenu={(e) => {
								e.preventDefault();
								e.stopPropagation();
								rowMenu(instance, e.clientX, e.clientY, e.currentTarget);
							}}
							onKeyDown={(e) => {
								if (e.key === 'ContextMenu' || (e.shiftKey && e.key === 'F10')) {
									e.preventDefault();
									const r = e.currentTarget.getBoundingClientRect();
									rowMenu(instance, r.left + 12, r.bottom, e.currentTarget);
								}
							}}
						>
							<button
								type="button"
								className="instance-open"
								aria-keyshortcuts="Shift+F10"
								onClick={() => selectInstance(instance)}
							>
								<InstanceMark instance={instance} />
								<span className="instance-copy">
									<strong title={name}>
										{name}
										{meta.favorite && (
											<Pin size={12} className="instance-pin" aria-label={tr('Fijada', 'Pinned')} />
										)}
									</strong>
									<span>
										{version} - {edition.charAt(0).toUpperCase() + edition.slice(1)}
										{running
											? ' · ' + vr('running')
											: instance.preparation
												? ' · ' + tr('Preparando', 'Preparing')
												: ''}
									</span>
								</span>
							</button>
							<div className="row-actions">
								{instance.server_type ? (
									<button
										type="button"
										className="vr-control"
										aria-label={vr('open') + ' ' + name}
										onClick={() => selectInstance(instance)}
									>
										<ChevronRight size={18} />
									</button>
								) : (
									<LaunchControl instance={instance} compact onError={setLaunchError} />
								)}
							</div>
						</article>
					))}
				</div>
				{!results.length && (
					<div className="library-empty">
						<Folder size={32} />
						<h2>
							{candidates.length
								? tr('No hay coincidencias', 'No matching instances')
								: serversOnly
									? tr('No hay servidores', 'No servers')
									: vr('empty')}
						</h2>
						<button
							className="vr-control"
							onClick={() => (candidates.length ? (setQuery(''), setFilter('all')) : create())}
						>
							{candidates.length
								? tr('Restablecer filtros', 'Reset filters')
								: tr('Crear instancia', 'Create instance')}
						</button>
					</div>
				)}
			</div>
			<footer className="library-hint">
				{tr(
					'Haz clic derecho en la lista para crear una instancia o grupo. Puedes arrastrar instancias a un grupo.',
					'Right-click anywhere in the list to create a new instance or group. You can drag instances onto a group to move them in.'
				)}
			</footer>
			{menu && (
				<ContextMenu
					key={menu.x + ':' + menu.y + ':' + menu.items.map((i) => i.id).join(',')}
					x={menu.x}
					y={menu.y}
					items={menu.items}
					onClose={() => setMenu(null)}
				/>
			)}
		</section>
	);
}
