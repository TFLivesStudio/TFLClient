import { useStore } from 'zustand';
import { Download, AlertTriangle } from 'lucide-react';
import { downloadTasks } from '$lib/state/downloadState.svelte';
import { t as tr, type TranslationKey, i18nState } from '$lib/i18n/index.svelte';
import { projectLegacyState } from './legacy.svelte';

const STAGE_LABEL_KEY: Record<string, TranslationKey> = {
	resolving: 'downloadProgressBar.resolving',
	library: 'downloadProgressBar.library',
	asset: 'downloadProgressBar.asset',
	native: 'downloadProgressBar.native',
	client: 'downloadProgressBar.client',
	verifying: 'downloadProgressBar.verifying',
	extracting: 'downloadProgressBar.extracting',
	processing: 'downloadProgressBar.processing',
	jre: 'downloadProgressBar.jre',
	downloading: 'downloadProgressBar.downloading',
	generic: 'downloadProgressBar.generic'
};

// Las tareas se identifican internamente como "fabric:1.21.1",
// "selection:tfl-selection-1.8.9", "java:25" — mostrar eso tal cual es
// ilegible para el usuario, así que se separa en un rótulo prolijo.
function taskLabel(task: string): string {
	const [kind, ...rest] = task.split(':');
	const id = rest.join(':');
	switch (kind) {
		case 'minecraft':
			return `Minecraft ${id}`;
		case 'fabric':
			return `Fabric — ${id}`;
		case 'forge':
			return `Forge — ${id}`;
		case 'neoforge':
			return `NeoForge — ${id}`;
		case 'quilt':
			return `Quilt — ${id}`;
		case 'ornithe':
			return `Ornithe Gen2 — ${id}`;
		case 'java':
			return `Java ${id}`;
		case 'selection':
			return 'TFLClient';
		default:
			return task;
	}
}
const state = projectLegacyState(() => ({ tasks: Object.values(downloadTasks).map((task) => ({ ...task })), locale: i18nState.locale }));
export function DownloadProgressBar() {
	const { tasks } = useStore(state, (s) => s.value);
	return tasks.length ? <div className="react-download-scope"><div className="progress-stack" aria-live="polite">
		{tasks.map((task) => {
			const percent = task.itemTotal > 0 ? Math.max(0, Math.min(100, task.itemCurrent / task.itemTotal * 100)) : undefined;
			return <div key={task.task} className={'progress-card' + (task.failed ? ' failed' : '')}>
				<div className="progress-header">{task.failed ? <AlertTriangle size={14} /> : <Download size={14} />}
					<span className="progress-title">{taskLabel(task.task)}</span></div>
				{task.failed ? <p className="progress-error" role="alert">{task.failed}</p> : <>
					<p className="progress-sub">{STAGE_LABEL_KEY[task.stage] ? tr(STAGE_LABEL_KEY[task.stage]) : task.stage}{task.currentItem && ' — ' + task.currentItem}</p>
					<div className="progress-track" role="progressbar" aria-label={taskLabel(task.task)} aria-valuemin={0} aria-valuemax={100} aria-valuenow={percent}>
						<div className={'progress-fill' + (percent === undefined ? ' indeterminate' : '')} style={{ width: percent === undefined ? undefined : percent + '%' }} />
					</div>
					{task.itemTotal > 0 && <p className="progress-count">{task.itemCurrent} / {task.itemTotal}</p>}
				</>}
			</div>;
		})}
	</div></div> : null;
}
