import { useState, useRef, useEffect } from 'react';
import { useStore } from 'zustand';
import {
	FileUp,
	RefreshCw,
	Trash2,
	ShieldCheck,
	RotateCcw,
	PlugZap,
	Copy,
	Check,
	X,
	Terminal,
	LockKeyhole
} from 'lucide-react';
import { listen } from '@tauri-apps/api/event';
import { writeText } from '@tauri-apps/plugin-clipboard-manager';
import { invoke } from '$lib/api/invoke';
import { addonState, refreshAddons, changeAddons } from '$lib/addons/state';
import type { AddonInspection } from '$lib/addons/model';
import { tr } from '$lib/i18n/experience';
import { experience } from '$lib/state/experience';
import { appState } from '$lib/state/state';
import {
	getMcpTargets,
	writeMcpTarget,
	MCP_CHECK_PROMPT,
	type McpClient,
	type McpTarget
} from '$lib/api/mcpQuickConnect';
import { projectState } from '$lib/state/observable';
import { SettingGroup } from '../console/SettingGroup';
import './extensions.css';
const shared = projectState(() => ({
	mode: experience.mode,
	instances: appState.instances.slice(),
	catalog: {
		...addonState.catalog,
		addons: [...addonState.catalog.addons],
		brokenAddons: [...(addonState.catalog.brokenAddons ?? [])],
		errors: [...(addonState.catalog.errors ?? [])]
	},
	loaded: addonState.loaded,
	error: addonState.error
}));
export function AddonSettings() {
	const { mode, catalog, loaded, error: catalogError } = useStore(shared, (s) => s.value),
		advanced = mode === 'advanced';
	const [path, setPath] = useState(''),
		[inspection, setInspection] = useState<AddonInspection | null>(null),
		[busy, setBusy] = useState(false),
		[error, setError] = useState(''),
		[notice, setNotice] = useState(''),
		[removeTarget, setRemoveTarget] = useState<{ id: string; name: string } | null>(null),
		[consent, setConsent] = useState(false);
	const busyRef = useRef(false);
	useEffect(() => {
		void refreshAddons();
	}, []);
	async function run(action: () => Promise<void>) {
		if (busyRef.current) return false;
		busyRef.current = true;
		setBusy(true);
		setError('');
		setNotice('');
		try {
			await action();
			return true;
		} catch (e) {
			setError(String(e));
			return false;
		} finally {
			busyRef.current = false;
			setBusy(false);
		}
	}
	async function inspectPath(p: string) {
		setInspection(null);
		setConsent(false);
		if (!p.trim()) throw new Error(tr('Selecciona un archivo .tfl.', 'Select a .tfl file.'));
		setInspection(await invoke<AddonInspection>('addons_inspect', { path: p.trim() }));
	}
	function pick() {
		return run(async () => {
			const chosen = await invoke<string | null>('addons_pick_file');
			if (chosen) {
				setPath(chosen);
				await inspectPath(chosen);
			}
		});
	}
	function install() {
		if (!inspection || !consent) return;
		const pending = inspection;
		return run(async () => {
			await changeAddons('addons_install', {
				path: path.trim(),
				digest: pending.digest,
				replace: Boolean(pending.installedVersion)
			});
			setInspection(null);
			setConsent(false);
			setPath('');
			setNotice(
				pending.installedVersion
					? tr(
							'Addon actualizado. Se conserva su estado de activación anterior.',
							'Addon updated. Its previous enabled state is preserved.'
						)
					: tr(
							'Instalado. Activa el addon para usar sus contribuciones.',
							'Installed. Enable the addon to use its contributions.'
						)
			);
		});
	}
	const action = (command: string, args: Record<string, unknown>) =>
		run(() => changeAddons(command, args));
	return (
		<div className="addon-settings react-extensions">
			<SettingGroup id="addons">
				<div className="intro">
					<ShieldCheck size={22} />
					<div>
						<h3>{tr('Personalización local', 'Local customization')}</h3>
						{advanced && (
							<p>
								{tr(
									'Instala temas, escenas e idiomas desde un archivo .tfl. Funcionan sin conexión y no son plugins de servidores Minecraft.',
									'Install themes, scenes and languages from a .tfl file. They work offline and are separate from Minecraft server plugins.'
								)}
							</p>
						)}
					</div>
				</div>
				{advanced && (
					<p className="trust">
						{tr(
							'Los addons no ejecutan código ni acceden a tus cuentas, archivos personales, red o procesos. Sus autores son declarados, no verificados.',
							'Addons do not execute code or access your accounts, personal files, network or processes. Authors are self-declared, not verified.'
						)}
					</p>
				)}
				<div className="import-row">
					<button type="button" className="vr-control" disabled={busy} onClick={() => void pick()}>
						<FileUp size={16} />
						{tr('Añadir addon', 'Add addon')}
					</button>
					<button
						type="button"
						className="vr-control"
						disabled={busy}
						onClick={() => void run(refreshAddons)}
					>
						<RefreshCw size={15} />
						{tr('Actualizar lista', 'Refresh list')}
					</button>
				</div>
				{advanced && (
					<>
						<label className="path-label">
							{tr(
								'Ruta local (también permite selección manual)',
								'Local path (also supports manual selection)'
							)}
							<input
								value={path}
								disabled={busy}
								onChange={(e) => {
									setPath(e.target.value);
									setInspection(null);
									setConsent(false);
								}}
								placeholder="addon.tfl"
							/>
						</label>
						<button
							type="button"
							className="vr-control"
							disabled={busy || !path.trim()}
							onClick={() => void run(() => inspectPath(path))}
						>
							{tr('Inspeccionar paquete', 'Inspect package')}
						</button>
					</>
				)}
				{inspection && (
					<section
						className="inspection"
						aria-label={tr('Inspección del addon', 'Addon inspection')}
					>
						<h3>
							{inspection.manifest.name} <small>{inspection.manifest.version}</small>
						</h3>
						<p>{inspection.manifest.description}</p>
						<dl>
							<dt>{tr('Autor declarado', 'Declared author')}</dt>
							<dd>{inspection.manifest.author}</dd>
							<dt>{tr('Contribuciones', 'Contributions')}</dt>
							<dd>
								{inspection.manifest.themes
									.map((t) => t.name)
									.concat(inspection.manifest.scenes.map((s) => s.name))
									.concat(
										(inspection.manifest.languages ?? []).map((l) => l.name + ' (' + l.locale + ')')
									)
									.join(' · ')}
							</dd>
							<dt>{tr('Permisos', 'Permissions')}</dt>
							<dd>
								{tr(
									'Ninguno. Solo recursos y tokens declarativos.',
									'None. Declarative resources and tokens only.'
								)}
							</dd>
						</dl>
						{advanced && (
							<details>
								<summary>{tr('Detalles del paquete', 'Package details')}</summary>
								<dl>
									<dt>ID</dt>
									<dd>{inspection.manifest.id}</dd>
									<dt>{tr('Esquema / API / launcher', 'Schema / API / launcher')}</dt>
									<dd>
										{inspection.manifest.schemaVersion} / {inspection.manifest.apiVersion} /{' '}
										{inspection.manifest.launcherVersion}
									</dd>
									<dt>SHA-256</dt>
									<dd className="digest">{inspection.digest}</dd>
									<dt>{tr('Firma', 'Signature')}</dt>
									<dd>
										{tr(
											'Sin firma verificable; el autor es declarado.',
											'No verifiable signature; the author is self-declared.'
										)}
									</dd>
								</dl>
							</details>
						)}
						{inspection.installedVersion && (
							<p>
								{tr('Actualización local desde', 'Local update from')} {inspection.installedVersion}
								.{' '}
								{tr(
									'Se conserva una versión para volver atrás.',
									'One previous version is kept for rollback.'
								)}
							</p>
						)}
						<label className="consent">
							<input
								type="checkbox"
								checked={consent}
								disabled={busy}
								onChange={(e) => setConsent(e.target.checked)}
							/>
							{tr(
								'Acepto instalar estas contribuciones declarativas de este autor no verificado.',
								'I agree to install these declarative contributions from this unverified author.'
							)}
						</label>
						<div className="import-row">
							<button
								type="button"
								className="vr-control primary"
								disabled={busy || !consent}
								onClick={() => void install()}
							>
								{inspection.installedVersion
									? tr('Actualizar addon', 'Update addon')
									: tr('Instalar addon', 'Install addon')}
							</button>
							<button
								type="button"
								className="vr-control"
								disabled={busy}
								onClick={() => {
									setInspection(null);
									setConsent(false);
								}}
							>
								{tr('Cancelar', 'Cancel')}
							</button>
						</div>
					</section>
				)}
			</SettingGroup>
			<section className="safe-mode">
				<label>
					<input
						type="checkbox"
						checked={catalog.safeMode}
						disabled={busy || !loaded}
						onChange={(e) => void action('addons_safe_mode', { enabled: e.target.checked })}
					/>
					<strong>
						{tr('Perfil seguro: desactivar todos los addons', 'Safe profile: disable all addons')}
					</strong>
				</label>
				{advanced && (
					<p>
						{tr(
							'Suspende las contribuciones sin desinstalar los paquetes. La apariencia, las escenas y el idioma activo usan una opción de respaldo.',
							'Suspends contributions without uninstalling packages. Active appearance, scenes and language use fallback options.'
						)}
					</p>
				)}
			</section>
			<section className="installed" aria-label={tr('Addons instalados', 'Installed addons')}>
				<h3>
					{tr('Instalados', 'Installed')} ({catalog.addons.length})
				</h3>
				{advanced && (
					<p>
						{tr(
							'Para actualizar un addon, selecciona su nuevo archivo .tfl y revisa el paquete antes de confirmar.',
							'To update an addon, choose its new .tfl file and review the package before confirming.'
						)}
					</p>
				)}
				{!loaded && !catalogError ? (
					<p role="status">{tr('Cargando addons…', 'Loading addons…')}</p>
				) : loaded && !catalog.addons.length ? (
					<p>{tr('Sin addons instalados.', 'No addons installed.')}</p>
				) : null}
				{catalog.addons.map((a) => (
					<article className="installed-addon" key={a.manifest.id}>
						<div className="addon-heading">
							<div>
								<h3>
									{a.manifest.name} <small>{a.manifest.version}</small>
								</h3>
								<p>
									{tr('Autor declarado:', 'Self-declared author:')} {a.manifest.author}
									{advanced ? ' · ' + a.manifest.id : ''}
								</p>
							</div>
							<label className="enabled">
								<input
									type="checkbox"
									checked={a.enabled}
									disabled={busy || catalog.safeMode}
									onChange={(e) =>
										void action('addons_set_enabled', {
											id: a.manifest.id,
											enabled: e.target.checked
										})
									}
								/>
								{tr('Activo', 'Enabled')}
							</label>
						</div>
						{advanced && (
							<>
								<p>{a.manifest.description}</p>
								<p>
									{a.manifest.themes.length} {tr('temas', 'themes')} · {a.manifest.scenes.length}{' '}
									{tr('escenas', 'scenes')} · {a.manifest.languages?.length ?? 0}{' '}
									{tr('idiomas', 'languages')} · {tr('sin código ejecutable', 'no executable code')}
								</p>
								<p>
									{tr(
										'Permisos: ninguno; solo contribuciones declarativas.',
										'Permissions: none; declarative contributions only.'
									)}
								</p>
							</>
						)}
						<div className="import-row">
							{a.rollbackAvailable && (
								<button
									className="vr-control"
									disabled={busy}
									onClick={() => void action('addons_rollback', { id: a.manifest.id })}
								>
									<RotateCcw size={15} />
									{tr('Volver a la versión anterior', 'Restore previous version')}
								</button>
							)}
							<button
								className="vr-control"
								disabled={busy}
								onClick={() => setRemoveTarget({ id: a.manifest.id, name: a.manifest.name })}
							>
								<Trash2 size={15} />
								{tr('Desinstalar', 'Uninstall')}
							</button>
						</div>
					</article>
				))}
			</section>
			{catalog.brokenAddons.length > 0 && (
				<section className="installed">
					<h3>{tr('Necesitan recuperación', 'Recovery needed')}</h3>
					{catalog.brokenAddons.map((a) => (
						<article key={a.id} className="installed-addon">
							<h3>{a.id}</h3>
							<p role="alert">{a.error}</p>
							<div className="import-row">
								{a.rollbackAvailable && (
									<button
										className="vr-control"
										disabled={busy}
										onClick={() => void action('addons_rollback', { id: a.id })}
									>
										<RotateCcw size={15} />
										{tr('Recuperar versión anterior', 'Recover previous version')}
									</button>
								)}
								<button
									className="vr-control"
									disabled={busy}
									onClick={() => setRemoveTarget({ id: a.id, name: a.id })}
								>
									<Trash2 size={15} />
									{tr('Desinstalar', 'Uninstall')}
								</button>
							</div>
						</article>
					))}
				</section>
			)}
			{removeTarget && (
				<section className="inspection" role="alert">
					<h3>
						{tr('Desinstalar', 'Uninstall')} {removeTarget.name}?
					</h3>
					<p>
						{tr(
							'Se desinstala el addon. Tus instancias y mundos se conservan; su apariencia e idioma activos usan una opción de respaldo. Pueden conservarse archivos temporales de recuperación hasta la siguiente limpieza.',
							'Uninstalls the addon. Your instances and worlds are preserved; its active appearance and language use fallback options. Temporary recovery files may remain until the next cleanup.'
						)}
					</p>
					<div className="import-row">
						<button
							className="vr-control"
							disabled={busy}
							onClick={async () => {
								if (await action('addons_remove', { id: removeTarget.id })) setRemoveTarget(null);
							}}
						>
							{tr('Confirmar desinstalación', 'Confirm uninstall')}
						</button>
						<button className="vr-control" disabled={busy} onClick={() => setRemoveTarget(null)}>
							{tr('Cancelar', 'Cancel')}
						</button>
					</div>
				</section>
			)}
			{busy && <p role="status">{tr('Procesando paquete…', 'Processing package…')}</p>}
			{notice && <p role="status">{notice}</p>}
			{(error || catalogError) && <p role="alert">{error || catalogError}</p>}
			{catalog.errors.map((p, i) => (
				<p key={i} role="alert">
					{p}
				</p>
			))}
		</div>
	);
}
const clients: { id: McpClient; name: string }[] = [
	{ id: 'codex', name: 'Codex (app/CLI)' },
	{ id: 'opencode', name: 'OpenCode (app/CLI)' },
	{ id: 'claude', name: 'Claude Code' }
];
function QuickConnect({
	enabled,
	busy,
	helperAvailable,
	onEnable
}: {
	enabled: boolean;
	busy: boolean;
	helperAvailable: boolean;
	onEnable: () => Promise<void>;
}) {
	const [targets, setTargets] = useState<McpTarget[]>([]),
		[selected, setSelected] = useState<Partial<Record<McpClient, string>>>({}),
		[loading, setLoading] = useState(true),
		[writing, setWriting] = useState(false),
		[error, setError] = useState(''),
		[feedback, setFeedback] = useState(''),
		[copied, setCopied] = useState(false);
	const alive = useRef(false),
		generation = useRef(0),
		writeLock = useRef(false);
	async function load() {
		const seq = ++generation.current;
		setLoading(true);
		try {
			const next = await getMcpTargets();
			if (alive.current && seq === generation.current) {
				setTargets(next);
				setError('');
			}
		} catch (e) {
			if (alive.current && seq === generation.current) setError(String(e));
		} finally {
			if (alive.current && seq === generation.current) setLoading(false);
		}
	}
	useEffect(() => {
		alive.current = true;
		void load();
		let unlisten: (() => void) | undefined;
		void listen('mcp-quick-connect-changed', () => void load())
			.then((fn) => {
				if (!alive.current) fn();
				else unlisten = fn;
			})
			.catch((e) => {
				if (alive.current) setError(String(e));
			});
		return () => {
			alive.current = false;
			generation.current++;
			unlisten?.();
		};
	}, []);
	async function configure(target: McpTarget, next: boolean) {
		if (writeLock.current || !target.supported || (target.configured && !target.managed)) return;
		writeLock.current = true;
		setWriting(true);
		setFeedback('');
		setError('');
		try {
			const result = await writeMcpTarget(target, next);
			if (alive.current) {
				setTargets(result);
				setFeedback(
					next
						? tr(
								'Configurado. Reinicia o recarga tu asistente y autoriza su sesión aquí.',
								'Configured. Restart or reload your assistant, then approve its session here.'
							)
						: tr(
								'Se retiró únicamente la entrada administrada por TFL. Recarga tu asistente.',
								'Only the TFL-managed entry was removed. Reload your assistant.'
							)
				);
			}
		} catch (e) {
			if (alive.current) setError(String(e));
		} finally {
			writeLock.current = false;
			if (alive.current) setWriting(false);
		}
	}
	return (
		<section
			className="quick-connect"
			aria-label={tr('Conexión de asistentes', 'Assistant connections')}
		>
			<div className="toggle-row">
				<div className="row-copy">
					<label htmlFor="mcp-local-toggle">{tr('Habilitar MCP local', 'Enable local MCP')}</label>
					<p>
						{enabled
							? tr(
									'Esperando conexiones con tu autorización.',
									'Waiting for connections with your approval.'
								)
							: tr('Desactivado', 'Disabled')}
					</p>
				</div>
				<input
					id="mcp-local-toggle"
					className="mcp-toggle"
					type="checkbox"
					role="switch"
					checked={enabled}
					disabled={busy || writing}
					onChange={() => void onEnable()}
				/>
			</div>
			{clients.map((c) => {
				const choices = targets.filter((t) => t.client === c.id),
					target =
						choices.find((t) => t.id === selected[c.id]) ??
						(choices.length === 1 ? choices[0] : undefined);
				return (
					<div key={c.id} className="client-row">
						<div className="toggle-row">
							<div className="row-copy">
								<label htmlFor={'mcp-connect-' + c.id}>
									{tr('Conectar', 'Connect')} {c.name}
								</label>
								<p>
									{loading
										? tr('Buscando instalación…', 'Looking for installation…')
										: target?.configured
											? target.managed
												? tr(
														'Configurado · la sesión requiere autorización',
														'Configured · session approval required'
													)
												: tr(
														'Configuración ajena: revisar manualmente',
														'External configuration: review manually'
													)
											: target?.installed
												? tr('Disponible para configurar', 'Available to configure')
												: choices.length > 1
													? tr('Selecciona un destino', 'Select a destination')
													: tr('Cliente no detectado', 'Client not detected')}
								</p>
							</div>
							<input
								id={'mcp-connect-' + c.id}
								className="mcp-toggle"
								type="checkbox"
								role="switch"
								checked={target?.configured ?? false}
								disabled={
									loading ||
									writing ||
									busy ||
									!target ||
									(!helperAvailable && !target.managed) ||
									(!target.installed && !target.managed) ||
									!target.supported ||
									(target.configured && !target.managed)
								}
								onChange={(e) => {
									if (target) void configure(target, e.target.checked);
								}}
							/>
						</div>
						{choices.length > 1 && (
							<label>
								{tr('Destino', 'Destination')}
								<select
									id={'mcp-destination-' + c.id}
									value={selected[c.id] ?? ''}
									disabled={writing || busy}
									onChange={(e) => setSelected((s) => ({ ...s, [c.id]: e.target.value }))}
								>
									<option value="">
										{tr('Seleccionar perfil o formato', 'Select profile or format')}
									</option>
									{choices.map((t) => (
										<option key={t.id} value={t.id}>
											{t.label}
										</option>
									))}
								</select>
							</label>
						)}
						{target && (
							<>
								<p className="destination">
									{tr('Archivo:', 'File:')} <code>{target.path}</code>
								</p>
								{target.reason && <p>{target.reason}</p>}
							</>
						)}
					</div>
				);
			})}
			{!helperAvailable && (
				<p>
					{tr(
						'El auxiliar MCP no está disponible. Usa un instalador que lo incluya.',
						'The MCP helper is unavailable. Use an installer that includes it.'
					)}
				</p>
			)}
			{error && (
				<>
					<p role="alert">{error}</p>
					<button disabled={loading || writing} onClick={() => void load()}>
						<RefreshCw size={14} />
						{tr('Actualizar destinos', 'Refresh destinations')}
					</button>
				</>
			)}
			{feedback && <p role="status">{feedback}</p>}
			<div className="check-prompt">
				<div>
					<strong>
						{tr('Comprueba la conexión desde tu agente', 'Verify the connection from your agent')}
					</strong>
					<p>
						{tr(
							'Copia este prompt. Solo solicita una consulta de lectura y nunca afirma conexión sin comprobarla.',
							'Copy this prompt. It requests a read-only query and never claims a connection without checking it.'
						)}
					</p>
				</div>
				<button
					onClick={async () => {
						try {
							await writeText(tr(MCP_CHECK_PROMPT.es, MCP_CHECK_PROMPT.en));
							setCopied(true);
						} catch (e) {
							setError(String(e));
						}
					}}
				>
					<Copy size={14} />
					{copied ? tr('Copiado', 'Copied') : tr('Copiar prompt', 'Copy prompt')}
				</button>
			</div>
		</section>
	);
}
type Client = {
	id: string;
	name: string;
	connected: boolean;
	approved: boolean;
	permissions: string[];
	instances: string[];
	expires: number;
	last_activity: number;
};
type Plan = {
	id: string;
	client_id: string;
	params: Record<string, string>;
	expires: number;
	approved: boolean;
	decided: boolean;
};
type Status = {
	enabled: boolean;
	sidecar_path: string | null;
	clients: Client[];
	plans: Plan[];
	audit: { at: number; client_id: string; action: string; decision: string }[];
};
const permissionLabels: Record<string, [string, string]> = {
	read: ['Consultar estado y diagnósticos', 'Read status & diagnostics'],
	configure: ['Cambiar apariencia y escenas', 'Change appearance & scenes'],
	operate: ['Crear, iniciar e instalar contenido', 'Create, launch & install content'],
	critical: [
		'Solicitar acciones críticas con confirmación local',
		'Request critical actions with local confirmation'
	]
};
const actionLabels: Record<string, [string, string]> = {
	delete_instance: ['Borrar instancia y sus archivos', 'Delete instance and its files'],
	stop_instance: ['Detener Minecraft o servidor', 'Stop Minecraft or server'],
	restore_backup: ['Restaurar backup y reemplazar mundos', 'Restore backup and replace worlds'],
	delete_backup: ['Eliminar backup', 'Delete backup'],
	remove_content: ['Eliminar contenido', 'Remove content'],
	rollback_mods: ['Restaurar versiones anteriores de mods', 'Roll back mod versions']
};
export function IntegrationsSettings() {
	const { mode, instances } = useStore(shared, (s) => s.value),
		advanced = mode === 'advanced';
	const [status, setStatus] = useState<Status | null>(null),
		[error, setError] = useState(''),
		[busy, setBusy] = useState(false),
		[copied, setCopied] = useState(''),
		[grants, setGrants] = useState<Record<string, string[]>>({}),
		[scopes, setScopes] = useState<Record<string, string[]>>({}),
		[clientKind, setClientKind] = useState('codex'),
		[diagnostic, setDiagnostic] = useState('');
	const alive = useRef(false),
		generation = useRef(0),
		lock = useRef(false);
	async function load() {
		const seq = ++generation.current;
		try {
			const next = await invoke<Status>('mcp_status');
			if (alive.current && seq === generation.current) {
				setStatus(next);
				setError('');
			}
		} catch (e) {
			if (alive.current && seq === generation.current) setError(String(e));
		}
	}
	async function action(fn: () => Promise<unknown>) {
		if (lock.current) return;
		lock.current = true;
		setBusy(true);
		try {
			await fn();
			await load();
		} catch (e) {
			if (alive.current) setError(String(e));
		} finally {
			lock.current = false;
			if (alive.current) setBusy(false);
		}
	}
	useEffect(() => {
		alive.current = true;
		void load();
		let unlisten: (() => void) | undefined;
		void listen('mcp-changed', () => void load())
			.then((fn) => {
				if (!alive.current) fn();
				else unlisten = fn;
			})
			.catch((e) => {
				if (alive.current) setError(String(e));
			});
		return () => {
			alive.current = false;
			generation.current++;
			unlisten?.();
		};
	}, []);
	const command = status?.sidecar_path ?? '',
		snippet =
			clientKind === 'codex'
				? '[mcp_servers.tflclient]\ncommand = ' +
					JSON.stringify(command) +
					'\nstartup_timeout_sec = 15\ntool_timeout_sec = 45'
				: clientKind === 'opencode'
					? JSON.stringify(
							{ mcp: { tflclient: { type: 'local', command: [command], enabled: true } } },
							null,
							2
						)
					: JSON.stringify({ mcpServers: { tflclient: { command, args: [] } } }, null, 2);
	const connection = status?.enabled
		? status.clients.some((c) => c.connected && c.approved)
			? tr('Conectado', 'Connected')
			: tr('Esperando aprobación o conexión', 'Waiting for approval or connection')
		: tr('Desactivado', 'Disabled');
	const toggle = (values: string[], value: string) =>
		values.includes(value) ? values.filter((p) => p !== value) : [...values, value];
	const plans = (status?.plans ?? []).filter((p) => !p.decided && p.expires * 1000 > Date.now());
	return (
		<div className="integrations react-extensions" data-setting="mcp" tabIndex={-1}>
			<div className="integration-hero">
				<PlugZap size={26} />
				<div>
					<h3>TFL Client MCP</h3>
					<p>
						{tr(
							'Tus asistentes, conectados a tus mundos. Tú decides quién entra y qué puede hacer.',
							'Your assistants, connected to your worlds. You choose who connects and what they can do.'
						)}
					</p>
				</div>
				<span className={'status' + (status?.enabled ? ' enabled' : '')}>{connection}</span>
			</div>
			{error && <p role="alert">{error}</p>}
			<QuickConnect
				enabled={status?.enabled ?? false}
				busy={busy || !status}
				helperAvailable={!!status?.sidecar_path}
				onEnable={() => action(() => invoke('mcp_enable', { enabled: !status?.enabled }))}
			/>
			{advanced && (
				<>
					<section>
						<div className="section-heading">
							<div>
								<h4>{tr('Permitir control mediante IA', 'Allow control through AI')}</h4>
								<p>
									{tr(
										'MCP local por stdio. Requiere el launcher abierto y una aprobación por cada sesión.',
										'Local MCP over stdio. Requires the launcher to be open and approval for each session.'
									)}
								</p>
							</div>
							<button
								data-pixel-control="primary"
								className="primary"
								disabled={busy || !status}
								onClick={() =>
									void action(() => invoke('mcp_enable', { enabled: !status?.enabled }))
								}
							>
								{status?.enabled
									? tr('Desactivar y revocar', 'Disable & revoke')
									: tr('Activar MCP', 'Enable MCP')}
							</button>
						</div>
						<p className="security">
							<LockKeyhole size={15} />
							{tr(
								'Sin servidor HTTP ni acceso remoto. Tus cuentas y tokens nunca se comparten.',
								'No HTTP server or remote access. Your accounts and tokens are never shared.'
							)}
						</p>
					</section>
					<section>
						<div className="section-heading">
							<h4>{tr('Conectar un asistente', 'Connect an assistant')}</h4>
							<button
								disabled={busy}
								onClick={() =>
									void action(async () => {
										await invoke('mcp_probe');
										setDiagnostic(
											tr(
												'Enlace autenticado correcto. Las consultas sin aprobación fueron rechazadas.',
												'Authenticated connection verified. Unapproved queries were denied.'
											)
										);
									})
								}
							>
								<RefreshCw size={14} />
								{tr('Probar enlace local', 'Test local connection')}
							</button>
						</div>
						<p>
							{tr(
								'Activa MCP, copia la configuración en tu cliente y aprueba la sesión aquí.',
								'Enable MCP, copy the configuration into your client, and approve the session here.'
							)}
						</p>
						{diagnostic && <p role="status">{diagnostic}</p>}
						<div className="client-tabs">
							{[
								['codex', 'Codex'],
								['opencode', 'OpenCode'],
								['claude', 'Claude Code']
							].map(([id, label]) => (
								<button
									key={id}
									aria-pressed={clientKind === id}
									onClick={() => {
										setClientKind(id);
										setCopied('');
									}}
								>
									{label}
								</button>
							))}
						</div>
						{status?.sidecar_path ? (
							<>
								<label htmlFor="mcp-config">
									{clientKind === 'codex'
										? '~/.codex/config.toml'
										: clientKind === 'opencode'
											? 'opencode.json'
											: '.mcp.json'}
								</label>
								<textarea id="mcp-config" readOnly rows={7} spellCheck={false} value={snippet} />
								<button
									onClick={async () => {
										try {
											await writeText(snippet);
											setCopied(tr('Copiado', 'Copied'));
										} catch (e) {
											setError(String(e));
										}
									}}
								>
									<Copy size={14} />
									{copied || tr('Copiar configuración', 'Copy configuration')}
								</button>
							</>
						) : (
							<p>
								{tr(
									'El auxiliar MCP no está instalado junto al launcher. Usa un instalador que incluya esta integración.',
									'The MCP helper is not installed beside the launcher. Use an installer that includes this integration.'
								)}
							</p>
						)}
						<p>
							{tr(
								'ChatGPT en la nube no puede acceder a este stdio local. No hay integración remota certificada. Consulta docs/mcp/CLIENTS.md.',
								'Cloud ChatGPT cannot access this local stdio. No remote integration is certified. See docs/mcp/CLIENTS.md.'
							)}
						</p>
					</section>
				</>
			)}
			<section>
				<div className="section-heading">
					<h4>
						<ShieldCheck size={17} />
						{tr('Sesiones y permisos', 'Sessions & permissions')}
					</h4>
					<button onClick={() => void load()}>
						<RefreshCw size={14} />
						{tr('Actualizar', 'Refresh')}
					</button>
				</div>
				<p>
					{tr(
						'Los nombres declarados por clientes no verifican su identidad. Aprueba solo la conexión que acabas de iniciar. Los permisos caducan en una hora.',
						'Reported client names do not verify identity. Only approve the connection you just started. Grants expire after one hour.'
					)}
				</p>
				{status?.clients.length ? (
					status.clients.map((c) => (
						<article className="client" key={c.id}>
							<div className="section-heading">
								<div>
									<strong>{c.name}</strong>
									<code>
										{c.id.slice(0, 8)} · {new Date(c.last_activity * 1000).toLocaleTimeString()}
									</code>
								</div>
								<span>
									{!c.connected
										? tr('Revocado', 'Revoked')
										: c.approved
											? tr('Autorizado', 'Approved')
											: tr('Espera tu permiso', 'Needs your approval')}
								</span>
							</div>
							{c.connected && !c.approved && (
								<>
									{advanced && (
										<div className="permissions">
											{Object.entries(permissionLabels).map(([id, label]) => (
												<label key={id}>
													<input
														type="checkbox"
														role="switch"
														className="mcp-toggle"
														checked={(grants[c.id] ?? ['read']).includes(id)}
														onChange={() =>
															setGrants((g) => ({ ...g, [c.id]: toggle(g[c.id] ?? ['read'], id) }))
														}
													/>
													{tr(...label)}
												</label>
											))}
										</div>
									)}
									<details>
										<summary>
											{tr(
												'Limitar a instancias concretas (ninguna seleccionada = todas)',
												'Restrict to specific instances (none selected = all)'
											)}
										</summary>
										{instances.map((i) => (
											<label key={i.uuid}>
												<input
													type="checkbox"
													role="switch"
													className="mcp-toggle"
													checked={(scopes[c.id] ?? []).includes(i.uuid)}
													onChange={() =>
														setScopes((s) => ({ ...s, [c.id]: toggle(s[c.id] ?? [], i.uuid) }))
													}
												/>
												{i.name}
											</label>
										))}
									</details>
									<button
										className="primary"
										data-pixel-control="primary"
										disabled={busy}
										onClick={() =>
											void action(() =>
												invoke('mcp_grant', {
													clientId: c.id,
													permissions: advanced ? (grants[c.id] ?? ['read']) : ['read'],
													instances: scopes[c.id] ?? []
												})
											)
										}
									>
										<Check size={14} />
										{advanced
											? tr('Autorizar esta sesión', 'Approve this session')
											: tr('Autorizar lectura', 'Approve read access')}
									</button>
								</>
							)}
							{c.connected && (
								<button
									disabled={busy}
									onClick={() => void action(() => invoke('mcp_revoke', { clientId: c.id }))}
								>
									<X size={14} />
									{tr('Revocar', 'Revoke')}
								</button>
							)}
						</article>
					))
				) : (
					<p>
						{tr(
							'Sin clientes. Conecta un asistente para que aparezca aquí.',
							'No clients. Connect an assistant to see it here.'
						)}
					</p>
				)}
			</section>
			<section>
				<h4>
					{tr('Acciones que requieren tu confirmación', 'Actions requiring your confirmation')}
				</h4>
				{plans.length ? (
					plans.map((p) => (
						<article key={p.id} className="approval">
							<h5>
								{tr(...(actionLabels[p.params.action] ?? ['Acción crítica', 'Critical action']))}
							</h5>
							<p>
								{instances.find((i) => i.uuid === p.params.instance_id)?.name ??
									p.params.instance_id}
							</p>
							<code>
								{p.params.instance_id} · {p.params.resource_id ?? ''}
							</code>
							<p>
								{tr('Solicitud de', 'Requested by')} {p.client_id.slice(0, 8)} ·{' '}
								{tr('Caduca', 'Expires')} {new Date(p.expires * 1000).toLocaleTimeString()}
							</p>
							<button
								disabled={busy}
								onClick={() =>
									void action(() => invoke('mcp_decide', { planId: p.id, approve: false }))
								}
							>
								{tr('Rechazar', 'Reject')}
							</button>
							<button
								className="danger"
								disabled={busy}
								onClick={() =>
									void action(() => invoke('mcp_decide', { planId: p.id, approve: true }))
								}
							>
								{tr('Aprobar esta acción exacta', 'Approve this exact action')}
							</button>
						</article>
					))
				) : (
					<p>{tr('No hay acciones pendientes.', 'No pending actions.')}</p>
				)}
			</section>
			{advanced && (
				<section>
					<div className="section-heading">
						<h4>
							<Terminal size={17} />
							{tr('Historial local', 'Local history')}
						</h4>
						<button disabled={busy} onClick={() => void action(() => invoke('mcp_clear_audit'))}>
							{tr('Limpiar historial', 'Clear history')}
						</button>
					</div>
					<p>
						{tr(
							'Hasta 300 decisiones. Sin tokens, logs del juego ni parámetros sensibles.',
							'Up to 300 decisions. No tokens, game logs or sensitive parameters.'
						)}
					</p>
					<div className="audit">
						{[...(status?.audit ?? [])]
							.reverse()
							.slice(0, 30)
							.map((e, i) => (
								<div key={i}>
									<time>{new Date(e.at * 1000).toLocaleTimeString()}</time>
									<code>{e.action}</code>
									<span>{e.decision}</span>
								</div>
							))}
					</div>
				</section>
			)}
		</div>
	);
}
