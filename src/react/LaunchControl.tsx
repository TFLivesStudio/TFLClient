import { useRef, useState } from 'react';
import { LoaderCircle, Play } from 'lucide-react';
import { launchInstance, patchSettings } from '$lib/api';
import { appState } from '$lib/state/state';
import { gameSession } from '$lib/state/gameSession';
import { multiInstanceWarningKind } from '$lib/state/launch';
import { LaunchConfirmation } from './LaunchConfirmation';
import { t } from '$lib/i18n/index';
import { instanceEdition } from '$lib/selection-identity';
import { vr } from '$lib/i18n/refresh';
import type { InstanceData } from '$lib/types/types';

export function LaunchControl({
	instance,
	featured = false,
	compact = false,
	onError
}: {
	instance: InstanceData;
	featured?: boolean;
	compact?: boolean;
	onError?: (message: string) => void;
}) {
	const [busy, setBusy] = useState(false);
	const pending = useRef(false);
	const [error, setError] = useState<{ uuid: string; message: string } | null>(null);
	const [warning, setWarning] = useState<ReturnType<typeof multiInstanceWarningKind>>(null);

	async function launch(remember = false) {
		if (pending.current) return;
		pending.current = true;
		setBusy(true);
		setError(null);
		onError?.('');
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
			if (onError) onError(instance.name + ': ' + String(failure));
			else setError({ uuid: instance.uuid, message: String(failure) });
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
				data-pixel-control={compact ? undefined : "primary"}
				className={compact ? "vr-control library-play" : "vr-control primary"}
				disabled={busy}
				aria-busy={busy}
				aria-label={`${vr('play')} ${instance.name}`}
				onClick={play}
			>
				{busy ? <LoaderCircle size={16} /> : <Play size={16} fill="currentColor" />}
				{featured ? (
					<span className="deck-launch-copy">
						<strong>{busy ? t('home.launching') : vr('play') + ' ' + instance.mc_version}</strong>
						<span>
							{instanceEdition(instance)}
							{!instance.selection ? ' ' + instance.mc_version : ''}
						</span>
					</span>
				) : compact ? null : busy ? (
					t('home.launching')
				) : (
					vr('play')
				)}
			</button>
			{error?.uuid === instance.uuid && (
				<p className="launch-error" role="alert">
					{error.message}
				</p>
			)}
			{warning && (
				<LaunchConfirmation
					sameAccount={warning === 'same-account'}
					onConfirm={(remember) => {
						setWarning(null);
						void launch(remember);
					}}
					onCancel={() => setWarning(null)}
				/>
			)}
		</>
	);
}
