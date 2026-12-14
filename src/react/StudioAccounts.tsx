import { useEffect, useState } from 'react';
import { UserRound, Check } from 'lucide-react';
import { getUserList, switchUser } from '$lib/api';
import { appState } from '$lib/state/state';
import { authText } from '$lib/i18n/auth';
import { closeModal, openSettingsAt } from '$lib/state/uiState';
import { vr } from '$lib/i18n/refresh';
import type { MinecraftUser } from '$lib/types/types';

export function StudioAccounts({ current, onChange }: { current?: string; onChange: () => void }) {
	const [accounts, setAccounts] = useState<MinecraftUser[]>([]);
	const [busy, setBusy] = useState(false);
	const [error, setError] = useState('');
	useEffect(() => {
		let active = true;
		void getUserList()
			.then((users) => {
				if (active) setAccounts(users);
			})
			.catch((e) => {
				if (active) setError(String(e));
			});
		return () => {
			active = false;
		};
	}, []);
	async function select(uuid: string) {
		if (busy) return;
		setBusy(true);
		setError('');
		try {
			appState.currentUser = await switchUser(uuid);
			onChange();
		} catch (e) {
			setError(String(e));
		} finally {
			setBusy(false);
		}
	}
	return (
		<aside className="studio-accounts">
			<span className="vr-eyebrow">{vr('account')}</span>
			{accounts.map((account) => (
				<button
					key={account.uuid}
					type="button"
					disabled={busy}
					aria-pressed={account.uuid === current}
					onClick={() => void select(account.uuid)}
				>
					<UserRound size={20} />
					<span>
						<strong>{account.username}</strong>
						<small>
							{account.user_type === 'Cracked'
								? 'Offline'
								: account.session_only
									? authText('Sesión temporal', 'Temporary session')
									: account.user_type}
						</small>
					</span>
					{account.uuid === current && <Check size={15} />}
				</button>
			))}
			{error && <p role="alert">{error}</p>}
			<button
				type="button"
				className="session-manage"
				onClick={() => {
					closeModal('skinManager');
					openSettingsAt('accounts');
				}}
			>
				{authText('Gestionar sesiones', 'Manage sessions')}
			</button>
		</aside>
	);
}
