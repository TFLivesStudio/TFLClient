import { useEffect, useState } from 'react';
import { ArrowLeft, ChevronRight, Copy, ListTodo, Minus, Search, Square, X } from 'lucide-react';
import { getCurrentWindow } from '@tauri-apps/api/window';
import { useStore } from 'zustand';
import { NotificationTrigger } from './NotificationCenter';
import { i18nState, t } from '$lib/i18n/index';
import { tr } from '$lib/i18n/experience';
import { vr } from '$lib/i18n/refresh';
import { appState } from '$lib/state/state';
import { openModal } from '$lib/state/uiState';
import { serverTasksStore } from '$lib/state/serverTasks';
import { navigate } from '$lib/visual/navigation';
import { instanceDisplayName } from '$lib/selection-identity';
import { AccountMenu } from './AccountMenu';
import { projectState } from '$lib/state/observable';

const titleBar = projectState(() => ({
	account: appState.currentUser,
	selected: appState.selectedInstance,
	locale: i18nState.locale
}));

export function TitleBar({
	notificationsOpen,
	notificationsDisabled,
	onNotifications
}: {
	notificationsOpen: boolean;
	notificationsDisabled: boolean;
	onNotifications: () => void;
}) {
	const { account, selected } = useStore(titleBar, (state) => state.value);
	const pending = useStore(serverTasksStore, (state) =>
		state.items.some((task) => ['preparing', 'downloading'].includes(task.status))
	);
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

	const parent = selected?.server_type ? 'servers' : 'library';
	const shortcut = /Mac/i.test(navigator.platform) ? '⌘ K' : 'Ctrl K';
	const activities = tr('Actividades', 'Activities');
	return (
		<div className="titlebar" data-tauri-drag-region>
			<div className="deck-brand" data-tauri-drag-region>
				<span>
					<b>TFL</b> Client
				</span>
			</div>
			{selected && (
				<div className="window-path">
					<button
						type="button"
						className="titlebar-search"
						onClick={() => navigate(parent)}
						aria-label={tr('Volver a ', 'Back to ') + vr(parent)}
					>
						<ArrowLeft size={15} /> <span>{vr(parent)}</span>
					</button>
					<ChevronRight size={13} />
					<strong title={instanceDisplayName(selected)}>{instanceDisplayName(selected)}</strong>
				</div>
			)}
			<div className="titlebar-drag" data-tauri-drag-region />
			<button
				type="button"
				className="titlebar-search"
				aria-label={vr('focusSearch')}
				onClick={() => window.dispatchEvent(new Event('tfl:command-palette'))}
			>
				<Search size={15} />
				<kbd>{shortcut}</kbd>
			</button>
			<NotificationTrigger
				open={notificationsOpen}
				disabled={notificationsDisabled}
				onClick={onNotifications}
			/>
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
			{account && <AccountMenu account={account} />}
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
