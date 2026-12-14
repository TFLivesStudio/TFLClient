import { FolderInput } from 'lucide-react';
import { useStore } from 'zustand';
import { dragDropStore } from '$lib/state/dragDrop';
import { t, i18nState } from '$lib/i18n/index';
import { projectState } from '$lib/state/observable';
const language = projectState(() => i18nState.locale);
export function DragDropOverlay() {
	useStore(language, (s) => s.value);
	const over = useStore(dragDropStore, (s) => s.over);
	return over ? (
		<div className="react-drag-scope">
			<div className="drag-overlay">
				<div className="drag-card">
					<FolderInput size={36} strokeWidth={1.5} />
					<p>{t('importInstance.dropHint')}</p>
				</div>
			</div>
		</div>
	) : null;
}
