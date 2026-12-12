import { useState } from 'react';
import { Boxes, Globe2, Zap, Plus } from 'lucide-react';
import { useStore } from 'zustand';
import { useCharacter } from './useCharacter';
import CharacterPanel from '$lib/components/home/CharacterPanel.svelte';
import { tr } from '$lib/i18n/experience';
import { appState } from '$lib/state/state.svelte';
import { navigate } from '$lib/visual/navigation.svelte';
import { openModal, openSavedServer } from '$lib/state/uiState.svelte';
import { instanceDisplayName } from '$lib/selection-identity';
import { selectInstance } from '$lib/state/instanceState.svelte';
import { directory } from './serverDirectory';
import { InstancePicker } from './InstancePicker';
import type { FavoriteServer } from '$lib/types/types';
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
	const profile = useCharacter(user);
	const quick = servers.slice(0, 4).map(({ address, name }) => ({ address, name }));
	for (const [name, address] of directory) {
		if (quick.length >= 4) break;
		if (!quick.some((s) => s.address === address)) quick.push({ name, address });
	}
	const game = games.find((i) => i.uuid === chosen) ?? games[0];
	return (
		<section className="deck-stage">
			<div className="deck-sky">
				<BackgroundLayer preview={preview} />
				<h1>{user?.username ?? 'TFL Client'}</h1>
				<div className="deck-avatar">
					<LegacyView
						component={CharacterPanel}
						props={{
							accountUuid: user?.uuid ?? null,
							username: user?.username,
							showSkinShortcuts: false,
							isPremium: user?.user_type !== 'Cracked' && !!user,
							profile,
							onOpenSkinManager: () => openModal('skinManager')
						}}
					/>
				</div>
				<div className="deck-launch">
					{game ? (
						<>
							<LaunchControl instance={game} featured />
							<InstancePicker games={games} selected={game} onChange={choose} />
							<button className="deck-game-details" onClick={() => selectInstance(game)}>
								<Boxes size={15} aria-hidden="true" />
								<span title={instanceDisplayName(game)}>{instanceDisplayName(game)}</span>
							</button>
						</>
					) : (
						<button className="deck-first" onClick={() => navigate('library')}>
							<Plus size={20} />
							{tr('Abrir Biblioteca', 'Open Library')}
						</button>
					)}
				</div>
			</div>
			{quickPlay && (
				<footer className="deck-quick">
					<span>
						<Zap size={14} />
						{tr('Acceso rápido', 'Quick play')}
					</span>
					{quick.map(({ address, name }) => (
						<button key={address} title={address} onClick={() => openSavedServer(address)}>
							<Globe2 size={14} />
							<b>{name}</b>
						</button>
					))}
				</footer>
			)}
		</section>
	);
}
