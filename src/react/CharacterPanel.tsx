import { useState } from 'react';
import { useStore } from 'zustand';
import { fallbackSkin } from '$lib/visual/offlineSkin';
import { downloadTasks } from '$lib/state/downloadState';
import { reaction } from '$lib/scenes/reactions';
import { scenes } from '$lib/scenes/preferences';
import { t } from '$lib/i18n/index';
import { tr } from '$lib/i18n/experience';
import type { MojangProfile } from '$lib/types/types';
import { CharacterViewer } from './CharacterViewer';
import { projectState } from '$lib/state/observable';

const activity = projectState(() => ({
	working: Object.values(downloadTasks).some((task) => !task.failed),
	event: scenes.global.reactive ? reaction.kind : ('idle' as const)
}));

type Props = {
	accountUuid: string | null;
	username?: string;
	isPremium: boolean;
	profile: MojangProfile | null;
	active?: boolean;
};

/** React owns the hero and renderer; the shared download/reaction stores are still legacy. */
export function CharacterPanel({ accountUuid, username = '', isPremium, profile, active = true }: Props) {
	const { working, event } = useStore(activity, (s) => s.value);
	const activeSkin = profile?.skins.find((skin) => skin.state === 'ACTIVE');
	const activeCape = profile?.capes.find((cape) => cape.state === 'ACTIVE');
	const [brokenUrl, setBrokenUrl] = useState<string | null>(null);
	const failed = !!activeSkin?.url && activeSkin.url === brokenUrl;
	const texture = !failed && activeSkin?.url
		? { url: activeSkin.url, model: activeSkin.variant === 'SLIM' ? 'slim' as const : 'default' as const }
		: accountUuid && profile ? fallbackSkin(username) : null;
	return (
		<>
			<div className="character-figure">
				{accountUuid && texture ? (
					<CharacterViewer key={accountUuid} skinUrl={texture.url} model={texture.model}
						capeUrl={activeCape?.url ?? null} width={220} height={320} zoom={0.9} active={active} fit="home"
						event={event === 'launch' ? 'launch' : working ? 'prepare' : event}
						onSkinError={() => { if (activeSkin?.url) setBrokenUrl(activeSkin.url); }} />
				) : accountUuid ? <div className="character-loading-space" style={{width:220,height:320}} aria-busy="true" aria-label={tr('Cargando personaje','Loading character')}/> : (
					<div className="no-account-orb" aria-hidden="true">
						<svg viewBox="0 0 64 64" width={36} height={36}>
							{[[18.5,32],[45.5,32],[32,18.5],[32,45.5]].map(([x,y]) =>
								<rect key={x + ':' + y} x={x - 7.8} y={y - 7.8} width={15.6} height={15.6} rx={2} fill="currentColor" transform={`rotate(45 ${x} ${y})`} />)}
						</svg>
					</div>
				)}
			</div>
			{accountUuid && !isPremium && <p className="account-caption">{tr('Cuenta offline', 'Offline account')}</p>}
			{!accountUuid && <p className="account-caption">{t('home.noAccountCaption')}</p>}
			{failed && <p className="skin-error" role="status">{tr('Se muestra la apariencia local.', 'Showing a local outfit.')}</p>}
		</>
	);
}
