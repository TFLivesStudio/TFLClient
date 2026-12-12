<script lang="ts">
	import { Cpu, MemoryStick, Terminal, Network, Folder } from 'lucide-svelte';
	import type { InstanceData, ServerConnectionInfo, ServerStatus } from '$lib/types/types';
	import { vr } from '$lib/i18n/refresh';
	import { tr } from '$lib/i18n/experience';
	import { pingServer } from '$lib/api/servers';
	let {
		instance,
		running,
		connection,
		onConsole,
		onFiles
	}: {
		instance: InstanceData;
		running: boolean;
		connection: ServerConnectionInfo | null;
		onConsole: () => void;
		onFiles: () => void;
	} = $props();

	let history = $state<Sample[]>([]);
	let visible = $state(!document.hidden);
	let seconds = $state(60);
	import { appendSample, sampleStats, chartPath, type Sample } from '$lib/console/model';
	import { getConsoleMetrics } from '$lib/api/instances';
	const latest = $derived(history.at(-1));
	const metrics = $derived([
		{
			key: 'cpu',
			title: tr('Procesador', 'Processor'),
			icon: Cpu,
			value: latest?.total,
			unit: '%',
			ceiling: 100
		},
		{
			key: 'ram',
			title: tr('Memoria', 'Memory'),
			icon: MemoryStick,
			value: latest?.ram,
			unit: ' MB',
			ceiling: Math.max(instance.max_memory ?? 1024, ...history.map((sample) => sample.ram ?? 0))
		}
	] as const);
	$effect(() => {
		const name = instance.name;
		if (!running) {
			history = [];
			return;
		}
		if (!visible) return;
		let active = true;
		let timer: ReturnType<typeof setTimeout>;
		async function sample() {
			const reading = await getConsoleMetrics(name).catch(() => null);
			if (!active) return;
			history = appendSample(history, sampleStats(reading));
			timer = setTimeout(sample, 2000);
		}
		void sample();
		return () => {
			active = false;
			clearTimeout(timer);
		};
	});
	let live = $state<ServerStatus | null>(null);
	$effect(() => {
		const port = connection?.port;
		const lan = connection?.local_ip;
		live = null;
		if (!running || !port || !visible) return;
		let stale = false;
		let timer: ReturnType<typeof setTimeout> | undefined;
		async function poll() {
			try {
				let status = await pingServer(`127.0.0.1:${port}`);
				if (!stale && !status.online && lan && lan !== '127.0.0.1')
					status = await pingServer(`${lan}:${port}`);
				if (!stale) live = status.online ? status : null;
			} catch {
				if (!stale) live = null;
			} finally {
				if (!stale) timer = setTimeout(poll, 15000);
			}
		}
		void poll();
		return () => {
			stale = true;
			clearTimeout(timer);
		};
	});
</script>

<svelte:document onvisibilitychange={() => (visible = !document.hidden)} />
<section class="server-dashboard">
	<div class="server-facts">
		<div>
			<span>{vr('status')}</span><strong class:online={running}
				>{running ? vr('running') : vr('stopped')}</strong
			>
		</div>
		<div>
			<span>{vr('server')}</span><strong>{instance.server_type} · {instance.mc_version}</strong>
		</div>
		<div>
			<span><Network size={13} /> LAN</span><strong
				>{connection?.local_ip ? `${connection.local_ip}:${connection.port}` : '—'}</strong
			>
		</div>
		<div>
			<span>{tr('Jugadores', 'Players')}</span>
			<strong
				>{live?.players_online != null && live.players_max != null
					? `${live.players_online} / ${live.players_max}`
					: tr('Sin datos', 'No data')}</strong
			>
		</div>
	</div>
	<div class="metric-row">
		{#each metrics as metric (metric.key)}
			{@const Icon = metric.icon}
			<section class="metric">
				<header>
					<Icon size={16} />{metric.title}<strong
						>{metric.value == null
							? '—'
							: metric.value.toFixed(metric.key === 'cpu' ? 1 : 0) + metric.unit}</strong
					>
				</header>
				<div class="plot">
					{#if latest && metric.value != null}
						<svg viewBox="0 0 400 100" preserveAspectRatio="none" aria-hidden="true">
							<path
								d={chartPath(history, metric.key, 'total', latest.time, seconds, metric.ceiling)}
								fill="none"
								vector-effect="non-scaling-stroke"
								stroke="currentColor"
								stroke-width="2"
							/>
						</svg>
					{:else}
						<span
							>{running
								? tr('Esperando datos…', 'Waiting for data…')
								: tr('Servidor detenido', 'Server stopped')}</span
						>
					{/if}
				</div>
			</section>
		{/each}
	</div>
	<div class="server-links">
		<button class="vr-control" onclick={onConsole}><Terminal size={17} />{vr('console')}</button
		><button class="vr-control" onclick={onFiles}><Folder size={17} />{vr('technical')}</button>
		<div class="ranges">
			{#each [30, 60, 180] as duration (duration)}
				<button
					type="button"
					class="vr-control"
					aria-pressed={seconds === duration}
					onclick={() => (seconds = duration)}>{duration} s</button
				>
			{/each}
		</div>
	</div>
</section>

<style>
	.server-dashboard {
		border: 1px solid var(--border);
		border-radius: var(--border-radius);
		background: var(--surface-card);
		padding: 14px;
		margin-bottom: 12px;
	}
	.metric-row {
		display: grid;
		grid-template-columns: repeat(2, minmax(0, 1fr));
		gap: 12px;
		margin: 14px 0;
	}
	.metric {
		background: var(--bg-input);
		border: 1px solid var(--border);
		padding: 12px;
		border-radius: var(--border-radius-sm);
		color: var(--text-accent);
	}
	.metric:nth-child(2) {
		color: var(--color-success);
	}
	.metric header,
	.ranges {
		display: flex;
		gap: 8px;
		align-items: center;
		font-size: var(--text-small);
	}
	.metric strong,
	.ranges {
		margin-left: auto;
	}
	.metric strong {
		color: var(--text-primary);
	}
	.plot {
		margin-top: 8px;
		height: clamp(78px, 12vh, 148px);
		background: repeating-linear-gradient(to bottom, var(--border) 0 1px, transparent 1px 25%);
		display: grid;
		place-items: center;
	}
	.plot span {
		font-size: 12px;
		color: var(--text-muted);
	}
	svg {
		width: 100%;
		height: 100%;
	}
	:global(html[data-visual='pixel']) :is(.metric, .server-dashboard) {
		clip-path: var(--pixel-cut);
		border-radius: 0;
	}
	.server-facts {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(135px, 1fr));
		gap: 18px;
		padding: 4px 0;
	}
	.server-facts > div {
		display: flex;
		flex-direction: column;
		gap: 6px;
	}
	.server-facts span {
		display: flex;
		align-items: center;
		gap: 5px;
		color: var(--text-muted);
		font-size: var(--text-caption);
	}
	.server-facts strong {
		font-size: var(--text-small);
		font-weight: 600;
		overflow-wrap: anywhere;
	}
	.online {
		color: var(--color-success);
	}
	.server-links {
		display: flex;
		flex-wrap: wrap;
		gap: 10px;
	}
	@media (max-width: 850px) {
		.server-facts {
			grid-template-columns: 1fr 1fr;
			gap: 16px;
		}
	}
</style>
