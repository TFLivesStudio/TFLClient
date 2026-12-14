import { useEffect, useRef, useState, type CSSProperties } from 'react';
import {
	Cpu,
	MemoryStick,
	HardDrive,
	Network,
	Activity,
	Monitor,
	GripVertical,
	Settings2,
	ArrowUp,
	ArrowDown,
	Info,
	X
} from 'lucide-react';
import { tr } from '$lib/i18n/experience';
import { w } from '$lib/i18n/workbench';
import { experience, type ExperienceMode } from '$lib/state/experience';
import { reorderHandle } from '$lib/console/reorder';
import {
	chartPath,
	monitorOf,
	processOf,
	type Sample,
	type ConsoleReading,
	type Metric,
	type ConsolePreferences
} from '$lib/console/model';
import { byteSize, metricSnapshot } from '$lib/console/metrics';
import { metricLabel } from '$lib/console/labels';
import './console.css';
const icons = {
	cpu: Cpu,
	ram: MemoryStick,
	storage: HardDrive,
	network: Network,
	disk: Activity,
	gpu: Monitor
};
function Handle({
	metric,
	drop,
	label
}: {
	metric: Metric;
	drop: (from: Metric, to: Metric) => void;
	label: string;
}) {
	const ref = useRef<HTMLButtonElement>(null),
		latest = useRef(drop);
	latest.current = drop;
	useEffect(() => {
		if (!ref.current) return;
		const action = reorderHandle(ref.current, { metric, drop: (a, b) => latest.current(a, b) });
		return () => action.destroy();
	}, [metric]);
	return (
		<button type="button" className="drag-handle" aria-label={label} ref={ref}>
			<GripVertical size={12} />
		</button>
	);
}
type Props = {
	history: Sample[];
	current?: ConsoleReading | null;
	p: ConsolePreferences;
	selected?: Metric | null;
	onMove: (m: Metric, d: number) => void;
	onDrop: (a: Metric, b: Metric) => void;
	onSelect?: (m: Metric) => void;
	mode?: ExperienceMode;
	running?: boolean;
};
export function MetricCards({
	history,
	current = null,
	p,
	selected = null,
	onMove,
	onDrop,
	onSelect,
	mode,
	running = true
}: Props) {
	const dragged = useRef<Metric | null>(null);
	const [detail, setDetail] = useState<Metric | null>(null);
	const dialog = useRef<HTMLDialogElement>(null);
	const live = !onSelect;
	useEffect(() => {
		const el = dialog.current;
		if (detail && el && !el.open) el.showModal();
		else if (!detail && el?.open) el.close();
	}, [detail]);
	const advanced = (mode ?? experience.mode) === 'advanced';
	const activeMetrics = p.order.filter((m) => p.visible[m]),
		end = history.at(-1)?.time ?? Date.now(),
		monitor = monitorOf(current),
		additionalGpus = monitor?.gpus.slice(1) ?? [],
		process = processOf(current);
	function name(metric: Metric) {
		return metricLabel(metric);
	}
	function scope(value: string) {
		return value === 'process_tree'
			? tr('Árbol de instancia', 'Instance process tree')
			: value === 'process'
				? tr('Proceso de instancia', 'Instance process')
				: value === 'machine_interfaces'
					? tr('Interfaces del equipo', 'Computer interfaces')
					: value === 'instance_volume'
						? tr('Volumen de instancia', 'Instance volume')
						: value === 'machine_disks'
							? tr('Discos del equipo', 'Computer disks')
							: value === 'machine_adapter'
								? tr('GPU del equipo', 'Computer GPU')
								: tr('No disponible', 'Unavailable');
	}
	function display(metric: Metric, value: number | null) {
		return value === null
			? '—'
			: metric === 'cpu' || metric === 'gpu'
				? `${value.toFixed(1)}%`
				: metric === 'ram'
					? byteSize(value * 1048576)
					: byteSize(value, metric === 'network' || metric === 'disk');
	}
	function maximum(metric: Metric) {
		const snapshot = metricSnapshot(current, metric, p.cpuMode);
		if (snapshot.maximum && snapshot.maximum > 0) return snapshot.maximum;
		const values = history
			.map((sample) =>
				metric === 'cpu' ? (p.cpuMode === 'cores' ? sample.cpu : sample.total) : sample[metric]
			)
			.filter((value): value is number => typeof value === 'number' && Number.isFinite(value));
		return Math.max(1, ...values) * 1.12;
	}
	function plot(metric: Metric) {
		const snapshot = metricSnapshot(current, metric, p.cpuMode);
		if (
			!running &&
			(metric === 'cpu' ||
				metric === 'ram' ||
				(metric === 'disk' && snapshot.scope === 'process_tree'))
		)
			return '';
		return chartPath(history, metric, p.cpuMode, end, p.metricSeconds[metric], maximum(metric));
	}
	function denominator(metric: Metric, maximum: number | null) {
		if (metric === 'cpu')
			return maximum === null
				? tr('Capacidad no disponible', 'Capacity unavailable')
				: `${tr('de', 'of')} ${maximum.toFixed(0)}% · ${p.cpuMode === 'cores' ? tr('suma por núcleo', 'sum across cores') : tr('normalizada al equipo', 'normalized to computer')}`;
		if (metric === 'ram')
			return maximum === null ? 'RSS' : `${tr('de', 'of')} ${byteSize(maximum * 1048576)} · RSS`;
		if (metric === 'storage')
			return maximum === null
				? tr('Capacidad no disponible', 'Capacity unavailable')
				: `${tr('de', 'of')} ${byteSize(maximum)}`;
		if (metric === 'gpu') {
			const gpu = monitor?.gpus?.[0];
			return gpu
				? `${gpu.name} · VRAM ${byteSize(gpu.vram_used_bytes)} / ${byteSize(gpu.vram_total_bytes)}`
				: tr('Sin proveedor compatible', 'No supported provider');
		}
		return tr('Entrada + salida por segundo', 'Input + output per second');
	}

	if (!activeMetrics.length) return null;
	return (
		<>
			<section
				data-metric-list
				className={
					'process-charts react-metrics' +
					(advanced ? ' advanced' : '') +
					(live ? ' live-metrics' : '')
				}
				style={
					{
						'--chart-columns': Math.min(p.columns, activeMetrics.length),
						'--metric-count': activeMetrics.length
					} as CSSProperties
				}
				aria-label={w('charts')}
			>
				{activeMetrics.map((metric) => {
					const Icon = icons[metric],
						snapshot = metricSnapshot(current, metric, p.cpuMode);
					return (
						<article
							key={metric}
							className={[
								'chart-card',
								selected === metric && 'selected',
								snapshot.value !== null && 'measured',
								snapshot.value !== null && snapshot.value > 0 && 'active',
								advanced && p.metricStyles[metric] === 'gauge' && 'gauge'
							]
								.filter(Boolean)
								.join(' ')}
							data-console-metric={metric}
							style={{ '--metric-color': p.colors[metric] } as CSSProperties}
							draggable={advanced}
							onDragStart={(e) => {
								dragged.current = metric;
								e.dataTransfer.setData('text/plain', metric);
							}}
							onDragEnd={() => {
								dragged.current = null;
							}}
							onDragOver={(e) => {
								if (dragged.current) e.preventDefault();
							}}
							onDrop={(e) => {
								if (!dragged.current) return;
								e.preventDefault();
								onDrop(dragged.current, metric);
								dragged.current = null;
							}}
						>
							<header>
								<span className="metric-label">
									<span className="metric-icon">
										<Icon size={14} />
									</span>
									{name(metric)}
								</span>
								<div
									className="metric-ring"
									role="img"
									aria-label={
										snapshot.percent === null
											? tr('Porcentaje no disponible', 'Percentage unavailable')
											: snapshot.percent.toFixed(0) + '%'
									}
								>
									<svg viewBox="0 0 32 32" aria-hidden="true">
										<circle cx="16" cy="16" r="13" className="ring-track" />
										<circle
											cx="16"
											cy="16"
											r="13"
											className="ring-value"
											style={{ strokeDasharray: (snapshot.percent ?? 0) + ' 100' }}
											pathLength="100"
										/>
									</svg>
									<small>
										{snapshot.percent === null ? '—' : Math.round(snapshot.percent) + '%'}
									</small>
								</div>
							</header>
							<strong className="metric-value">{display(metric, snapshot.value)}</strong>
							<p className="metric-denominator" title={denominator(metric, snapshot.maximum)}>
								{denominator(metric, snapshot.maximum)}
							</p>
							{(metric === 'network' || metric === 'disk') && (
								<p className="directions">
									↓ {byteSize(snapshot.incoming, true)}{' '}
									<span>↑ {byteSize(snapshot.outgoing, true)}</span>
								</p>
							)}
							<p className="metric-scope" title={scope(snapshot.scope)}>
								{scope(snapshot.scope)}
								{snapshot.value === null && ' · ' + tr('No disponible', 'Unavailable')}
							</p>
							{advanced && !live && (
								<div className="metric-diagnostics">
									<span title={snapshot.provider}>
										{snapshot.provider || tr('Proveedor no disponible', 'Provider unavailable')}
									</span>
									{(metric === 'network' || metric === 'disk') && (
										<>
											<span>
												Σ ↓ {byteSize(snapshot.totalIncoming)} · ↑{' '}
												{byteSize(snapshot.totalOutgoing)}
											</span>
											<span>
												{metric === 'network'
													? tr(
															'Totales desde inicio de interfaces',
															'Totals since interface startup'
														)
													: monitor?.io?.total_period === 'unavailable'
														? tr(
																'Totales no disponibles en este proveedor',
																'Totals unavailable from this provider'
															)
														: tr('Totales de procesos presentes', 'Totals of current processes')}
											</span>
										</>
									)}
									{(metric === 'cpu' || metric === 'ram') && (
										<span>
											{process?.process_count ?? '—'}{' '}
											{tr(
												'procesos · memoria residente, no heap',
												'processes · resident memory, not heap'
											)}
										</span>
									)}
									{metric === 'gpu' &&
										additionalGpus.map((gpu, i) => (
											<span key={gpu.name + ':' + i}>
												{gpu.name}:{' '}
												{gpu.utilization_percent === null ? '—' : gpu.utilization_percent + '%'} ·
												VRAM {byteSize(gpu.vram_used_bytes)}
											</span>
										))}
								</div>
							)}
							<div className="plot">
								<svg
									viewBox="0 0 400 100"
									preserveAspectRatio="none"
									role="img"
									aria-label={name(metric) + ' · ' + p.metricSeconds[metric] + ' s'}
								>
									<path d="M0,98H400" className="baseline" />
									{(!advanced || p.metricStyles[metric] === 'lines') && (
										<path d={plot(metric)} className="trace" />
									)}
								</svg>
							</div>
							{advanced && (
								<footer>
									<small>−{p.metricSeconds[metric]}s → 0s</small>
									<span className="moves">
										{live && (
											<button
												type="button"
												aria-label={
													name(metric) + ' · ' + tr('Detalles de la métrica', 'Metric details')
												}
												title={tr('Detalles de la métrica', 'Metric details')}
												onClick={() => setDetail(metric)}
											>
												<Info size={14} />
											</button>
										)}
										{onSelect && (
											<button
												type="button"
												aria-label={name(metric) + ' · ' + w('settings')}
												aria-pressed={selected === metric}
												onClick={() => onSelect(metric)}
											>
												<Settings2 size={12} />
											</button>
										)}
										<Handle
											metric={metric}
											drop={onDrop}
											label={w('dragHint') + ' · ' + name(metric)}
										/>
										<button
											type="button"
											aria-label={w('up') + ' · ' + name(metric)}
											disabled={p.order.indexOf(metric) === 0}
											onClick={() => onMove(metric, -1)}
										>
											<ArrowUp size={12} />
										</button>
										<button
											type="button"
											aria-label={w('down') + ' · ' + name(metric)}
											disabled={p.order.indexOf(metric) === p.order.length - 1}
											onClick={() => onMove(metric, 1)}
										>
											<ArrowDown size={12} />
										</button>
									</span>
								</footer>
							)}
						</article>
					);
				})}
			</section>
			{live && (
				<dialog
					ref={dialog}
					className="metric-detail-dialog"
					onClose={() => setDetail(null)}
					aria-label={detail ? name(detail) : tr('Detalles de la métrica', 'Metric details')}
				>
					{detail &&
						(() => {
							const s = metricSnapshot(current, detail, p.cpuMode);
							return (
								<>
									<header>
										<h2>{name(detail)}</h2>
										<button type="button" aria-label={w('close')} onClick={() => setDetail(null)}>
											<X size={18} />
										</button>
									</header>
									<strong>{display(detail, s.value)}</strong>
									<p>{denominator(detail, s.maximum)}</p>
									<p>{scope(s.scope)}</p>
									<p>{s.provider || tr('Proveedor no disponible', 'Provider unavailable')}</p>
									{(detail === 'network' || detail === 'disk') && (
										<>
											<p>
												↓ {byteSize(s.incoming, true)} · ↑ {byteSize(s.outgoing, true)}
											</p>
											<p>
												Σ ↓ {byteSize(s.totalIncoming)} · ↑ {byteSize(s.totalOutgoing)}
											</p>
											<p>
												{detail === 'network'
													? tr(
															'Totales desde el inicio de las interfaces',
															'Totals since interface startup'
														)
													: monitor?.io?.total_period === 'unavailable'
														? tr(
																'Totales no disponibles en este proveedor',
																'Totals unavailable from this provider'
															)
														: tr('Totales de los procesos actuales', 'Totals of current processes')}
											</p>
										</>
									)}
									{(detail === 'cpu' || detail === 'ram') && (
										<p>
											{process?.process_count ?? '—'}{' '}
											{tr(
												'procesos · memoria residente, no heap',
												'processes · resident memory, not heap'
											)}
										</p>
									)}
									{detail === 'gpu' &&
										additionalGpus.map((g, i) => (
											<p key={g.name + ':' + i}>
												{g.name}:{' '}
												{g.utilization_percent === null ? '—' : g.utilization_percent + '%'} · VRAM{' '}
												{byteSize(g.vram_used_bytes)}
											</p>
										))}
								</>
							);
						})()}
				</dialog>
			)}
		</>
	);
}
