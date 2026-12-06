import { useEffect, useRef, useState } from 'react';
import { Pencil } from 'lucide-react';
import { useStore } from 'zustand';
import { convertFileSrc } from '@tauri-apps/api/core';
import {
	getCharacterProfile,
	getFavoriteServers,
	getInstanceIconPath,
	getRecentActivity,
	getSystemStatus,
	launchInstance,
	patchSettings
} from '$lib/api';
import { t, i18nState } from '$lib/i18n/index.svelte';
import { tr } from '$lib/i18n/experience';
import { react as playReaction } from '$lib/scenes/reactions.svelte';
import { appState } from '$lib/state/state.svelte';
import { gameSession } from '$lib/state/gameSession.svelte';
import { multiInstanceWarningKind } from '$lib/state/launch';
import { openModal, openSettingsAt } from '$lib/state/uiState.svelte';
import { visual, instanceVisual } from '$lib/visual/preferences.svelte';
import ConfirmDialog from '$lib/components/ui/ConfirmDialog.svelte';
import HomeEmptyState from '$lib/components/home/HomeEmptyState.svelte';
import FavoriteServersPanel from '$lib/components/home/FavoriteServersPanel.svelte';
import RecentActivityPanel from '$lib/components/home/RecentActivityPanel.svelte';
import SystemStatusPanel from '$lib/components/home/SystemStatusPanel.svelte';
import type { ActivityEntry, FavoriteServer, MojangProfile, SystemStatus } from '$lib/types/types';
import { HomeHero } from './HomeHero';
import { LegacyView } from './LegacyView';
import { projectLegacyState } from './legacy.svelte';

const home = projectLegacyState(() => {
	const featured = appState.instances.reduce<(typeof appState.instances)[number] | null>(
		(latest, instance) => {
			if (instance.server_type) return latest;
			return !latest || instance.last_played > latest.last_played ? instance : latest;
		},
		null
	);
	const sessions = gameSession.running;
	return {
		featured,
		running: featured ? sessions.some((session) => session.name === featured.name) : false,
		warning: multiInstanceWarningKind(
			featured ? sessions.filter((session) => session.name !== featured.name) : [],
			appState.currentUser?.uuid
		),
		artwork: featured ? instanceVisual(featured.uuid).artwork : 'auto',
		account: appState.currentUser,
		panels: { ...visual.home },
		locale: i18nState.locale
	};
});

function relativeDayLabel(unixSeconds: number) {
	const days = Math.floor((Date.now() - unixSeconds * 1000) / 86_400_000);
	if (days <= 0) return t('instanceDetail.playedToday');
	if (days === 1) return t('instanceDetail.playedYesterday');
	return t('instanceDetail.playedDaysAgo', { days });
}

function durationLabel(seconds: number) {
	const h = Math.floor(seconds / 3600);
	const m = Math.floor((seconds % 3600) / 60);
	return h > 0
		? t('instanceDetail.playTimeHours', { h, m })
		: t('instanceDetail.playTimeMinutes', { m });
}

export function HomeView() {
	const { featured, running, warning, artwork, account, panels } = useStore(
		home,
		(state) => state.value
	);
	const [servers, setServers] = useState<FavoriteServer[]>([]);
	const [activity, setActivity] = useState<ActivityEntry[]>([]);
	const [activityIcons, setActivityIcons] = useState<Record<string, string | null>>({});
	const [systemStatus, setSystemStatus] = useState<SystemStatus | null>(null);
	const [loadingSystem, setLoadingSystem] = useState(true);
	const [systemAttempt, retrySystem] = useState(0);
	const [profile, setProfile] = useState<{ uuid: string; value: MojangProfile } | null>(null);
	const [confirm, setConfirm] = useState(false);
	const [launching, setLaunching] = useState(false);
	const [launchError, setLaunchError] = useState<string | null>(null);
	const launchInProgress = useRef(false);
	const accountUuid = account?.uuid;
	const hasFeatured = Boolean(featured);

	useEffect(() => {
		if (!hasFeatured || !panels.servers) return;
		let active = true;
		void getFavoriteServers()
			.then((list) => {
				if (active) setServers(list.slice(0, 4));
			})
			.catch(() => {
				if (active) setServers([]);
			});
		return () => {
			active = false;
		};
	}, [hasFeatured, panels.servers]);

	useEffect(() => {
		if (!hasFeatured || !panels.activity) return;
		let active = true;
		void (async () => {
			try {
				const entries = await getRecentActivity(5);
				if (!active) return;
				setActivity(entries);
				const names = [...new Set(entries.map((entry) => entry.instance_name))];
				const icons = await Promise.all(
					names.map(async (name) => {
						const path = await getInstanceIconPath(name).catch(() => null);
						return [name, path ? convertFileSrc(path) : null] as const;
					})
				);
				if (active) setActivityIcons(Object.fromEntries(icons));
			} catch {
				if (active) {
					setActivity([]);
					setActivityIcons({});
				}
			}
		})();
		return () => {
			active = false;
		};
	}, [hasFeatured, panels.activity]);

	useEffect(() => {
		if (!hasFeatured || !panels.system) return;
		let active = true;
		setLoadingSystem(true);
		void getSystemStatus()
			.catch(() => null)
			.then((status) => {
				if (!active) return;
				setSystemStatus(status);
				setLoadingSystem(false);
			});
		return () => {
			active = false;
		};
	}, [hasFeatured, panels.system, systemAttempt]);

	useEffect(() => {
		if (!accountUuid || !hasFeatured) return;
		let active = true;
		void getCharacterProfile(accountUuid)
			.then((value) => {
				if (active) setProfile({ uuid: accountUuid, value });
			})
			.catch(() => {
				if (active) setProfile(null);
			});
		return () => {
			active = false;
		};
	}, [accountUuid, hasFeatured]);

	async function launch(name: string, remember = false) {
		if (launchInProgress.current) return;
		launchInProgress.current = true;
		setLaunching(true);
		setLaunchError(null);
		try {
			if (remember && appState.settings) {
				await patchSettings({ multi_instance_warning_dismissed: true })
					.then(() => {
						if (appState.settings) appState.settings.multi_instance_warning_dismissed = true;
					})
					.catch(() => {});
			}
			playReaction('launch');
			await launchInstance(name);
		} catch (error) {
			setLaunchError(String(error));
			playReaction('error');
		} finally {
			launchInProgress.current = false;
			setLaunching(false);
		}
	}

	const showDashboard = panels.servers || panels.activity || panels.system;
	const customize = tr('Personalizar Inicio', 'Customize Home');
	return (
		<div className="home-shell">
			{featured ? (
				<div className={`home-rich vr-stagger${showDashboard ? ' has-dashboard' : ''}`}>
					<HomeHero
						instance={featured}
						artwork={artwork}
						running={running}
						accountUuid={accountUuid ?? null}
						premium={Boolean(account && account.user_type !== 'Cracked')}
						profile={profile?.uuid === accountUuid ? (profile?.value ?? null) : null}
						launching={launching}
						error={launchError}
						lastPlayed={featured.last_played ? relativeDayLabel(featured.last_played) : null}
						duration={
							(featured.play_time_secs ?? 0) >= 60
								? durationLabel(featured.play_time_secs ?? 0)
								: null
						}
						onPlay={() => {
							if (warning && appState.settings?.multi_instance_warning_dismissed !== true) {
								setConfirm(true);
							} else {
								void launch(featured.name);
							}
						}}
					/>
					{showDashboard && (
						<div className="dash-grid">
							{panels.servers && (
								<LegacyView
									component={FavoriteServersPanel}
									props={{
										servers,
										onSeeAll: () => openModal('joinServer')
									}}
								/>
							)}
							{panels.activity && (
								<LegacyView
									component={RecentActivityPanel}
									props={{
										activity,
										iconUrls: activityIcons,
										relativeDayLabel,
										durationLabel
									}}
								/>
							)}
							{panels.system && (
								<LegacyView
									component={SystemStatusPanel}
									props={{
										status: systemStatus,
										loading: loadingSystem,
										onRetry: () => retrySystem((attempt) => attempt + 1)
									}}
								/>
							)}
						</div>
					)}
					{confirm && (
						<LegacyView
							component={ConfirmDialog}
							props={{
								title: t('instanceDetail.multiInstanceTitle'),
								message: t(
									warning === 'same-account'
										? 'instanceDetail.multiInstanceSameAccount'
										: 'instanceDetail.multiInstanceDifferentAccount'
								),
								confirmLabel: t('instanceDetail.multiInstanceProceed'),
								checkboxLabel: t('instanceDetail.multiInstanceDontAskAgain'),
								onConfirm: (checked: boolean) => {
									setConfirm(false);
									void launch(featured.name, checked);
								},
								onCancel: () => setConfirm(false)
							}}
						/>
					)}
				</div>
			) : (
				<LegacyView component={HomeEmptyState} props={{}} />
			)}
			<div className="home-customize">
				<button
					type="button"
					className="vr-control"
					title={customize}
					aria-label={customize}
					onClick={() => openSettingsAt('home')}
				>
					<Pencil size={16} />
				</button>
			</div>
		</div>
	);
}
