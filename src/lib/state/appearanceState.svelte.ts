import { convertFileSrc } from '@tauri-apps/api/core';
import { getCustomWallpaperPath } from '$lib/api';
import { appState } from '$lib/state/state.svelte';
import { gameSession } from '$lib/state/gameSession.svelte';
import { visual } from '$lib/visual/preferences.svelte';
import { automaticQuality } from '$lib/visual/policy';

export type QualityVisualProfile = 'lite' | 'balanced' | 'experience';

// SettingsPanel cambia data-ambience/data-quality/data-no-blur/
// data-no-infinite-fx directo en <html> (localStorage + setAttribute/
// toggleAttribute), no hay ningún store — para saber cuándo mostrar las
// partículas (u otro comportamiento ramificado por perfil) hace falta
// observar esos atributos (ver `observeAppearance`). Entrega A (Visual
// Foundation) agrega quality/noBlur/noInfiniteFx a este objeto para que
// sea la fuente de verdad reactiva ÚNICA de los perfiles visuales —
// cualquier componente Svelte nuevo (ver src/lib/components/ui/) lee
// `appearance.quality`/`appearance.noBlur`/`appearance.noInfiniteFx` en
// vez de leer document.documentElement a mano, sección 5.5 del encargo.
export const appearance = $state<{
	ambience: string;
	reduceMotion: boolean;
	quality: QualityVisualProfile;
	noBlur: boolean;
	noInfiniteFx: boolean;
}>({
	ambience:
		typeof document !== 'undefined'
			? (document.documentElement.getAttribute('data-ambience') ?? 'aurora')
			: 'aurora',
	reduceMotion: false,
	quality:
		typeof document !== 'undefined'
			? ((document.documentElement.getAttribute('data-quality') as QualityVisualProfile | null) ??
				'balanced')
			: 'balanced',
	noBlur: false,
	noInfiniteFx: false
});

/** Sincroniza `appearance` con los atributos de <html> y la mantiene al día. */
export function observeAppearance(): MutationObserver {
	const root = document.documentElement;
	const sync = () => {
		appearance.ambience = root.getAttribute('data-ambience') ?? 'aurora';
		appearance.reduceMotion = root.hasAttribute('data-reduce-motion');
		appearance.quality =
			(root.getAttribute('data-quality') as QualityVisualProfile | null) ?? 'balanced';
		appearance.noBlur = root.hasAttribute('data-no-blur');
		appearance.noInfiniteFx = root.hasAttribute('data-no-infinite-fx');
	};
	sync();
	const observer = new MutationObserver(sync);
	observer.observe(root, {
		attributes: true,
		attributeFilter: [
			'data-ambience',
			'data-reduce-motion',
			'data-quality',
			'data-no-blur',
			'data-no-infinite-fx'
		]
	});
	return observer;
}

export async function restoreAppearance() {
	const root = document.documentElement;
	const preferences = [
		['tfl-accent', 'data-accent', 'blue'],
		['tfl-surface', 'data-surface', 'obsidian'],
		['tfl-ambience', 'data-ambience', 'aurora'],
		['tfl-density', 'data-density', 'comfortable'],
		['tfl-wallpaper', 'data-wallpaper', 'none'],
		['tfl-card-style', 'data-card-style', 'rich'],
		['tfl-font', 'data-font', 'system']
	] as const;
	for (const [storageKey, attribute, defaultValue] of preferences) {
		let value = localStorage.getItem(storageKey) ?? defaultValue;
		// OLED no tiene variante clara. Estados viejos (de antes del fix
		// de exclusión mutua OLED/claro) pueden tener surface='oled' con
		// theme='light' guardado a la vez — se normaliza acá una sola
		// vez, en vez de arrastrar el estado inválido en cada arranque.
		if (
			attribute === 'data-surface' &&
			value === 'oled' &&
			root.getAttribute('data-theme') === 'light'
		) {
			value = defaultValue;
			localStorage.setItem(storageKey, defaultValue);
		}
		if (value === defaultValue) root.removeAttribute(attribute);
		else root.setAttribute(attribute, value);
	}
	// El wallpaper propio no tiene regla fija en la hoja de estilos (la
	// URL es dinámica) — SettingsPanel lo setea inline al elegirlo, pero
	// eso no sobrevive un reinicio. Hay que reconstruirlo acá.
	if (localStorage.getItem('tfl-wallpaper') === 'custom') {
		try {
			const path = await getCustomWallpaperPath();
			if (path) root.style.setProperty('--wallpaper-bg', `url("${convertFileSrc(path)}")`);
		} catch {
			// sin wallpaper propio disponible, se queda con el fondo vacío
		}
	}
}

export function applyQualityVisuals(
	settings: NonNullable<typeof appState.settings>,
	systemReducedMotion = matchMedia('(prefers-reduced-motion: reduce)').matches
) {
	const root = document.documentElement;
	const quality = visual.autoQuality
		? automaticQuality({
				logicalProcessors: navigator.hardwareConcurrency || 0,
				lowMemory:
					((navigator as Navigator & { deviceMemory?: number }).deviceMemory ?? Infinity) <= 4,
				blurSupported: CSS.supports('backdrop-filter', 'blur(4px)'),
				reducedMotion: settings.reduce_animations || systemReducedMotion,
				gameRunning: gameSession.running.length > 0
			})
		: settings.quality_profile.toLowerCase();
	root.setAttribute('data-quality', quality);
	// Entrega D, sección 5.4: `reduce_animations` estaba tipado en Settings
	// (backend y frontend) pero nada lo leía todavía — data-reduce-motion
	// salía únicamente de quality_profile==='Lite'. Ahora es un override
	// independiente editable en Ajustes → Rendimiento (ver SettingsPanel.svelte),
	// así que reduce-motion queda activo si CUALQUIERA de los dos lo pide —
	// elegir Lite sigue forzándolo igual que antes, y además un usuario en
	// Balanced/Experience puede pedirlo a mano sin bajar de perfil.
	root.toggleAttribute('data-reduce-motion', quality === 'lite' || settings.reduce_animations);
	root.toggleAttribute('data-no-blur', settings.disable_blur_effects);
	// Único consumidor real de disable_infinite_animations (antes se
	// guardaba en el backend pero ninguna CSS lo leía — por eso Balanced
	// y Experience se veían idénticos). Con el atributo ausente, la capa
	// de resplandor pasivo de Experience puede correr (ver global.css).
	root.toggleAttribute('data-no-infinite-fx', settings.disable_infinite_animations);
}
