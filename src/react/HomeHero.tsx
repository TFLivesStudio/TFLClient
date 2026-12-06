import { ArrowUpRight, Box, Clock, LoaderCircle, Play } from 'lucide-react';
import type { CSSProperties } from 'react';
import CharacterPanel from '$lib/components/home/CharacterPanel.svelte';
import { t } from '$lib/i18n/index.svelte';
import { vr } from '$lib/i18n/refresh';
import { resolveBanner } from '$lib/visual/banners';
import { instanceDisplayName, instanceEdition } from '$lib/selection-identity';
import { selectInstance } from '$lib/state/instanceState.svelte';
import { openModal } from '$lib/state/uiState.svelte';
import type { InstanceData, MojangProfile } from '$lib/types/types';
import { LegacyView } from './LegacyView';
import { useInstanceIcon } from './useInstanceIcon';

interface HeroProps {
	instance: InstanceData;
	artwork: string;
	running: boolean;
	launching: boolean;
	error: string | null;
	lastPlayed: string | null;
	duration: string | null;
	premium: boolean;
	accountUuid: string | null;
	profile: MojangProfile | null;
	onPlay: () => void;
}

export function HomeHero({
	instance,
	artwork,
	running,
	launching,
	error,
	lastPlayed,
	duration,
	premium,
	accountUuid,
	profile,
	onPlay
}: HeroProps) {
	const banner = resolveBanner(instance.mc_version, artwork);
	const name = instanceDisplayName(instance);
	const icon = useInstanceIcon(instance);
	const background = {
		'--hero-image': banner.url ? `url("${banner.url}")` : 'none',
		'--banner-position': banner.position
	} as CSSProperties;

	return (
		<section
			className={`hero${launching ? ' launching' : ''}${running ? ' running' : ''}`}
			data-banner-source={banner.source}
			data-banner-id={banner.id}
			style={background}
		>
			<div className="hero-art" aria-hidden="true" />
			<div className="hero-light" aria-hidden="true" />
			<div className="hero-identity">
				<div className="hero-edition" data-instance-artwork={instance.uuid}>
					{icon ? <img src={icon} alt="" /> : <Box size={18} />}
					<span>Minecraft {instance.mc_version}</span>
				</div>
				<h1 className="hero-name">{name}</h1>
				<div className="hero-meta">
					<span className="hero-badge">{instanceEdition(instance)}</span>
					{running && <span className="hero-status">{t('home.runningBadge')}</span>}
					<span>
						<Clock size={14} />
						{lastPlayed ?? t('home.neverPlayed')}
					</span>
					{duration && <span>{duration}</span>}
				</div>
				<div className="hero-actions">
					<button
						type="button"
						data-pixel-control="primary"
						className="tfl-btn vr-control primary"
						disabled={launching}
						aria-busy={launching}
						onClick={onPlay}
					>
						{launching ? (
							<LoaderCircle size={19} aria-hidden="true" />
						) : (
							<Play size={19} fill="currentColor" aria-hidden="true" />
						)}
						{t(launching ? 'home.launching' : 'home.play')}
					</button>
					<button
						type="button"
						className="hero-detail"
						aria-label={`${vr('open')} ${name}`}
						onClick={() => selectInstance(instance)}
					>
						<ArrowUpRight size={21} />
					</button>
				</div>
				{launching && (
					<p className="launch-caption" role="status">
						{vr('launch')}
					</p>
				)}
				{error && (
					<p className="launch-error" role="alert">
						{error}
					</p>
				)}
			</div>
			<div className="hero-character">
				<div className="character-stage" aria-hidden="true" />
				<LegacyView
					component={CharacterPanel}
					props={{
						isPremium: premium,
						accountUuid,
						profile,
						launching,
						onOpenSkinManager: () => openModal('skinManager')
					}}
				/>
			</div>
		</section>
	);
}
