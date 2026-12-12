import { useEffect, useLayoutEffect, useRef, useState } from 'react';
import type { LucideIcon } from 'lucide-react';
import type { KeyboardEvent } from 'react';
import './home-widgets.css';

export interface ContextMenuItem { id: string; label: string; icon?: LucideIcon; danger?: boolean; run: () => unknown }
export function ContextMenu({ x, y, items, onClose }: { x: number; y: number; items: ContextMenuItem[]; onClose: () => void }) {
	const [position, setPosition] = useState({ x, y });
	const [busy, setBusy] = useState<string | null>(null);
	const [done, setDone] = useState<string | null>(null);
	const [active, setActive] = useState(0);
	const [closing, setClosing] = useState(false);
	const menu = useRef<HTMLDivElement>(null);
	const buttons = useRef<(HTMLButtonElement | null)[]>([]);
	const close = useRef(onClose);
	close.current = onClose;
	const timers = useRef<ReturnType<typeof setTimeout>[]>([]);
	const closingRef = useRef(false);
	const pending = useRef(false);
	function closeAnimated() {
		if (closingRef.current) return;
		closingRef.current = true;
		setClosing(true);
		const cssDuration = menu.current ? parseFloat(getComputedStyle(menu.current).animationDuration) * 1000 || 0 : 0;
		timers.current.push(setTimeout(() => close.current(), cssDuration));
	}
	useLayoutEffect(() => {
		if (!menu.current) return;
		const { width, height } = menu.current.getBoundingClientRect();
		setPosition({ x: Math.max(8, Math.min(x, window.innerWidth - width - 8)), y: Math.max(8, Math.min(y, window.innerHeight - height - 8)) });
		buttons.current[0]?.focus();
	}, [x, y]);
	useEffect(() => {
		const outside = (e: MouseEvent) => { if (!menu.current?.contains(e.target as Node)) closeAnimated(); };
		const context = (e: MouseEvent) => { if (!e.defaultPrevented && !menu.current?.contains(e.target as Node)) { e.preventDefault(); closeAnimated(); } };
		const key = (e: globalThis.KeyboardEvent) => { if (e.key === 'Escape') closeAnimated(); };
		window.addEventListener('click', outside); window.addEventListener('contextmenu', context); window.addEventListener('keydown', key);
		return () => { window.removeEventListener('click', outside); window.removeEventListener('contextmenu', context); window.removeEventListener('keydown', key); timers.current.forEach(clearTimeout); };
	}, []);
	function move(next: number) {
		if (!items.length) return;
		const i = ((next % items.length) + items.length) % items.length;
		setActive(i); buttons.current[i]?.focus();
	}
	function key(e: KeyboardEvent) {
		if (e.key === 'ArrowDown' || e.key === 'ArrowUp' || e.key === 'Home' || e.key === 'End') {
			e.preventDefault(); move(e.key === 'Home' ? 0 : e.key === 'End' ? items.length - 1 : active + (e.key === 'ArrowDown' ? 1 : -1));
		}
	}
	async function run(item: ContextMenuItem) {
		if (pending.current || closingRef.current) return;
		pending.current = true; setBusy(item.id);
		try { await item.run(); setDone(item.id); timers.current.push(setTimeout(closeAnimated, 500)); }
		catch (error) { console.error('[ContextMenu]', error); closeAnimated(); }
		finally { pending.current = false; setBusy(null); }
	}
	return <div ref={menu} className={'context-menu react-context-menu' + (closing ? ' closing' : '')} style={{ left: position.x, top: position.y }} onKeyDown={key} role="menu" tabIndex={-1}>
		{items.map((item, i) => <button key={item.id} ref={(node) => { buttons.current[i] = node; }} type="button" className={'menu-item' + (item.danger ? ' danger' : '')} role="menuitem" tabIndex={active === i ? 0 : -1} onFocus={() => setActive(i)} onClick={() => void run(item)}>
			{item.icon && <item.icon size={14} />}<span>{item.label}</span>{busy === item.id ? <span className="menu-status">…</span> : done === item.id && <span className="menu-status">✓</span>}
		</button>)}
	</div>;
}
