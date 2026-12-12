<script lang="ts">
	import { ChartNoAxesColumn, History } from 'lucide-svelte';
	import { getRecentActivity } from '$lib/api/activity';
	import type { ActivityEntry } from '$lib/types/types';
	import { i18nState } from '$lib/i18n/index.svelte';
	import { tr } from '$lib/i18n/experience';

	let { name }: { name: string } = $props();
	let sessions = $state<ActivityEntry[]>([]);
	let failed = $state(false);
	$effect(() => {
		const current = name;
		let live = true;
		void getRecentActivity()
			.then((entries) => {
				if (live) sessions = entries.filter((entry) => entry.instance_name === current);
			})
			.catch(() => {
				if (live) failed = true;
			});
		return () => {
			live = false;
		};
	});
	const weekdays = $derived(
		Array.from({ length: 7 }, (_, day) =>
			new Date(2024, 0, 1 + day).toLocaleDateString(i18nState.locale, { weekday: 'short' })
		)
	);
	const starts = $derived.by(() => {
		const counts = Array<number>(168).fill(0);
		for (const entry of sessions) {
			const start = new Date((entry.ended_at - entry.duration_secs) * 1000);
			counts[((start.getDay() + 6) % 7) * 24 + start.getHours()]++;
		}
		return counts;
	});
	const peak = $derived(Math.max(1, ...starts));
</script>

<div class="instance-activity">
	<section>
		<h3>
			<ChartNoAxesColumn size={15} />{tr('Sesiones por hora de inicio', 'Sessions by start time')}
		</h3>
		<div class="activity-map">
			<span></span>
			{#each Array.from({ length: 24 }, (_, i) => i) as hour (hour)}
				<span>{hour % 2 ? '' : String(hour).padStart(2, '0')}</span>
			{/each}
			{#each weekdays as weekday, day (day)}
				<span>{weekday}</span>
				{#each starts.slice(day * 24, day * 24 + 24) as count, hour (hour)}
					<i
						style:--intensity={count ? 30 + (70 * count) / peak + '%' : '0%'}
						title={weekday + ' ' + hour + ':00 · ' + count}
					></i>
				{/each}
			{/each}
		</div>
	</section>
	<section>
		<h3><History size={15} />{tr('Sesiones recientes', 'Recent sessions')}</h3>
		{#each sessions.slice(0, 5) as session (session.id)}
			<div class="history-entry">
				<span
					>{new Date(session.ended_at * 1000).toLocaleString(i18nState.locale, {
						dateStyle: 'medium',
						timeStyle: 'short'
					})}</span
				>
				<span>{session.mc_version}</span>
				<strong>{Math.floor(session.duration_secs / 60) || '<1'} min</strong>
			</div>
		{:else}
			<p>
				{failed
					? tr('No se pudo leer el historial.', 'Could not load history.')
					: tr('Sin sesiones registradas.', 'No recorded sessions.')}
			</p>
		{/each}
	</section>
</div>

<style>
	.instance-activity {
		display: grid;
		grid-template-columns: 1.1fr 1fr;
		gap: 12px;
		margin-bottom: 12px;
	}
	section {
		min-width: 0;
		border: 1px solid var(--border);
		background: var(--surface-card);
		padding: 16px;
		color: var(--text-secondary);
		font-size: 12px;
		border-radius: var(--border-radius);
	}
	h3 {
		display: flex;
		align-items: center;
		gap: 8px;
		font-size: 14px;
		margin: 0 0 12px;
	}
	.activity-map {
		display: grid;
		grid-template-columns: 36px repeat(24, minmax(0, 1fr));
		gap: 3px;
		align-items: center;
		font-size: 10px;
		font-variant-numeric: tabular-nums;
	}
	i {
		height: 18px;
		background: color-mix(
			in srgb,
			var(--accent) var(--intensity),
			color-mix(in srgb, var(--surface-card), var(--text-secondary) 18%)
		);
		border-radius: var(--border-radius-sm);
	}
	.history-entry {
		display: flex;
		gap: 12px;
		align-items: center;
		justify-content: space-between;
		padding: 7px 0;
		border-top: 1px solid var(--border);
	}
	strong {
		color: var(--text-primary);
	}
	@media (max-width: 985px) {
		.instance-activity {
			grid-template-columns: 1fr;
		}
	}
</style>
