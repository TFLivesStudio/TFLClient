import { observable } from '$lib/state/observable';
import { navigation } from '$lib/visual/navigation.svelte';
import { appState } from '$lib/state/state.svelte';
import type { InstanceData } from '$lib/types/types';

// Estado de UI global del shell de la app: flags de arranque/onboarding,
// menú contextual y modales. Vive en un módulo (objetos `observable` mutables,
// igual que `appState`) para que cualquier componente pueda abrir un modal
// sin pasar callbacks por varios niveles.

export interface ContextMenuState {
	x: number;
	y: number;
	instance: InstanceData;
}

export const ui = observable<{
	/** true hasta que termina la carga inicial (cuenta, ajustes, instancias). */
	loading: boolean;
	/** Se acaba de completar el onboarding de cuenta en esta sesión. */
	justOnboarded: boolean;
	/** El banner de modo de diálogos se cerró con la X (solo por esta sesión). */
	/** Menú contextual abierto sobre una instancia de la barra lateral. */
	contextMenu: ContextMenuState | null;
}>({
	loading: true,
	justOnboarded: false,
	contextMenu: null
});

export const modals = observable({
	activities: false,
	createChooser: false,
	create: false,
	createServer: false,
	importInstance: false,
	serverConnectionInfo: false,
	joinServer: false,
	skinManager: false,
	settings: false,
	tflSelection: false,
	modrinthModpacks: false
});

export type ModalName = keyof typeof modals;

export function openModal(name: ModalName) {
	if (
		!appState.selectedInstance &&
		((name === 'settings' && navigation.section === 'preferences') ||
			(name === 'skinManager' && navigation.section === 'studio'))
	)
		return;
	modals[name] = true;
}

export function closeModal(name: ModalName) {
	modals[name] = false;
	if (name === 'joinServer') connectionIntent.address = '';
}

export const connectionIntent = observable({ address: '' });

export function openSavedServer(address: string) {
	connectionIntent.address = address;
	openModal('joinServer');
}

/** Tipo de contenido que el explorador amplio puede mostrar — espejo del
 * `Kind` de ContentManager.svelte más `'modpack'` (Modpacks no pasa por
 * ContentManager, pero sí comparte el mismo explorador amplio). */
export type ContentExplorerKind = 'mod' | 'shader' | 'resourcepack' | 'plugin' | 'modpack';

export interface ContentExplorerParams {
	instance: InstanceData;
	kind: ContentExplorerKind;
}

/** Vista amplia de exploración de contenido — slot APARTE de `modals`
 * (que es solo booleano por nombre) porque esta vista necesita parámetros
 * de navegación (qué instancia, qué tipo de contenido). Generalizar
 * `modals` a parámetros tipados tocaría los 8 modales existentes sin
 * necesidad; esto es más simple y no les afecta. */
export const contentExplorer = observable<{
	open: boolean;
	params: ContentExplorerParams | null;
}>({
	open: false,
	params: null
});

export function openContentExplorer(params: ContentExplorerParams) {
	contentExplorer.params = params;
	contentExplorer.open = true;
}

export function closeContentExplorer() {
	contentExplorer.open = false;
}

export function openInstanceContextMenu(instance: InstanceData, x: number, y: number) {
	ui.contextMenu = { x, y, instance };
}

export function closeInstanceContextMenu() {
	ui.contextMenu = null;
}

/** La paleta de comandos no se abre encima de estos modales. Ojo: el modal
 * de importar NO está en la lista (así era antes de extraer esto). */
export function isCommandPaletteBlocked(): boolean {
	return (
		modals.createChooser ||
		modals.create ||
		modals.createServer ||
		modals.joinServer ||
		modals.skinManager ||
		modals.serverConnectionInfo ||
		modals.settings ||
		modals.tflSelection ||
		contentExplorer.open
	);
}

// Derivados del flujo de arranque/onboarding. Se exponen como getters (no se
// puede exportar un `$derived` desde un módulo); al leerse dentro de un
// template o un efecto siguen siendo reactivos.
export const flow = {
	get needsOnboarding(): boolean {
		return appState.settings?.onboarded !== true;
	}
};

/** Deep settings links share the canonical registry with the panel search. */
export const settingsIntent = observable<{ target: import('$lib/settings/catalog').SettingId | null }>({
	target: null
});
export function openSettingsAt(target: import('$lib/settings/catalog').SettingId) {
	settingsIntent.target = target;
	openModal('settings');
}

/** Arrastrar un .mrpack sobre la ventana y soltarlo abre el modal de
 * importar directo en la vista de confirmación de ese archivo (ver
 * `initDragDropListener` en bootstrap.ts y `ImportInstanceModal.svelte`).
 * Mismo patrón de "intent" que `settingsIntent`: el modal consume y limpia
 * este valor al montarse. */
export const mrpackDropIntent = observable<{ path: string | null }>({ path: null });
export function openMrpackDrop(path: string) {
	mrpackDropIntent.path = path;
	openModal('importInstance');
}
