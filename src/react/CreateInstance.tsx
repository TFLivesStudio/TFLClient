import { useEffect, useState } from 'react';
import { getAvailableVersions, createInstance, getLoaderVersions } from '$lib/api';
import type { InstanceData, MinecraftVersion, Loader } from '$lib/types/types';
import { tr } from '$lib/i18n/experience';
import { t } from '$lib/i18n/index';
import { openModal } from '$lib/state/uiState';
import { VersionPicker } from './VersionPicker';
import { EngineIcon } from './EngineIcon';
const loaders = [
	['vanilla', 'Vanilla'],
	['fabric', 'Fabric'],
	['forge', 'Forge'],
	['neoforge', 'NeoForge'],
	['quilt', 'Quilt']
] as const;
export default function CreateInstance({
	onClose,
	onCreated
}: {
	onClose: () => void;
	onCreated: (instance: InstanceData) => void | Promise<void>;
}) {
	const [name, setName] = useState<string>();
	const [all, setAll] = useState<MinecraftVersion[]>([]);
	const [version, setVersion] = useState('');
	const [loader, setLoader] = useState<Loader>('vanilla');
	const [loading, setLoading] = useState(true);
	const [busy, setBusy] = useState(false);
	const [error, setError] = useState<string | null>(null);
	const [experimental, setExperimental] = useState(false);
	const [loaderVersions, setLoaderVersions] = useState<string[]>([]),
		[loaderVersion, setLoaderVersion] = useState(''),
		[loaderLoading, setLoaderLoading] = useState(false),
		[loaderError, setLoaderError] = useState(''),
		[retry, setRetry] = useState(0);
	useEffect(() => {
		let active = true;
		setLoaderVersions([]);
		setLoaderVersion('');
		setLoaderError('');
		if (!version || loader === 'vanilla') {
			setLoaderLoading(false);
			return;
		}
		setLoaderLoading(true);
		void getLoaderVersions(version, loader)
			.then((rows) => {
				if (active) {
					setLoaderVersions(rows);
					setLoaderVersion(rows[0] ?? '');
				}
			})
			.catch((e) => {
				if (active) setLoaderError(String(e));
			})
			.finally(() => {
				if (active) setLoaderLoading(false);
			});
		return () => {
			active = false;
		};
	}, [version, loader, retry]);
	const versions =
		loader === 'vanilla' && experimental ? all : all.filter((v) => v.type === 'release');
	const selection = loaders.find(([id]) => id === loader)?.[1] ?? 'Vanilla';
	const displayName = name ?? version + ' ' + selection;
	useEffect(() => {
		let active = true;
		void getAvailableVersions()
			.then((result) => {
				if (!active) return;
				setAll(result);
				setVersion(result.find((v) => v.type === 'release')?.id ?? '');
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
	}, []);
	async function create() {
		if (
			!displayName.trim() ||
			!version ||
			busy ||
			(loader !== 'vanilla' && (!loaderVersion || loaderLoading))
		)
			return;
		setBusy(true);
		setError(null);
		try {
			await onCreated(
				await createInstance(
					displayName.trim(),
					version,
					loader,
					loader === 'vanilla' ? undefined : loaderVersion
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
			title={t('createInstance.title')}
			versions={versions}
			loading={loading}
			error={error}
			busy={busy}
			selection={selection}
			version={version}
			onVersion={setVersion}
			onClose={onClose}
			onBack={() => {
				onClose();
				openModal('createChooser');
			}}
			onCreate={() => void create()}
			enabled={
				!!displayName.trim() && (loader === 'vanilla' || (!loaderLoading && !!loaderVersion))
			}
			createLabel={t('createInstance.create')}
			filters={
				loader === 'vanilla' && (
					<label className="creation-check">
						<input
							type="checkbox"
							checked={experimental}
							onChange={(e) => setExperimental(e.currentTarget.checked)}
						/>
						{tr('Experimentales', 'Experimental')}
					</label>
				)
			}
			engines={loaders.map(([id, label]) => (
				<button key={id} type="button" aria-pressed={loader === id} onClick={() => setLoader(id)}>
					<EngineIcon id={id} />
					{label}
				</button>
			))}
			finish={
				<>
					<label className="creation-field" htmlFor="instance-name">
						{t('createInstance.nameLabel')}
						<input
							id="instance-name"
							type="text"
							value={displayName}
							onChange={(e) => setName(e.currentTarget.value)}
							placeholder={version + ' ' + selection}
							autoComplete="off"
							disabled={busy}
						/>
					</label>
					{loader !== 'vanilla' && (
						<label className="creation-field">
							{tr('Versión del loader', 'Loader version')}
							<select
								aria-label={tr('Versión del loader', 'Loader version')}
								value={loaderVersion}
								disabled={busy || loaderLoading || !loaderVersions.length}
								onChange={(e) => setLoaderVersion(e.target.value)}
							>
								{loaderLoading ? (
									<option value="">{tr('Consultando versiones…', 'Loading versions…')}</option>
								) : !loaderVersions.length ? (
									<option value="">
										{tr('Sin versiones disponibles', 'No versions available')}
									</option>
								) : (
									loaderVersions.map((v, i) => (
										<option key={v} value={v}>
											{v}
											{i === 0 ? ' · ' + tr('Predeterminada', 'Default') : ''}
										</option>
									))
								)}
							</select>
						</label>
					)}
					{loaderError && (
						<p role="alert">
							{loaderError}{' '}
							<button type="button" className="vr-control" onClick={() => setRetry((v) => v + 1)}>
								{tr('Reintentar', 'Retry')}
							</button>
						</p>
					)}
				</>
			}
		/>
	);
}
