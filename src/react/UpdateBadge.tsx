import { useStore } from 'zustand';
import { Download, RotateCw, AlertTriangle, X, Loader2 } from 'lucide-react';
import { updateState, downloadUpdate, installDownloadedUpdate, retryUpdate, dismissUpdateBadge } from '$lib/state/updateState.svelte';
import { isBadgeVisible, progressPercent } from '$lib/state/updateMachine';
import { t, i18nState } from '$lib/i18n/index.svelte';
import { isSidebarEffectiveCollapsed, SIDEBAR_COLLAPSED_WIDTH, SIDEBAR_EXPANDED_WIDTH } from '$lib/state/viewport.svelte';
import { formatVersion } from '$lib/version';
import { projectLegacyState } from './legacy.svelte';
const state = projectLegacyState(() => ({ update: { ...updateState }, collapsed: isSidebarEffectiveCollapsed(), locale: i18nState.locale }));
export function UpdateBadge() {
	const { update, collapsed } = useStore(state, (s) => s.value);
	if (!isBadgeVisible(update, update.dismissed)) return null;
	const phase = update.phase, percent = progressPercent(update), version = formatVersion(update.version ?? '');
	const Icon = phase === 'installing' ? Loader2 : phase === 'downloaded' ? RotateCw : phase === 'error' ? AlertTriangle : Download;
	return <div className="react-update-scope"><div className={'update-badge' + (phase === 'error' ? ' is-error' : '')}
		style={{ left: (collapsed ? SIDEBAR_COLLAPSED_WIDTH : SIDEBAR_EXPANDED_WIDTH) + 16 }} role="status" aria-live="polite">
		<span className="badge-icon"><Icon size={16} className={phase === 'installing' ? 'spin' : undefined} /></span>
		<span className="badge-text">
			{phase === 'available' ? <><span className="badge-title">{t('updateBadge.available')}</span><span className="badge-sub">{t('updateBadge.availableSub', { version })}</span></>
			: phase === 'downloading' ? <><span className="badge-title">{t('updateBadge.downloading')}</span><span className="badge-sub">{percent === null ? t('updateBadge.downloadingSubUnknown', { version }) : t('updateBadge.downloadingSub', { version, percent })}</span>
				<span className={'badge-progress' + (percent === null ? ' indeterminate' : '')} role="progressbar" aria-valuemin={0} aria-valuemax={100} aria-valuenow={percent ?? undefined}><span className="badge-progress-fill" style={{ width: percent === null ? undefined : percent + '%' }} /></span></>
			: phase === 'downloaded' ? <><span className="badge-title">{t('updateBadge.ready')}</span><span className="badge-sub">{t('updateBadge.readySub', { version })}</span></>
			: phase === 'installing' ? <span className="badge-title">{t('updateBadge.installing')}</span>
			: phase === 'error' ? <><span className="badge-title">{t('updateBadge.error')}</span><span className="badge-sub badge-error" title={update.error?.message}>{update.error?.message}</span></> : null}
		</span>
		{phase === 'available' && <button type="button" className="badge-action" onClick={() => void downloadUpdate()}>{t('updateBadge.download')}</button>}
		{phase === 'downloaded' && <button type="button" className="badge-action primary" data-pixel-control="primary" onClick={() => void installDownloadedUpdate()}>{t('updateBadge.restart')}</button>}
		{phase === 'error' && <button type="button" className="badge-action" onClick={() => void retryUpdate()}>{t('updateBadge.retry')}</button>}
		<button type="button" className="badge-close" disabled={phase === 'installing'} onClick={dismissUpdateBadge} aria-label={t('settings.close')}><X size={12} /></button>
	</div></div>;
}
