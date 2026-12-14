import { useLayoutEffect, useRef } from 'react';
import { Wifi, Globe } from 'lucide-react';
import { modalFocus } from '$lib/visual/modalFocus';
import { t } from '$lib/i18n/index';
import './server-dialogs.css';
export default function ServerConnectionInfo({ onDone }: { onDone: () => void }) {
	const dialog = useRef<HTMLDivElement>(null),
		done = useRef(onDone);
	done.current = onDone;
	useLayoutEffect(() => {
		if (!dialog.current) return;
		const trap = modalFocus(dialog.current, () => done.current());
		return () => trap.destroy();
	}, []);
	return (
		<div className="react-connection-scope">
			<div className="overlay">
				<div
					ref={dialog}
					className="card"
					role="dialog"
					aria-modal="true"
					aria-labelledby="server-connection-help"
				>
					<h1 id="server-connection-help">{t('serverConnectionInfo.title')}</h1>
					<p className="lead">{t('serverConnectionInfo.lead')}</p>
					<div className="rows">
						<div className="row">
							<span className="row-icon">
								<Wifi size={18} />
							</span>
							<span className="row-text">
								<span className="row-title">{t('serverConnectionInfo.upnpTitle')}</span>
								<span className="row-sub">{t('serverConnectionInfo.upnpSub')}</span>
							</span>
						</div>
						<div className="row">
							<span className="row-icon">
								<Globe size={18} />
							</span>
							<span className="row-text">
								<span className="row-title">{t('serverConnectionInfo.playitTitle')}</span>
								<span className="row-sub">{t('serverConnectionInfo.playitSub')}</span>
							</span>
						</div>
					</div>
					<button data-pixel-control type="button" className="ok-btn" onClick={onDone}>
						{t('serverConnectionInfo.gotIt')}
					</button>
				</div>
			</div>
		</div>
	);
}
