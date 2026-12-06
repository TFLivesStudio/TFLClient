import { Disclosure, DisclosureButton, DisclosurePanel } from '@headlessui/react';
import { useEffect, useState } from 'react';
import {
	ArrowUpRight,
	ChevronDown,
	ChevronRight,
	Cpu,
	Globe2,
	History,
	SlidersHorizontal
} from 'lucide-react';
import { useStore } from 'zustand';
import { getFavoriteServers, getRecentActivity, getSystemStatus } from '$lib/api';
import { tr } from '$lib/i18n/experience';
import { i18nState } from '$lib/i18n/index.svelte';
import { modals, openModal, openSavedServer, openSettingsAt } from '$lib/state/uiState.svelte';
import { visual } from '$lib/visual/preferences.svelte';
import type { ActivityEntry, FavoriteServer, SystemStatus } from '$lib/types/types';
import SystemStatusPanel from '$lib/components/home/SystemStatusPanel.svelte';
import { HomeHero } from './HomeHero';
import { LegacyView } from './LegacyView';
import { projectLegacyState } from './legacy.svelte';

const prefs = projectLegacyState(() => ({
	...visual.home,
	locale: i18nState.locale,
	joining: modals.joinServer
}));
export function HomeView({ preview = false }: { preview?: boolean }) {
	const prefsValue = useStore(prefs, (s) => s.value);
	const [servers, setServers] = useState<FavoriteServer[]>([]);
	const [history, setHistory] = useState<ActivityEntry[]>([]);
	const [system, setSystem] = useState<SystemStatus | null>(null);
	const [fetching, loading] = useState(true);
	const [attempt, retry] = useState(0);
	useEffect(() => {
		if (prefsValue.joining) return;
		let active = true;
		void getFavoriteServers()
			.then((v) => {
				if (active) setServers(v);
			})
			.catch(() => {});
		return () => {
			active = false;
		};
	}, [prefsValue.joining]);
	useEffect(() => {
		let active = true;
		if (prefsValue.activity)
			void getRecentActivity(3)
				.then((v) => {
					if (active) setHistory(v);
				})
				.catch(() => {});
		return () => {
			active = false;
		};
	}, [prefsValue.activity]);
	useEffect(() => {
		let active = true;
		if (prefsValue.system) {
			loading(true);
			void getSystemStatus()
				.catch(() => null)
				.then((v) => {
					if (active) {
						setSystem(v);
						loading(false);
					}
				});
		}
		return () => {
			active = false;
		};
	}, [attempt, prefsValue.system]);
	return (
		<div className="deck-home">
			<HomeHero servers={servers} quickPlay={prefsValue.recent} preview={preview} />
			<aside className="deck-feed" aria-label={tr('Resumen de inicio', 'Home overview')}>
				{prefsValue.servers && (
					<section className="deck-panel">
						<header>
							<Globe2 />
							{tr('Mis servidores', 'My servers')}
							<button
								onClick={() => openModal('joinServer')}
								aria-label={tr('Conectar', 'Connect')}
							>
								<ArrowUpRight />
							</button>
						</header>
						{servers.length ? (
							servers.slice(0, 4).map((s) => (
								<button className="deck-line" key={s.id} onClick={() => openSavedServer(s.address)}>
									<b>{s.name}</b>
									<small>{s.address}</small>
								</button>
							))
						) : (
							<button className="deck-empty" onClick={() => openModal('joinServer')}>
								{tr('Añadir un servidor', 'Add a server')} <ChevronRight size={15} />
							</button>
						)}
					</section>
				)}
				<button className="deck-feature" onClick={() => openModal('tflSelection')}>
					<span className="deck-feature-arrow">
						<ArrowUpRight size={17} />
					</span>
					<span>TFL Selection</span>
					<b>{tr('Explorar clientes', 'Explore clients')}</b>
				</button>
				{prefsValue.activity && (
					<section className="deck-panel">
						<header>
							<History />
							{tr('Actividad reciente', 'Recent activity')}
						</header>
						{history.length ? (
							history.map((entry) => (
								<div className="deck-line" key={entry.id}>
									<b>{entry.instance_name}</b>
									<small>
										{entry.mc_version} · {Math.floor(entry.duration_secs / 60)} min
									</small>
								</div>
							))
						) : (
							<p>{tr('Aquí aparecerán tus sesiones.', 'Your sessions will appear here.')}</p>
						)}
					</section>
				)}
				{prefsValue.system && (
					<Disclosure as="section" className="deck-panel deck-system">
						<DisclosureButton className="deck-system-toggle">
							<Cpu size={16} />
							{tr('Estado del equipo', 'System status')}
							<ChevronDown size={14} />
						</DisclosureButton>
						<DisclosurePanel>
							<LegacyView
								component={SystemStatusPanel}
								props={{ status: system, loading: fetching, onRetry: () => retry((n) => n + 1) }}
							/>
						</DisclosurePanel>
					</Disclosure>
				)}
				<button className="deck-config" onClick={() => openSettingsAt('home')}>
					<SlidersHorizontal size={14} />
					{tr('Personalizar inicio', 'Customize home')}
				</button>
			</aside>
		</div>
	);
}
