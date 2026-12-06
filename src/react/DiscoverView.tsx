import { ArrowUpRight, Box } from 'lucide-react';
import { useStore } from 'zustand';
import { vr } from '$lib/i18n/refresh';
import { appState } from '$lib/state/state.svelte';
import { experience } from '$lib/state/experience.svelte';
import { i18nState } from '$lib/i18n/index.svelte';
import { tr } from '$lib/i18n/experience';
import { openModal, openContentExplorer } from '$lib/state/uiState.svelte';
import { InstanceMark } from './InstanceMark';
import Tfl from '$lib/icons/Tfl.svelte';
import { LegacyView } from './LegacyView';
import { projectLegacyState } from './legacy.svelte';

const discover = projectLegacyState(() => ({
	clients: appState.instances.filter((instance) => !instance.server_type),
	advanced: experience.mode === 'advanced',
	locale: i18nState.locale
}));

export function DiscoverView() {
	const { clients, advanced } = useStore(discover, (state) => state.value);
	return (
		<section className="vr-page discover-view tfl-workspace" aria-labelledby="discover-heading">
			<header className="tfl-workspace-heading">
				<h1 id="discover-heading">{vr('discover')}</h1>
				<button type="button" className="vr-control" onClick={() => openModal('importInstance')}>
					<Box size={17} />
					{tr('Importar una instancia', 'Import an instance')}
				</button>
			</header>
			<article className="vr-editorial">
				<img className="tfl-editorial-art" src="/wallpapers/pack-mountain-vista.jpg" alt="" />
				<div className="tfl-editorial-copy">
					<h2>{vr('selection')}</h2>
					<p>{vr('selectionSub')}</p>
					<button
						type="button"
						data-pixel-control="primary"
						className="vr-control primary"
						onClick={() => openModal('tflSelection')}
					>
						{vr('selectionAction')}
						<ArrowUpRight size={17} />
					</button>
				</div>
				<div className="tfl-editorial-mark" aria-hidden="true">
					<LegacyView component={Tfl} props={{}} />
				</div>
			</article>
			{advanced && (
				<div className="discover-context">
					<h2>{vr('contextual')}</h2>
					<p className="vr-muted">{vr('contextualHint')}</p>
					{clients.length === 0 ? (
						<p className="vr-muted">{vr('noExplore')}</p>
					) : (
						<div className="context-list">
							{clients.map((instance) => (
								<button
									key={instance.uuid}
									type="button"
									data-tfl-material="row"
									onClick={() =>
										openContentExplorer({
											instance,
											kind: instance.loader === 'vanilla' ? 'resourcepack' : 'mod'
										})
									}
								>
									<InstanceMark instance={instance} />
									<span>
										<strong>{instance.name}</strong>
										<small>
											{instance.mc_version} · {instance.loader}
										</small>
									</span>
									<ArrowUpRight size={17} />
								</button>
							))}
						</div>
					)}
				</div>
			)}
		</section>
	);
}
