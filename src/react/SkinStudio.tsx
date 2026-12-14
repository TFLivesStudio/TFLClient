import { useEffect, useLayoutEffect, useMemo, useRef, useState, type CSSProperties } from 'react';
import { useStore } from 'zustand';
import { X, Upload, RotateCcw, Loader2, Ban, Plus, Check, UserRound } from 'lucide-react';
import {
	getMojangProfile,
	setSkinFromFile,
	resetSkin,
	setActiveCape,
	hideCape,
	pickImageFile
} from '$lib/api';
import { appState } from '$lib/state/state';
import {
	fallbackSkin,
	peekCharacterProfile,
	characterProfile,
	type PlayerSkin
} from '$lib/visual/offlineSkin';
import { vr } from '$lib/i18n/refresh';
import { tr } from '$lib/i18n/experience';
import { t, i18nState } from '$lib/i18n/index';
import { modalFocus } from '$lib/visual/modalFocus';
import type { MojangProfile } from '$lib/types/types';
import { CharacterViewer } from './CharacterViewer';
import { StudioAccounts } from './StudioAccounts';
import { projectState } from '$lib/state/observable';
import './skin-studio.css';

const accountState = projectState(() => ({ user: appState.currentUser, locale: i18nState.locale }));
type Preview = PlayerSkin & { name: string };
type Tab = 'skin' | 'cape' | 'accounts';

function Miniature({
	skin,
	back = false,
	capeUrl
}: {
	skin: PlayerSkin;
	back?: boolean;
	capeUrl?: string;
}) {
	return (
		<span
			className={'miniature' + (back ? ' back' : '') + (skin.model === 'slim' ? ' slim' : '')}
			style={{ '--atlas': 'url(' + JSON.stringify(skin.url) + ')' } as CSSProperties}
			aria-hidden="true"
		>
			{['head', 'body', 'arm left', 'arm right', 'leg left', 'leg right'].map((part) => (
				<i key={part} className={part} />
			))}
			{capeUrl && (
				<i className="cape" style={{ backgroundImage: 'url(' + JSON.stringify(capeUrl) + ')' }} />
			)}
		</span>
	);
}

export default function SkinStudio({
	onClose,
	workspace = false
}: {
	onClose: () => void;
	workspace?: boolean;
}) {
	const { user } = useStore(accountState, (s) => s.value);
	const accountKey = user ? [user.uuid, user.username, user.user_type].join('|') : '';
	const fallback = useMemo(() => fallbackSkin(user?.username ?? ''), [user?.username]);
	const [profile, setProfile] = useState<MojangProfile | null>(() =>
		user ? peekCharacterProfile(user.uuid) : null
	);
	const [profileOwner, setProfileOwner] = useState(user?.uuid);
	const cachedProfile = user ? peekCharacterProfile(user.uuid) : null;
	const [editableUuid, setEditableUuid] = useState<string | null>(null);
	const [loading, setLoading] = useState(true);
	const [error, setError] = useState('');
	const [busy, setBusy] = useState(false);
	const [tab, setTab] = useState<Tab>('skin');
	const [selectedModel, setSelectedModel] = useState<PlayerSkin['model'] | null>(null);
	const [selectedCape, setSelectedCape] = useState<string | null | undefined>();
	const [brokenUrl, setBrokenUrl] = useState('');
	const [local, setLocal] = useState<Preview | null>(null);
	const [showLocal, setShowLocal] = useState(false);
	const [dragging, setDragging] = useState(false);
	const fileInput = useRef<HTMLInputElement>(null);
	const dialog = useRef<HTMLDivElement>(null);
	const close = useRef(onClose);
	close.current = onClose;
	const revision = useRef(0);
	const accountRef = useRef(accountKey);
	accountRef.current = accountKey;
	const canEdit = !!editableUuid && editableUuid === user?.uuid;
	const visibleProfile = profileOwner === user?.uuid ? (profile ?? cachedProfile) : cachedProfile;
	const activeSkin = visibleProfile?.skins.find((s) => s.state === 'ACTIVE');
	const activeCape = visibleProfile?.capes.find((c) => c.state === 'ACTIVE');
	const current: PlayerSkin = activeSkin
		? { url: activeSkin.url, model: activeSkin.variant === 'SLIM' ? 'slim' : 'default' }
		: fallback;
	const preview = showLocal && local ? local : current;
	const texture = brokenUrl === preview.url ? fallback : preview;
	const model = selectedModel ?? texture.model;
	const cape =
		selectedCape === undefined
			? activeCape
			: visibleProfile?.capes.find((c) => c.id === selectedCape);
	const capeChanged = cape?.id !== activeCape?.id;

	function restorePreview() {
		setSelectedModel(null);
		setSelectedCape(undefined);
		setShowLocal(false);
		setError('');
	}
	async function load(authorize = false) {
		const account = user;
		const sequence = ++revision.current;
		const key = accountKey;
		const valid = () => sequence === revision.current && key === accountRef.current;
		setError('');
		setLoading(!!account && (authorize || !peekCharacterProfile(account.uuid)));
		if (!account) return;
		try {
			const owned = authorize && account.user_type === 'Microsoft';
			const result = owned
				? await getMojangProfile()
				: await characterProfile(account.username, account.uuid);
			if (!valid()) return;
			setProfileOwner(account.uuid);
			setProfile(result);
			if (owned) setEditableUuid(account.uuid);
			setSelectedCape(undefined);
			setBrokenUrl('');
		} catch (e) {
			if (valid()) setError(String(e));
		} finally {
			if (valid()) setLoading(false);
		}
	}
	useEffect(() => {
		setEditableUuid(null);
		setProfile(user ? peekCharacterProfile(user.uuid) : null);
		setProfileOwner(user?.uuid);
		setLocal(null);
		setBusy(false);
		restorePreview();
		setBrokenUrl('');
		if (!user) setTab('accounts');
		void load();
		return () => {
			revision.current++;
		};
	}, [accountKey]);
	useLayoutEffect(() => {
		if (workspace || !dialog.current) return;
		const trap = modalFocus(dialog.current, () => close.current());
		return () => trap.destroy();
	}, [workspace]);
	async function previewPng(file?: File) {
		if (!file || busy || loading) return;
		const sequence = revision.current;
		const key = accountKey;
		const valid = () => sequence === revision.current && key === accountRef.current;
		setBusy(true);
		setError('');
		try {
			if (file.size > 1024 * 1024 || !/\.png$/i.test(file.name)) throw new Error();
			const header = new DataView(await file.slice(0, 24).arrayBuffer());
			if (
				header.getUint32(0) !== 0x89504e47 ||
				header.getUint32(4) !== 0x0d0a1a0a ||
				header.getUint32(12) !== 0x49484452 ||
				header.getUint32(16) !== 64 ||
				![32, 64].includes(header.getUint32(20))
			)
				throw new Error();
			const reader = new FileReader();
			const url = await new Promise<string>((resolve, reject) => {
				reader.onload = () => resolve(String(reader.result));
				reader.onerror = reject;
				reader.readAsDataURL(file.slice(0, file.size, 'image/png'));
			});
			const image = new Image();
			image.src = url;
			await image.decode();
			if (!valid()) return;
			setLocal({ url, name: file.name, model: image.naturalHeight === 32 ? 'default' : model });
			setSelectedModel(null);
			setShowLocal(true);
			setBrokenUrl('');
		} catch {
			if (valid())
				setError(
					tr(
						'Elige una skin PNG de 64 × 64 o 64 × 32, de hasta 1 MB.',
						'Choose a 64 × 64 or 64 × 32 PNG skin, up to 1 MB.'
					)
				);
		} finally {
			if (valid()) setBusy(false);
		}
	}
	async function apply(kind: 'upload' | 'reset' | 'cape') {
		if (!canEdit || busy || loading) return;
		const uuid = editableUuid;
		const sequence = revision.current;
		const key = accountKey;
		const valid = () => accountRef.current === key && appState.currentUser?.uuid === uuid;
		setBusy(true);
		setError('');
		try {
			if (kind === 'upload') {
				const path = await pickImageFile();
				if (!path || !valid() || sequence !== revision.current) return;
				await setSkinFromFile(path, model === 'slim' ? 'slim' : 'classic');
			} else if (kind === 'reset') await resetSkin();
			else if (cape) await setActiveCape(cape.id);
			else await hideCape();
			if (valid() && sequence === revision.current) {
				if (kind !== 'cape') restorePreview();
				await load(true);
			}
			window.dispatchEvent(new Event('tfl:skin-changed'));
		} catch (e) {
			if (valid()) setError(String(e));
		} finally {
			if (valid()) setBusy(false);
		}
	}
	const disabled = busy || loading;
	const body = (
		<>
			<div className="studio-head">
				<div className="switcher" role="group" aria-label={vr('studio')}>
					<button
						type="button"
						aria-pressed={tab === 'skin'}
						disabled={busy || !user}
						onClick={() => setTab('skin')}
					>
						Skins
					</button>
					<button
						type="button"
						aria-pressed={tab === 'cape'}
						disabled={busy || !user}
						onClick={() => setTab('cape')}
					>
						{tr('Capas', 'Capes')}
					</button>
					<button
						type="button"
						aria-pressed={tab === 'accounts'}
						disabled={busy}
						onClick={() => setTab('accounts')}
					>
						<UserRound size={14} />
						{tr('Cuentas', 'Accounts')}
					</button>
				</div>
				<div className="studio-heading">
					<h2>
						{tab === 'skin'
							? tr('Mis skins', 'My skins')
							: tab === 'cape'
								? tr('Mis capas', 'My capes')
								: vr('account')}
					</h2>
					{!workspace && (
						<button
							className="tool"
							type="button"
							onClick={onClose}
							aria-label={t('settings.close')}
						>
							<X size={16} />
						</button>
					)}
				</div>
			</div>
			<div className="studio-body">
				<div className="look">
					<div className="stage">
						<h3>
							{showLocal ? tr('Vista previa', 'Preview') : tr('Mi apariencia', 'My current look')}
						</h3>
						{user && (visibleProfile || showLocal) ? (
							<CharacterViewer
								key={user.uuid}
								width={260}
								height={258}
								zoom={0.87}
								fit="studio"
								skinUrl={texture.url}
								model={model}
								capeUrl={cape?.url ?? null}
								backView={tab === 'cape'}
								onSkinError={() => setBrokenUrl(preview.url)}
							/>
						) : user ? (
							<div className="character-loading-space" aria-busy="true" />
						) : (
							<UserRound size={64} strokeWidth={1} />
						)}
						{disabled && !visibleProfile && (
							<div className="loading">
								<Loader2 size={22} className="spin" />
							</div>
						)}
					</div>
					<div className="look-actions">
						{tab === 'skin' && user && (
							<div className="switcher model" role="group" aria-label={tr('Modelo', 'Model')}>
								<button
									type="button"
									title={t('skinManager.variantSlim')}
									aria-pressed={model === 'slim'}
									disabled={disabled}
									onClick={() => setSelectedModel('slim')}
								>
									Slim
								</button>
								<button
									type="button"
									title={t('skinManager.variantClassic')}
									aria-pressed={model === 'default'}
									disabled={disabled}
									onClick={() => setSelectedModel('default')}
								>
									{tr('Ancho', 'Wide')}
								</button>
							</div>
						)}
						{brokenUrl === preview.url && <p className="error">{t('skinManager.skinLoadError')}</p>}
						{showLocal && tab === 'skin' && (
							<p>
								{tr(
									'Vista previa local. La imagen se descarta al salir del estudio.',
									'Local preview. The image is discarded when you leave the studio.'
								)}
							</p>
						)}
						{error && (
							<p className="error" role="alert">
								{error}
							</p>
						)}
						<div className="look-footer">
							{tab !== 'accounts' && user?.user_type === 'Microsoft' && !canEdit ? (
								<button
									className="tool primary"
									type="button"
									disabled={disabled}
									onClick={() => void load(true)}
								>
									{tr('Administrar skin y capa oficiales', 'Manage official skin and cape')}
								</button>
							) : tab === 'skin' && canEdit ? (
								<>
									<button
										className="tool"
										type="button"
										disabled={disabled}
										onClick={() => void apply('reset')}
									>
										<RotateCcw size={14} />
										{t('skinManager.resetSkin')}
									</button>
									<button
										className="tool primary"
										type="button"
										disabled={disabled}
										onClick={() => void apply('upload')}
									>
										<Upload size={14} />
										{tr('Elegir archivo y subir skin', 'Choose file and upload skin')}
									</button>
								</>
							) : tab === 'cape' && canEdit ? (
								<button
									className="tool primary"
									type="button"
									disabled={disabled || !capeChanged}
									onClick={() => void apply('cape')}
								>
									<Check size={15} />
									{tr('Aplicar cambios', 'Apply changes')}
								</button>
							) : tab !== 'accounts' && user ? (
								<button
									className="tool"
									type="button"
									disabled={disabled || (!showLocal && model === current.model && !capeChanged)}
									onClick={restorePreview}
								>
									<RotateCcw size={14} />
									{tr('Restaurar vista', 'Reset preview')}
								</button>
							) : null}
						</div>
					</div>
				</div>
				<div className="wardrobe">
					{tab === 'accounts' || !user ? (
						<StudioAccounts current={user?.uuid} onChange={() => setTab('skin')} />
					) : tab === 'skin' ? (
						<>
							<input
								type="file"
								accept="image/png,.png"
								hidden
								ref={fileInput}
								onChange={(e) => {
									void previewPng(e.currentTarget.files?.[0]);
									e.currentTarget.value = '';
								}}
							/>
							<div className="inventory">
								<button
									type="button"
									className={'item add' + (dragging ? ' dragging' : '')}
									disabled={disabled}
									onClick={() => fileInput.current?.click()}
									onDragOver={(e) => {
										e.preventDefault();
										setDragging(true);
									}}
									onDragLeave={() => setDragging(false)}
									onDrop={(e) => {
										e.preventDefault();
										setDragging(false);
										void previewPng(e.dataTransfer.files[0]);
									}}
								>
									<span className="plus">
										<Plus size={22} />
									</span>
									<span>{tr('Probar un PNG', 'Preview a PNG')}</span>
								</button>
								<button
									type="button"
									className="item"
									aria-pressed={!showLocal}
									disabled={disabled}
									onClick={() => {
										setShowLocal(false);
										setSelectedModel(null);
									}}
								>
									{visibleProfile && (
										<Miniature skin={brokenUrl === current.url ? fallback : current} />
									)}
									<span>{user.username}</span>
								</button>
								{local && (
									<button
										type="button"
										className="item"
										aria-pressed={showLocal}
										title={local.name}
										disabled={disabled}
										onClick={() => {
											setShowLocal(true);
											setSelectedModel(null);
										}}
									>
										<Miniature skin={local} />
										<span>{local.name}</span>
									</button>
								)}
							</div>
						</>
					) : (
						<>
							<div className="inventory">
								<button
									type="button"
									className="item"
									aria-pressed={!cape}
									disabled={disabled}
									onClick={() => setSelectedCape(null)}
								>
									<span>{t('skinManager.noCape')}</span>
									<div className="empty-cape">
										<Ban size={36} />
									</div>
								</button>
								{(visibleProfile?.capes ?? []).map((option) => (
									<button
										key={option.id}
										type="button"
										className="item"
										aria-pressed={cape?.id === option.id}
										disabled={disabled}
										onClick={() => setSelectedCape(option.id)}
									>
										<span>{option.alias ?? t('skinManager.tabCape')}</span>
										<Miniature skin={texture} back capeUrl={option.url} />
									</button>
								))}
							</div>
							{!loading &&
								!visibleProfile?.capes.length &&
								(canEdit || user.user_type !== 'Microsoft') && <p>{t('skinManager.noCapes')}</p>}
						</>
					)}
				</div>
			</div>
		</>
	);
	return (
		<div className="react-studio-scope">
			{workspace ? (
				<section
					className="studio-refresh workspace-panel character-studio"
					aria-label={vr('studio')}
				>
					{body}
				</section>
			) : (
				<div
					className="studio-overlay"
					role="presentation"
					onClick={(e) => {
						if (e.target === e.currentTarget) onClose();
					}}
				>
					<div
						ref={dialog}
						className="character-studio"
						role="dialog"
						aria-modal="true"
						aria-label={vr('studio')}
						tabIndex={-1}
					>
						{body}
					</div>
				</div>
			)}
		</div>
	);
}
