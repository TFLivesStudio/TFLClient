import { useEffect, useState } from 'react';
import {
	characterProfile,
	invalidateCharacter,
	localCharacterProfile,
	peekCharacterProfile
} from '$lib/visual/offlineSkin';
import type { MinecraftUser, MojangProfile } from '$lib/types/types';
export function useCharacter(user: MinecraftUser | null | undefined) {
	const uuid = user?.uuid,
		name = user?.username;
	const [loaded, setLoaded] = useState<{ uuid: string; profile: MojangProfile }>();
	useEffect(() => {
		if (!uuid || !name) return;
		let revision = 0,
			timer: ReturnType<typeof setTimeout> | undefined;
		function load(id: string, username: string) {
			const current = ++revision;
			clearTimeout(timer);
			const cached = peekCharacterProfile(id);
			if (cached) setLoaded({ uuid: id, profile: cached });
			// Do not show a fake 2D model while the final skin is resolving. A slow
			// network gets a local *3D* character after a bounded wait instead.
			timer = setTimeout(() => {
				if (current === revision)
					setLoaded((previous) =>
						previous?.uuid === id
							? previous
							: { uuid: id, profile: localCharacterProfile(username) }
					);
			}, 1800);
			void characterProfile(username, id)
				.then((profile) => {
					if (current === revision) {
						clearTimeout(timer);
						setLoaded({ uuid: id, profile });
					}
				})
				.catch(() => {
					if (current === revision) {
						clearTimeout(timer);
						setLoaded((previous) =>
							previous?.uuid === id
								? previous
								: { uuid: id, profile: localCharacterProfile(username) }
						);
					}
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
			clearTimeout(timer);
			window.removeEventListener('tfl:skin-changed', refresh);
		};
	}, [uuid, name]);
	return loaded?.uuid === uuid
		? (loaded?.profile ?? null)
		: uuid
			? peekCharacterProfile(uuid)
			: null;
}
