import { useEffect, useState } from 'react';
import {
	Signal,
	Users,
	Star,
	Globe2,
	HardDrive,
	Server,
	Search,
	RefreshCw,
	Plus
} from 'lucide-react';
import { Tab, TabGroup, TabList, TabPanel, TabPanels } from '@headlessui/react';
import { pingServer, getFavoriteServers } from '$lib/api/servers';
import type { ServerStatus } from '$lib/types/types';
import { tr } from '$lib/i18n/experience';
import { useStore } from 'zustand';
import { projectLegacyState } from './legacy.svelte';
import { modals, openModal, openSavedServer } from '$lib/state/uiState.svelte';
import { LibraryView } from './LibraryView';
import { directory } from './serverDirectory';
import { Pagination } from './Pagination';

const cache = new Map<string, { timestamp: number; status: ServerStatus | null }>();
const inFlight = new Map<string, Promise<ServerStatus | null>>();

function queryStatus(address: string) {
	let pending = inFlight.get(address);
	if (!pending) {
		pending = pingServer(address)
			.catch(() => null)
			.then((status) => {
				cache.set(address, { timestamp: Date.now(), status });
				inFlight.delete(address);
				return status;
			});
		inFlight.set(address, pending);
	}
	return pending;
}

const covers = ['26.3', '1.19.4', '1.21.4', '1.18.2'];
const joinState = projectLegacyState(() => ({ joining: modals.joinServer }));
let lastTab = 0;

export function ServersWorkspace() {
	return (
		<section className="servers-workspace tfl-workspace">
			<header className="tfl-workspace-heading">
				<HardDrive size={32} aria-hidden="true" />
				<div className="host-copy">
					<h1>{tr('Servidores', 'Servers')}</h1>
					<p>
						{tr(
							'Crea un servidor en tu equipo o únete a una comunidad.',
							'Host a server on your PC or join a community.'
						)}
					</p>
				</div>
				<button
					type="button"
					className="vr-control primary"
					onClick={() => openModal('createServer')}
				>
					<Plus size={16} />
					{tr('Crear servidor', 'Create server')}
				</button>
			</header>
			<TabGroup
				className="server-tabs"
				defaultIndex={lastTab}
				onChange={(index) => {
					lastTab = index;
				}}
			>
				<TabList className="background-tabs">
					<Tab>
						<Globe2 size={15} />
						{tr('Públicos', 'Public')}
					</Tab>
					<Tab>
						<HardDrive size={15} />
						{tr('Mis instancias', 'My instances')}
					</Tab>
				</TabList>
				<TabPanels className="server-tab-panels">
					<TabPanel className="directory-scroll">
						<PublicDirectory />
					</TabPanel>
					<TabPanel className="paged-workspace">
						<LibraryView serversOnly />
					</TabPanel>
				</TabPanels>
			</TabGroup>
		</section>
	);
}

function PublicDirectory() {
	const joining = useStore(joinState, (s) => s.value.joining);
	const [search, setSearch] = useState('');
	const [language, setLanguage] = useState('');
	const [index, setIndex] = useState(0);
	const [refresh, setRefresh] = useState(0);
	const [saved, setSaved] = useState<Array<readonly [string, string, string]>>([]);
	const [, update] = useState(0);
	const capacity = 12;
	const [order, setOrder] = useState('default');
	const term = search.toLowerCase().trim();
	const known = new Set(directory.map(([, host]) => String(host)));
	const entries = [...directory, ...saved.filter(([, host]) => !known.has(host))];
	const matches = entries.filter(
		([name, host, locale]) =>
			(!language || locale === language) && `${name} ${host}`.toLowerCase().includes(term)
	);
	if (order === 'players') {
		matches.sort(
			(a, b) =>
				(cache.get(b[1])?.status?.players_online ?? -1) -
				(cache.get(a[1])?.status?.players_online ?? -1)
		);
	} else if (order === 'ping') {
		matches.sort(
			(a, b) =>
				(cache.get(a[1])?.status?.latency_ms ?? Infinity) -
				(cache.get(b[1])?.status?.latency_ms ?? Infinity)
		);
	}
	const pages = Math.max(1, Math.ceil(matches.length / capacity));
	const page = Math.min(index, pages - 1);
	const items = matches.slice(page * capacity, (page + 1) * capacity);
	const hosts = JSON.stringify(entries.map(([, host]) => host));
	useEffect(() => {
		if (joining) return;
		let active = true;
		void getFavoriteServers()
			.then((list) => {
				if (active) setSaved(list.map((s) => [s.name, s.address, '']));
			})
			.catch(() => {});
		return () => {
			active = false;
		};
	}, [joining]);
	useEffect(() => {
		let active = true;
		const addresses: string[] = JSON.parse(hosts);
		async function load() {
			const remaining = addresses.filter(
				(address) => Date.now() - (cache.get(address)?.timestamp ?? 0) > 45_000
			);
			while (active && remaining.length) {
				await Promise.all(
					remaining.splice(0, 4).map(async (address) => {
						await queryStatus(address);
						if (active) update((value) => value + 1);
					})
				);
			}
		}
		void load();
		const timer = setInterval(() => {
			if (!document.hidden) void load();
		}, 60_000);
		return () => {
			active = false;
			clearInterval(timer);
		};
	}, [hosts, refresh]);
	return (
		<>
			<h2 className="directory-heading">{tr('Servidores destacados', 'Featured servers')}</h2>
			<div className="directory-spotlights">
				{directory.slice(0, 4).map(([name, host, locale], i) => {
					const status = cache.get(host)?.status;
					return (
						<button
							key={host}
							type="button"
							className="server-spotlight"
							onClick={() => openSavedServer(host)}
						>
							<img
								className="server-landscape"
								alt=""
								src={'/banners/thumbnails/minecraft-' + covers[i] + '.webp'}
							/>
							<span className="server-emblem">
								{status?.favicon ? <img src={status.favicon} alt="" /> : <Server size={19} />}
							</span>
							<span className="spotlight-summary">
								<strong>{name}</strong>
								<small>{host}</small>
								<span className="spotlight-info">
									<b>{locale.toUpperCase()}</b>{' '}
									{status?.online ? (
										<>
											<Signal size={13} />
											{status.latency_ms} ms
										</>
									) : status ? (
										tr('Sin respuesta', 'No response')
									) : (
										tr('Consultando…', 'Checking…')
									)}
								</span>
							</span>
							{status?.online && status.players_online != null && (
								<span className="spotlight-count">
									<Users size={12} />
									{status.players_online.toLocaleString()}
								</span>
							)}
						</button>
					);
				})}
			</div>
			<div className="directory-layout">
				<section className="directory-list">
					<h2>{tr('Explorar servidores', 'Explore servers')}</h2>
					<div className="tfl-workspace-actions">
						<label className="library-search" data-search-control>
							<Search size={16} />
							<input
								type="search"
								aria-label={tr('Buscar servidores', 'Search servers')}
								placeholder={tr('Buscar servidores…', 'Search servers…')}
								value={search}
								onChange={(e) => {
									setIndex(0);
									setSearch(e.target.value);
								}}
							/>
						</label>
						<select
							className="directory-language"
							value={language}
							aria-label={tr('Idioma del servidor', 'Server language')}
							onChange={(e) => {
								setIndex(0);
								setLanguage(e.target.value);
							}}
						>
							<option value="">{tr('Todos los idiomas', 'All languages')}</option>
							<option value="es">Español</option>
							<option value="en">English</option>
						</select>
						<select
							className="directory-language"
							value={order}
							aria-label={tr('Ordenar', 'Sort')}
							onChange={(event) => {
								setOrder(event.target.value);
								setIndex(0);
							}}
						>
							<option value="default">{tr('Orden original', 'Default order')}</option>
							<option value="players">{tr('Más jugadores', 'Most players')}</option>
							<option value="ping">{tr('Menor ping', 'Lowest ping')}</option>
						</select>
						<button
							type="button"
							className="vr-control"
							aria-label={tr('Actualizar ping', 'Refresh ping')}
							onClick={() => {
								for (const [, host] of entries) cache.delete(host);
								setRefresh((value) => value + 1);
							}}
						>
							<RefreshCw size={16} />
						</button>
						<button type="button" className="vr-control" onClick={() => openModal('joinServer')}>
							{tr('Conexión directa', 'Direct connect')}
						</button>
					</div>
					<div className="public-server-grid">
						{items.map(([name, host, locale]) => {
							const entry = cache.get(host);
							const status = entry?.status;
							return (
								<button
									type="button"
									key={host}
									className="public-server-card"
									onClick={() => openSavedServer(host)}
								>
									<span className="public-server-icon">
										{status?.favicon ? <img src={status.favicon} alt="" /> : <Server size={20} />}
									</span>
									<span className="public-server-copy">
										<strong>{name}</strong>
										<small>
											{host} {locale ? '· ' + locale.toUpperCase() : ''}
										</small>
									</span>
									<span className="public-server-version">{status?.version}</span>
									<span className="public-server-stats">
										{status?.online ? (
											<>
												<strong>
													<Signal size={13} />
													{status.latency_ms == null ? '— ms' : status.latency_ms + ' ms'}
												</strong>
												<small>
													{status.players_online ?? '—'} {tr('jug.', 'players')}
												</small>
											</>
										) : (
											<small>
												{entry
													? tr('Sin respuesta', 'No response')
													: tr('Consultando…', 'Checking…')}
											</small>
										)}
									</span>
								</button>
							);
						})}
					</div>
					{!items.length && (
						<p className="directory-empty">
							{tr('No hay servidores que coincidan.', 'No matching servers.')}
						</p>
					)}
					<Pagination page={page} pages={pages} total={matches.length} change={setIndex} />
				</section>
				<aside className="directory-saved">
					<h2>
						<Star size={15} />
						{tr('Guardados', 'Saved')}
					</h2>
					{saved.map(([name, address]) => (
						<button key={address} type="button" onClick={() => openSavedServer(address)}>
							<strong>{name}</strong>
							<small>{address}</small>
						</button>
					))}
					<button type="button" className="vr-control" onClick={() => openModal('joinServer')}>
						<Plus size={14} />
						{tr('Añadir servidor', 'Add server')}
					</button>
				</aside>
			</div>
		</>
	);
}
