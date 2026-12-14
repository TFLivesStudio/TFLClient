import { useLayoutEffect, useRef, useState, type CSSProperties } from 'react';
import { Field, Label, Switch } from '@headlessui/react';
import { useStore } from 'zustand';
import { Cpu, Globe2, History, Zap } from 'lucide-react';
import { tr } from '$lib/i18n/experience';
import { i18nState } from '$lib/i18n/index';
import { setVisual, visual } from '$lib/visual/preferences';
import { projectState } from '$lib/state/observable';
import { HomeView } from './HomeView';

const homePreferences = projectState(() => ({ ...visual.home, locale: i18nState.locale }));
const controls = [
	['recent', Zap, 'Acceso rápido', 'Quick play'],
	['servers', Globe2, 'Mis servidores', 'My servers'],
	['activity', History, 'Actividad reciente', 'Recent activity'],
	['system', Cpu, 'Estado del equipo', 'System status']
] as const;

export function HomeOrganization() {
	const prefs = useStore(homePreferences, (store) => store.value);
	const frame = useRef<HTMLDivElement>(null);
	const [size, setSize] = useState({ width: 1000, height: 640, scale: 0.5 });
	useLayoutEffect(() => {
		const el = frame.current;
		if (!el) return;
		const update = () => {
			const width = Math.max(1, window.innerWidth - 96),
				height = Math.max(390, window.innerHeight - 58);
			const scale = Math.min(
				1,
				el.clientWidth / width,
				Math.max(210, window.innerHeight * 0.66) / height
			);
			setSize((old) =>
				old.width === width && old.height === height && Math.abs(old.scale - scale) < 0.001
					? old
					: { width, height, scale }
			);
		};
		const observer = new ResizeObserver(update);
		observer.observe(el);
		window.addEventListener('resize', update);
		update();
		return () => {
			observer.disconnect();
			window.removeEventListener('resize', update);
		};
	}, []);
	return (
		<div className="home-organization">
			<div
				ref={frame}
				className="home-organization-preview"
				style={
					{
						height: size.height * size.scale,
						'--preview-scale': size.scale,
						'--preview-width': size.width + 'px',
						'--preview-height': size.height + 'px'
					} as CSSProperties
				}
				inert
				aria-hidden="true"
			>
				<HomeView preview />
			</div>
			<div className="home-organization-controls">
				{controls.map(([key, Icon, es, en]) => (
					<Field key={key} className="home-organization-control">
						<Icon size={16} />
						<Label>{tr(es, en)}</Label>
						<Switch
							checked={prefs[key]}
							onChange={(value) => setVisual('home', { ...visual.home, [key]: value })}
							className="home-switch"
						>
							<span />
						</Switch>
					</Field>
				))}
			</div>
		</div>
	);
}
