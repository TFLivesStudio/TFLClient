import type { CSSProperties, ReactNode, RefObject } from 'react';
import { w } from '$lib/i18n/workbench';
import type { ConsolePreferences, Severity } from '$lib/console/model';
import './console.css';
export function ConsoleLayout({
	dock,
	charts,
	log
}: {
	dock: ConsolePreferences['dock'];
	charts: ReactNode;
	log: ReactNode;
}) {
	return (
		<div
			className={
				'console-layout react-console-layout ' + dock + (charts ? ' has-charts' : ' no-charts')
			}
		>
			<div className="charts-slot">{charts}</div>
			<div className="log-slot">{log}</div>
		</div>
	);
}
export function LogBlock({
	p,
	shown,
	total,
	empty,
	element,
	onScroll
}: {
	p: ConsolePreferences;
	shown: readonly { line: string; severity: Severity }[];
	total: number;
	empty: string;
	element?: RefObject<HTMLDivElement | null>;
	onScroll?: () => void;
}) {
	return (
		<div
			className={'log react-log-block' + (p.wrap ? ' wrap' : '')}
			ref={element}
			onScroll={onScroll}
			role="region"
			aria-label={w('log')}
			tabIndex={0}
			style={
				{
					'--log-info': p.colors.info,
					'--log-warn': p.colors.warn,
					'--log-error': p.colors.error,
					'--log-debug': p.colors.debug
				} as CSSProperties
			}
		>
			{shown.map((entry, i) => (
				<div key={i} className={'line ' + entry.severity}>
					<span className="level" aria-label={w(entry.severity)}>
						{entry.severity.toUpperCase()}
					</span>
					<span>{entry.line}</span>
				</div>
			))}
			{!total ? (
				<p className="empty">{empty}</p>
			) : (
				!shown.length && <p className="empty">0 / {total}</p>
			)}
		</div>
	);
}
