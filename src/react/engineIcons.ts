import type { InstanceData, ServerType } from '$lib/types/types';
export const SERVER_ENGINES: ReadonlyArray<{ id: ServerType; label: string; description: string }> =
	[
		{ id: 'vanilla', label: 'Vanilla', description: 'Minecraft official server' },
		{ id: 'paper', label: 'Paper', description: 'Bukkit plugins' },
		{ id: 'purpur', label: 'Purpur', description: 'Paper fork' },
		{
			id: 'folia',
			label: 'Folia',
			description: 'Regionized multithreading; Folia-compatible plugins'
		},
		{ id: 'divinemc', label: 'DivineMC', description: 'Purpur fork' },
		{ id: 'leaf', label: 'Leaf', description: 'Performance-oriented Paper fork' },
		{ id: 'mohist', label: 'Mohist', description: 'Hybrid Forge and Bukkit' },
		{
			id: 'arclight',
			label: 'Arclight',
			description: 'Hybrid server; compatibility varies by build'
		},
		{ id: 'fabric', label: 'Fabric', description: 'Fabric mods' },
		{ id: 'neoforge', label: 'NeoForge', description: 'NeoForge mods' },
		{ id: 'forge', label: 'Forge', description: 'Forge mods' }
	];
const ids = new Set<string>([...SERVER_ENGINES.map((x) => x.id), 'quilt']);
export function engineIcon(id: string): string | null {
	return ids.has(id) ? '/engine-icons/' + id + '.png' : null;
}
export function engineIconRemote(id: string): string | null {
	return ids.has(id) ? 'https://s3.mcjars.app/icons/' + id + '.png' : null;
}
export function instanceEngineIcon(instance: InstanceData) {
	return instance.selection
		? '/images/tfl.svg'
		: engineIcon(instance.server_type ?? instance.loader);
}
