import { i18nState, syncAddonLanguages } from '$lib/i18n/index';
import type { AddonCatalog } from '$lib/addons/model';
import { invoke } from '$lib/api/invoke';
import { prefetchCharacter } from '$lib/visual/offlineSkin';
import { startPreferenceAuthority } from '$lib/integrations/preferences';
import { restoreVisualPreferences } from '$lib/visual/preferences';
import { listen } from '@tauri-apps/api/event';
import { exposePerfReport, perfMarkUsable, perfMeasure } from '$lib/perf';
import { getCurrentUser, getSettings } from '$lib/api';
import {
	applyQualityVisuals,
	observeAppearance,
	restoreAppearance
} from '$lib/state/appearanceState';
import { initDownloadListener } from '$lib/state/downloadState';
import { initDragDropListener } from '$lib/state/dragDrop';
import { initGameSessionListener } from '$lib/state/gameSession';
import { refreshAfterInstanceStopped, refreshInstances } from '$lib/state/instanceState';
import { initNetworkListener } from '$lib/state/network';
import { initServerSessionListener } from '$lib/state/serverSessions';
import { appState } from '$lib/state/state';
import { ui } from '$lib/state/uiState';
import { checkAndDownloadUpdate } from '$lib/state/updateState';

// Esta misma index.html también se usa para la ventana emergente del log
// en vivo — Tauri la abre con un initialization_script que setea esta
// variable global ANTES de que cargue cualquier script de la página
// (no por query string: WebviewUrl::App toma el string entero como
// path de archivo literal, no lo parsea como URL+query). Si está
// presente, esta ventana es la de log — se salta toda la carga normal
// del launcher (cuentas, instancias, ajustes…).
export const isLogWindow =
	typeof window !== 'undefined' &&
	typeof (window as unknown as { __TFL_LOG_INSTANCE__?: string }).__TFL_LOG_INSTANCE__ === 'string';

let startup: Promise<void> | undefined;

/** IPC listeners belong to this webview for its lifetime. */
export function startApp() {
	return (startup ??= bootApp());
}

async function bootApp() {
	if (isLogWindow) {
		void startPreferenceAuthority(true);
		restoreVisualPreferences();
		document.documentElement.dataset.theme =
			localStorage.getItem('tfl-theme') === 'light' ? 'light' : 'dark';
		for (const key of ['accent', 'surface', 'font']) {
			const value = localStorage.getItem(`tfl-${key}`);
			if (value) document.documentElement.setAttribute(`data-${key}`, value);
		}
		const syncLogSettings = async () => {
			try {
				appState.settings = await getSettings();
				document.documentElement.lang = i18nState.locale;
				document.documentElement.dataset.mode = appState.settings.ui_mode ?? 'simple';
			} catch {
				/* keep local fallback */
			}
			try {
				syncAddonLanguages(await invoke<AddonCatalog>('addons_list'));
				document.documentElement.lang = i18nState.locale;
			} catch {
				/* built-in fallback */
			}
		};
		void syncLogSettings();
		void listen('settings-changed', () => void syncLogSettings());
		ui.loading = false;
		return;
	}

	exposePerfReport();
	observeAppearance();

	initDownloadListener();
	initDragDropListener();
	initGameSessionListener();
	listen<{ type: string; data: { status?: string } }>('app-event', async (event) => {
		if (
			event.payload.type !== 'InstanceStatusChanged' ||
			!['running', 'stopped'].includes(event.payload.data.status ?? '')
		)
			return;
		await refreshAfterInstanceStopped();
	});
	initServerSessionListener();
	void listen('settings-changed', async () => {
		try {
			const settings = await getSettings();
			document.documentElement.dataset.theme = settings.theme;
			document.documentElement.dataset.mode = settings.ui_mode ?? 'simple';
			applyQualityVisuals();
		} catch {
			/* A closing window can reload its committed state next time. */
		}
	});
	initNetworkListener();
	void listen('mcp-library-changed', () => void refreshInstances());
	void listen('accounts-changed', async () => {
		try {
			const wasOnboarded = appState.settings?.onboarded;
			const [user, settings] = await Promise.all([getCurrentUser(), getSettings()]);
			appState.currentUser = user;
			if (user?.uuid && user.username) prefetchCharacter(user.username, user.uuid);
			appState.settings = settings;
			document.documentElement.dataset.mode = settings.ui_mode ?? 'simple';
			if (!wasOnboarded && settings.onboarded) ui.justOnboarded = true;
		} catch {
			/* The main window may be closing. Reopening reloads public account state. */
		}
	});
	const syncPreferences = async () => {
		restoreVisualPreferences();
		try {
			const settings = await getSettings();
			appState.settings = settings;
			document.documentElement.dataset.theme = settings.theme;
			localStorage.setItem('tfl-theme', settings.theme);
			if (settings.theme === 'light' && localStorage.getItem('tfl-surface') === 'oled') {
				localStorage.setItem('tfl-surface', 'obsidian');
				document.documentElement.removeAttribute('data-surface');
			}
			applyQualityVisuals();
		} catch {
			/* launcher closing */
		}
	};
	window.addEventListener('tfl-authority-updated', () => void syncPreferences());
	try {
		const [user, settings] = await perfMeasure('accounts_settings', () =>
			Promise.all([getCurrentUser(), getSettings()])
		);
		appState.currentUser = user;
		if (user?.uuid && user.username) prefetchCharacter(user.username, user.uuid);
		appState.settings = settings;
		if (settings.theme === 'light' || settings.theme === 'dark') {
			document.documentElement.setAttribute('data-theme', settings.theme);
			localStorage.setItem('tfl-theme', settings.theme);
		}
		await startPreferenceAuthority();
		restoreAppearance();
		applyQualityVisuals();
		await perfMeasure('instances', () => refreshInstances());
		// No await a propósito — chequeo/descarga en segundo plano, no
		// debe bloquear el arranque del launcher. El badge (si aparece)
		// lo dispara el store cuando termine, no esto.
		if (settings.auto_updates) void checkAndDownloadUpdate();
	} finally {
		ui.loading = false;
		perfMarkUsable();
	}
}
