import { useEffect, useLayoutEffect, useRef, useState } from 'react';
import { Loader2, Star, Trash2, Play, Pencil } from 'lucide-react';
import { connectionIntent } from '$lib/state/uiState';
import { modalFocus } from '$lib/visual/modalFocus';
import {
	getAvailableVersions,
	createInstance,
	launchInstance,
	getFavoriteServers,
	addFavoriteServer,
	updateFavoriteServer,
	removeFavoriteServer,
	pingServer
} from '$lib/api';
import type {
	InstanceData,
	MinecraftUser,
	MinecraftVersion,
	FavoriteServer,
	ServerStatus
} from '$lib/types/types';
import { t } from '$lib/i18n/index';
import { tr } from '$lib/i18n/experience';
import './join-server.css';

type Props = {
	instances: InstanceData[];
	currentUser: MinecraftUser | null;
	onClose: () => void;
	onLaunched: () => void | Promise<void>;
};
function supportsQuickPlay(version: string) {
	const [major, minor = 0, patch = 0] = version.split('.').map(Number);
	return major !== 1 || minor > 20 || (minor === 20 && patch >= 2);
}
export default function JoinServer({ instances, currentUser, onClose, onLaunched }: Props) {
	const joinable = instances.filter((i) => !i.server_type);
	const [mode, setMode] = useState<'existing' | 'quick'>(() =>
		joinable.length ? 'existing' : 'quick'
	);
	const [address, setAddress] = useState(() => connectionIntent.address);
	const [instance, setInstance] = useState(() => joinable[0]?.name ?? '');
	const [versions, setVersions] = useState<MinecraftVersion[]>([]);
	const [version, setVersion] = useState('');
	const [loading, setLoading] = useState(true);
	const [joining, setJoining] = useState(false);
	const [error, setError] = useState<string | null>(null);
	const [favorites, setFavorites] = useState<FavoriteServer[]>([]);
	const [statuses, setStatuses] = useState<Record<string, ServerStatus | 'loading'>>({});
	const [saving, setSaving] = useState(false);
	const [favoriteName, setFavoriteName] = useState('');
	const [favoriteError, setFavoriteError] = useState<string | null>(null);
	const [editing, setEditing] = useState<string | null>(null);
	const [favoriteBusy, setFavoriteBusy] = useState(false);
	const dialog = useRef<HTMLDivElement>(null);
	const busy = useRef(false),
		favoritePending = useRef(false),
		alive = useRef(false);
	const close = useRef(onClose);
	close.current = onClose;
	const sequence = useRef(new Map<string, number>());
	const blocked = !currentUser;
	const selected = mode === 'existing' ? joinable.find((i) => i.name === instance) : undefined;
	const targetVersion = mode === 'existing' ? selected?.mc_version : version;
	const alreadyFavorite = favorites.some(
		(f) => f.address.toLowerCase() === address.trim().toLowerCase()
	);
	useLayoutEffect(() => {
		if (!dialog.current) return;
		const trap = modalFocus(dialog.current, () => {
			if (!busy.current && !favoritePending.current) close.current();
		});
		return () => trap.destroy();
	}, []);
	useEffect(() => {
		if (!joinable.some((i) => i.name === instance)) setInstance(joinable[0]?.name ?? '');
	}, [instances, instance]);
	async function refreshStatus(fav: FavoriteServer) {
		const id = (sequence.current.get(fav.id) ?? 0) + 1;
		sequence.current.set(fav.id, id);
		setStatuses((s) => ({ ...s, [fav.id]: 'loading' }));
		let result: ServerStatus;
		try {
			result = await pingServer(fav.address);
		} catch {
			result = {
				online: false,
				motd: null,
				players_online: null,
				players_max: null,
				version: null,
				latency_ms: null
			};
		}
		if (alive.current && sequence.current.get(fav.id) === id)
			setStatuses((s) => ({ ...s, [fav.id]: result }));
	}
	useEffect(() => {
		alive.current = true;
		let active = true;
		void getAvailableVersions()
			.then((v) => {
				if (!active) return;
				const release = v.filter((x) => x.type === 'release');
				setVersions(release);
				setVersion(release[0]?.id ?? '');
			})
			.catch((e) => {
				if (active) setError(String(e));
			})
			.finally(() => {
				if (active) setLoading(false);
			});
		void getFavoriteServers()
			.then((f) => {
				if (active) {
					setFavorites(f);
					f.forEach((v) => void refreshStatus(v));
				}
			})
			.catch((e) => {
				if (active) setFavoriteError(String(e));
			});
		return () => {
			active = false;
			alive.current = false;
			sequence.current.clear();
		};
	}, []);
	async function saveFavorite() {
		if (!address.trim() || favoritePending.current) return;
		favoritePending.current = true;
		setFavoriteBusy(true);
		setFavoriteError(null);
		try {
			const added = editing
				? await updateFavoriteServer(editing, favoriteName, address.trim())
				: await addFavoriteServer(favoriteName, address.trim());
			if (!alive.current) return;
			setFavorites((f) =>
				editing ? f.map((v) => (v.id === added.id ? added : v)) : [...f, added]
			);
			setSaving(false);
			setEditing(null);
			setFavoriteName('');
			void refreshStatus(added);
		} catch (e) {
			if (alive.current) setFavoriteError(String(e));
		} finally {
			favoritePending.current = false;
			if (alive.current) setFavoriteBusy(false);
		}
	}
	async function removeFavorite(fav: FavoriteServer) {
		if (favoritePending.current) return;
		favoritePending.current = true;
		setFavoriteBusy(true);
		setFavoriteError(null);
		try {
			await removeFavoriteServer(fav.id);
			if (!alive.current) return;
			sequence.current.delete(fav.id);
			setFavorites((f) => f.filter((v) => v.id !== fav.id));
			if (editing === fav.id) {
				setEditing(null);
				setSaving(false);
			}
		} catch (e) {
			if (alive.current) setFavoriteError(String(e));
		} finally {
			favoritePending.current = false;
			if (alive.current) setFavoriteBusy(false);
		}
	}
	async function join(target = address) {
		const trimmed = target.trim();
		if (
			!trimmed ||
			blocked ||
			busy.current ||
			favoritePending.current ||
			(mode === 'existing' ? !selected : !version)
		)
			return;
		busy.current = true;
		setJoining(true);
		setError(null);
		try {
			if (mode === 'existing' && selected) await launchInstance(selected.name, trimmed);
			else {
				const existing = instances.find(
					(i) => i.loader === 'vanilla' && i.mc_version === version && !i.server_type
				);
				const name =
					existing?.name ??
					(await createInstance('Quick Join ' + version, version, 'vanilla')).name;
				await launchInstance(name, trimmed);
			}
			await onLaunched();
		} catch (e) {
			if (alive.current) setError(String(e));
		} finally {
			busy.current = false;
			if (alive.current) setJoining(false);
		}
	}
	const disabled = joining || favoriteBusy;
	return (
		<div className="react-join-server">
			<div
				className="overlay"
				role="presentation"
				onClick={(e) => {
					if (e.target === e.currentTarget && !disabled) onClose();
				}}
			>
				<div
					ref={dialog}
					className="modal"
					role="dialog"
					aria-modal="true"
					aria-label={t('joinServer.title')}
					tabIndex={-1}
				>
					<h2>{t('joinServer.title')}</h2>
					{blocked ? (
						<p className="error">{t('joinServer.crackedBlocked')}</p>
					) : (
						<>
							{favorites.length > 0 && (
								<>
									<span className="fav-label">{t('joinServer.favorites')}</span>
									<div className="fav-list">
										{favorites.map((fav) => {
											const st = statuses[fav.id],
												waiting = st === undefined || st === 'loading',
												online = !waiting && st.online;
											return (
												<div className="fav-row" key={fav.id}>
													<button
														type="button"
														className="fav-main"
														disabled={disabled}
														onClick={() => setAddress(fav.address)}
													>
														<span
															className={'dot' + (online ? ' online' : waiting ? ' loading' : '')}
														/>
														<span className="fav-text">
															<span className="fav-name">{fav.name}</span>
															<span className="fav-sub">
																{waiting
																	? fav.address
																	: online
																		? (st.motd ?? fav.address)
																		: t('joinServer.offline') + ' · ' + fav.address}
															</span>
														</span>
														{online && (
															<span className="fav-meta">
																{st.players_online !== null && (
																	<>
																		{st.players_online}
																		{st.players_max !== null && '/' + st.players_max}
																	</>
																)}
																{st.latency_ms !== null && <small>{st.latency_ms} ms</small>}
															</span>
														)}
													</button>
													<button
														type="button"
														className="fav-icon"
														disabled={disabled || (mode === 'existing' ? !selected : !version)}
														title={t('joinServer.join')}
														aria-label={t('joinServer.join')}
														onClick={() => {
															setAddress(fav.address);
															void join(fav.address);
														}}
													>
														<Play size={13} />
													</button>
													<button
														type="button"
														className="fav-icon"
														disabled={disabled}
														aria-label={tr('Editar favorito', 'Edit favorite')}
														title={tr('Editar favorito', 'Edit favorite')}
														onClick={() => {
															setAddress(fav.address);
															setFavoriteName(fav.name);
															setEditing(fav.id);
															setSaving(true);
															setFavoriteError(null);
														}}
													>
														<Pencil size={13} />
													</button>
													<button
														type="button"
														className="fav-icon danger"
														disabled={disabled}
														title={t('joinServer.removeFavorite')}
														aria-label={t('joinServer.removeFavorite')}
														onClick={() => void removeFavorite(fav)}
													>
														<Trash2 size={13} />
													</button>
												</div>
											);
										})}
									</div>
								</>
							)}
							<label htmlFor="join-address">{t('joinServer.addressLabel')}</label>
							<div className="address-row">
								<input
									id="join-address"
									value={address}
									onChange={(e) => setAddress(e.currentTarget.value)}
									placeholder={t('joinServer.addressPlaceholder')}
									autoComplete="off"
									disabled={disabled}
								/>
								<button
									type="button"
									className="star-btn"
									data-pixel-control
									disabled={disabled || !address.trim() || alreadyFavorite}
									title={
										alreadyFavorite ? t('joinServer.alreadyFavorite') : t('joinServer.saveFavorite')
									}
									aria-label={t('joinServer.saveFavorite')}
									onClick={() => {
										setEditing(null);
										setFavoriteName('');
										setSaving(!saving);
									}}
								>
									<Star size={15} fill={alreadyFavorite ? 'currentColor' : 'none'} />
								</button>
							</div>
							{saving && (editing || !alreadyFavorite) && (
								<div className="address-row">
									<input
										value={favoriteName}
										onChange={(e) => setFavoriteName(e.currentTarget.value)}
										placeholder={t('joinServer.favoriteNamePlaceholder')}
										maxLength={40}
										disabled={disabled}
										onKeyDown={(e) => {
											if (e.key === 'Enter') void saveFavorite();
										}}
									/>
									<button
										type="button"
										data-pixel-control
										className="btn"
										disabled={disabled || !address.trim()}
										onClick={() => void saveFavorite()}
									>
										{editing
											? tr('Actualizar favorito', 'Update favorite')
											: t('joinServer.saveFavoriteConfirm')}
									</button>
									{editing && (
										<button
											type="button"
											className="btn"
											disabled={disabled}
											onClick={() => {
												setEditing(null);
												setSaving(false);
												setFavoriteError(null);
											}}
										>
											{t('common.cancel')}
										</button>
									)}
								</div>
							)}
							{favoriteError && (
								<p className="error" role="alert">
									{favoriteError}
								</p>
							)}
							<div className="mode-tabs">
								<button
									type="button"
									data-pixel-control
									className={'mode-tab' + (mode === 'existing' ? ' active' : '')}
									aria-pressed={mode === 'existing'}
									disabled={disabled || !joinable.length}
									onClick={() => setMode('existing')}
								>
									{t('joinServer.modeExisting')}
								</button>
								<button
									type="button"
									data-pixel-control
									className={'mode-tab' + (mode === 'quick' ? ' active' : '')}
									aria-pressed={mode === 'quick'}
									disabled={disabled}
									onClick={() => setMode('quick')}
								>
									{t('joinServer.modeQuick')}
								</button>
							</div>
							{mode === 'existing' ? (
								joinable.length ? (
									<select
										value={instance}
										onChange={(e) => setInstance(e.currentTarget.value)}
										disabled={disabled}
										aria-label={t('joinServer.modeExisting')}
									>
										{joinable.map((i) => (
											<option key={i.uuid} value={i.name}>
												{i.name} · {i.mc_version}
											</option>
										))}
									</select>
								) : (
									<p className="hint">{t('joinServer.noInstances')}</p>
								)
							) : loading ? (
								<div className="loading" role="status">
									<Loader2 size={16} className="spin" />
									{t('createInstance.loadingVersions')}
								</div>
							) : (
								<>
									<select
										value={version}
										onChange={(e) => setVersion(e.currentTarget.value)}
										disabled={disabled}
										aria-label={t('joinServer.modeQuick')}
									>
										{versions.map((v) => (
											<option key={v.id} value={v.id}>
												{v.id}
											</option>
										))}
									</select>
									<p className="hint">{t('joinServer.quickHint')}</p>
								</>
							)}
							{targetVersion && !supportsQuickPlay(targetVersion) && (
								<p className="hint warn">{t('joinServer.quickPlayUnsupported')}</p>
							)}
							{error && (
								<p className="error" role="alert">
									{error}
								</p>
							)}
						</>
					)}
					<div className="actions">
						<button
							type="button"
							data-pixel-control
							className="btn"
							disabled={disabled}
							onClick={onClose}
						>
							{t('common.cancel')}
						</button>
						{!blocked && (
							<button
								type="button"
								data-pixel-control="primary"
								className="btn primary"
								disabled={
									disabled || !address.trim() || (mode === 'existing' ? !selected : !version)
								}
								onClick={() => void join()}
							>
								{joining && <Loader2 size={16} className="spin" />}
								{joining ? t('joinServer.joining') : t('joinServer.join')}
							</button>
						)}
					</div>
				</div>
			</div>
		</div>
	);
}
