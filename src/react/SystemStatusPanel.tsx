import { Cpu, Monitor, MemoryStick, HardDrive } from 'lucide-react';
import { useStore } from 'zustand';
import { experience } from '$lib/state/experience';
import { t, i18nState } from '$lib/i18n/index';
import { tr } from '$lib/i18n/experience';
import type { SystemStatus } from '$lib/types/types';
import { projectState } from '$lib/state/observable';
import './home-widgets.css';
const prefs = projectState(() => ({ mode: experience.mode, locale: i18nState.locale }));
export function SystemStatusPanel({
	status,
	loading,
	onRetry,
	compact = false
}: {
	status: SystemStatus | null;
	loading: boolean;
	onRetry: () => void;
	compact?: boolean;
}) {
	const { mode } = useStore(prefs, (s) => s.value);
	const advanced = !compact && mode === 'advanced',
		unavailable = tr('No disponible', 'Unavailable');
	const gib = (value: number | null | undefined) =>
		typeof value === 'number' && Number.isFinite(value) && value >= 0
			? value.toFixed(value < 10 ? 1 : 0) + ' GiB'
			: unavailable;
	return (
		<section className="tfl-surface card react-system-status">
			<div className={'panel' + (compact ? ' compact' : '')}>
				{!compact && (
					<div className="panel-title">
						<Cpu size={14} />
						<span>{t('home.systemStatus')}</span>
						<small>{tr('Equipo', 'Computer')}</small>
					</div>
				)}
				{loading ? (
					<div
						className="status-list"
						aria-label={tr('Cargando hardware del equipo', 'Loading computer hardware')}
						aria-busy="true"
					>
						{[85, 70, 60].map((n) => (
							<span
								key={n}
								className="tfl-skeleton shimmer"
								style={{ width: n + '%', height: '0.9em', borderRadius: 'var(--border-radius-sm)' }}
								aria-hidden="true"
							/>
						))}
					</div>
				) : status ? (
					<>
						<dl className="status-list">
							<div className="hardware-row">
								<Cpu size={16} />
								<div>
									<dt>CPU</dt>
									<dd>{status.cpu_model || unavailable}</dd>
								</div>
							</div>
							<div className="hardware-row">
								<Monitor size={16} />
								<div>
									<dt>GPU</dt>
									{status.gpu_adapters?.length ? (
										status.gpu_adapters.slice(0, compact ? 2 : undefined).map((adapter, i) => (
											<dd key={adapter.name + ':' + i}>
												{adapter.name}
												{advanced && (
													<small>
														{adapter.provider}
														{adapter.vram_bytes != null &&
															' · VRAM ' + gib(adapter.vram_bytes / 1073741824)}
													</small>
												)}
											</dd>
										))
									) : (
										<dd>{unavailable}</dd>
									)}
								</div>
							</div>
							<div className="hardware-row">
								<MemoryStick size={16} />
								<div>
									<dt>{tr('Memoria', 'Memory')}</dt>
									<dd>
										{status.ram_total_mb > 0
											? gib(status.ram_available_mb / 1024) +
												' ' +
												(compact ? '/' : tr('disponibles de', 'available of')) +
												' ' +
												gib(status.ram_total_mb / 1024)
											: unavailable}
									</dd>
									{advanced && (
										<dd className="context">
											{tr('Límite configurado para Minecraft', 'Configured Minecraft limit')}:{' '}
											{gib(status.ram_assigned_mb / 1024)}
										</dd>
									)}
								</div>
							</div>
							<div className="hardware-row">
								<HardDrive size={16} />
								<div>
									<dt>
										{compact
											? tr('Disco', 'Storage')
											: tr('Almacenamiento de instancias', 'Instance storage')}
									</dt>
									<dd>
										{status.disk_free_gb != null && status.disk_total_gb != null
											? gib(status.disk_free_gb) +
												' ' +
												(compact ? '/' : tr('libres de', 'free of')) +
												' ' +
												gib(status.disk_total_gb)
											: unavailable}
									</dd>
									{advanced && status.instances_dir && (
										<dd className="context path" title={status.instances_dir}>
											{status.instances_dir}
										</dd>
									)}
								</div>
							</div>
						</dl>
						{status.hardware_error && !compact && (
							<p className="hardware-notice" role="status">
								{tr(
									'Algunos datos de hardware no están disponibles.',
									'Some hardware information is unavailable.'
								)}
							</p>
						)}
					</>
				) : (
					<div className="tfl-error-state">
						<div className="tfl-error-icon">
							<Cpu size={22} />
						</div>
						<p className="tfl-error-title">{t('home.systemStatusUnavailable')}</p>
						<div className="tfl-error-action">
							<button type="button" className="vr-control" onClick={onRetry}>
								{t('home.systemStatusRetry')}
							</button>
						</div>
					</div>
				)}
			</div>
		</section>
	);
}
