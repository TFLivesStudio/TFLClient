import { observable } from '$lib/state/observable';
import { appState } from '$lib/state/state.svelte';
export type Section = 'home' | 'library' | 'servers' | 'studio' | 'preferences';
export const navigation = observable<{ section: Section }>({ section: 'home' });
export function navigate(section: Section) {
	navigation.section = section;
	appState.selectedInstance = null;
}
