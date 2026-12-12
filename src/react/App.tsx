import { navigate } from '$lib/visual/navigation.svelte';
import { useEffect } from 'react';
import { useStore } from 'zustand';
import { ModalHost } from './ModalHost';
import { DragDropOverlay } from './DragDropOverlay';
import './app-overlays.css';
import { isLogWindow, startApp } from '$lib/app/bootstrap';
import InstanceLogWindow from '$lib/components/library/InstanceLogWindow.svelte';
import { CommandPalette } from './CommandPalette';
import { WhatsNewTips } from './WhatsNewTips';
import { DownloadProgressBar } from './DownloadProgressBar';
import { UpdateBadge } from './UpdateBadge';
import { appState } from '$lib/state/state.svelte';
import { selectInstance } from '$lib/state/instanceState.svelte';
import { flow, isCommandPaletteBlocked, openModal } from '$lib/state/uiState.svelte';
import { AppShell } from './AppShell';
import { LegacyView } from './LegacyView';
import { projectLegacyState } from './legacy.svelte';

const app = projectLegacyState(() => ({
	instances: appState.instances.slice(),
	blocked: isCommandPaletteBlocked(),
	needsOnboarding: flow.needsOnboarding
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
			{isLogWindow ? <LegacyView component={InstanceLogWindow} props={{}} /> : <AppShell />}
			<ModalHost />
			{!isLogWindow && (
				<>
					<DragDropOverlay />
					<CommandPalette instances={instances} blocked={blocked} onSelectInstance={selectInstance}
						onCreate={() => { navigate('library'); openModal('createChooser'); }}
						onOpenSettings={() => openModal('settings')} onOpenTflSelection={() => openModal('tflSelection')}
						onJoinServer={() => openModal('joinServer')} onOpenSkinManager={() => openModal('skinManager')} />
					{!needsOnboarding && <WhatsNewTips />}
				</>
			)}
			<DownloadProgressBar />
			<UpdateBadge />
		</>
	);
}
