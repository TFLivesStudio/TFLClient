import { useEffect, useLayoutEffect, useRef, useState } from 'react';
import {
	Boxes,
	Plus,
	Settings as SettingsIcon,
	Sparkles,
	CornerDownLeft,
	Globe,
	Shirt,
	Search,
	type LucideIcon
} from 'lucide-react';
import { instanceDisplayName } from '$lib/selection-identity';
import { modalFocus } from '$lib/visual/modalFocus';
import { navigate } from '$lib/visual/navigation';
import { vr } from '$lib/i18n/refresh';
import { t } from '$lib/i18n/index';
import type { InstanceData } from '$lib/types/types';
type Props = {
	instances: InstanceData[];
	blocked?: boolean;
	onSelectInstance: (i: InstanceData) => void;
	onCreate: () => void;
	onOpenSettings: () => void;
	onOpenTflSelection: () => void;
	onJoinServer: () => void;
	onOpenSkinManager: () => void;
};
type Item = { id: string; label: string; hint: string; icon: LucideIcon; run: () => void };
export function CommandPalette(props: Props) {
	const [open, setOpen] = useState(false);
	const [query, setQuery] = useState('');
	const [index, setIndex] = useState(0);
	const input = useRef<HTMLInputElement>(null);
	const dialog = useRef<HTMLDivElement>(null);
	const itemRefs = useRef<(HTMLButtonElement | null)[]>([]);
	const close = () => setOpen(false);
	const openPalette = () => {
		setQuery('');
		setIndex(0);
		setOpen(true);
	};
	useEffect(() => {
		const isMac = /Mac/i.test(navigator.platform);
		const external = () => {
			if (!props.blocked) openPalette();
		};
		const key = (e: KeyboardEvent) => {
			if ((isMac ? e.metaKey : e.ctrlKey) && e.key.toLowerCase() === 'k') {
				if (props.blocked && !open) return;
				e.preventDefault();
				if (open) close();
				else openPalette();
			}
		};
		window.addEventListener('tfl:command-palette', external);
		window.addEventListener('keydown', key);
		return () => {
			window.removeEventListener('tfl:command-palette', external);
			window.removeEventListener('keydown', key);
		};
	}, [open, props.blocked]);
	useEffect(() => {
		if (props.blocked) close();
	}, [props.blocked]);
	useLayoutEffect(() => {
		if (!open || !dialog.current) return;
		const trap = modalFocus(dialog.current, close);
		input.current?.focus();
		return () => trap.destroy();
	}, [open]);
	const action = (id: string, label: string, icon: LucideIcon, run: () => void): Item => ({
		id,
		label,
		icon,
		run,
		hint: t('commandPalette.action')
	});
	const items = [
		...props.instances.map((inst): Item => ({
			id: 'instance:' + inst.uuid,
			label: instanceDisplayName(inst),
			hint: inst.mc_version + ' · ' + inst.loader,
			icon: Boxes,
			run: () => props.onSelectInstance(inst)
		})),
		...(['home', 'library'] as const).map((section) =>
			action('nav:' + section, vr(section), Boxes, () => navigate(section))
		),
		action('action:create', t('sidebar.createInstance'), Plus, props.onCreate),
		action('action:tfl-selection', 'TFL Selection', Sparkles, props.onOpenTflSelection),
		action('action:join-server', t('sidebar.joinServer'), Globe, props.onJoinServer),
		action('action:skin-manager', t('skinManager.title'), Shirt, props.onOpenSkinManager),
		action('action:settings', t('sidebar.openSettings'), SettingsIcon, props.onOpenSettings)
	].filter((item) => item.label.toLowerCase().includes(query.trim().toLowerCase()));
	const selected = Math.min(index, Math.max(0, items.length - 1));
	useEffect(() => {
		if (open) itemRefs.current[selected]?.scrollIntoView({ block: 'nearest' });
	}, [open, selected]);
	const run = (item?: Item) => {
		if (!item) return;
		close();
		item.run();
	};
	if (!open) return null;
	return (
		<div className="react-palette-scope">
			<div
				className="overlay"
				role="presentation"
				onClick={(e) => {
					if (e.target === e.currentTarget) close();
				}}
			>
				<div
					ref={dialog}
					className="palette anim-fade-in"
					role="dialog"
					aria-modal="true"
					aria-label={t('commandPalette.searchPlaceholder')}
					tabIndex={-1}
				>
					<div className="input-row" data-search-control>
						<Search size={15} className="search-icon" />
						<input
							ref={input}
							value={query}
							onChange={(e) => {
								setQuery(e.currentTarget.value);
								setIndex(0);
							}}
							onKeyDown={(e) => {
								if (e.key === 'ArrowDown') {
									e.preventDefault();
									setIndex(Math.min(selected + 1, Math.max(0, items.length - 1)));
								} else if (e.key === 'ArrowUp') {
									e.preventDefault();
									setIndex(Math.max(0, selected - 1));
								} else if (e.key === 'Enter') {
									e.preventDefault();
									run(items[selected]);
								}
							}}
							aria-label={t('commandPalette.searchPlaceholder')}
							placeholder={t('commandPalette.searchPlaceholder')}
							type="text"
							autoComplete="off"
							spellCheck={false}
						/>
						<kbd>Esc</kbd>
					</div>
					<div className="items">
						{!items.length && <p className="empty">{t('commandPalette.noResults')}</p>}
						{items.map((item, i) => (
							<button
								key={item.id}
								ref={(node) => {
									itemRefs.current[i] = node;
								}}
								type="button"
								className={'item' + (i === selected ? ' active' : '')}
								onMouseEnter={() => setIndex(i)}
								onFocus={() => setIndex(i)}
								onClick={() => run(item)}
							>
								<item.icon size={15} className="item-icon" />
								<span className="item-label">{item.label}</span>
								<span className="item-hint">{item.hint}</span>
								{i === selected && <CornerDownLeft size={13} className="item-enter" />}
							</button>
						))}
					</div>
				</div>
			</div>
		</div>
	);
}
