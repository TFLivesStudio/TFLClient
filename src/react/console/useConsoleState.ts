import { useStore } from 'zustand';
import { projectLegacyState } from '../legacy.svelte';
import { consolePrefs,consoleStorage } from '$lib/console/preferences.svelte';
import { experience } from '$lib/state/experience.svelte';
import { appState } from '$lib/state/state.svelte';
import { parseConsole } from '$lib/console/model';
const state=projectLegacyState(()=>({p:parseConsole(JSON.parse(JSON.stringify(consolePrefs))),error:consoleStorage.error,mode:experience.mode,hasSettings:!!appState.settings}));
export function useConsoleState(){return useStore(state,s=>s.value);}
