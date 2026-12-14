import { useEffect, useRef } from 'react';
import { useStore } from 'zustand';
import { Bell, CheckCircle2, AlertCircle, Info, X, Download, Trash2, ListTodo } from 'lucide-react';
import { notifications } from '$lib/visual/notifications';
import { downloadTasks } from '$lib/state/downloadState';
import { updateState } from '$lib/state/updateState';
import { isBadgeVisible } from '$lib/state/updateMachine';
import { serverTasksStore } from '$lib/state/serverTasks';
import { openModal } from '$lib/state/uiState';
import { vr } from '$lib/i18n/refresh';
import { tr } from '$lib/i18n/experience';
import { i18nState } from '$lib/i18n/index';
import { projectState } from '$lib/state/observable';
import { DownloadProgressBar, taskLabel } from './DownloadProgressBar';
import { UpdateBadge } from './UpdateBadge';
import './notifications.css';

const state = projectState(() => ({
	items: notifications.items.map((n) => ({ ...n })),
	tasks: Object.values(downloadTasks)
		.filter((task) => !task.failed)
		.map((task) => ({ ...task })),
	updateVisible:
		isBadgeVisible(updateState, updateState.dismissed) ||
		['downloading', 'installing'].includes(updateState.phase),
	updateRunning: ['downloading', 'installing'].includes(updateState.phase),
	locale: i18nState.locale
}));
const runningServer = (status: string) => status === 'preparing' || status === 'downloading';

export function NotificationTrigger({
	open,
	onClick,
	disabled = false
}: {
	open: boolean;
	onClick: () => void;
	disabled?: boolean;
}) {
	const { items, tasks, updateVisible, updateRunning } = useStore(state, (s) => s.value);
	const serverCount = useStore(
		serverTasksStore,
		(s) => s.items.filter((t) => runningServer(t.status)).length
	);
	const active = tasks.length + serverCount + Number(updateRunning);
	const unread = items.filter((n) => !n.read).length;
	const count = unread + Number(updateVisible && !updateRunning);
	const label =
		vr('notifications') +
		' · ' +
		tr('En curso', 'In progress') +
		': ' +
		active +
		' · ' +
		tr('Sin leer', 'Unread') +
		': ' +
		count;
	return (
		<>
			<button
				type="button"
				id="notification-trigger"
				className="notice-trigger activity-trigger"
				data-open={open || undefined}
				aria-label={label}
				title={label}
				aria-expanded={open}
				aria-controls={open ? 'notification-workspace' : undefined}
				disabled={disabled}
				onClick={onClick}
			>
				{active > 0 ? <Download size={17} /> : <Bell size={17} />}
				{active > 0 && <span className="activity-count">{active}</span>}
				{count > 0 && <span className="notice-dot">{count > 99 ? '99+' : count}</span>}
			</button>
			<span className="activity-screen-reader" role="status" aria-live="polite">
				{label}
			</span>
		</>
	);
}

export function NotificationCenter({ onClose }: { onClose: () => void }) {
	const { items, tasks, updateVisible, updateRunning, locale } = useStore(state, (s) => s.value);
	const servers = useStore(serverTasksStore, (s) => s.items);
	const activeServers = servers.filter((t) => runningServer(t.status));
	const active = tasks.length + activeServers.length + Number(updateRunning);
	const heading = useRef<HTMLHeadingElement>(null);
	useEffect(() => {
		heading.current?.focus();
	}, []);
	useEffect(() => {
		for (const notice of notifications.items) if (!notice.read) notice.read = true;
	}, [items]);
	return (
		<section
			id="notification-workspace"
			className="activity-workspace"
			aria-labelledby="activity-heading"
		>
			<header className="activity-heading">
				<div>
					<h1 ref={heading} tabIndex={-1} id="activity-heading">
						{vr('notifications')}
					</h1>
					<p>
						{tr('Descargas, actualizaciones y avisos.', 'Downloads, updates and notifications.')}
					</p>
				</div>
				<button
					type="button"
					className="vr-control activity-back"
					onClick={onClose}
					aria-label={tr('Cerrar', 'Close')}
				>
					<X size={18} />
				</button>
			</header>
			<div className="activity-columns">
				<section
					className="activity-section activity-live"
					aria-label={tr('En curso', 'In progress')}
				>
					<header>
						<div>
							<Download size={18} />
							<h2>{tr('En curso', 'In progress')}</h2>
							<span className="activity-number">{active}</span>
						</div>
					</header>
					<div className="activity-live-list">
						<DownloadProgressBar />
						{updateVisible && updateRunning && <UpdateBadge />}
						{activeServers.map((task) => {
							const total = task.bytes_total ?? 0,
								pct =
									total > 0
										? Math.min(100, Math.max(0, Math.floor((task.bytes_current / total) * 100)))
										: undefined;
							return (
								<article className="activity-server" key={task.id}>
									<div className="activity-server-title">
										<ListTodo size={16} />
										<strong>{task.instance_name}</strong>
										{pct !== undefined && <span>{pct}%</span>}
									</div>
									<p>
										{task.server_type} · {task.mc_version} ·{' '}
										{tr('Preparación de servidor', 'Server preparation')}
									</p>
									<progress
										aria-label={task.instance_name}
										value={total > 0 ? Math.min(task.bytes_current, total) : undefined}
										max={total || 1}
									/>
									<button
										type="button"
										className="vr-control"
										onClick={() => openModal('activities')}
									>
										{tr('Administrar tarea', 'Manage task')}
									</button>
								</article>
							);
						})}
						{!active && (
							<div className="activity-empty">
								<CheckCircle2 size={24} />
								<strong>{tr('Todo al día', 'All caught up')}</strong>
								<p>{tr('No hay descargas en ejecución.', 'No downloads in progress.')}</p>
							</div>
						)}
					</div>
				</section>
				<section
					className="activity-section activity-history"
					aria-label={tr('Historial', 'History')}
				>
					<header>
						<div>
							<Bell size={18} />
							<h2>{tr('Historial', 'History')}</h2>
							<span className="activity-number">{items.length}</span>
						</div>
						{items.length > 0 && (
							<button
								className="vr-control activity-clear"
								type="button"
								onClick={() => {
									notifications.items = [];
								}}
							>
								<Trash2 size={14} />
								{vr('clear')}
							</button>
						)}
					</header>
					<div className="activity-history-list">
						{updateVisible && !updateRunning && <UpdateBadge />}
						{items.map((notice) => (
							<article key={notice.id} className="activity-notice" data-kind={notice.kind}>
								<span className="activity-notice-icon">
									{notice.kind === 'success' ? (
										<CheckCircle2 size={19} />
									) : notice.kind === 'error' ? (
										<AlertCircle size={19} />
									) : (
										<Info size={19} />
									)}
								</span>
								<div>
									<strong>{vr(notice.title)}</strong>
									<p>{notice.title === 'finished' ? taskLabel(notice.message) : notice.message}</p>
									<time dateTime={new Date(notice.time).toISOString()}>
										{new Date(notice.time).toLocaleString(locale, {
											dateStyle: 'short',
											timeStyle: 'short'
										})}
									</time>
								</div>
							</article>
						))}
						{!items.length && !(updateVisible && !updateRunning) && (
							<div className="activity-empty">
								<Bell size={24} />
								<strong>{vr('noNotifications')}</strong>
								<p>{vr('noNotificationsHint')}</p>
							</div>
						)}
					</div>
					<footer>{vr('notificationsRetention')}</footer>
				</section>
			</div>
		</section>
	);
}
