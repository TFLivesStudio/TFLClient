import { useEffect, useState } from 'react';
import { useStore } from 'zustand';
import { experience } from '$lib/state/experience';
import { tr } from '$lib/i18n/experience';
import { openExternalUrl } from '$lib/api/system';
import { getServerVersions, createServerInstance, getRecommendedRam } from '$lib/api';
import type { InstanceData, ServerType } from '$lib/types/types';
import { t } from '$lib/i18n/index';
import { projectState } from '$lib/state/observable';
import { VersionPicker } from './VersionPicker';
import WakeSlider from './controls/WakeSlider';
import { SERVER_ENGINES } from './engineIcons';
import { EngineIcon } from './EngineIcon';
const types = SERVER_ENGINES;
const mode = projectState(() => experience.mode);
export default function CreateServer({
	onClose,
	onCreated
}: {
	onClose: () => void;
	onCreated: (instance: InstanceData) => void | Promise<void>;
}) {
	const advanced = useStore(mode, (s) => s.value) === 'advanced';
	const [name, setName] = useState<string>();
	const [engine, setEngine] = useState<ServerType>('paper');
	const [versions, setVersions] = useState<{ id: string }[]>([]);
	const [version, setVersion] = useState('');
	const [loading, setLoading] = useState(true);
	const [busy, setBusy] = useState(false);
	const [error, setError] = useState<string | null>(null);
	const [port, setPort] = useState<number>();
	const [acceptEula, setAcceptEula] = useState(false);
	const [memory, setMemory] = useState(2048);
	const [maxMemory, setMaxMemory] = useState(16384);
	const selection = types.find((row) => row.id === engine)?.label ?? 'Paper';
	const displayName = name ?? selection + ' ' + version;
	const customPort = advanced ? port : undefined;
	const valid =
		!!displayName.trim() &&
		(customPort === undefined ||
			(Number.isInteger(customPort) && customPort > 0 && customPort < 65536));
	useEffect(() => {
		let active = true;
		void getRecommendedRam()
			.then(({ total_mb }) => {
				if (active && total_mb > 0) setMaxMemory(Math.max(2048, Math.floor(total_mb / 256) * 256));
			})
			.catch(() => {});
		return () => {
			active = false;
		};
	}, []);
	useEffect(() => {
		let active = true;
		setLoading(true);
		setError(null);
		setVersions([]);
		setVersion('');
		void getServerVersions(engine)
			.then((ids) => {
				if (!active) return;
				setVersions(ids.map((id) => ({ id })));
				setVersion(ids[0] ?? '');
			})
			.catch((e) => {
				if (active) setError(String(e));
			})
			.finally(() => {
				if (active) setLoading(false);
			});
		return () => {
			active = false;
		};
	}, [engine]);
	async function create() {
		if (!valid || !version || busy) return;
		setBusy(true);
		setError(null);
		try {
			await onCreated(
				await createServerInstance(
					displayName.trim(),
					version,
					engine,
					customPort ?? null,
					acceptEula,
					memory
				)
			);
		} catch (e) {
			setError(String(e));
		} finally {
			setBusy(false);
		}
	}
	return (
		<VersionPicker
			title={t('createServer.title')}
			versions={versions}
			loading={loading}
			error={error}
			busy={busy}
			selection={selection}
			version={version}
			onVersion={setVersion}
			onClose={onClose}
			grid
			onCreate={() => void create()}
			enabled={valid}
			createLabel={busy ? t('createServer.creating') : t('createServer.create')}
			engines={types.map(({ id, label, description }) => (
				<button
					key={id}
					type="button"
					aria-pressed={engine === id}
					title={description}
					onClick={() => setEngine(id)}
				>
					<EngineIcon id={id} />
					{label}
				</button>
			))}
			finish={
				<>
					<label className="creation-field" htmlFor="server-name">
						{tr('Nombre del servidor', 'Server name')}
						<input
							id="server-name"
							type="text"
							value={displayName}
							onChange={(e) => setName(e.currentTarget.value)}
							autoComplete="off"
							disabled={busy}
						/>
					</label>
					<div className="creation-field">
						<span>{tr('Memoria', 'Memory')}</span>
						<div className="ram-wake">
							<WakeSlider
								value={memory}
								max={maxMemory}
								min={512}
								step={256}
								ariaLabel={tr('Memoria del servidor', 'Server memory')}
								onChange={(n) => {
									if (!busy) setMemory(n);
								}}
								height={32}
								restHeight={8}
								fillColor="var(--accent)"
								trackColor="var(--border)"
								crestColor="var(--text-accent)"
								showValue
								formatValue={(mb) => mb + ' MB'}
							/>
						</div>
					</div>
					{advanced && (
						<label className="creation-field" htmlFor="server-port">
							{tr('Puerto TCP', 'TCP port')}
							<input
								id="server-port"
								type="number"
								min={1}
								max={65535}
								placeholder={tr('Automático', 'Automatic')}
								value={port ?? ''}
								onChange={(e) =>
									setPort(e.currentTarget.value === '' ? undefined : e.currentTarget.valueAsNumber)
								}
								disabled={busy}
							/>
						</label>
					)}
					<div className="creation-consent">
						<label className="creation-check">
							<input
								type="checkbox"
								checked={acceptEula}
								onChange={(e) => setAcceptEula(e.currentTarget.checked)}
								disabled={busy}
							/>
							{tr(
								'He leído y acepto la EULA de Minecraft para este servidor.',
								'I have read and accept the Minecraft EULA for this server.'
							)}
						</label>
						<button
							type="button"
							className="vr-control"
							onClick={() => void openExternalUrl('https://www.minecraft.net/eula')}
						>
							{tr('Leer EULA', 'Read EULA')}
						</button>
					</div>
					<p>
						{tr(
							'La descarga continuará en Actividades.',
							'The download will continue in Activities.'
						)}
					</p>
				</>
			}
		/>
	);
}
