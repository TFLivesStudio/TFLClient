import { useEffect, useState } from 'react';
import { characterProfile, invalidateCharacter } from '$lib/visual/offlineSkin';
import type { MinecraftUser, MojangProfile } from '$lib/types/types';

export function useCharacter(user: MinecraftUser | null | undefined) {
	const uuid = user?.uuid;
	const name = user?.username;
	const [loaded, setLoaded] = useState<{ uuid: string; profile: MojangProfile }>();
	useEffect(() => {
		if (!uuid || !name) return;
		let revision = 0;
		function load(id: string, username: string) {
			const current = ++revision;
			void characterProfile(username, id).then((profile) => {
				if (current === revision) setLoaded({ uuid: id, profile });
			});
		}
		const refresh = () => {
			invalidateCharacter(uuid);
			load(uuid, name);
		};
		load(uuid, name);
		window.addEventListener('tfl:skin-changed', refresh);
		return () => {
			revision++;
			window.removeEventListener('tfl:skin-changed', refresh);
		};
	}, [uuid, name]);
	return loaded && loaded.uuid === uuid ? loaded.profile : null;
}
