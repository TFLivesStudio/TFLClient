import { useEffect, useRef, useState } from 'react';
import { listen } from '@tauri-apps/api/event';
import {
	appendSample,
	sampleStats,
	monitorOf,
	type Sample,
	type ConsoleReading
} from '$lib/console/model';
import type { ExperienceMode } from '$lib/state/experience';
import { watchConsole, moveMetric, dropMetric } from '$lib/console/preferences';
import { tr } from '$lib/i18n/experience';
import { MetricCards } from './MetricCards';
import { useConsoleState } from './useConsoleState';
import './console.css';
type Props = {
	instanceName: string;
	readStats: () => Promise<ConsoleReading | null>;
	running?: boolean;
	mode?: ExperienceMode;
	onMode?: (v: ExperienceMode) => void;
};
export function ProcessCharts({ instanceName, readStats, running = true, mode, onMode }: Props) {
	const { p } = useConsoleState();
	const [history, setHistory] = useState<Sample[]>([]),
		[current, setCurrent] = useState<ConsoleReading | null>(null);
	const [visible, setVisible] = useState(() => !document.hidden),
		[requestState, setRequestState] = useState<'loading' | 'ready' | 'error'>('loading'),
		[nonce, refresh] = useState(0);
	const latest = useRef({ readStats, onMode });
	latest.current = { readStats, onMode };
	const needMetrics = p.order.some((m) => p.visible[m]);
	useEffect(() => {
		let disposed = false;
		let stop: (() => void) | undefined;
		const sync = () => setVisible(!document.hidden);
		sync();
		document.addEventListener('visibilitychange', sync);
		const clean = watchConsole();
		void listen('settings-changed', () => refresh((n) => n + 1))
			.then((f) => {
				if (disposed) f();
				else stop = f;
			})
			.catch(console.error);
		return () => {
			disposed = true;
			stop?.();
			clean();
			document.removeEventListener('visibilitychange', sync);
		};
	}, []);
	useEffect(() => {
		setHistory([]);
		setCurrent(null);
	}, [instanceName]);
	useEffect(() => {
		if (!visible) return;
		let disposed = false,
			timer: ReturnType<typeof setTimeout> | undefined;
		setCurrent(null);
		setRequestState('loading');
		async function poll() {
			let result: ConsoleReading | null = null,
				failed = false;
			try {
				result = await latest.current.readStats();
			} catch {
				failed = true;
			}
			if (disposed) return;
			setCurrent(result);
			const observed = monitorOf(result)?.ui_mode;
			if (observed === 'simple' || observed === 'advanced') latest.current.onMode?.(observed);
			setRequestState(failed ? 'error' : 'ready');
			setHistory((h) => appendSample(h, sampleStats(result)));
			if (running && needMetrics) timer = setTimeout(() => void poll(), 2000);
		}
		void poll();
		return () => {
			disposed = true;
			clearTimeout(timer);
		};
	}, [instanceName, running, needMetrics, visible, nonce]);
	return (
		<div className="react-process-charts">
			<div className="monitor-caption" role="status">
				<span>
					{requestState === 'loading'
						? tr('Consultando métricas…', 'Reading metrics…')
						: requestState === 'error'
							? tr('No se pudieron consultar las métricas.', 'Metrics could not be read.')
							: running
								? tr('Monitoreo · 2 s', 'Monitoring · 2 s')
								: tr(
										'Instancia detenida · instantánea del equipo',
										'Instance stopped · computer snapshot'
									)}
				</span>
				{requestState === 'error' && (
					<button type="button" onClick={() => refresh((n) => n + 1)}>
						{tr('Reintentar', 'Retry')}
					</button>
				)}
				{current && (
					<time dateTime={new Date(current.sampled_at_ms).toISOString()}>
						{new Date(current.sampled_at_ms).toLocaleTimeString()}
					</time>
				)}
			</div>
			<MetricCards
				history={history}
				current={current}
				p={p}
				running={running}
				mode={mode}
				onMove={moveMetric}
				onDrop={dropMetric}
			/>
		</div>
	);
}
