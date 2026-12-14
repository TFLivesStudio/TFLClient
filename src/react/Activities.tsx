import { useLayoutEffect, useRef, useState } from 'react';
import { X, Download, Check, RefreshCw, Square, ArrowUpRight } from 'lucide-react';
import { useStore } from 'zustand';
import { serverTasksStore, refreshServerTasks } from '$lib/state/serverTasks';
import { cancelServerTask, retryServerTask, type ServerTask } from '$lib/api/serverTasks';
import { appState } from '$lib/state/state';
import { selectInstance } from '$lib/state/instanceState';
import { modalFocus } from '$lib/visual/modalFocus';
import { tr } from '$lib/i18n/experience';
import './server-dialogs.css';
const active = (task: ServerTask) => ['preparing', 'downloading'].includes(task.status);
const labels = () => ({
	preparing: tr('Resolviendo servidor', 'Resolving server'),
	downloading: tr('Descargando', 'Downloading'),
	ready: tr('Listo', 'Ready'),
	failed: tr('Error de preparación', 'Preparation failed'),
	cancelled: tr('Cancelado', 'Cancelled'),
	interrupted: tr('Interrumpido', 'Interrupted')
});
export function Activities({ onClose }: { onClose: () => void }) {
	const { items, error: serverError } = useStore(serverTasksStore);
	const [error, setError] = useState(''),
		[busy, setBusy] = useState('');
	const dialog = useRef<HTMLElement>(null),
		close = useRef(onClose);
	close.current = onClose;
	useLayoutEffect(() => {
		if (!dialog.current) return;
		const trap = modalFocus(dialog.current, () => close.current());
		return () => trap.destroy();
	}, []);
	async function action(task: ServerTask, cancel = false) {
		setBusy(task.id);
		setError('');
		try {
			await (cancel ? cancelServerTask(task.id) : retryServerTask(task.id));
			await refreshServerTasks();
		} catch (e) {
			setError(String(e));
		} finally {
			setBusy('');
		}
	}
	function open(task: ServerTask) {
		const i = appState.instances.find((i) => i.name === task.instance_name);
		if (i) {
			selectInstance(i);
			onClose();
		}
	}
	return (
		<div className="react-activities-scope">
			<div
				className="activity-scrim"
				role="presentation"
				onClick={(e) => {
					if (e.target === e.currentTarget) onClose();
				}}
			>
				<section
					ref={dialog}
					className="activities"
					role="dialog"
					aria-modal="true"
					aria-label={tr('Actividades', 'Activities')}
					tabIndex={-1}
				>
					<header>
						<div>
							<h2>{tr('Actividades', 'Activities')}</h2>
							<p>
								{tr(
									'Puedes cerrar este panel mientras se prepara tu servidor.',
									'You can close this panel while your server is being prepared.'
								)}
							</p>
						</div>
						<button
							type="button"
							className="vr-control"
							onClick={onClose}
							aria-label={tr('Cerrar', 'Close')}
						>
							<X size={18} />
						</button>
					</header>
					{(error || serverError) && (
						<p className="error" role="alert">
							{error || serverError}
						</p>
					)}
					<div className="task-list">
						{items.length ? (
							items.map((task) => (
								<article key={task.id}>
									<div className="task-heading">
										{task.status === 'ready' ? <Check size={20} /> : <Download size={20} />}
										<div>
											<strong>{task.instance_name}</strong>
											<small>
												{task.server_type} · {task.mc_version}
											</small>
										</div>
										<span role="status">{labels()[task.status]}</span>
									</div>
									{active(task) && (
										<>
											{task.bytes_total ? (
												<progress
													value={task.bytes_current}
													max={task.bytes_total}
													aria-label={tr('Progreso de descarga', 'Download progress')}
												/>
											) : (
												<p className="hint">
													{tr('Esperando datos del proveedor…', 'Waiting for provider data…')}
												</p>
											)}
											<small>
												{(task.bytes_current / 1048576).toFixed(1)} MiB
												{task.bytes_total
													? ' / ' + (task.bytes_total / 1048576).toFixed(1) + ' MiB'
													: ''}
											</small>
										</>
									)}
									{task.error && <p className="error">{task.error}</p>}
									<footer>
										{active(task) ? (
											<button
												type="button"
												className="vr-control"
												disabled={busy === task.id}
												onClick={() => void action(task, true)}
											>
												<Square size={14} />
												{tr('Cancelar preparación', 'Cancel preparation')}
											</button>
										) : (
											task.status !== 'ready' && (
												<button
													type="button"
													className="vr-control"
													disabled={busy === task.id}
													onClick={() => void action(task)}
												>
													<RefreshCw size={14} />
													{tr('Reintentar', 'Retry')}
												</button>
											)
										)}
										<button type="button" className="vr-control" onClick={() => open(task)}>
											<ArrowUpRight size={14} />
											{tr('Ver instancia', 'View instance')}
										</button>
									</footer>
								</article>
							))
						) : (
							<p className="empty">
								{tr(
									'No hay preparaciones de servidor. Las nuevas aparecerán aquí.',
									'No server preparations. New ones will appear here.'
								)}
							</p>
						)}
					</div>
				</section>
			</div>
		</div>
	);
}
