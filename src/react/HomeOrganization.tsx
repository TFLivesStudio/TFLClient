import { Field, Label, Switch } from '@headlessui/react';
import { useStore } from 'zustand';
import { Cpu, Globe2, History, Zap } from 'lucide-react';
import { tr } from '$lib/i18n/experience';
import { i18nState } from '$lib/i18n/index.svelte';
import { setVisual, visual } from '$lib/visual/preferences.svelte';
import { projectLegacyState } from './legacy.svelte';
import { HomeView } from './HomeView';

const homePreferences = projectLegacyState(() => ({ ...visual.home, locale: i18nState.locale }));
const controls = [
	['recent', Zap, 'Acceso rápido', 'Quick play'],
	['servers', Globe2, 'Mis servidores', 'My servers'],
	['activity', History, 'Actividad reciente', 'Recent activity'],
	['system', Cpu, 'Estado del equipo', 'System status']
] as const;

export function HomeOrganization() {
	const prefs = useStore(homePreferences, (store) => store.value);
	return (
		<div className="home-organization">
			<div className="home-organization-preview" inert aria-hidden="true">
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
