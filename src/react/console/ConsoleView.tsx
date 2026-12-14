import { useEffect, useLayoutEffect, useMemo, useRef, useState, type CSSProperties } from 'react';
import { writeText } from '@tauri-apps/plugin-clipboard-manager';
import { ChartLine, Settings2, Copy, X } from 'lucide-react';
import { tr } from '$lib/i18n/experience';
import { w } from '$lib/i18n/workbench';
import { severity, type ConsoleReading, type Severity } from '$lib/console/model';
import { watchConsole } from '$lib/console/preferences';
import { modalFocus } from '$lib/visual/modalFocus';
import type { ExperienceMode } from '$lib/state/experience';
import { ConsoleLayout, LogBlock } from './ConsolePrimitives';
import { ConsoleSettings } from './ConsoleSettings';
import { ProcessCharts } from './ProcessCharts';
import { useConsoleState } from './useConsoleState';
import './console.css';
const levels: Severity[] = ['info', 'warn', 'error', 'debug'];
type Props = {
	instanceName: string;
	readStats: () => Promise<ConsoleReading | null>;
	running?: boolean;
	compact?: boolean;
	lines: { stream: string; line: string }[];
	empty: string;
};
export function ConsoleView({
	instanceName,
	readStats,
	running = true,
	compact = false,
	lines,
	empty
}: Props) {
	const { p, mode: storedMode, hasSettings } = useConsoleState();
	const [expanded, setExpanded] = useState(true),
		[query, setQuery] = useState(''),
		[level, setLevel] = useState('all'),
		[customize, setCustomize] = useState(false),
		[copyState, setCopyState] = useState<'copy' | 'copied' | 'copyFailed'>('copy'),
		[observedMode, setObservedMode] = useState<ExperienceMode | null>(null),
		[follow, setFollow] = useState(p.follow);
	const log = useRef<HTMLDivElement>(null),
		dialog = useRef<HTMLDivElement>(null),
		copyTimer = useRef<ReturnType<typeof setTimeout> | undefined>(undefined);
	const mode = hasSettings ? storedMode : (observedMode ?? storedMode);
	const shown = useMemo(
		() =>
			lines
				.map((e) => ({ ...e, severity: severity(e.line, e.stream) }))
				.filter(
					(e) =>
						(level === 'all' || e.severity === level) &&
						(!query || e.line.toLowerCase().includes(query.toLowerCase()))
				),
		[lines, level, query]
	);
	useEffect(() => {
		const clean = watchConsole();
		return () => {
			clean();
			clearTimeout(copyTimer.current);
		};
	}, []);
	useEffect(() => setFollow(p.follow), [p.follow]);
	useLayoutEffect(() => {
		if (log.current && follow) log.current.scrollTop = log.current.scrollHeight;
	}, [shown, follow]);
	useLayoutEffect(() => {
		if (!customize || !dialog.current) return;
		const trap = modalFocus(dialog.current, () => setCustomize(false));
		return () => trap.destroy();
	}, [customize]);
	async function copy() {
		try {
			await writeText(shown.map((e) => e.line).join('\n'));
			setCopyState('copied');
		} catch {
			setCopyState('copyFailed');
		}
		clearTimeout(copyTimer.current);
		copyTimer.current = setTimeout(() => setCopyState('copy'), 2000);
	}
	return (
		<div
			className="console-view react-console-view"
			style={{ '--log-size': p.fontSize + 'px' } as CSSProperties}
		>
			<div className="toolbar">
				<input
					type="search"
					value={query}
					onChange={(e) => setQuery(e.currentTarget.value)}
					placeholder={w('filter')}
					aria-label={w('filter')}
				/>
				<select
					value={level}
					onChange={(e) => setLevel(e.currentTarget.value)}
					aria-label={w('log')}
				>
					<option value="all">{w('all')}</option>
					{levels.map((l) => (
						<option key={l} value={l}>
							{w(l)}
						</option>
					))}
				</select>
				{compact && (
					<button
						type="button"
						aria-pressed={expanded}
						aria-label={
							expanded
								? tr('Ocultar gráficos', 'Hide charts')
								: tr('Mostrar gráficos', 'Show charts')
						}
						title={
							expanded
								? tr('Ocultar gráficos', 'Hide charts')
								: tr('Mostrar gráficos', 'Show charts')
						}
						onClick={() => setExpanded((v) => !v)}
					>
						<ChartLine size={15} />
					</button>
				)}
				<button
					type="button"
					onClick={() => void copy()}
					title={w(copyState)}
					aria-label={w(copyState)}
				>
					<Copy size={15} />
				</button>
				<button
					type="button"
					onClick={() => setCustomize(true)}
					aria-label={w('settings')}
					title={w('settings')}
				>
					<Settings2 size={15} />
				</button>
			</div>
			<ConsoleLayout
				dock={p.dock}
				charts={
					!compact || expanded ? (
						<ProcessCharts
							instanceName={instanceName}
							readStats={readStats}
							running={running}
							mode={mode}
							onMode={setObservedMode}
						/>
					) : null
				}
				log={
					<>
						<LogBlock
							p={p}
							shown={shown}
							total={lines.length}
							empty={empty}
							element={log}
							onScroll={() => {
								const el = log.current;
								if (el) setFollow(el.scrollHeight - el.scrollTop - el.clientHeight < 40);
							}}
						/>
						<label className="follow">
							<input
								type="checkbox"
								checked={follow}
								onChange={(e) => setFollow(e.currentTarget.checked)}
							/>
							{w('follow')}
							<small>
								{shown.length} / {lines.length}
							</small>
						</label>
					</>
				}
			/>
			{customize && (
				<div
					className="config-backdrop"
					role="presentation"
					onClick={(e) => {
						if (e.target === e.currentTarget) setCustomize(false);
					}}
				>
					<div
						ref={dialog}
						className="config-dialog"
						role="dialog"
						aria-modal="true"
						aria-label={w('settings')}
						tabIndex={-1}
					>
						<header>
							<h2>{w('settings')}</h2>
							<button type="button" onClick={() => setCustomize(false)} aria-label={w('close')}>
								<X size={18} />
							</button>
						</header>
						<div className="config-body">
							<ConsoleSettings mode={mode} />
						</div>
					</div>
				</div>
			)}
		</div>
	);
}
