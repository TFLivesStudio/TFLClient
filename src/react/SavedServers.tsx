import { useEffect, useState } from 'react';
import { ArrowUpRight, Server } from 'lucide-react';
import { useStore } from 'zustand';
import { getFavoriteServers } from '$lib/api';
import { tr } from '$lib/i18n/experience';
import { modals, openModal, openSavedServer } from '$lib/state/uiState.svelte';
import type { FavoriteServer } from '$lib/types/types';
import { projectLegacyState } from './legacy.svelte';

const connection = projectLegacyState(() => modals.joinServer);

export function SavedServers() {
	const joining = useStore(connection, (state) => state.value);
	const [servers, setServers] = useState<FavoriteServer[]>([]);
	useEffect(() => {
		if (joining) return;
		let active = true;
		void getFavoriteServers()
			.then((favorites) => {
				if (active) setServers(favorites);
			})
			.catch(() => {
				if (active) setServers([]);
			});
		return () => {
			active = false;
		};
	}, [joining]);

	if (!servers.length)
		return (
			<section className="deck-connect">
				<div>
					<h2>{tr('Multijugador', 'Multiplayer')}</h2>
					<button className="vr-control" onClick={() => openModal('joinServer')}>
						<Server size={15} />
						{tr('Conectar por dirección', 'Connect by address')}
					</button>
				</div>
			</section>
		);
	return (
		<section className="saved-servers" aria-labelledby="saved-server-heading">
			<h2 id="saved-server-heading">{tr('Servidores guardados', 'Saved servers')}</h2>
			<ul>
				{servers.map(({ id, name, address }) => (
					<li key={id}>
						<button type="button" onClick={() => openSavedServer(address)}>
							<div className="deck-server-art" aria-hidden="true" />
							<Server size={19} aria-hidden="true" />
							<span>
								<strong>{name}</strong>
								<small>{address}</small>
							</span>
							<ArrowUpRight size={17} aria-hidden="true" />
						</button>
					</li>
				))}
			</ul>
		</section>
	);
}
