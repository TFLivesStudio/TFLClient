// Public Java addresses documented by the servers or listed by MC-Status.
export const directory = [
	['Hypixel', 'mc.hypixel.net', 'en'],
	['Wynncraft', 'play.wynncraft.com', 'en'],
	['UniversoCraft', 'mc.universocraft.com', 'es'],
	['MCC Island', 'play.mccisland.net', 'en'],
	['CubeCraft', 'play.cubecraft.net', 'en'],
	['Infection', 'play.infection.fun', 'es'],
	['Regorland', 'regorland.net', 'es'],
	['Complex Gaming', 'hub.mc-complex.com', 'en'],
	['Monumenta', 'play.monumenta.gg', 'en'],
	['Diosesmon', 'mc.diosesmon.net', 'es'],
	['DiosesMC', 'diosesmc.net', 'es'],
	['Origin Realms', 'play.originrealms.com', 'en'],
	['MunchyMC', 'munchymc.com', 'en'],
	['Blurkit', 'mc.blurkit.net', 'es'],
	['Minebosh', 'minebosh.net', 'es'],
	['PikaNetwork', 'play.pika-network.net', 'en'],
	['JartexNetwork', 'play.jartexnetwork.com', 'en'],
	['SpookMC', 'spookmc.net', 'es'],
	['Librecraft', 'mc.librecraft.com', 'es'],
	['Minehut', 'mc.minehut.com', 'en'],
	['Purple Prison', 'purpleprison.net', 'en'],
	['HyCraft', 'mc.hycraft.us', 'es'],
	['2b2t', '2b2t.org', 'en'],
	['HopLite', 'hoplite.gg', 'en']
] as const;

// Curated Home defaults; user favorites still come first.
export const quickPlayDirectory = [
	['Hypixel', 'mc.hypixel.net'],
	['Mush', 'jogar.mush.com.br'],
	['UniversoCraft', 'mc.universocraft.com'],
	['HyCraft', 'mc.hycraft.us']
] as const;
