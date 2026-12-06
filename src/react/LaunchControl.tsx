import { useRef, useState } from 'react';
import { LoaderCircle, Play } from 'lucide-react';
import { launchInstance, patchSettings } from '$lib/api';
import { appState } from '$lib/state/state.svelte';
import { gameSession } from '$lib/state/gameSession.svelte';
import { multiInstanceWarningKind } from '$lib/state/launch';
import ConfirmDialog from '$lib/components/ui/ConfirmDialog.svelte';
import { t } from '$lib/i18n/index.svelte';
import { vr } from '$lib/i18n/refresh';
import type { InstanceData } from '$lib/types/types';
import { LegacyView } from './LegacyView';

export function LaunchControl({ instance }: { instance: InstanceData }) {
	const [busy, setBusy] = useState(false);
	const pending = useRef(false);
	const [error, setError] = useState('');
	const [warning, setWarning] = useState<ReturnType<typeof multiInstanceWarningKind>>(null);

	async function launch(remember = false) {
		if (pending.current) return;
		pending.current = true;
		setBusy(true);
		setError('');
		try {
			if (remember && appState.settings) {
				await patchSettings({ multi_instance_warning_dismissed: true })
					.then(() => {
						if (appState.settings) appState.settings.multi_instance_warning_dismissed = true;
					})
					.catch(() => {});
			}
			await launchInstance(instance.name);
		} catch (failure) {
			setError(String(failure));
		} finally {
			pending.current = false;
			setBusy(false);
		}
	}

	function play() {
		const kind = multiInstanceWarningKind(
			gameSession.running.filter((session) => session.name !== instance.name),
			appState.currentUser?.uuid
		);
		if (kind && !appState.settings?.multi_instance_warning_dismissed) {
			setWarning(kind);
		} else {
			void launch();
		}
	}

	return (
		<>
			<button
				type="button"
				data-pixel-control="primary"
				className="vr-control primary"
				disabled={busy}
				aria-busy={busy}
				aria-label={`${vr('play')} ${instance.name}`}
				onClick={play}
			>
				{busy ? <LoaderCircle size={16} /> : <Play size={16} fill="currentColor" />}
				{vr('play')}
			</button>
			{error && (
				<p className="launch-error" role="alert">
					{error}
				</p>
			)}
			{warning && (
				<LegacyView
					component={ConfirmDialog}
					props={{
						title: t('instanceDetail.multiInstanceTitle'),
						message: t(
							warning === 'same-account'
								? 'instanceDetail.multiInstanceSameAccount'
								: 'instanceDetail.multiInstanceDifferentAccount'
						),
						confirmLabel: t('instanceDetail.multiInstanceProceed'),
						checkboxLabel: t('instanceDetail.multiInstanceDontAskAgain'),
						onConfirm: (checked: boolean) => {
							setWarning(null);
							void launch(checked);
						},
						onCancel: () => setWarning(null)
					}}
				/>
			)}
		</>
	);
}
