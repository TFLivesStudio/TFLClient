import { useEffect, useState } from 'react';
import { ArrowUpRight, ChevronRight, Cpu, Globe2, History, SlidersHorizontal } from 'lucide-react';
import { useStore } from 'zustand';
import { getFavoriteServers, getRecentActivity, getSystemStatus } from '$lib/api';
import { tr } from '$lib/i18n/experience';
import { i18nState } from '$lib/i18n/index';
import { modals, openModal, openSavedServer, openSettingsAt } from '$lib/state/uiState';
import { resolveBanner } from '$lib/visual/banners';
import { navigate } from '$lib/visual/navigation';
import { visual } from '$lib/visual/preferences';
import type { ActivityEntry, FavoriteServer, SystemStatus } from '$lib/types/types';
import { SystemStatusPanel } from './SystemStatusPanel';
import { HomeHero } from './HomeHero';
import { projectState } from '$lib/state/observable';

const prefs = projectState(() => ({
	...visual.home,
	locale: i18nState.locale,
	joining: modals.joinServer
}));
export function HomeView({
	preview = false,
	active = true
}: {
	preview?: boolean;
	active?: boolean;
}) {
	const prefsValue = useStore(prefs, (s) => s.value);
	const showFeed = prefsValue.servers || prefsValue.activity || prefsValue.system;
	const [servers, setServers] = useState<FavoriteServer[]>([]);
	const [history, setHistory] = useState<ActivityEntry[]>([]);
	const [system, setSystem] = useState<SystemStatus | null>(null);
	const [fetching, loading] = useState(true);
	const [attempt, retry] = useState(0);
	useEffect(() => {
		if (!active || prefsValue.joining || (!prefsValue.servers && !prefsValue.recent)) return;
		let current = true;
		void getFavoriteServers()
			.then((v) => {
				if (current) setServers(v);
			})
			.catch(() => {});
		return () => {
			current = false;
		};
	}, [prefsValue.joining, active, prefsValue.servers, prefsValue.recent]);
	useEffect(() => {
		let current = true;
		if (active && prefsValue.activity)
			void getRecentActivity(3)
				.then((v) => {
					if (current) setHistory(v);
				})
				.catch(() => {});
		return () => {
			current = false;
		};
	}, [prefsValue.activity, active]);
	useEffect(() => {
		let current = true;
		if (active && prefsValue.system) {
			loading(true);
			void getSystemStatus()
				.catch(() => null)
				.then((v) => {
					if (current) {
						setSystem(v);
						loading(false);
					}
				});
		}
		return () => {
			current = false;
		};
	}, [attempt, prefsValue.system, active]);
	return (
		<div className="deck-home">
			<HomeHero servers={servers} quickPlay={prefsValue.recent} preview={preview} active={active} />
			{showFeed && (
				<aside className="deck-feed" aria-label={tr('Resumen de inicio', 'Home overview')}>
					{prefsValue.servers && (
						<section className="deck-panel deck-favorites">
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
								servers.slice(0, 3).map((s) => (
									<button
										className="deck-line"
										key={s.id}
										title={s.address}
										onClick={() => openSavedServer(s.address)}
									>
										<span className="favorite-name">
											<b>{s.name}</b>
											<small>{s.address}</small>
										</span>
										<ChevronRight size={14} aria-hidden="true" />
									</button>
								))
							) : (
								<button className="deck-empty" onClick={() => openModal('joinServer')}>
									{tr('Añadir un servidor', 'Add a server')} <ChevronRight size={15} />
								</button>
							)}
						</section>
					)}
					{prefsValue.activity && (
						<section className="deck-panel deck-history">
							<header>
								<History />
								{tr('Actividad reciente', 'Recent activity')}
								<button
									type="button"
									aria-label={tr('Abrir biblioteca', 'Open library')}
									onClick={() => navigate('library')}
								>
									<ArrowUpRight />
								</button>
							</header>
							{history.length ? (
								history.slice(0, 3).map((entry) => (
									<div className="deck-line" key={entry.id}>
										<img src={resolveBanner(entry.mc_version).thumbnail ?? undefined} alt="" />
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
						<section className="deck-panel deck-hardware">
							<header>
								<Cpu />
								{tr('Información del equipo', 'Computer information')}
							</header>
							<SystemStatusPanel
								status={system}
								loading={fetching}
								onRetry={() => retry((n) => n + 1)}
								compact
							/>
						</section>
					)}
					<button className="deck-config" onClick={() => openSettingsAt('home')}>
						<SlidersHorizontal size={14} />
						{tr('Personalizar inicio', 'Customize home')}
					</button>
				</aside>
			)}
		</div>
	);
}
