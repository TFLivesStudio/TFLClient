import { observable } from '$lib/state/observable';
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
export const appearance = observable<{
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
				'experience')
			: 'experience',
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
			(root.getAttribute('data-quality') as QualityVisualProfile | null) ?? 'experience';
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

export function restoreAppearance() {
	const root = document.documentElement;
	const preferences = [
		['tfl-accent', 'data-accent', 'blue'],
		['tfl-density', 'data-density', 'comfortable'],
		['tfl-card-style', 'data-card-style', 'rich'],
		['tfl-font', 'data-font', 'system']
	] as const;
	for (const [storageKey, attribute, defaultValue] of preferences) {
		const value = localStorage.getItem(storageKey) ?? defaultValue;
		if (value === defaultValue) root.removeAttribute(attribute);
		else root.setAttribute(attribute, value);
	}
	const oled = localStorage.getItem('tfl-surface') === 'oled' && root.dataset.theme !== 'light';
	if (oled) root.dataset.surface = 'oled';
	else {
		root.removeAttribute('data-surface');
		localStorage.setItem('tfl-surface', 'obsidian');
	}
	root.removeAttribute('data-ambience');
	root.removeAttribute('data-wallpaper');
	root.style.removeProperty('--wallpaper-bg');
}

export function applyQualityVisuals() {
	const root = document.documentElement;
	root.dataset.quality = 'experience';
	root.removeAttribute('data-reduce-motion');
	root.removeAttribute('data-no-blur');
	root.removeAttribute('data-no-infinite-fx');
}
