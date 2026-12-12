import { PlayerPortrait } from './PlayerPortrait';
import { Menu, MenuButton, MenuItem, MenuItems } from '@headlessui/react';
import { ChevronDown, Shirt, UsersRound } from 'lucide-react';
import { tr } from '$lib/i18n/experience';
import { openSettingsAt } from '$lib/state/uiState.svelte';
import { navigate } from '$lib/visual/navigation.svelte';
import type { MinecraftUser } from '$lib/types/types';

export function AccountMenu({ account }: { account: MinecraftUser }) {
	return (
		<Menu>
			<MenuButton className="deck-account">
				<PlayerPortrait account={account} />
				<span>{account.username}</span>
				<ChevronDown size={13} aria-hidden="true" />
			</MenuButton>
			<MenuItems
				anchor={{ to: 'bottom end', gap: 8, padding: 10 }}
				modal={false}
				transition
				className="deck-flyout deck-account-menu focus:outline-none"
			>
				<div className="deck-account-summary" role="presentation">
					<strong>{account.username}</strong>
					<span>
						{account.user_type === 'Cracked'
							? tr('Cuenta offline', 'Offline account')
							: 'Microsoft'}
					</span>
				</div>
				<MenuItem
					as="button"
					type="button"
					className="deck-option"
					onClick={() => openSettingsAt('accounts')}
				>
					<UsersRound size={16} />
					{tr('Gestionar cuentas', 'Manage accounts')}
				</MenuItem>
				<MenuItem
					as="button"
					type="button"
					className="deck-option"
					onClick={() => navigate('studio')}
				>
					<Shirt size={16} />
					{tr('Personalizar personaje', 'Customize character')}
				</MenuItem>
			</MenuItems>
		</Menu>
	);
}
