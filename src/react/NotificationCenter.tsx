import { useEffect, useLayoutEffect, useRef, useState } from 'react';
import { useStore } from 'zustand';
import { Bell, CheckCircle2, AlertCircle, Info, X } from 'lucide-react';
import { notifications } from '$lib/visual/notifications.svelte';
import { vr } from '$lib/i18n/refresh';
import { i18nState } from '$lib/i18n/index.svelte';
import { modalFocus } from '$lib/visual/modalFocus';
import { projectLegacyState } from './legacy.svelte';
const state = projectLegacyState(() => ({ items: notifications.items.map((n) => ({ ...n })), toasts: notifications.toasts.map((n) => ({ ...n })), locale: i18nState.locale }));
export function NotificationCenter() {
	const { items, toasts, locale } = useStore(state, (s) => s.value);
	const [open, setOpen] = useState(false);
	const dialog = useRef<HTMLDivElement>(null);
	const unread = items.filter((n) => !n.read).length;
	useLayoutEffect(() => {
		if (!open || !dialog.current) return;
		const trap = modalFocus(dialog.current, () => setOpen(false));
		return () => trap.destroy();
	}, [open]);
	useEffect(() => {
		if (!toasts.length) return;
		const timer = setTimeout(() => {
			notifications.toasts = notifications.toasts.filter((n) => n.time + 6000 > Date.now());
		}, Math.max(0, Math.min(...toasts.map((n) => n.time + 6000)) - Date.now()));
		return () => clearTimeout(timer);
	}, [toasts]);
	return <div className="react-notice-scope">
		<button type="button" className="notice-trigger" aria-label={vr('notifications')} aria-expanded={open} onClick={() => {
			if (!open) for (const item of notifications.items) item.read = true;
			setOpen(!open);
		}}><Bell size={17} />{unread > 0 && <span className="notice-dot">{unread}</span>}</button>
		{open && <div className="notice-scrim" role="presentation" onClick={(e) => { if (e.target === e.currentTarget) setOpen(false); }}>
			<div ref={dialog} className="notice-center" role="dialog" aria-modal="true" aria-label={vr('notifications')}>
				<header><div><h2>{vr('notifications')}</h2><p>{vr('notificationsRetention')}</p></div><button type="button" className="vr-control" aria-label={vr('cancel')} onClick={() => setOpen(false)}><X size={17} /></button></header>
				<div className="notice-list">
					{items.length ? items.map((notice) => <article key={notice.id} className={notice.kind === 'error' ? 'error' : undefined}>
						{notice.kind === 'success' ? <CheckCircle2 size={19} /> : notice.kind === 'error' ? <AlertCircle size={19} /> : <Info size={19} />}
						<div><strong>{vr(notice.title)}</strong><p>{notice.message}</p><small>{new Date(notice.time).toLocaleTimeString(locale)}</small></div>
					</article>) : <div className="notice-empty"><CheckCircle2 size={36} /><h3>{vr('noNotifications')}</h3><p>{vr('noNotificationsHint')}</p></div>}
				</div>
				{items.length > 0 && <button type="button" className="vr-control" onClick={() => { notifications.items = []; notifications.toasts = []; }}>{vr('clear')}</button>}
			</div>
		</div>}
		<div className="notice-toasts" aria-live="polite" aria-atomic="false">
			{toasts.map((notice) => <div key={notice.id} className={'notice-toast' + (notice.kind === 'error' ? ' error' : '')}>
				<span>{notice.kind === 'error' ? <AlertCircle size={19} /> : notice.kind === 'info' ? <Info size={19} /> : <CheckCircle2 size={19} />}</span>
				<div><strong>{vr(notice.title)}</strong><p>{notice.message}</p></div>
				<button type="button" aria-label={vr('cancel')} onClick={() => { notifications.toasts = notifications.toasts.filter((n) => n.id !== notice.id); }}><X size={15} /></button>
			</div>)}
		</div>
	</div>;
}
