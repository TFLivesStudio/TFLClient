import { useState } from 'react';
import { User, Gamepad2, Loader2 } from 'lucide-react';
import { addOfflineAccount } from '$lib/api';
import type { MinecraftUser } from '$lib/types/types';
import { t } from '$lib/i18n/index';
import { MicrosoftSignIn } from './MicrosoftSignIn';
import { TflLogo } from './TflLogo';
import './authentication.css';
export function Onboarding({ onDone }: { onDone: (user: MinecraftUser) => void | Promise<void> }) {
	const [mode, setMode] = useState<'choose' | 'offline' | 'microsoft'>('choose');
	const [name, setName] = useState('');
	const [error, setError] = useState<string | null>(null);
	const [busy, setBusy] = useState(false);
	async function handleOffline() {
		if (!name.trim() || busy) return;
		setBusy(true);
		setError(null);
		try {
			await onDone(await addOfflineAccount(name.trim()));
		} catch (e) {
			setError(String(e));
		} finally {
			setBusy(false);
		}
	}
	return (
		<div className="onboarding react-onboarding">
			<div className="ambient-bg" />
			<div className="onboarding-card">
				<div className="brand">
					<div className="brand-mark">
						<TflLogo width={34} height={34} />
					</div>
					<h1>TFL Client</h1>
					<p>{t('onboarding.tagline')}</p>
				</div>
				{mode === 'choose' ? (
					<div className="options">
						<button
							type="button"
							data-pixel-control="primary"
							className="option-card primary"
							onClick={() => setMode('microsoft')}
						>
							<span className="option-icon">
								<Gamepad2 size={20} />
							</span>
							<span className="option-text">
								<span className="option-title">{t('onboarding.microsoftTitle')}</span>
								<span className="option-sub">{t('onboarding.microsoftSub')}</span>
							</span>
						</button>
						<button type="button" className="option-card" onClick={() => setMode('offline')}>
							<span className="option-icon">
								<User size={20} />
							</span>
							<span className="option-text">
								<span className="option-title">{t('onboarding.offlineTitle')}</span>
								<span className="option-sub">{t('onboarding.offlineSub')}</span>
							</span>
						</button>
					</div>
				) : mode === 'offline' ? (
					<form
						className="offline-form"
						onSubmit={(e) => {
							e.preventDefault();
							void handleOffline();
						}}
					>
						<label htmlFor="offline-username">{t('onboarding.usernameLabel')}</label>
						<input
							id="offline-username"
							value={name}
							onChange={(e) => setName(e.currentTarget.value)}
							placeholder="Steve"
							maxLength={16}
							autoComplete="off"
							disabled={busy}
						/>
						<p className="hint">{t('onboarding.offlineHint')}</p>
						<div className="form-actions">
							<button
								type="button"
								data-pixel-control
								className="option-btn"
								disabled={busy}
								onClick={() => setMode('choose')}
							>
								{t('common.back')}
							</button>
							<button
								type="submit"
								data-pixel-control
								className="option-btn primary"
								disabled={busy || !name.trim()}
							>
								{busy && <Loader2 size={16} className="spin" />}
								{t('common.continue')}
							</button>
						</div>
						{error && (
							<p className="error" role="alert">
								{error}
							</p>
						)}
					</form>
				) : (
					<MicrosoftSignIn onDone={onDone} onCancel={() => setMode('choose')} />
				)}
			</div>
		</div>
	);
}
