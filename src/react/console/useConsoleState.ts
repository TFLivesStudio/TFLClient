import { useStore } from 'zustand';
import { projectState } from '$lib/state/observable';
import { consolePrefs, consoleStorage } from '$lib/console/preferences';
import { experience } from '$lib/state/experience';
import { appState } from '$lib/state/state';
import { i18nState } from '$lib/i18n/index';
import { parseConsole } from '$lib/console/model';
const state = projectState(() => ({
	p: parseConsole(JSON.parse(JSON.stringify(consolePrefs))),
	error: consoleStorage.error,
	mode: experience.mode,
	hasSettings: !!appState.settings,
	locale: i18nState.locale
}));
export function useConsoleState() {
	return useStore(state, (s) => s.value);
}
