import { lazy } from 'react';
import { navigate } from '$lib/visual/navigation.svelte';
import { LegacyView } from './LegacyView';

const goHome = () => navigate('home');

export const PreferencesWorkspace = lazy(async () => {
	const { default: Panel } = await import('$lib/components/settings/SettingsPanel.svelte');
	return {
		default: () => <LegacyView component={Panel} props={{ onClose: goHome, workspace: true }} />
	};
});

export const StudioWorkspace = lazy(async () => {
	const { default: Panel } = await import('$lib/components/library/SkinManagerModal.svelte');
	return {
		default: () => <LegacyView component={Panel} props={{ onClose: goHome, workspace: true }} />
	};
});
