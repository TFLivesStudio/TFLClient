import { useEffect, useRef, useState } from 'react';
import { Plus, RefreshCw, Globe, Trash2, Play } from 'lucide-react';
import type { FavoriteServer, ServerStatus } from '$lib/types/types';
import {
	getFavoriteServers,
	addFavoriteServer,
	removeFavoriteServer,
	pingServer
} from '$lib/api/servers';
import { openSavedServer } from '$lib/state/uiState';
import { tr } from '$lib/i18n/experience';
export function InstanceServers() {
	const [items, setItems] = useState<FavoriteServer[]>([]),
		[statuses, setStatuses] = useState<Record<string, ServerStatus>>({}),
		[adding, setAdding] = useState(false),
		[name, setName] = useState(''),
		[address, setAddress] = useState(''),
		[error, setError] = useState(''),
		[busy, setBusy] = useState(false);
	const generation = useRef(0);
	async function refresh() {
		const token = ++generation.current;
		try {
			const list = await getFavoriteServers();
			if (token !== generation.current) return;
			setItems(list);
			setStatuses({});
			for (let i = 0; i < list.length; i += 4) {
				await Promise.all(
					list.slice(i, i + 4).map(async (s) => {
						try {
							const status = await pingServer(s.address);
							if (token === generation.current) setStatuses((v) => ({ ...v, [s.id]: status }));
						} catch {
							/* Unreachable servers have no live status. */
						}
					})
				);
				if (token !== generation.current) return;
			}
		} catch (e) {
			if (token === generation.current) setError(String(e));
		}
	}
	useEffect(() => {
		void refresh();
		return () => {
			generation.current++;
		};
	}, []);
	async function run(fn: () => Promise<unknown>) {
		if (busy) return;
		setBusy(true);
		setError('');
		try {
			await fn();
			await refresh();
		} catch (e) {
			setError(String(e));
		} finally {
			setBusy(false);
		}
	}
	return (
		<div className="instance-server-list">
			<p className="hint">
				{tr('Servidores favoritos compartidos del launcher.', 'Shared launcher server favorites.')}
			</p>
			{items.map((s) => {
				const status = statuses[s.id];
				return (
					<article className="instance-server-card" key={s.id}>
						{status?.favicon ? <img src={status.favicon} alt="" /> : <Globe size={34} />}
						<div>
							<strong>{s.name}</strong>
							<small>{s.address}</small>
							<p>
								{status?.motd ||
									(status
										? status.online
											? tr('En línea', 'Online')
											: tr('Sin respuesta', 'No response')
										: tr('Consultando…', 'Checking…'))}
							</p>
						</div>
						<span>{status?.online ? status.players_online + ' / ' + status.players_max : '—'}</span>
						<button
							className="vr-control"
							aria-label={tr('Conectar', 'Connect') + ' ' + s.name}
							onClick={() => openSavedServer(s.address)}
						>
							<Play size={15} />
						</button>
						<button
							className="vr-control danger"
							disabled={busy}
							aria-label={tr('Eliminar favorito', 'Remove favorite')}
							onClick={() => void run(() => removeFavoriteServer(s.id))}
						>
							<Trash2 size={14} />
						</button>
					</article>
				);
			})}
			{!items.length && <p>{tr('No hay servidores guardados.', 'No saved servers.')}</p>}
			{adding && (
				<form
					className="instance-panel-actions"
					onSubmit={(e) => {
						e.preventDefault();
						if (!name.trim() || !address.trim()) return;
						void run(async () => {
							await addFavoriteServer(name.trim(), address.trim());
							setAdding(false);
							setName('');
							setAddress('');
						});
					}}
				>
					<input
						required
						placeholder={tr('Nombre', 'Name')}
						value={name}
						onChange={(e) => setName(e.target.value)}
					/>
					<input
						required
						placeholder="play.example.net"
						value={address}
						onChange={(e) => setAddress(e.target.value)}
					/>
					<button className="vr-control primary" disabled={busy} type="submit">
						{tr('Guardar', 'Save')}
					</button>
				</form>
			)}
			<footer>
				<button className="vr-control primary" onClick={() => setAdding((v) => !v)}>
					<Plus size={15} />
					{tr('Añadir servidor', 'Add server')}
				</button>
				<button className="vr-control" disabled={busy} onClick={() => void refresh()}>
					<RefreshCw size={15} />
					{tr('Actualizar', 'Refresh')}
				</button>
			</footer>
			{error && <p role="alert">{error}</p>}
		</div>
	);
}
