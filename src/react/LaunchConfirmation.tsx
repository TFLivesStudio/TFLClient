import { useState } from 'react';
import {
	Checkbox,
	Description,
	Dialog,
	DialogBackdrop,
	DialogPanel,
	DialogTitle,
	Field,
	Label
} from '@headlessui/react';
import { Check, Layers2 } from 'lucide-react';
import { t } from '$lib/i18n/index.svelte';

export function LaunchConfirmation({
	sameAccount,
	onConfirm,
	onCancel
}: {
	sameAccount: boolean;
	onConfirm: (remember: boolean) => void;
	onCancel: () => void;
}) {
	const [remember, setRemember] = useState(false);
	return (
		<Dialog open onClose={onCancel} role="alertdialog" className="deck-confirm">
			<DialogBackdrop className="deck-confirm-backdrop" />
			<div className="deck-confirm-position">
				<DialogPanel className="deck-confirm-panel">
					<div className="deck-confirm-mark">
						<Layers2 size={23} aria-hidden="true" />
					</div>
					<DialogTitle>{t('instanceDetail.multiInstanceTitle')}</DialogTitle>
					<Description>
						{t(
							sameAccount
								? 'instanceDetail.multiInstanceSameAccount'
								: 'instanceDetail.multiInstanceDifferentAccount'
						)}
					</Description>
					<Field className="deck-confirm-choice">
						<Checkbox checked={remember} onChange={setRemember} className="deck-check">
							<Check size={14} aria-hidden="true" />
						</Checkbox>
						<Label>{t('instanceDetail.multiInstanceDontAskAgain')}</Label>
					</Field>
					<footer>
						<button type="button" data-autofocus className="deck-confirm-btn" onClick={onCancel}>
							{t('common.cancel')}
						</button>
						<button
							type="button"
							className="deck-confirm-btn primary"
							onClick={() => onConfirm(remember)}
						>
							{t('instanceDetail.multiInstanceProceed')}
						</button>
					</footer>
				</DialogPanel>
			</div>
		</Dialog>
	);
}
