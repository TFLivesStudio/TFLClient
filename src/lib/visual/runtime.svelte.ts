import { gameSession } from '$lib/state/gameSession.svelte';
import { scenes } from '$lib/scenes/preferences.svelte';
import { appState } from '$lib/state/state.svelte';
import { appearance, applyQualityVisuals } from '$lib/state/appearanceState.svelte';
import { visual } from './preferences.svelte';
import { resolveCapabilities } from './policy';
export const runtime = $state({
	visible: true,
	focused: true,
	systemReducedMotion: false,
	overlay: false,
	modalDepth: 0
});
export const effects = {
	get current() {
		const scene =
			(appState.selectedInstance && scenes.instances[appState.selectedInstance.uuid]) ||
			scenes.global;
		return resolveCapabilities({
			quality: appearance.quality,
			reducedMotion: appearance.reduceMotion,
			systemReducedMotion: runtime.systemReducedMotion,
			noBlur: appearance.noBlur,
			noInfiniteFx: appearance.noInfiniteFx,
			active:
				runtime.visible &&
				runtime.focused &&
				(!gameSession.running.length || scene.gamePolicy === 'keep')
		});
	}
};
export function startVisualRuntime() {
	const media = matchMedia('(prefers-reduced-motion: reduce)');
	const sync = () => {
		runtime.visible = !document.hidden;
		runtime.focused = document.hasFocus();
		runtime.systemReducedMotion = media.matches;
		document.documentElement.toggleAttribute('data-system-reduce-motion', media.matches);
		document.documentElement.toggleAttribute(
			'data-visual-paused',
			!runtime.visible || !runtime.focused
		);
	};
	sync();
	const stopQuality = $effect.root(() => {
		$effect(() => {
			const settings = appState.settings;
			// Reading the media state here also tracks changes to the system preference.
			const reduced = runtime.systemReducedMotion;
			if (visual.autoQuality && settings) {
				applyQualityVisuals(settings, reduced);
			}
		});
	});
	media.addEventListener('change', sync);
	document.addEventListener('visibilitychange', sync);
	window.addEventListener('focus', sync);
	window.addEventListener('blur', sync);
	return () => {
		stopQuality();
		media.removeEventListener('change', sync);
		document.removeEventListener('visibilitychange', sync);
		window.removeEventListener('focus', sync);
		window.removeEventListener('blur', sync);
	};
}
