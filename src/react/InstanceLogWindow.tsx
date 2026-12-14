import { useEffect, useRef, useState } from 'react';
import { listen } from '@tauri-apps/api/event';
import { getCurrentWindow } from '@tauri-apps/api/window';
import { invoke } from '@tauri-apps/api/core';
import { useStore } from 'zustand';
import { projectState } from '$lib/state/observable';
import { i18nState, t, type TranslationKey } from '$lib/i18n/index';
import { diagnoseCrash, setModEnabled, rollbackModUpdate, getConsoleMetrics } from '$lib/api';
import type { CrashSuspect } from '$lib/types/types';
import { Square, X, Loader2 } from 'lucide-react';
import { ConsoleView } from './console/ConsoleView';
import './log-window.css';
const instanceName =
	(window as unknown as { __TFL_LOG_INSTANCE__?: string }).__TFL_LOG_INSTANCE__ ?? '';
type LogLine = { stream: 'stdout' | 'stderr'; line: string };
const MAX_LINES = 5000;
const language = projectState(() => i18nState.locale);
const readStats = () => getConsoleMetrics(instanceName);
const KNOWN_ERRORS: { pattern: RegExp; key: TranslationKey }[] = [
	{
		pattern: /OutOfMemoryError|Java heap space/i,
		key: 'instanceLogWindow.errors.outOfMemory'
	},
	{
		pattern: /UnsupportedClassVersionError/i,
		key: 'instanceLogWindow.errors.unsupportedJavaVersion'
	},
	{
		pattern: /Could not reserve enough space for( the)? object heap/i,
		key: 'instanceLogWindow.errors.insufficientSystemRam'
	},
	{
		pattern: /A JNI error has occurred/i,
		key: 'instanceLogWindow.errors.jniError'
	},
	{
		pattern: /Mixin apply .*failed|MixinApplicatorStandard/i,
		key: 'instanceLogWindow.errors.mixinConflict'
	},
	{
		pattern: /NoClassDefFoundError|ClassNotFoundException/i,
		key: 'instanceLogWindow.errors.missingDependency'
	},
	{
		pattern: /DuplicateModsFoundException|duplicate mod/i,
		key: 'instanceLogWindow.errors.duplicateMod'
	},
	{
		pattern: /A fatal error has been detected by the Java Runtime Environment/i,
		key: 'instanceLogWindow.errors.nativeCrash'
	}
];

export function InstanceLogWindow() {
	useStore(language, (s) => s.value);
	const [lines, setLines] = useState<LogLine[]>([]),
		[exitCode, setExitCode] = useState<number | null | undefined>(undefined),
		[stopping, setStopping] = useState(false);
	const [friendlyError, setFriendlyError] = useState<string | null>(null),
		[suspects, setSuspects] = useState<CrashSuspect[]>([]),
		[rollbackAvailable, setRollbackAvailable] = useState(false),
		[disabledSuspects, setDisabledSuspects] = useState<Set<string>>(new Set()),
		[rolledBack, setRolledBack] = useState(false),
		[actionBusy, setActionBusy] = useState<string | null>(null),
		[actionError, setActionError] = useState<string | null>(null);
	const stopped = useRef(false),
		alive = useRef(false),
		friendly = useRef<string | null>(null),
		pending = useRef(false);
	function showError(value: string | null) {
		friendly.current = value;
		setFriendlyError(value);
	}
	function append(line: LogLine) {
		setLines((v) => [...v, line].slice(-MAX_LINES));
	}
	async function handleStop() {
		if (stopping) return;
		setStopping(true);
		stopped.current = true;
		try {
			await invoke('stop_running_instance', { instanceName });
		} catch (e) {
			stopped.current = false;
			if (alive.current)
				append({ stream: 'stderr', line: t('instanceLogWindow.stopFailed', { error: String(e) }) });
		} finally {
			if (alive.current) setStopping(false);
		}
	}
	function checkForKnownError(line: string) {
		if (friendly.current) return;
		const match = KNOWN_ERRORS.find((e) => e.pattern.test(line));
		if (match) showError(t(match.key));
	}
	async function runDiagnosis() {
		try {
			const d = await diagnoseCrash(instanceName);
			if (alive.current) {
				setSuspects(d.suspects);
				setRollbackAvailable(d.rollback_available);
			}
		} catch {
			/* optional diagnosis */
		}
	}
	async function runAction(filename?: string) {
		if (pending.current) return;
		pending.current = true;
		setActionBusy(filename ?? '__rollback__');
		setActionError(null);
		try {
			if (filename) {
				await setModEnabled(instanceName, filename, false);
				if (alive.current) setDisabledSuspects((v) => new Set([...v, filename]));
			} else {
				await rollbackModUpdate(instanceName);
				if (alive.current) setRolledBack(true);
			}
		} catch (e) {
			if (alive.current) setActionError(String(e));
		} finally {
			pending.current = false;
			if (alive.current) setActionBusy(null);
		}
	}
	async function handleExit(code: number | null) {
		if (code === 0 || stopped.current) return;
		void runDiagnosis();
		if (friendly.current) return;
		try {
			const summary = await invoke<string | null>('get_crash_report', { name: instanceName });
			if (!alive.current || friendly.current) return;
			if (summary) {
				showError(t('instanceLogWindow.crashSummary', { summary }));
				return;
			}
		} catch {
			/* use fallback */
		}
		if (!alive.current || friendly.current) return;
		showError(
			code === -9
				? t('instanceLogWindow.exitOom')
				: code === null
					? t('instanceLogWindow.exitNullCode')
					: t('instanceLogWindow.exitOtherCode', { code })
		);
	}
	useEffect(() => {
		alive.current = true;
		let disposed = false,
			stop: (() => void) | undefined;
		void listen<{ type: string; data: Record<string, unknown> }>('app-event', ({ payload }) => {
			if (disposed) return;
			if (payload.type === 'InstanceLogLine') {
				const d = payload.data as { instance: string; stream: string; line: string };
				if (d.instance !== instanceName) return;
				append({ stream: d.stream === 'stderr' ? 'stderr' : 'stdout', line: d.line });
				if (d.stream === 'stderr') checkForKnownError(d.line);
			} else if (payload.type === 'InstanceExited') {
				const d = payload.data as { instance: string; code: number | null };
				if (d.instance !== instanceName) return;
				setExitCode(d.code);
				void handleExit(d.code);
			}
		})
			.then((f) => {
				if (disposed) f();
				else stop = f;
			})
			.catch((e) => {
				if (!disposed) append({ stream: 'stderr', line: String(e) });
			});
		return () => {
			disposed = true;
			alive.current = false;
			stop?.();
		};
	}, []);
	return (
		<div className="log-window react-log-window">
			<header>
				<div>
					<h1>{instanceName}</h1>
					<span className={'status' + (exitCode !== undefined ? ' exited' : '')}>
						{exitCode === undefined
							? t('instanceLogWindow.running')
							: t('instanceLogWindow.exited', {
									codeSuffix:
										exitCode !== null
											? t('instanceLogWindow.exitedCodeSuffix', { code: exitCode })
											: ''
								})}
					</span>
				</div>
				<div className="actions">
					<button
						type="button"
						disabled={exitCode !== undefined || stopping}
						onClick={() => void handleStop()}
					>
						{stopping ? <Loader2 size={13} className="spin" /> : <Square size={13} />}{' '}
						{t('instanceLogWindow.stop')}
					</button>
					<button type="button" onClick={() => void getCurrentWindow().close()}>
						<X size={13} /> {t('settings.close')}
					</button>
				</div>
			</header>
			{friendlyError && (
				<div className="friendly-error" role="alert">
					<span>{friendlyError}</span>
					<button
						type="button"
						onClick={() => showError(null)}
						aria-label={t('instanceLogWindow.closeNotice')}
					>
						✕
					</button>
				</div>
			)}
			{(suspects.length > 0 || (rollbackAvailable && !rolledBack)) && (
				<div className="suspects">
					{suspects.length > 0 && (
						<>
							<div className="suspects-head">
								<strong>{t('instanceLogWindow.suspectsTitle')}</strong>
								<span>{t('instanceLogWindow.suspectsHint')}</span>
							</div>
							{suspects.map((s) => (
								<div className="suspect-row" key={s.filename}>
									<span className="suspect-name">
										{s.mod_name ?? s.mod_id}
										<small>{s.filename}</small>
									</span>
									<button
										type="button"
										disabled={disabledSuspects.has(s.filename) || !!actionBusy}
										onClick={() => void runAction(s.filename)}
									>
										{disabledSuspects.has(s.filename)
											? t('instanceLogWindow.suspectDisabled')
											: t('instanceLogWindow.disableMod')}
									</button>
								</div>
							))}
						</>
					)}
					{rollbackAvailable && !rolledBack && (
						<div className="suspect-row">
							<span className="suspect-name">{t('instanceLogWindow.rollbackHint')}</span>
							<button type="button" disabled={!!actionBusy} onClick={() => void runAction()}>
								{t('instanceLogWindow.rollbackMods')}
							</button>
						</div>
					)}
					{actionError && (
						<p className="suspect-error" role="alert">
							{actionError}
						</p>
					)}
				</div>
			)}
			{rolledBack && (
				<div className="suspects">
					<p className="suspect-ok">{t('instanceLogWindow.rolledBackDone')}</p>
				</div>
			)}
			<ConsoleView
				instanceName={instanceName}
				readStats={readStats}
				lines={lines}
				running={exitCode === undefined}
				empty={t('instanceLogWindow.waitingOutput')}
			/>
		</div>
	);
}
