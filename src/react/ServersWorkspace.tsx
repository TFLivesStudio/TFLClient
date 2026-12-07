import { useEffect, useState } from 'react';
import { Globe2, HardDrive, Server, Search, RefreshCw, Plus } from 'lucide-react';
import { Tab, TabGroup, TabList, TabPanel, TabPanels } from '@headlessui/react';
import { pingServer, getFavoriteServers } from '$lib/api/servers';
import type { ServerStatus } from '$lib/types/types';
import { tr } from '$lib/i18n/experience';
import { openModal, openSavedServer } from '$lib/state/uiState.svelte';
import { LibraryView } from './LibraryView';
import { directory } from './serverDirectory';
import { Pagination, useCapacity } from './Pagination';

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

export function ServersWorkspace() {
	return (
		<section className="servers-workspace tfl-workspace">
			<header className="tfl-workspace-heading">
				<h1>{tr('Servidores', 'Servers')}</h1>
				<button
					type="button"
					className="vr-control primary"
					onClick={() => openModal('createServer')}
				>
					<Plus size={16} />
					{tr('Crear servidor', 'Create server')}
				</button>
			</header>
			<TabGroup className="server-tabs">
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
					<TabPanel className="paged-workspace">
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
	const [search, setSearch] = useState('');
	const [language, setLanguage] = useState('');
	const [index, setIndex] = useState(0);
	const [refresh, setRefresh] = useState(0);
	const [saved, setSaved] = useState<Array<readonly [string, string, string]>>([]);
	const [, update] = useState(0);
	const { container, capacity, columns } = useCapacity(320, 62, 8);
	const term = search.toLowerCase().trim();
	const known = new Set(directory.map(([, host]) => String(host)));
	const matches = [...directory, ...saved.filter(([, host]) => !known.has(host))].filter(
		([name, host, locale]) =>
			(!language || locale === language) && `${name} ${host}`.toLowerCase().includes(term)
	);
	const pages = Math.max(1, Math.ceil(matches.length / capacity));
	const page = Math.min(index, pages - 1);
	const items = matches.slice(page * capacity, (page + 1) * capacity);
	const hosts = items.map(([, host]) => host).join(' ');
	useEffect(() => {
		let active = true;
		void getFavoriteServers()
			.then((list) => {
				if (active) setSaved(list.map((s) => [s.name, s.address, '']));
			})
			.catch(() => {});
		return () => {
			active = false;
		};
	}, []);
	useEffect(() => {
		let active = true;
		const addresses = hosts.split(' ').filter(Boolean);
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
				<button
					type="button"
					className="vr-control"
					aria-label={tr('Actualizar ping', 'Refresh ping')}
					onClick={() => {
						for (const [, host] of items) cache.delete(host);
						setRefresh((value) => value + 1);
					}}
				>
					<RefreshCw size={16} />
				</button>
				<button type="button" className="vr-control" onClick={() => openModal('joinServer')}>
					{tr('Conexión directa', 'Direct connect')}
				</button>
			</div>
			<div className="paged-results" ref={container}>
				<div
					className="public-server-grid"
					style={{ gridTemplateColumns: `repeat(${columns}, minmax(0, 1fr))` }}
				>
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
								<span className="public-server-stats">
									{status?.online ? (
										<>
											<strong>
												{status.latency_ms == null ? '— ms' : status.latency_ms + ' ms'}
											</strong>
											<small>
												{status.players_online ?? '—'} {tr('jug.', 'players')}
											</small>
										</>
									) : (
										<small>
											{entry ? tr('Sin respuesta', 'No response') : tr('Consultando…', 'Checking…')}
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
			</div>
			<Pagination page={page} pages={pages} total={matches.length} change={setIndex} />
		</>
	);
}
