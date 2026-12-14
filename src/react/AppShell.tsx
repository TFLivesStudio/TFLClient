import { Suspense, useEffect, useRef, useState } from 'react';
import { useStore } from 'zustand';
import { startServerTasks } from '$lib/state/serverTasks';
import { contentExplorer, flow, modals, ui } from '$lib/state/uiState';
import { reveal } from '$lib/visual/motion';
import { startNotifications } from '$lib/visual/notifications';
import { navigation } from '$lib/visual/navigation';
import { restoreVisualPreferences } from '$lib/visual/preferences';
import { startAddons } from '$lib/addons/state';
import { startVisualRuntime, effects, runtime } from '$lib/visual/runtime';
import { TitleBar } from './TitleBar';
import { Rail } from './Rail';
import { Onboarding } from './Onboarding';
import { InstanceDetail } from './instance/InstanceDetail';
import { HomeView } from './HomeView';
import { NotificationCenter } from './NotificationCenter';
import { TflLogo } from './TflLogo';
import { appState } from '$lib/state/state';
import { initViewportListener } from '$lib/state/viewport';
import { handleOnboardingDone } from '$lib/state/accountState';
import { handleInstanceChanged, instanceNav } from '$lib/state/instanceState';
import { projectState } from '$lib/state/observable';
import { LibraryView } from './LibraryView';
import { ServersWorkspace } from './ServersWorkspace';
import { PreferencesWorkspace, StudioWorkspace } from './WorkspacePanels';
import { tr } from '$lib/i18n/experience';

const shell = projectState(() => ({
	selected: appState.selectedInstance,
	section: navigation.section,
	loading: ui.loading,
	onboarding: flow.needsOnboarding,
	navNonce: instanceNav.navNonce,
	initialTab: instanceNav.pendingInitialTab,
	overlay: Object.values(modals).some(Boolean) || contentExplorer.open,
	motion: effects.current.motion
}));

export function AppShell() {
	const state = useStore(shell, (store) => store.value);
	const main = useRef<HTMLElement>(null);
	const home = useRef<HTMLElement>(null);
	const [noticesOpen, setNoticesOpen] = useState(false);
	const homeActive = !state.selected && state.section === 'home';
	const closeNotices = () => {
		setNoticesOpen(false);
		requestAnimationFrame(() => document.getElementById('notification-trigger')?.focus());
	};
	const ready = !state.loading && !state.onboarding;
	const revealKey = `${state.selected?.uuid ?? state.section}:${state.motion}`;

	useEffect(() => {
		restoreVisualPreferences();
		const stop = [
			startServerTasks(),
			initViewportListener(),
			startAddons(),
			startVisualRuntime(),
			startNotifications()
		];
		return () => stop.forEach((dispose) => dispose?.());
	}, []);

	useEffect(() => {
		runtime.overlay = state.overlay;
		return () => {
			runtime.overlay = false;
		};
	}, [state.overlay]);
	useEffect(() => {
		const target = homeActive ? home.current : main.current;
		if (!ready || !target) return;
		const action = reveal(target, revealKey);
		return () => action.destroy();
	}, [ready, revealKey, homeActive]);
	useEffect(() => {
		if (!ready) setNoticesOpen(false);
	}, [ready]);
	useEffect(() => {
		setNoticesOpen(false);
	}, [state.section, state.selected?.uuid]);
	useEffect(() => {
		if (!noticesOpen) return;
		const outside = (e: PointerEvent) => {
			const target = e.target;
			if (
				target instanceof Element &&
				!target.closest('.notification-drawer,#notification-trigger')
			)
				setNoticesOpen(false);
		};
		document.addEventListener('pointerdown', outside);
		const key = (e: KeyboardEvent) => {
			if (e.key === 'Escape' && !state.overlay) {
				e.preventDefault();
				closeNotices();
			}
		};
		window.addEventListener('keydown', key);
		return () => {
			window.removeEventListener('keydown', key);
			document.removeEventListener('pointerdown', outside);
		};
	}, [noticesOpen, state.overlay]);

	return (
		<div className="app-shell">
			<TitleBar
				notificationsOpen={noticesOpen}
				notificationsDisabled={!ready}
				onNotifications={() => setNoticesOpen((v) => !v)}
			/>
			{state.loading ? (
				<div className="tfl-loading" role="status" aria-label="TFL Client">
					<TflLogo />
				</div>
			) : state.onboarding ? (
				<Onboarding onDone={handleOnboardingDone} />
			) : (
				<div className="app-body">
					<Rail
						onNavigate={() => setNoticesOpen(false)}
						current={
							state.selected ? (state.selected.server_type ? 'servers' : 'library') : state.section
						}
					/>
					<main className="main-content" ref={home} hidden={!homeActive}>
						<HomeView active={homeActive} />
					</main>
					<main className="main-content" ref={main} hidden={homeActive}>
						{state.selected ? (
							<InstanceDetail
								key={`${state.selected.uuid}-${state.navNonce}`}
								instance={state.selected}
								initialTab={state.initialTab}
								onChanged={handleInstanceChanged}
							/>
						) : state.section === 'library' ? (
							<LibraryView />
						) : state.section === 'servers' ? (
							<ServersWorkspace />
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
						) : null}
					</main>
					{noticesOpen && (
						<aside
							className="notification-drawer"
							aria-label={tr('Notificaciones', 'Notifications')}
						>
							<NotificationCenter onClose={closeNotices} />
						</aside>
					)}
				</div>
			)}
		</div>
	);
}
