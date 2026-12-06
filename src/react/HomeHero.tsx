import { useEffect, useState } from 'react';
import { ArrowUpRight, Play, Plus, Shirt } from 'lucide-react';
import { useStore } from 'zustand';
import { getCharacterProfile } from '$lib/api';
import CharacterPanel from '$lib/components/home/CharacterPanel.svelte';
import { tr } from '$lib/i18n/experience';
import { appState } from '$lib/state/state.svelte';
import { openModal, openSavedServer } from '$lib/state/uiState.svelte';
import { navigate } from '$lib/visual/navigation.svelte';
import { instanceDisplayName } from '$lib/selection-identity';
import { selectInstance } from '$lib/state/instanceState.svelte';
import { InstancePicker } from './InstancePicker';
import type { FavoriteServer, MojangProfile } from '$lib/types/types';
import { LegacyView } from './LegacyView';
import { projectLegacyState } from './legacy.svelte';
import { LaunchControl } from './LaunchControl';
import { BackgroundLayer } from './backgrounds/BackgroundLayer';

const lobby = projectLegacyState(() => ({
	user: appState.currentUser,
	games: appState.instances
		.filter((i) => !i.server_type)
		.sort((a, b) => b.last_played - a.last_played)
}));

export function HomeHero({
	servers,
	quickPlay,
	preview
}: {
	servers: FavoriteServer[];
	quickPlay: boolean;
	preview: boolean;
}) {
	const { user, games } = useStore(lobby, (s) => s.value);
	const [chosen, choose] = useState('');
	const [profile, setProfile] = useState<MojangProfile | null>(null);
	const game = games.find((i) => i.uuid === chosen) ?? games[0];
	useEffect(() => {
		let alive = true;
		setProfile(null);
		if (user && user.user_type !== 'Cracked')
			void getCharacterProfile(user.uuid)
				.then((p) => {
					if (alive) setProfile(p);
				})
				.catch(() => {});
		return () => {
			alive = false;
		};
	}, [user?.uuid, user?.user_type]);
	return (
		<section className="deck-stage">
			<div className="deck-sky">
				<BackgroundLayer preview={preview} />
				<button
					className="deck-outfit"
					aria-label={tr('Cambiar apariencia', 'Change appearance')}
					onClick={() => navigate('studio')}
				>
					<Shirt size={17} />
				</button>
				<h1>{user?.username ?? 'TFL Client'}</h1>
				<div className="deck-avatar">
					<LegacyView
						component={CharacterPanel}
						props={{
							accountUuid: user?.uuid ?? null,
							showSkinShortcuts: false,
							isPremium: user?.user_type !== 'Cracked' && !!user,
							profile,
							onOpenSkinManager: () => navigate('studio')
						}}
					/>
				</div>
				<div className="deck-launch">
					{game ? (
						<>
							<LaunchControl instance={game} featured />
							<InstancePicker games={games} selected={game} onChange={choose} />
							<button className="deck-game-details" onClick={() => selectInstance(game)}>
								<span>{instanceDisplayName(game)}</span>
								<ArrowUpRight size={12} aria-hidden="true" />
							</button>
						</>
					) : (
						<button className="deck-first" onClick={() => openModal('createChooser')}>
							<Plus size={20} />
							{tr('Crear primera instancia', 'Create first instance')}
						</button>
					)}
				</div>
			</div>
			{quickPlay && (
				<footer className="deck-quick">
					<span>
						<Play size={12} />
						{tr('Acceso rápido', 'Quick play')}
					</span>
					{servers.length ? (
						servers.slice(0, 3).map((s) => (
							<button key={s.id} onClick={() => openSavedServer(s.address)}>
								{s.name}
							</button>
						))
					) : (
						<button onClick={() => openModal('joinServer')}>
							{tr('Conectar a un servidor', 'Connect to a server')}
						</button>
					)}
				</footer>
			)}
		</section>
	);
}
