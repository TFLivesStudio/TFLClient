import { getCharacterProfile } from '$lib/api';
import { invoke } from '$lib/api/invoke';
import type { MojangProfile } from '$lib/types/types';

export type PlayerSkin = { url: string; model: 'slim' | 'default'; capes?: MojangProfile['capes'] };
const local = new Map<number, PlayerSkin>();
const palettes = [
	['#f1bb92', '#4c302a', '#794738', '#244860', '#74c8c6', '#eff6ed'],
	['#be805a', '#281d26', '#513546', '#492e56', '#c77376', '#ffe4c3'],
	['#f3c29e', '#853b21', '#cc7034', '#254941', '#82ad72', '#ffeeca'],
	['#92583e', '#251a16', '#472f27', '#253353', '#6781cb', '#f5c66e']
];

function indexFor(name: string) {
	let hash = 0;
	for (const c of name.toLowerCase()) hash = (Math.imul(hash, 31) + c.charCodeAt(0)) >>> 0;
	return hash % 8;
}

// Original 64x64 outfit atlas for a clean install with no network or game files.
export function fallbackSkin(name: string): PlayerSkin {
	const id = indexFor(name) % palettes.length;
	const known = local.get(id);
	if (known) return known;
	const [skin, hair, fringe, coat, trim, light] = palettes[id];
	const canvas = document.createElement('canvas');
	canvas.width = canvas.height = 64;
	const ctx = canvas.getContext('2d')!;
	function rect(x: number, y: number, w: number, h: number, fill: string) {
		ctx.fillStyle = fill;
		ctx.fillRect(x, y, w, h);
	}
	rect(0, 0, 32, 16, hair);
	rect(0, 12, 24, 4, skin);
	rect(8, 10, 8, 6, skin);
	rect(8, 10, 2, 2, fringe);
	rect(14, 10, 2, 1, hair);
	for (const x of [9, 13]) {
		rect(x, 12, 2, 1, '#fff8f3');
		rect(x === 9 ? 10 : 13, 12, 1, 1, '#203444');
	}
	rect(11, 14, 2, 1, '#7f4339');
	rect(32, 8, 32, 2, hair);
	rect(40, 9, 4, 1, fringe);
	rect(40, 10, 1, 2, hair);
	rect(43, 10, 2, 1, hair);
	rect(46, 9, 2, 2, fringe);
	rect(16, 16, 24, 16, coat);
	rect(16, 23, 24, 3, trim);
	rect(16, 26, 24, 1, light);
	rect(22, 20, 4, 1, skin);
	rect(23, 21, 2, 1, skin);
	rect(21, 36, 1, 4, light);
	rect(26, 36, 1, 5, light);
	rect(32, 36, 8, 4, coat);
	rect(33, 40, 6, 1, trim);
	for (const [x, y] of [
		[40, 16],
		[32, 48]
	]) {
		rect(x, y, 16, 16, coat);
		rect(x, y + 7, 16, 3, trim);
		rect(x, y + 10, 16, 1, light);
		rect(x, y + 14, 16, 2, skin);
		rect(x + 8, y, 4, 4, skin);
	}
	for (const [x, y] of [
		[0, 16],
		[16, 48]
	]) {
		rect(x, y, 16, 16, '#273044');
		rect(x + 4, y + 4, 1, 10, '#343f54');
		rect(x, y + 13, 16, 2, coat);
		rect(x, y + 15, 16, 1, light);
		rect(x + 8, y, 4, 4, light);
	}
	const result = { url: canvas.toDataURL(), model: 'default' as const };
	local.set(id, result);
	return result;
}
const profiles = new Map<string, { expires: number; request: Promise<MojangProfile> }>();
const resolvedProfiles = new Map<string, MojangProfile>();
const decodedTextures = new Map<string, HTMLImageElement>();
export function characterTexture(url: string): HTMLImageElement {
	const cached = decodedTextures.get(url);
	if (cached) return cached;
	const image = new Image();
	if (/^https?:\/\//i.test(url)) image.crossOrigin = 'anonymous';
	image.addEventListener(
		'error',
		() => {
			if (decodedTextures.get(url) === image) decodedTextures.delete(url);
		},
		{ once: true }
	);
	image.src = url;
	if (decodedTextures.size >= 24) decodedTextures.delete(decodedTextures.keys().next().value!);
	decodedTextures.set(url, image);
	return image;
}
export function peekCharacterProfile(uuid: string) {
	return resolvedProfiles.get(uuid) ?? null;
}
export function localCharacterProfile(username: string): MojangProfile {
	const skin = fallbackSkin(username);
	return {
		skins: [
			{
				id: 'local',
				state: 'ACTIVE',
				variant: skin.model === 'slim' ? 'SLIM' : 'CLASSIC',
				url: skin.url
			}
		],
		capes: []
	} as MojangProfile;
}
export function prefetchCharacter(username: string, uuid: string) {
	void characterProfile(username, uuid)
		.then((profile) => {
			for (const texture of [...profile.skins, ...profile.capes])
				if (texture.state === 'ACTIVE' && texture.url) {
					const image = characterTexture(texture.url);
					void image.decode().catch(() => {
						decodedTextures.delete(texture.url);
					});
				}
		})
		.catch(() => {});
}

export function invalidateCharacter(uuid: string) {
	profiles.delete(uuid);
	resolvedProfiles.delete(uuid);
}
export function characterProfile(username: string, uuid: string): Promise<MojangProfile> {
	const cached = profiles.get(uuid);
	if (cached && cached.expires > Date.now()) return cached.request;
	const request = getCharacterProfile(uuid)
		.catch(() => null)
		.then(async (profile) => {
			if (profile?.skins.some((s) => s.state === 'ACTIVE' && s.url)) return profile;
			const index = indexFor(username);
			const url = await invoke<string | null>('get_bundled_player_skin', { index }).catch(
				() => null
			);
			const fallback =
				typeof url === 'string' && url.startsWith('data:image/png;base64,')
					? { url, model: [0, 1, 4, 6].includes(index) ? 'slim' : 'default' }
					: fallbackSkin(username);
			return {
				skins: [
					{
						id: 'local',
						state: 'ACTIVE',
						variant: fallback.model === 'slim' ? 'SLIM' : 'CLASSIC',
						url: fallback.url
					}
				],
				capes: []
			} as MojangProfile;
		});
	if (profiles.size >= 12) profiles.delete(profiles.keys().next().value!);
	profiles.set(uuid, { request, expires: Date.now() + 60_000 });
	void request
		.then((profile) => {
			if (profiles.get(uuid)?.request === request) {
				if (resolvedProfiles.size >= 12)
					resolvedProfiles.delete(resolvedProfiles.keys().next().value!);
				resolvedProfiles.set(uuid, profile);
			}
		})
		.catch(() => {});
	return request;
}
export async function resolveOfflineSkin(
	username: string,
	accountUuid: string
): Promise<PlayerSkin> {
	const profile = await characterProfile(username, accountUuid);
	const skin = profile.skins.find((s) => s.state === 'ACTIVE');
	return skin
		? { capes: profile.capes, url: skin.url, model: skin.variant === 'SLIM' ? 'slim' : 'default' }
		: fallbackSkin(username);
}
