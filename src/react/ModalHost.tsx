import { lazy, Suspense, useLayoutEffect, useRef, useState } from 'react';
import { tr } from '$lib/i18n/experience';
import { modalFocus } from '$lib/visual/modalFocus';
import { useStore } from 'zustand';
import type { Component } from 'svelte';
import Activities from '$lib/components/library/Activities.svelte';
import { CreateClientDialog } from './CreateClientDialog';
import ContextMenu from '$lib/components/ui/ContextMenu.svelte';
import { buildInstanceContextMenuItems } from '$lib/app/instanceContextMenu';
import { appState } from '$lib/state/state.svelte';
import {
	handleCreated,
	handleServerCreated,
	refreshInstances
} from '$lib/state/instanceState.svelte';
import {
	closeInstanceContextMenu,
	closeModal,
	closeContentExplorer,
	contentExplorer,
	modals,
	ui
} from '$lib/state/uiState.svelte';
import { LegacyView } from './LegacyView';
import { projectLegacyState } from './legacy.svelte';

function lazyView<Props extends Record<string, unknown>>(
	load: () => Promise<{ default: Component<Props> }>
) {
	return lazy(async () => {
		const { default: component } = await load();
		return {
			default: (props: Props) => (
				<div className="launcher-form-scope">
					<LegacyView component={component} props={props} />
				</div>
			)
		};
	});
}

function LoadingDialog({ close, failed = false }: { close: () => void; failed?: boolean }) {
	const status = useRef<HTMLDivElement>(null);
	useLayoutEffect(() => {
		if (!status.current) return;
		const trap = modalFocus(status.current, close);
		return () => trap.destroy();
	}, [close]);

	return (
		<div className="tfl-dialog-loading">
			<div ref={status} role="status" aria-live="polite">
				{failed ? (
					<>
						<p>{tr('No se pudieron abrir los ajustes.', 'Could not open settings.')}</p>
						<button type="button" className="vr-control" onClick={close}>
							{tr('Cerrar', 'Close')}
						</button>
					</>
				) : (
					tr('Abriendo…', 'Opening…')
				)}
			</div>
		</div>
	);
}

const CreateInstanceModal = lazyView(
	() => import('$lib/components/library/CreateInstanceModal.svelte')
);
const CreateServerModal = lazyView(
	() => import('$lib/components/library/CreateServerModal.svelte')
);
const ImportInstanceModal = lazyView(
	() => import('$lib/components/library/ImportInstanceModal.svelte')
);
const JoinServerModal = lazyView(() => import('$lib/components/library/JoinServerModal.svelte'));
const SkinManagerModal = lazyView(() => import('$lib/components/library/SkinManagerModal.svelte'));
const ServerConnectionInfoModal = lazyView(
	() => import('$lib/components/library/ServerConnectionInfoModal.svelte')
);
let loadedSettings: Component<{ onClose: () => void }> | undefined;

function closeSettings() {
	closeModal('settings');
}

function DeferredSettings() {
	const [settings, setSettings] = useState(() => loadedSettings);
	const [failed, setFailed] = useState(false);

	useLayoutEffect(() => {
		if (settings) return;
		let active = true;
		void import('$lib/components/settings/SettingsPanel.svelte')
			.then(({ default: component }) => {
				loadedSettings = component;
				if (active) setSettings(() => component);
			})
			.catch(() => {
				if (active) setFailed(true);
			});
		return () => {
			active = false;
		};
	}, [settings]);

	return settings ? (
		<LegacyView component={settings} props={{ onClose: closeSettings }} />
	) : (
		<LoadingDialog close={closeSettings} failed={failed} />
	);
}
const TflSelection = lazyView(() => import('$lib/components/library/TflSelection.svelte'));
const ModrinthModpacksModal = lazyView(
	() => import('$lib/components/library/ModrinthModpacksModal.svelte')
);
const ContentExplorerView = lazyView(
	() => import('$lib/components/library/ContentExplorerView.svelte')
);

const modalState = projectLegacyState(() => ({
	open: { ...modals },
	contextMenu: ui.contextMenu,
	explorer: contentExplorer.open ? contentExplorer.params : null,
	instances: appState.instances.slice(),
	user: appState.currentUser
}));

function closeCreator() {
	closeModal('createChooser');
}

async function finishCreating(instance: Parameters<typeof handleCreated>[0]) {
	closeCreator();
	await handleCreated(instance);
}

function CreatePanelLoading() {
	return (
		<p className="client-create-loading" role="status">
			{tr('Abriendo…', 'Opening…')}
		</p>
	);
}

export function ModalHost() {
	const { open, contextMenu, explorer, instances, user } = useStore(
		modalState,
		(state) => state.value
	);
	return (
		<>
			{open.activities && (
				<LegacyView component={Activities} props={{ onClose: () => closeModal('activities') }} />
			)}
			{/* DOM order determines the stacking of dialogs at the same z-index. */}
			{open.createChooser && (
				<CreateClientDialog
					panels={{
						create: (
							<Suspense fallback={<CreatePanelLoading />}>
								<CreateInstanceModal embedded onClose={closeCreator} onCreated={finishCreating} />
							</Suspense>
						),
						modrinthModpacks: (
							<Suspense fallback={<CreatePanelLoading />}>
								<ModrinthModpacksModal
									embedded
									onClose={closeCreator}
									onInstanceCreated={finishCreating}
								/>
							</Suspense>
						),
						tflSelection: (
							<Suspense fallback={<CreatePanelLoading />}>
								<TflSelection
									embedded
									instances={instances}
									onClose={closeCreator}
									onInstanceCreated={refreshInstances}
								/>
							</Suspense>
						)
					}}
				/>
			)}
			<Suspense fallback={<LoadingDialog close={() => closeModal('importInstance')} />}>
				{open.importInstance && (
					<ImportInstanceModal
						onClose={() => closeModal('importInstance')}
						onImported={async (instance: Parameters<typeof handleCreated>[0]) => {
							closeModal('importInstance');
							await handleCreated(instance);
						}}
					/>
				)}
			</Suspense>
			<Suspense fallback={<LoadingDialog close={() => closeModal('create')} />}>
				{open.create && (
					<CreateInstanceModal onClose={() => closeModal('create')} onCreated={handleCreated} />
				)}
			</Suspense>
			<Suspense fallback={<LoadingDialog close={() => closeModal('createServer')} />}>
				{open.createServer && (
					<CreateServerModal
						onClose={() => closeModal('createServer')}
						onCreated={handleServerCreated}
					/>
				)}
			</Suspense>
			<Suspense fallback={<LoadingDialog close={() => closeModal('serverConnectionInfo')} />}>
				{open.serverConnectionInfo && (
					<ServerConnectionInfoModal onDone={() => closeModal('serverConnectionInfo')} />
				)}
			</Suspense>
			<Suspense fallback={<LoadingDialog close={() => closeModal('skinManager')} />}>
				{open.skinManager && <SkinManagerModal onClose={() => closeModal('skinManager')} />}
			</Suspense>
			{contextMenu && (
				<LegacyView
					component={ContextMenu}
					props={{
						x: contextMenu.x,
						y: contextMenu.y,
						items: buildInstanceContextMenuItems(contextMenu.instance),
						onClose: closeInstanceContextMenu
					}}
				/>
			)}
			<Suspense fallback={<LoadingDialog close={() => closeModal('joinServer')} />}>
				{open.joinServer && (
					<JoinServerModal
						instances={instances}
						currentUser={user}
						onClose={() => closeModal('joinServer')}
						onLaunched={async () => {
							closeModal('joinServer');
							await refreshInstances();
						}}
					/>
				)}
			</Suspense>
			{open.settings && <DeferredSettings />}
			<Suspense fallback={<LoadingDialog close={() => closeModal('tflSelection')} />}>
				{open.tflSelection && (
					<TflSelection
						instances={instances}
						onClose={() => closeModal('tflSelection')}
						onInstanceCreated={refreshInstances}
					/>
				)}
			</Suspense>
			<Suspense fallback={<LoadingDialog close={() => closeModal('modrinthModpacks')} />}>
				{open.modrinthModpacks && (
					<ModrinthModpacksModal
						onClose={() => closeModal('modrinthModpacks')}
						onInstanceCreated={async (instance: Parameters<typeof handleCreated>[0]) => {
							closeModal('modrinthModpacks');
							await handleCreated(instance);
						}}
					/>
				)}
			</Suspense>
			<Suspense fallback={<LoadingDialog close={closeContentExplorer} />}>
				{explorer && (
					<ContentExplorerView
						instance={explorer.instance}
						kind={explorer.kind}
						onClose={closeContentExplorer}
					/>
				)}
			</Suspense>
		</>
	);
}
