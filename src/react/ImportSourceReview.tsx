import { useEffect, useRef, useState } from 'react';
import {
	inspectInstanceSource,
	importInstanceSource,
	cancelInstanceImport,
	type ImportPreview
} from '$lib/api/importSources';
import type { InstanceData } from '$lib/types/types';
import { tr } from '$lib/i18n/experience';
import {
	ArrowLeft,
	Download,
	Loader2,
	FileCheck,
	AlertTriangle,
	Server,
	Gamepad2
} from 'lucide-react';

const labels: Record<string, string> = {
	'multimc-v1': 'MultiMC / Prism / PolyMC / Freesm',
	'curseforge-installed': 'CurseForge',
	'modrinth-sqlite': 'Modrinth App',
	'tfl-server-v1': 'TFL Server ZIP'
};
const size = (bytes: number) =>
	bytes >= 1024 ** 3
		? (bytes / 1024 ** 3).toFixed(2) + ' GiB'
		: (bytes / 1024 ** 2).toFixed(1) + ' MiB';
type Props = {
	path: string;
	advanced: boolean;
	onImported: (instance: InstanceData) => void | Promise<void>;
	onBack: () => void;
	onBusyChange: (busy: boolean) => void;
};
export function ImportSourceReview({ path, advanced, onImported, onBack, onBusyChange }: Props) {
	const [preview, setPreview] = useState<ImportPreview | null>(null);
	const [loading, setLoading] = useState(true);
	const [importing, setImporting] = useState(false);
	const [cancelling, setCancelling] = useState(false);
	const [name, setName] = useState('');
	const [error, setError] = useState<string | null>(null);
	const request = useRef<string | null>(null);
	const alive = useRef(false);
	useEffect(() => {
		alive.current = true;
		let active = true;
		setLoading(true);
		setPreview(null);
		setError(null);
		void inspectInstanceSource(path)
			.then((p) => {
				if (active) {
					setPreview(p);
					setName(p.candidate.name);
				}
			})
			.catch((e) => {
				if (active) setError(String(e));
			})
			.finally(() => {
				if (active) setLoading(false);
			});
		return () => {
			active = false;
			alive.current = false;
			if (request.current) void cancelInstanceImport(request.current).catch(console.error);
		};
	}, [path]);
	async function start() {
		if (!preview?.importable || !name.trim() || request.current) return;
		const id = crypto.randomUUID();
		request.current = id;
		setImporting(true);
		setCancelling(false);
		setError(null);
		onBusyChange(true);
		try {
			const instance = await importInstanceSource(path, name.trim(), preview.fingerprint, id);
			request.current = null;
			if (alive.current) await onImported(instance);
		} catch (e) {
			if (alive.current) setError(String(e));
		} finally {
			request.current = null;
			if (alive.current) {
				setImporting(false);
				setCancelling(false);
				onBusyChange(false);
			}
		}
	}
	async function cancel() {
		if (!request.current || cancelling) return;
		setCancelling(true);
		try {
			await cancelInstanceImport(request.current);
		} catch (e) {
			if (alive.current) {
				setError(String(e));
				setCancelling(false);
			}
		}
	}
	return (
		<section
			className="review react-source-review"
			aria-label={tr('Previsualizar importación', 'Import preview')}
			aria-busy={loading || importing}
		>
			<h2>{tr('Revisar antes de importar', 'Review before importing')}</h2>
			{loading ? (
				<p className="status">
					<Loader2 size={17} className="spin" />
					{tr('Inspeccionando el origen…', 'Inspecting source…')}
				</p>
			) : (
				preview && (
					<>
						<div className="identity">
							{preview.server_type ? <Server size={24} /> : <Gamepad2 size={24} />}
							<div>
								<strong>{preview.candidate.name}</strong>
								<p>
									{labels[preview.format] ?? preview.format} ·{' '}
									{preview.server_type ?? preview.candidate.loader}{' '}
									{preview.candidate.loader_version ?? ''} · Minecraft{' '}
									{preview.candidate.mc_version ?? '—'}
								</p>
							</div>
						</div>
						<p className="summary">
							{preview.file_count} {tr('archivos', 'files')} · {size(preview.size_bytes)}
						</p>
						<div className="included">
							<FileCheck size={16} />
							<p>
								{tr('Se importará', 'Will import')}:{' '}
								{preview.included.length
									? preview.included.join(', ')
									: tr('No hay contenido compatible', 'No compatible content')}
							</p>
						</div>
						<p className="hint">
							{tr(
								'El origen se conserva. No se importan cuentas, tokens ni comandos de inicio del otro launcher.',
								'The source is preserved. Accounts, tokens and launcher start commands are not imported.'
							)}
						</p>
						{preview.server_type && (
							<p className="notice">
								{tr(
									'Se asignará un puerto libre. El servidor no se inicia ni acepta la EULA automáticamente. Se conserva la política de autenticación declarada.',
									'An available port will be assigned. The server will not start or accept the EULA automatically. Its declared authentication policy is preserved.'
								)}
							</p>
						)}
						{preview.warnings.length > 0 && (
							<div className="warnings" role="alert">
								<AlertTriangle size={17} />
								<div>
									{preview.warnings.map((w, i) => (
										<p key={i}>{w}</p>
									))}
								</div>
							</div>
						)}
						<details open={advanced}>
							<summary>
								{tr(
									'Contenido omitido y detalles del formato',
									'Omitted content and format details'
								)}
							</summary>
							<ul>
								{preview.omitted.map((v, i) => (
									<li key={i}>{v}</li>
								))}
							</ul>
							{advanced && (
								<>
									<p className="path">{path}</p>
									<code>{preview.format}</code>
								</>
							)}
						</details>
						{preview.importable && (
							<label>
								{tr('Nombre de la nueva instancia', 'New instance name')}
								<input
									value={name}
									maxLength={60}
									disabled={importing}
									onChange={(e) => setName(e.currentTarget.value)}
								/>
							</label>
						)}
					</>
				)
			)}
			{error && (
				<p className="error" role="alert">
					{error}
				</p>
			)}
			{importing && (
				<p className="status" role="status">
					<Loader2 size={15} className="spin" />
					{cancelling
						? tr(
								'Cancelando y retirando la copia incompleta…',
								'Cancelling and removing the incomplete copy…'
							)
						: tr(
								'Copiando y verificando. No cierres el launcher.',
								'Copying and verifying. Keep the launcher open.'
							)}
				</p>
			)}
			<div className="actions">
				{importing ? (
					<button type="button" disabled={cancelling} onClick={() => void cancel()}>
						{tr('Cancelar importación', 'Cancel import')}
					</button>
				) : (
					<>
						<button type="button" onClick={onBack}>
							<ArrowLeft size={15} />
							{tr('Volver', 'Back')}
						</button>
						<button
							type="button"
							className="primary"
							disabled={loading || !preview?.importable || !name.trim()}
							onClick={() => void start()}
						>
							<Download size={15} />
							{tr('Importar instancia', 'Import instance')}
						</button>
					</>
				)}
			</div>
		</section>
	);
}
