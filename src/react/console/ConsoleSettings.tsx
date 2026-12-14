import { useEffect, useRef, useState, type CSSProperties } from 'react';
import { ArrowUp, ArrowDown, Undo2, RotateCcw, Check } from 'lucide-react';
import { w } from '$lib/i18n/workbench';
import { tr } from '$lib/i18n/experience';
import type { ExperienceMode } from '$lib/state/experience';
import { metricLabel } from '$lib/console/labels';
import {
	DEFAULT_CONSOLE,
	METRICS,
	parseConsole,
	type ConsolePreferences,
	type Metric,
	type Severity
} from '$lib/console/model';
import { saveConsole, watchConsole } from '$lib/console/preferences';
import { DEMO_HISTORY, DEMO_LINES, DEMO_CURRENT } from '$lib/console/demo';
import { MetricCards } from './MetricCards';
import { ConsoleLayout, LogBlock } from './ConsolePrimitives';
import { SettingGroup } from './SettingGroup';
import { useConsoleState } from './useConsoleState';
import './console.css';
const levels: Severity[] = ['info', 'warn', 'error', 'debug'];
const windows = [30, 60, 180] as const;
export function ConsoleSettings({ mode }: { mode?: ExperienceMode }) {
	const { p: live, error, mode: storedMode } = useConsoleState();
	const advanced = (mode ?? storedMode) === 'advanced';
	const [draft, setDraft] = useState<ConsolePreferences>(() => structuredClone(live)),
		[selected, setSelected] = useState<Metric | 'log'>('cpu'),
		[undo, setUndo] = useState<ConsolePreferences[]>([]),
		[saved, setSaved] = useState(false);
	const draftRef = useRef(draft),
		dirtyRef = useRef(false),
		timer = useRef<ReturnType<typeof setTimeout> | undefined>(undefined),
		advancedRef = useRef(advanced);
	advancedRef.current = advanced;
	const dirty = JSON.stringify(draft) !== JSON.stringify(live);
	function replace(next: ConsolePreferences) {
		draftRef.current = next;
		setDraft(next);
	}
	function apply() {
		clearTimeout(timer.current);
		const accepted = saveConsole(draftRef.current);
		dirtyRef.current = !accepted;
		setSaved(accepted);
	}
	function queue() {
		clearTimeout(timer.current);
		if (!advancedRef.current) timer.current = setTimeout(apply, 300);
	}
	useEffect(() => {
		const stop = watchConsole();
		return () => {
			clearTimeout(timer.current);
			if (!advancedRef.current && dirtyRef.current) saveConsole(draftRef.current);
			stop();
		};
	}, []);
	useEffect(() => {
		if (!dirtyRef.current) replace(structuredClone(live));
	}, [live]);
	function patch(value: Partial<ConsolePreferences>) {
		const next = { ...value };
		if (next.chartStyle && !next.metricStyles)
			next.metricStyles = Object.fromEntries(
				METRICS.map((m) => [m, next.chartStyle])
			) as ConsolePreferences['metricStyles'];
		if (next.seconds && !next.metricSeconds)
			next.metricSeconds = Object.fromEntries(
				METRICS.map((m) => [m, next.seconds])
			) as ConsolePreferences['metricSeconds'];
		setUndo((u) => [...u.slice(-19), structuredClone(draftRef.current)]);
		replace(parseConsole({ ...draftRef.current, ...next }));
		dirtyRef.current = true;
		setSaved(false);
		queue();
	}
	function move(m: Metric, delta: number) {
		const order = [...draftRef.current.order],
			from = order.indexOf(m);
		if (from < 0) return;
		const to = Math.max(0, Math.min(order.length - 1, from + delta));
		order.splice(from, 1);
		order.splice(to, 0, m);
		patch({ order });
	}
	function drop(a: Metric, b: Metric) {
		move(a, draftRef.current.order.indexOf(b) - draftRef.current.order.indexOf(a));
	}
	function cancel() {
		clearTimeout(timer.current);
		replace(structuredClone(live));
		setUndo([]);
		dirtyRef.current = false;
		setSaved(false);
	}
	function undoLast() {
		const previous = undo.at(-1);
		if (!previous) return;
		replace(previous);
		setUndo((u) => u.slice(0, -1));
		dirtyRef.current = true;
		setSaved(false);
		queue();
	}
	function preset(id: string) {
		if (id === 'classic')
			patch({
				dock: 'top',
				visible: Object.fromEntries(METRICS.map((m) => [m, false])) as ConsolePreferences['visible']
			});
		else if (id === 'compact')
			patch({
				dock: 'top',
				columns: 3,
				chartStyle: 'gauge',
				visible: Object.fromEntries(METRICS.map((m) => [m, true])) as ConsolePreferences['visible'],
				fontSize: 11
			});
		else
			patch({
				dock: id as ConsolePreferences['dock'],
				columns: id === 'side' ? 1 : 2,
				visible: { ...draftRef.current.visible, cpu: true, ram: true }
			});
	}
	return (
		<div className="console-designer react-console-settings">
			<SettingGroup
				id="console-layout"
				hint={
					advanced
						? tr(
								'Arrastra las asas de las tarjetas o usa sus flechas. Revisa la vista previa y aplica los cambios.',
								'Drag card handles or use their arrows. Review the preview and apply changes.'
							)
						: tr(
								'Elige cómo ver el registro. Los cambios se guardan automáticamente.',
								'Choose how to view the log. Changes save automatically.'
							)
				}
			>
				<div className="molds">
					{[
						['classic', tr('Clásica', 'Classic')],
						['top', tr('Superior', 'Top')],
						['bottom', tr('Inferior', 'Bottom')],
						['side', tr('Lateral', 'Side')],
						['compact', tr('Compacta', 'Compact')]
					].map(([id, label]) => (
						<button type="button" className="mold" key={id} onClick={() => preset(id)}>
							<span className={'mold-art ' + id}>
								<i />
								<i />
								<b />
							</span>
							{label}
						</button>
					))}
				</div>
				{advanced && (
					<div className="demo-label">
						<strong>
							{tr('VISTA PREVIA · DATOS DE DEMOSTRACIÓN', 'PREVIEW · DEMONSTRATION DATA')}
						</strong>
						<span>
							{tr(
								'Sin consultar procesos ni iniciar Minecraft',
								'No process polling or Minecraft launch'
							)}
						</span>
					</div>
				)}
				<div
					className="designer-preview"
					style={{ '--log-size': draft.fontSize + 'px' } as CSSProperties}
				>
					<ConsoleLayout
						dock={draft.dock}
						charts={
							<MetricCards
								history={DEMO_HISTORY}
								current={DEMO_CURRENT}
								p={draft}
								mode={mode}
								selected={selected === 'log' ? null : selected}
								onMove={move}
								onDrop={drop}
								onSelect={setSelected}
							/>
						}
						log={
							<>
								<button
									type="button"
									className={'log-inspect' + (selected === 'log' ? ' selected' : '')}
									onClick={() => setSelected('log')}
								>
									{tr('Seleccionar registro', 'Select log block')}
								</button>
								<LogBlock p={draft} shown={DEMO_LINES} total={DEMO_LINES.length} empty="" />
							</>
						}
					/>
				</div>
				<div className="actions">
					{advanced && (
						<>
							<button
								data-pixel-control="primary"
								type="button"
								className="vr-control primary"
								disabled={!dirty}
								onClick={apply}
							>
								<Check size={14} />
								{tr('Aplicar', 'Apply')}
							</button>
							<button type="button" className="vr-control" disabled={!dirty} onClick={cancel}>
								{tr('Cancelar', 'Cancel')}
							</button>
						</>
					)}
					<button type="button" className="vr-control" disabled={!undo.length} onClick={undoLast}>
						<Undo2 size={14} />
						{tr('Deshacer', 'Undo')}
					</button>
					<button
						type="button"
						className="vr-control"
						onClick={() => patch(structuredClone(DEFAULT_CONSOLE))}
					>
						<RotateCcw size={14} />
						{tr('Restablecer', 'Reset')}
					</button>
				</div>
				{saved && (
					<p role="status">
						{tr(
							'Consola guardada. Las ventanas abiertas se sincronizan automáticamente.',
							'Console saved. Open windows sync automatically.'
						)}
					</p>
				)}
			</SettingGroup>
			{!advanced ? (
				<SettingGroup id="console-metrics">
					<div className="simple-metric-grid">
						{METRICS.map((m) => (
							<label key={m}>
								<input
									type="checkbox"
									checked={draft.visible[m]}
									onChange={(e) =>
										patch({ visible: { ...draft.visible, [m]: e.currentTarget.checked } })
									}
								/>
								{metricLabel(m)}
							</label>
						))}
					</div>
				</SettingGroup>
			) : (
				<SettingGroup
					id="console-metrics"
					hint={tr(
						'Selecciona una tarjeta para personalizarla. CPU por núcleo puede superar 100%; RAM muestra memoria residente, no solo el heap de Java.',
						'Select a card to customize it. Per-core CPU can exceed 100%; RAM shows resident memory, not only Java heap.'
					)}
				>
					<div className="metric-tabs">
						{METRICS.map((m) => (
							<button
								type="button"
								className="vr-control"
								key={m}
								aria-pressed={selected === m}
								onClick={() => setSelected(m)}
							>
								{metricLabel(m)}
							</button>
						))}
					</div>
					{selected !== 'log' && (
						<div className="inspector">
							<h4>{metricLabel(selected)}</h4>
							<label>
								{w('chartStyle')}
								<select
									value={draft.metricStyles[selected]}
									onChange={(e) =>
										patch({
											metricStyles: {
												...draft.metricStyles,
												[selected]: e.currentTarget.value as 'lines' | 'gauge'
											}
										})
									}
								>
									<option value="lines">{w('styleLines')}</option>
									<option value="gauge">{w('styleGauge')}</option>
								</select>
							</label>
							<label>
								{w('window')}
								<select
									value={draft.metricSeconds[selected]}
									onChange={(e) =>
										patch({
											metricSeconds: {
												...draft.metricSeconds,
												[selected]: Number(e.currentTarget.value) as 30 | 60 | 180
											}
										})
									}
								>
									{windows.map((n) => (
										<option key={n} value={n}>
											{n} s
										</option>
									))}
								</select>
							</label>
							<label>
								{w('show')}
								<input
									type="checkbox"
									checked={draft.visible[selected]}
									onChange={(e) =>
										patch({ visible: { ...draft.visible, [selected]: e.currentTarget.checked } })
									}
								/>
							</label>
							<label>
								{w('colors')}
								<input
									type="color"
									value={draft.colors[selected]}
									onChange={(e) =>
										patch({ colors: { ...draft.colors, [selected]: e.currentTarget.value } })
									}
								/>
							</label>
							<div className="actions">
								<button
									type="button"
									className="vr-control"
									aria-label={w('up') + ' · ' + metricLabel(selected)}
									disabled={draft.order.indexOf(selected) === 0}
									onClick={() => move(selected, -1)}
								>
									<ArrowUp size={14} />
									{w('up')}
								</button>
								<button
									type="button"
									className="vr-control"
									aria-label={w('down') + ' · ' + metricLabel(selected)}
									disabled={draft.order.indexOf(selected) === draft.order.length - 1}
									onClick={() => move(selected, 1)}
								>
									<ArrowDown size={14} />
									{w('down')}
								</button>
							</div>
						</div>
					)}
					<div className="fields">
						<label>
							{w('columns')}
							<select
								value={draft.columns}
								onChange={(e) => patch({ columns: Number(e.currentTarget.value) as 1 | 2 | 3 })}
							>
								{[1, 2, 3].map((n) => (
									<option key={n} value={n}>
										{n}
									</option>
								))}
							</select>
						</label>
						<label>
							{w('window')}
							<select
								value={draft.seconds}
								onChange={(e) => patch({ seconds: Number(e.currentTarget.value) as 30 | 60 | 180 })}
							>
								{windows.map((n) => (
									<option key={n} value={n}>
										{n} s
									</option>
								))}
							</select>
						</label>
					</div>
					<label>
						{w('cpuMode')}
						<select
							value={draft.cpuMode}
							onChange={(e) => patch({ cpuMode: e.currentTarget.value as 'cores' | 'total' })}
						>
							<option value="cores">{w('cores')}</option>
							<option value="total">{w('total')}</option>
						</select>
					</label>
					<label>
						{w('chartStyle')}
						<select
							value={draft.chartStyle}
							onChange={(e) => patch({ chartStyle: e.currentTarget.value as 'lines' | 'gauge' })}
						>
							<option value="lines">{w('styleLines')}</option>
							<option value="gauge">{w('styleGauge')}</option>
						</select>
					</label>
				</SettingGroup>
			)}
			<SettingGroup
				id="console-log"
				hint={tr(
					'Los niveles tienen texto y color para distinguir avisos incluso sin percibir el color.',
					'Levels use text and color to distinguish warnings without color perception.'
				)}
			>
				<div className="levels">
					{levels.map((level) => (
						<label key={level}>
							<span>{w(level)}</span>
							<input
								type="color"
								value={draft.colors[level]}
								aria-label={w(level) + ' · ' + w('colors')}
								onChange={(e) =>
									patch({ colors: { ...draft.colors, [level]: e.currentTarget.value } })
								}
							/>
						</label>
					))}
				</div>
				<label>
					{w('fontSize')}
					<input
						type="number"
						min={10}
						max={20}
						value={draft.fontSize}
						onChange={(e) => patch({ fontSize: Number(e.currentTarget.value) })}
					/>
				</label>
				<label>
					{w('wrap')}
					<input
						type="checkbox"
						checked={draft.wrap}
						onChange={(e) => patch({ wrap: e.currentTarget.checked })}
					/>
				</label>
				<label>
					{w('follow')}
					<input
						type="checkbox"
						checked={draft.follow}
						onChange={(e) => patch({ follow: e.currentTarget.checked })}
					/>
				</label>
			</SettingGroup>
			{advanced && dirty && (
				<div className="pending">
					<span>{tr('Cambios sin aplicar', 'Unapplied changes')}</span>
					<button
						data-pixel-control="primary"
						type="button"
						className="vr-control primary"
						onClick={apply}
					>
						{tr('Aplicar cambios', 'Apply changes')}
					</button>
				</div>
			)}
			{error && (
				<p className="error" role="alert">
					{w('saveError')}
				</p>
			)}
		</div>
	);
}
