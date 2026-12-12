import { useEffect, useState } from 'react';
import { getAvailableVersions, createInstance } from '$lib/api';
import type { InstanceData, MinecraftVersion, Loader } from '$lib/types/types';
import { tr } from '$lib/i18n/experience';
import { t } from '$lib/i18n/index.svelte';
import { openModal } from '$lib/state/uiState.svelte';
import { VersionPicker } from './VersionPicker';
const loaders = [['vanilla','Vanilla'], ['fabric','Fabric'], ['forge','Forge'], ['neoforge','NeoForge'], ['quilt','Quilt']] as const;
export default function CreateInstance({ onClose, onCreated }: { onClose: () => void; onCreated: (instance: InstanceData) => void | Promise<void> }) {
	const [name, setName] = useState<string>();
	const [all, setAll] = useState<MinecraftVersion[]>([]);
	const [version, setVersion] = useState('');
	const [loader, setLoader] = useState<Loader>('vanilla');
	const [loading, setLoading] = useState(true);
	const [busy, setBusy] = useState(false);
	const [error, setError] = useState<string | null>(null);
	const [experimental, setExperimental] = useState(false);
	const versions = loader === 'vanilla' && experimental ? all : all.filter((v) => v.type === 'release');
	const selection = loaders.find(([id]) => id === loader)?.[1] ?? 'Vanilla';
	const displayName = name ?? version + ' ' + selection;
	useEffect(() => {
		let active = true;
		void getAvailableVersions().then((result) => {
			if (!active) return;
			setAll(result); setVersion(result.find((v) => v.type === 'release')?.id ?? '');
		}).catch((e) => { if (active) setError(String(e)); }).finally(() => { if (active) setLoading(false); });
		return () => { active = false; };
	}, []);
	async function create() {
		if (!displayName.trim() || !version || busy) return;
		setBusy(true); setError(null);
		try { await onCreated(await createInstance(displayName.trim(), version, loader)); }
		catch (e) { setError(String(e)); } finally { setBusy(false); }
	}
	return <VersionPicker title={t('createInstance.title')} versions={versions} loading={loading} error={error} busy={busy} selection={selection} version={version} onVersion={setVersion}
		onClose={onClose} onBack={() => { onClose(); openModal('createChooser'); }} onCreate={() => void create()} enabled={!!displayName.trim()} createLabel={t('createInstance.create')}
		filters={loader === 'vanilla' && <label className="creation-check"><input type="checkbox" checked={experimental} onChange={(e) => setExperimental(e.currentTarget.checked)} />{tr('Experimentales', 'Experimental')}</label>}
		engines={loaders.map(([id,label]) => <button key={id} type="button" aria-pressed={loader === id} onClick={() => setLoader(id)}><span className="creation-mark" style={{ background: 'var(--loader-' + id + ')' }} />{label}</button>)}
		finish={<><label className="creation-field" htmlFor="instance-name">{t('createInstance.nameLabel')}<input id="instance-name" type="text" value={displayName} onChange={(e) => setName(e.currentTarget.value)} placeholder={version + ' ' + selection} autoComplete="off" disabled={busy} /></label><p>{t('createInstance.loaderHint')}</p></>} />;
}
