import { lazy } from 'react';
import { navigate } from '$lib/visual/navigation.svelte';

const goHome = () => navigate('home');

export const PreferencesWorkspace = lazy(async () => {
	const { default: Panel } = await import('./settings/SettingsPanel');
	return {
		default: () => <Panel onClose={goHome} workspace />
	};
});

export const StudioWorkspace = lazy(async () => {
	const { default: Panel } = await import('./SkinStudio');
	return {
		default: () => <Panel onClose={goHome} workspace />
	};
});
