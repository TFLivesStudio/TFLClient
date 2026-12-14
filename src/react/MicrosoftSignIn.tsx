import { useEffect, useRef, useState } from 'react';
import { writeText } from '@tauri-apps/plugin-clipboard-manager';
import { ShieldCheck, ExternalLink, KeyRound, Check, Copy, X, RotateCcw } from 'lucide-react';
import {
	startMicrosoftAuth,
	microsoftAuthStatus,
	cancelMicrosoftAuth,
	microsoftMemorySession,
	microsoftRetryStorage,
	microsoftOpenDevice,
	type MicrosoftLogin,
	type AuthMethod
} from '$lib/api/auth';
import type { MinecraftUser } from '$lib/types/types';
import { authText as text, authError, authPhase } from '$lib/i18n/auth';
import './authentication.css';

const terminal = (login: MicrosoftLogin | null) =>
	!login || ['success', 'error', 'cancelled', 'expired'].includes(login.phase);
type Props = {
	onDone: (user: MinecraftUser) => void | Promise<void>;
	onCancel: () => void;
	expectedUuid?: string;
};
export function MicrosoftSignIn({ onDone, onCancel, expectedUuid }: Props) {
	const [login, setLogin] = useState<MicrosoftLogin | null>(null);
	const [localError, setLocalError] = useState<string | null>(null);
	const [starting, setStarting] = useState(false);
	const [copied, setCopied] = useState(false);
	const active = !terminal(login),
		saving = login?.phase === 'saving';
	const refs = useRef({
		alive: false,
		generation: 0,
		finished: false,
		busy: false,
		login: null as MicrosoftLogin | null,
		timer: undefined as ReturnType<typeof setTimeout> | undefined,
		copiedTimer: undefined as ReturnType<typeof setTimeout> | undefined
	});
	const callbacks = useRef({ onDone, onCancel });
	callbacks.current = { onDone, onCancel };
	function accept(snapshot: MicrosoftLogin, generation: number) {
		const state = refs.current;
		if (!state.alive || state.generation !== generation) return;
		state.login = snapshot;
		setLogin(snapshot);
		if (snapshot.phase === 'success' && snapshot.user && !state.finished) {
			state.finished = true;
			void Promise.resolve(callbacks.current.onDone(snapshot.user)).catch(() => {
				if (state.alive)
					setLocalError(
						text(
							'La cuenta está conectada. Cierra y vuelve a abrir este panel.',
							'The account is connected. Close and reopen this panel.'
						)
					);
			});
		}
	}
	async function poll(id: string, version: number) {
		const state = refs.current;
		try {
			const snapshot = await microsoftAuthStatus(id);
			if (!state.alive || version !== state.generation) return;
			accept(snapshot, version);
			if (!terminal(snapshot)) state.timer = setTimeout(() => void poll(id, version), 500);
		} catch {
			if (state.alive && version === state.generation)
				setLocalError(
					text(
						'No se pudo consultar el estado. Cancela y vuelve a intentarlo.',
						'Status could not be retrieved. Cancel and try again.'
					)
				);
		}
	}
	async function begin(method: AuthMethod = 'auto') {
		const state = refs.current;
		if (state.busy || state.login?.phase === 'saving') return;
		state.busy = true;
		setStarting(true);
		setLocalError(null);
		clearTimeout(state.timer);
		const version = ++state.generation;
		try {
			if (state.login && !terminal(state.login)) await cancelMicrosoftAuth(state.login.id);
			const snapshot = await startMicrosoftAuth(method, expectedUuid);
			if (!state.alive || version !== state.generation) {
				await cancelMicrosoftAuth(snapshot.id).catch(() => {});
				return;
			}
			accept(snapshot, version);
			if (!terminal(snapshot)) void poll(snapshot.id, version);
		} catch (error) {
			if (state.alive && version === state.generation) setLocalError(authError(String(error)));
		} finally {
			if (state.alive && version === state.generation) {
				state.busy = false;
				setStarting(false);
			}
		}
	}
	async function cancel() {
		const state = refs.current;
		if (state.busy || state.login?.phase === 'saving') return;
		state.busy = true;
		setStarting(true);
		clearTimeout(state.timer);
		const version = ++state.generation;
		try {
			if (state.login && !terminal(state.login))
				accept(await cancelMicrosoftAuth(state.login.id), version);
			if (state.alive && version === state.generation) callbacks.current.onCancel();
		} catch (error) {
			if (state.alive) setLocalError(authError(String(error)));
		} finally {
			if (state.alive && version === state.generation) {
				state.busy = false;
				setStarting(false);
			}
		}
	}
	async function storage(memory: boolean) {
		const state = refs.current;
		if (!state.login || state.busy) return;
		const id = state.login.id,
			version = ++state.generation;
		clearTimeout(state.timer);
		state.busy = true;
		setStarting(true);
		try {
			const snapshot = await (memory ? microsoftMemorySession(id) : microsoftRetryStorage(id));
			accept(snapshot, version);
			if (state.alive && version === state.generation && !terminal(snapshot))
				void poll(id, version);
		} catch (error) {
			if (state.alive) setLocalError(authError(String(error)));
		} finally {
			if (state.alive && version === state.generation) {
				state.busy = false;
				setStarting(false);
			}
		}
	}
	async function copyCode() {
		if (!login?.user_code) return;
		try {
			await writeText(login.user_code);
			if (!refs.current.alive) return;
			setCopied(true);
			clearTimeout(refs.current.copiedTimer);
			refs.current.copiedTimer = setTimeout(() => setCopied(false), 1800);
		} catch {
			if (refs.current.alive)
				setLocalError(text('No se pudo copiar el código.', 'The code could not be copied.'));
		}
	}
	async function openDevice() {
		if (!login) return;
		try {
			await microsoftOpenDevice(login.id);
		} catch (error) {
			if (refs.current.alive) setLocalError(authError(String(error)));
		}
	}
	useEffect(() => {
		const state = refs.current;
		state.alive = true;
		state.finished = false;
		state.busy = false;
		state.login = null;
		void begin();
		return () => {
			state.alive = false;
			state.generation++;
			clearTimeout(state.timer);
			clearTimeout(state.copiedTimer);
			if (state.login && !terminal(state.login) && !state.finished)
				void cancelMicrosoftAuth(state.login.id).catch(() => {});
		};
	}, [expectedUuid]);
	return (
		<div
			className="microsoft-sign-in react-ms-auth"
			aria-label={text('Iniciar sesión con Microsoft', 'Sign in with Microsoft')}
		>
			<header>
				<div className="auth-mark">
					<ShieldCheck size={22} aria-hidden="true" />
				</div>
				<div>
					<h3>{text('Tu cuenta, con Microsoft', 'Your account, with Microsoft')}</h3>
					<p>
						{text(
							'Tu contraseña se introduce únicamente en la página oficial de Microsoft.',
							'Your password is entered only on Microsoft’s official page.'
						)}
					</p>
				</div>
			</header>
			<div className="auth-status" role="status" aria-live="polite" aria-atomic="true">
				<strong>{authPhase(login?.phase || 'preparing')}</strong>
				{login?.domain && (
					<span className="auth-domain">
						<ShieldCheck size={14} aria-hidden="true" />
						{login.domain}
					</span>
				)}
			</div>
			{active && !['storage_required', 'saving'].includes(login?.phase || '') && (
				<p className="auth-hint">
					{login?.method === 'embedded'
						? text(
								'Completa la autorización en la ventana de Microsoft. Si no carga o necesitas otro método de verificación, continúa en tu navegador.',
								'Complete authorization in the Microsoft window. If it does not load or you need another verification method, continue in your browser.'
							)
						: login?.method === 'external'
							? text(
									'Completa el inicio de sesión en tu navegador y vuelve al launcher. Esta ventana se actualizará automáticamente.',
									'Finish signing in in your browser and return to the launcher. This panel will update automatically.'
								)
							: text(
									'Abre Microsoft e introduce el código que aparece aquí. El launcher seguirá esperando tu autorización.',
									'Open Microsoft and enter the code shown here. The launcher will wait for your authorization.'
								)}
				</p>
			)}
			{login?.user_code && (
				<>
					<p className="auth-hint">{login.verification_uri}</p>
					<div className="auth-device">
						<code aria-label={text('Código de dispositivo', 'Device code')}>{login.user_code}</code>
						<button type="button" disabled={starting} onClick={() => void copyCode()}>
							{copied ? <Check size={16} /> : <Copy size={16} />}
							{text('Copiar', 'Copy')}
						</button>
						<button
							data-pixel-control="primary"
							type="button"
							className="auth-primary"
							disabled={starting}
							onClick={() => void openDevice()}
						>
							<ExternalLink size={16} />
							{text('Abrir Microsoft', 'Open Microsoft')}
						</button>
					</div>
				</>
			)}
			{login?.test_build && (
				<p className="auth-notice">
					{text(
						'Compilación de prueba: la identidad Microsoft configurada no implica aprobación de Minecraft.',
						'Test build: the configured Microsoft identity does not imply Minecraft approval.'
					)}
				</p>
			)}
			{login?.error && (
				<p className="auth-error" role="alert">
					{authError(login.error)}
				</p>
			)}
			{localError && (
				<p className="auth-error" role="alert">
					{localError}
				</p>
			)}
			{login?.phase === 'storage_required' ? (
				<div className="auth-storage">
					<p>
						{text(
							'Una sesión temporal solo funciona hasta que cierres el launcher. Se descartarán las credenciales guardadas de esta cuenta en el dispositivo y tendrás que iniciar sesión de nuevo después.',
							'A temporary session lasts only until you close the launcher. Saved credentials for this account on this device will be discarded and you will need to sign in again afterwards.'
						)}
					</p>
					<button type="button" disabled={starting} onClick={() => void storage(false)}>
						<RotateCcw size={16} />
						{text('Reintentar guardado seguro', 'Retry secure storage')}
					</button>
					<button type="button" disabled={starting} onClick={() => void storage(true)}>
						{text('Usar sesión temporal', 'Use temporary session')}
					</button>
				</div>
			) : (
				!active &&
				!starting &&
				login?.phase !== 'success' && (
					<button
						data-pixel-control="primary"
						type="button"
						className="auth-primary"
						onClick={() => void begin()}
					>
						<RotateCcw size={16} />
						{text('Reintentar', 'Retry')}
					</button>
				)
			)}
			{login?.phase !== 'success' && (
				<div className="auth-actions">
					<button
						type="button"
						disabled={starting || saving}
						onClick={() => void begin('external')}
					>
						<ExternalLink size={15} />
						{text('Usar navegador', 'Use browser')}
					</button>
					<button type="button" disabled={starting || saving} onClick={() => void begin('device')}>
						<KeyRound size={15} />
						{text('Usar código', 'Use device code')}
					</button>
					<button type="button" disabled={starting || saving} onClick={() => void cancel()}>
						<X size={15} />
						{text('Cancelar', 'Cancel')}
					</button>
				</div>
			)}
			<p className="auth-footnote">
				{text(
					'La sesión se protege con el almacén seguro del sistema. Si no está disponible, podrás elegir una sesión temporal.',
					'The system secure store protects your session. If it is unavailable, you can choose a temporary session.'
				)}
			</p>
		</div>
	);
}
