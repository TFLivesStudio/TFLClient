import { useEffect, useState } from 'react';
import { Copy, ListTodo, Minus, Search, Square, X } from 'lucide-react';
import { getCurrentWindow } from '@tauri-apps/api/window';
import { useStore } from 'zustand';
import NotificationCenter from '$lib/components/refresh/NotificationCenter.svelte';
import Tfl from '$lib/icons/Tfl.svelte';
import { i18nState, t } from '$lib/i18n/index.svelte';
import { tr } from '$lib/i18n/experience';
import { vr } from '$lib/i18n/refresh';
import { appState } from '$lib/state/state.svelte';
import { openModal } from '$lib/state/uiState.svelte';
import { serverTasks } from '$lib/state/serverTasks.svelte';
import {
	SIDEBAR_COLLAPSED_WIDTH,
	SIDEBAR_EXPANDED_WIDTH,
	isSidebarEffectiveCollapsed
} from '$lib/state/viewport.svelte';
import { navigation } from '$lib/visual/navigation.svelte';
import { LegacyView } from './LegacyView';
import { projectLegacyState } from './legacy.svelte';

const titleBar = projectLegacyState(() => ({
	location: appState.selectedInstance?.name ?? vr(navigation.section),
	collapsed: isSidebarEffectiveCollapsed(),
	pending: serverTasks.items.some((task) => ['preparing', 'downloading'].includes(task.status)),
	locale: i18nState.locale
}));

export function TitleBar() {
	const { location, collapsed, pending } = useStore(titleBar, (state) => state.value);
	const [maximized, setMaximized] = useState(false);
	const win = getCurrentWindow();

	useEffect(() => {
		const currentWindow = getCurrentWindow();
		let active = true;
		const refresh = async () => {
			const value = await currentWindow.isMaximized().catch(() => false);
			if (active) setMaximized(value);
		};
		void refresh();
		const unlisten = currentWindow.onResized(refresh).catch(() => undefined);
		return () => {
			active = false;
			void unlisten.then((dispose) => dispose?.());
		};
	}, []);

	const shortcut = /Mac/i.test(navigator.platform) ? '⌘ K' : 'Ctrl K';
	const activities = tr('Actividades', 'Activities');
	return (
		<div className="titlebar" data-tauri-drag-region>
			<div
				className={`titlebar-brand${collapsed ? ' collapsed' : ''}`}
				data-tauri-drag-region
				style={{ width: collapsed ? SIDEBAR_COLLAPSED_WIDTH : SIDEBAR_EXPANDED_WIDTH }}
			>
				<LegacyView component={Tfl} props={{ width: 19, height: 19 }} />
				{!collapsed && <span>TFL Client</span>}
			</div>
			<div className="titlebar-drag" data-tauri-drag-region>
				<span className="titlebar-location">{location}</span>
			</div>
			<button
				type="button"
				className="titlebar-search"
				aria-label={vr('focusSearch')}
				onClick={() => window.dispatchEvent(new Event('tfl:command-palette'))}
			>
				<Search size={15} />
				<kbd>{shortcut}</kbd>
			</button>
			<LegacyView component={NotificationCenter} props={{}} />
			<button
				type="button"
				className="titlebar-search"
				aria-label={activities}
				title={activities}
				onClick={() => openModal('activities')}
			>
				<ListTodo size={17} />
				{pending && (
					<span
						className="tfl-task-indicator"
						aria-label={tr('Tareas en curso', 'Tasks in progress')}
					>
						●
					</span>
				)}
			</button>
			<div className="titlebar-controls">
				<button
					type="button"
					className="titlebar-btn"
					aria-label={t('titleBar.minimize')}
					onClick={() => void win.minimize()}
				>
					<Minus size={14} />
				</button>
				<button
					type="button"
					className="titlebar-btn"
					aria-label={maximized ? t('titleBar.restore') : t('titleBar.maximize')}
					onClick={() => void win.toggleMaximize()}
				>
					{maximized ? <Copy size={13} /> : <Square size={12} />}
				</button>
				<button
					type="button"
					className="titlebar-btn titlebar-btn-close"
					aria-label={t('settings.close')}
					onClick={() => void win.close()}
				>
					<X size={15} />
				</button>
			</div>
		</div>
	);
}
