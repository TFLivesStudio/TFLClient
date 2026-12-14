import { useLayoutEffect, useRef, useState } from 'react';
import { Sparkles, X, ExternalLink } from 'lucide-react';
import { modalFocus } from '$lib/visual/modalFocus';
import { openExternalUrl } from '$lib/api';
import { RELEASE_NOTES } from '$lib/releaseNotes';
import { t, type TranslationKey } from '$lib/i18n/index';
import { formatVersion } from '$lib/version';
const STORAGE_KEY = 'tfl-last-seen-version';
type Mode = 'none' | 'first-run' | 'update';
function detectMode(): Mode {
	const seen = localStorage.getItem(STORAGE_KEY);
	return seen === null ? 'first-run' : seen !== __APP_VERSION__ ? 'update' : 'none';
}
const TIP_KEYS: TranslationKey[] = [
	'whatsNewTips.tip1',
	'whatsNewTips.tip2',
	'whatsNewTips.tip3',
	'whatsNewTips.tip4'
];
export function WhatsNewTips() {
	const [mode, setMode] = useState(detectMode);
	const dialog = useRef<HTMLDivElement>(null);
	function dismiss() {
		localStorage.setItem(STORAGE_KEY, __APP_VERSION__);
		setMode('none');
	}
	useLayoutEffect(() => {
		if (mode === 'none' || !dialog.current) return;
		const trap = modalFocus(dialog.current, dismiss);
		return () => trap.destroy();
	}, [mode]);
	if (mode === 'none') return null;
	const notes = RELEASE_NOTES[__APP_VERSION__] ?? [];
	const version = formatVersion(__APP_VERSION__);
	return (
		<div className="react-tips-scope">
			<div
				className="overlay"
				role="presentation"
				onClick={(e) => {
					if (e.target === e.currentTarget) dismiss();
				}}
			>
				<div
					className="panel anim-fade-in"
					ref={dialog}
					role="dialog"
					aria-modal="true"
					tabIndex={-1}
				>
					<div className="panel-header">
						<div className="title-row">
							<Sparkles size={16} />
							<h2>
								{mode === 'first-run'
									? t('whatsNewTips.welcomeTitle')
									: t('whatsNewTips.updatesTitle', { version })}
							</h2>
						</div>
						<button
							type="button"
							className="close-btn"
							onClick={dismiss}
							aria-label={t('settings.close')}
						>
							<X size={16} />
						</button>
					</div>
					{mode === 'first-run' ? (
						<ul className="tips">
							{TIP_KEYS.map((key) => (
								<li key={key}>{t(key)}</li>
							))}
						</ul>
					) : (
						<>
							<p className="update-text">
								{notes.length
									? t('whatsNewTips.updatedToVersionWithNotes', { version })
									: t('whatsNewTips.updatedToVersionNoNotes', { version })}
							</p>
							{notes.length > 0 && (
								<ul className="tips">
									{notes.map((note, i) => (
										<li key={i}>{note}</li>
									))}
								</ul>
							)}
							<button
								type="button"
								className="release-link"
								onClick={() =>
									void openExternalUrl(
										'https://github.com/TFLivesStudio/TFLClient/releases/tag/v' + __APP_VERSION__
									)
								}
							>
								<ExternalLink size={13} />
								{notes.length
									? t('whatsNewTips.viewTechnicalDetail')
									: t('whatsNewTips.viewFullRelease')}
							</button>
						</>
					)}
					<button data-pixel-control type="button" className="got-it-btn" onClick={dismiss}>
						{t('whatsNewTips.gotIt')}
					</button>
				</div>
			</div>
		</div>
	);
}
