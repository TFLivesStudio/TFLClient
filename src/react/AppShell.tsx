import { Suspense, useEffect, useRef } from 'react';
import { useStore } from 'zustand';
import { startServerTasks } from '$lib/state/serverTasks.svelte';
import { contentExplorer, flow, modals, ui } from '$lib/state/uiState.svelte';
import { reveal } from '$lib/visual/motion';
import { startNotifications } from '$lib/visual/notifications.svelte';
import { navigation } from '$lib/visual/navigation.svelte';
import { restoreVisualPreferences } from '$lib/visual/preferences.svelte';
import { startAddons } from '$lib/addons/state.svelte';
import { startVisualRuntime, effects, runtime } from '$lib/visual/runtime.svelte';
import { scenes, watchScenes } from '$lib/scenes/preferences.svelte';
import { TitleBar } from './TitleBar';
import { Rail } from './Rail';
import Onboarding from '$lib/components/onboarding/Onboarding.svelte';
import InstanceDetail from '$lib/components/library/InstanceDetail.svelte';
import { HomeView } from './HomeView';
import Tfl from '$lib/icons/Tfl.svelte';
import { appState } from '$lib/state/state.svelte';
import { initViewportListener } from '$lib/state/viewport.svelte';
import { handleOnboardingDone } from '$lib/state/accountState.svelte';
import { handleInstanceChanged, instanceNav } from '$lib/state/instanceState.svelte';
import { LegacyView } from './LegacyView';
import { projectLegacyState } from './legacy.svelte';
import { LibraryView } from './LibraryView';
import { DiscoverView } from './DiscoverView';
import { PreferencesWorkspace, StudioWorkspace } from './WorkspacePanels';
import { tr } from '$lib/i18n/experience';

const shell = projectLegacyState(() => ({
	selected: appState.selectedInstance,
	section: navigation.section,
	loading: ui.loading,
	onboarding: flow.needsOnboarding,
	navNonce: instanceNav.navNonce,
	initialTab: instanceNav.pendingInitialTab,
	livingBackground: scenes.global.preset !== 'legacy',
	overlay: Object.values(modals).some(Boolean) || contentExplorer.open,
	motion: effects.current.motion
}));

export function AppShell() {
	const state = useStore(shell, (store) => store.value);
	const main = useRef<HTMLElement>(null);
	const ready = !state.loading && !state.onboarding;
	const revealKey = `${state.selected?.uuid ?? state.section}:${state.motion}`;

	useEffect(() => {
		restoreVisualPreferences();
		const stop = [
			startServerTasks(),
			initViewportListener(),
			watchScenes(),
			startAddons(),
			startVisualRuntime(),
			startNotifications()
		];
		return () => stop.forEach((dispose) => dispose?.());
	}, []);
	useEffect(() => {
		document.documentElement.toggleAttribute('data-living-background', state.livingBackground);
		return () => document.documentElement.removeAttribute('data-living-background');
	}, [state.livingBackground]);
	useEffect(() => {
		runtime.overlay = state.overlay;
		return () => {
			runtime.overlay = false;
		};
	}, [state.overlay]);
	useEffect(() => {
		if (!ready || !main.current) return;
		const action = reveal(main.current, revealKey);
		return () => action.destroy();
	}, [ready, revealKey]);

	return (
		<div className="app-shell">
			<TitleBar />
			{state.loading ? (
				<div className="tfl-loading" role="status" aria-label="TFL Client">
					<LegacyView component={Tfl} props={{ width: '28', height: '28' }} />
				</div>
			) : state.onboarding ? (
				<LegacyView component={Onboarding} props={{ onDone: handleOnboardingDone }} />
			) : (
				<div className="app-body">
					<Rail current={state.selected ? null : state.section} />
					<main className="main-content" ref={main}>
						{state.selected ? (
							<LegacyView
								key={`${state.selected.uuid}-${state.navNonce}`}
								component={InstanceDetail}
								props={{
									instance: state.selected,
									initialTab: state.initialTab,
									onChanged: handleInstanceChanged
								}}
							/>
						) : state.section === 'library' || state.section === 'servers' ? (
							<LibraryView key={state.section} serversOnly={state.section === 'servers'} />
						) : state.section === 'discover' ? (
							<DiscoverView />
						) : state.section === 'preferences' || state.section === 'studio' ? (
							<Suspense
								fallback={
									<p className="workspace-loading" role="status">
										{tr('Cargando…', 'Loading…')}
									</p>
								}
							>
								{state.section === 'preferences' ? <PreferencesWorkspace /> : <StudioWorkspace />}
							</Suspense>
						) : (
							<HomeView />
						)}
					</main>
				</div>
			)}
		</div>
	);
}
