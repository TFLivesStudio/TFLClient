import { useEffect, useState } from 'react';
import { useStore } from 'zustand';
import { listen } from '@tauri-apps/api/event';
import type { InstanceData } from '$lib/types/types';
import { sendServerCommand, getConsoleMetrics } from '$lib/api';
import { serverSessions } from '$lib/state/serverSessions';
import { gameSession } from '$lib/state/gameSession';
import { t } from '$lib/i18n/index';
import { tr } from '$lib/i18n/experience';
import { Send } from 'lucide-react';
import { ConsoleView } from './console/ConsoleView';
import { projectState } from '$lib/state/observable';
import './log-window.css';
type LogEntry = { stream: 'stdout' | 'stderr'; line: string };
const sessions = projectState(() => ({
	servers: [...serverSessions.running],
	games: gameSession.running.map((r) => r.name)
}));
export function ServerConsole({ instance }: { instance: InstanceData }) {
	const { servers, games } = useStore(sessions, (s) => s.value),
		running = instance.server_type
			? servers.includes(instance.name)
			: games.includes(instance.name);
	const [lines, setLines] = useState<LogEntry[]>([]),
		[command, setCommand] = useState('');
	function append(entry: LogEntry) {
		setLines((v) => [...v, entry].slice(-2000));
	}
	useEffect(() => {
		setLines([]);
		let disposed = false,
			stop: (() => void) | undefined;
		void listen<{ type: string; data: Record<string, unknown> }>('app-event', ({ payload }) => {
			if (disposed || payload.type !== 'InstanceLogLine') return;
			const d = payload.data as { instance: string; stream: string; line: string };
			if (d.instance === instance.name)
				append({ stream: d.stream === 'stderr' ? 'stderr' : 'stdout', line: d.line });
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
			stop?.();
		};
	}, [instance.name]);
	async function send() {
		const cmd = command.trim();
		if (!cmd || !running) return;
		append({ stream: 'stdout', line: '> ' + cmd });
		setCommand('');
		try {
			await sendServerCommand(instance.name, cmd);
		} catch (e) {
			append({ stream: 'stderr', line: '[ERROR] ' + String(e) });
		}
	}
	return (
		<div className="console react-server-console">
			<ConsoleView
				compact
				instanceName={instance.name}
				readStats={() => getConsoleMetrics(instance.name)}
				running={running}
				lines={lines}
				empty={
					running
						? t('serverConsole.waitingOutput')
						: instance.server_type
							? t('serverConsole.notRunning')
							: tr(
									'La instancia está detenida. Iníciala para ver su registro.',
									'The instance is stopped. Launch it to view its log.'
								)
				}
			/>
			{instance.server_type && (
				<form
					className="command-row"
					onSubmit={(e) => {
						e.preventDefault();
						void send();
					}}
				>
					<input
						type="text"
						value={command}
						onChange={(e) => setCommand(e.currentTarget.value)}
						disabled={!running}
						placeholder={
							running ? t('serverConsole.commandPlaceholder') : t('serverConsole.notRunning')
						}
						autoComplete="off"
					/>
					<button
						type="submit"
						className="send-btn"
						disabled={!running || !command.trim()}
						aria-label={t('serverConsole.send')}
					>
						<Send size={14} />
						{t('serverConsole.send')}
					</button>
				</form>
			)}
		</div>
	);
}
