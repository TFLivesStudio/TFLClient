import { FolderInput } from 'lucide-react';
import { useStore } from 'zustand';
import { dragDrop } from '$lib/state/dragDrop.svelte';
import { t, i18nState } from '$lib/i18n/index.svelte';
import { projectLegacyState } from './legacy.svelte';
const state = projectLegacyState(() => ({ over: dragDrop.over, locale: i18nState.locale }));
export function DragDropOverlay() {
	const { over } = useStore(state, (s) => s.value);
	return over ? <div className="react-drag-scope"><div className="drag-overlay"><div className="drag-card">
		<FolderInput size={36} strokeWidth={1.5} /><p>{t('importInstance.dropHint')}</p>
	</div></div></div> : null;
}
