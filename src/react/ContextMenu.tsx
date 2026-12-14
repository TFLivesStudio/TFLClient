import { useEffect, useLayoutEffect, useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import type { LucideIcon } from 'lucide-react';
import type { KeyboardEvent } from 'react';
import './home-widgets.css';

export interface ContextMenuItem {
	id: string;
	label: string;
	icon?: LucideIcon;
	danger?: boolean;
	separator?: boolean;
	run: () => unknown;
}
export function ContextMenu({
	x,
	y,
	items,
	onClose
}: {
	x: number;
	y: number;
	items: ContextMenuItem[];
	onClose: () => void;
}) {
	const [position, setPosition] = useState({ x, y }),
		[busy, setBusy] = useState(false),
		[error, setError] = useState(''),
		[active, setActive] = useState(0);
	const menu = useRef<HTMLDivElement>(null),
		buttons = useRef<(HTMLButtonElement | null)[]>([]),
		origin = useRef<Element | null>(document.activeElement),
		close = useRef(onClose),
		pending = useRef(false);
	close.current = onClose;
	function dismiss(restore = false) {
		close.current();
		if (restore && origin.current instanceof HTMLElement && origin.current.isConnected)
			origin.current.focus();
	}
	useLayoutEffect(() => {
		const el = menu.current;
		if (!el) return;
		function clamp() {
			if (!el) return;
			const width = el.offsetWidth,
				height = el.offsetHeight;
			setPosition({
				x: Math.max(8, Math.min(x, window.innerWidth - width - 8)),
				y: Math.max(8, Math.min(y, window.innerHeight - height - 8))
			});
		}
		clamp();
		buttons.current[0]?.focus({ preventScroll: true });
		window.addEventListener('resize', clamp);
		const observer = new ResizeObserver(clamp);
		observer.observe(el);
		return () => {
			observer.disconnect();
			window.removeEventListener('resize', clamp);
		};
	}, [x, y]);
	useEffect(() => {
		const outside = (e: PointerEvent) => {
			if (e.button === 0 && !menu.current?.contains(e.target as Node)) dismiss();
		};
		const context = (e: MouseEvent) => {
			if (!e.defaultPrevented && !menu.current?.contains(e.target as Node)) dismiss();
		};
		const key = (e: globalThis.KeyboardEvent) => {
			if (e.key === 'Escape') {
				e.preventDefault();
				dismiss(true);
			}
		};
		window.addEventListener('pointerdown', outside, true);
		window.addEventListener('contextmenu', context);
		window.addEventListener('keydown', key);
		return () => {
			window.removeEventListener('pointerdown', outside, true);
			window.removeEventListener('contextmenu', context);
			window.removeEventListener('keydown', key);
		};
	}, []);
	function key(e: KeyboardEvent) {
		if (e.key === 'Tab') {
			e.preventDefault();
			dismiss(true);
			return;
		}
		if (['ArrowDown', 'ArrowUp', 'Home', 'End'].includes(e.key)) {
			e.preventDefault();
			if (!items.length) return;
			const i =
				e.key === 'Home'
					? 0
					: e.key === 'End'
						? items.length - 1
						: (active + (e.key === 'ArrowDown' ? 1 : -1) + items.length) % items.length;
			setActive(i);
			buttons.current[i]?.focus();
		}
	}
	async function run(item: ContextMenuItem) {
		if (pending.current) return;
		pending.current = true;
		setBusy(true);
		setError('');
		try {
			await item.run();
			dismiss();
		} catch (e) {
			setError(String(e));
		} finally {
			pending.current = false;
			setBusy(false);
		}
	}
	return createPortal(
		<div
			ref={menu}
			className="context-menu react-context-menu"
			style={{ left: position.x, top: position.y }}
			role="menu"
			aria-busy={busy}
			onKeyDown={key}
			onContextMenu={(e) => e.preventDefault()}
			tabIndex={-1}
		>
			{items.map((item, i) => (
				<button
					key={item.id}
					ref={(node) => {
						buttons.current[i] = node;
					}}
					type="button"
					className={
						'menu-item' + (item.danger ? ' danger' : '') + (item.separator ? ' menu-separator' : '')
					}
					role="menuitem"
					tabIndex={active === i ? 0 : -1}
					onFocus={() => setActive(i)}
					onClick={() => void run(item)}
					aria-disabled={busy}
				>
					{item.icon && <item.icon size={15} />}
					<span>{item.label}</span>
				</button>
			))}
			{error && (
				<p className="context-error" role="alert">
					{error}
				</p>
			)}
		</div>,
		document.body
	);
}
