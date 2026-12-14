import { i18nState, languageState } from '$lib/i18n/index';
import { navigate } from '$lib/visual/navigation';
import { useEffect } from 'react';
import { useStore } from 'zustand';
import { ModalHost } from './ModalHost';
import { DragDropOverlay } from './DragDropOverlay';
import './app-overlays.css';
import { isLogWindow, startApp } from '$lib/app/bootstrap';
import { InstanceLogWindow } from './InstanceLogWindow';
import { CommandPalette } from './CommandPalette';
import { WhatsNewTips } from './WhatsNewTips';
import { appState } from '$lib/state/state';
import { selectInstance } from '$lib/state/instanceState';
import { flow, isCommandPaletteBlocked, openModal } from '$lib/state/uiState';
import { AppShell } from './AppShell';
import { projectState } from '$lib/state/observable';

const app = projectState(() => ({
	instances: appState.instances.slice(),
	blocked: isCommandPaletteBlocked(),
	needsOnboarding: flow.needsOnboarding,
	locale: i18nState.locale,
	languagePacks: languageState.addons
}));

function blockNativeContextMenu(event: MouseEvent) {
	const target = event.target;
	if (target instanceof Element && getComputedStyle(target).userSelect !== 'none') return;
	event.preventDefault();
}

export function App() {
	const { instances, blocked, needsOnboarding } = useStore(app, (state) => state.value);
	useEffect(() => {
		void startApp();
		window.addEventListener('contextmenu', blockNativeContextMenu);
		return () => window.removeEventListener('contextmenu', blockNativeContextMenu);
	}, []);
	return (
		<>
			{isLogWindow ? <InstanceLogWindow /> : <AppShell />}
			<ModalHost />
			{!isLogWindow && (
				<>
					<DragDropOverlay />
					<CommandPalette
						instances={instances}
						blocked={blocked}
						onSelectInstance={selectInstance}
						onCreate={() => {
							navigate('library');
							openModal('createChooser');
						}}
						onOpenSettings={() => openModal('settings')}
						onOpenTflSelection={() => openModal('tflSelection')}
						onJoinServer={() => openModal('joinServer')}
						onOpenSkinManager={() => openModal('skinManager')}
					/>
					{!needsOnboarding && <WhatsNewTips />}
				</>
			)}
		</>
	);
}
