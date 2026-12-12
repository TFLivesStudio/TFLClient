<script lang="ts">
	import { onMount } from 'svelte';
	import { getAvailableVersions, createInstance } from '$lib/api';
	import type { InstanceData, MinecraftVersion, Loader } from '$lib/types/types';
	import { tr } from '$lib/i18n/experience';
	import { t } from '$lib/i18n/index.svelte';
	import { openModal } from '$lib/state/uiState.svelte';
	import VersionPicker from './VersionPicker.svelte';

	let { onClose, onCreated }: { onClose: () => void; onCreated: (instance: InstanceData) => void } =
		$props();
	const loaders = [
		['vanilla', 'Vanilla'],
		['fabric', 'Fabric'],
		['forge', 'Forge'],
		['neoforge', 'NeoForge'],
		['quilt', 'Quilt']
	] as const;

	let name = $state<string | undefined>();
	let allVersions = $state<MinecraftVersion[]>([]);
	let selectedVersion = $state('');
	let selectedLoader = $state<Loader>('vanilla');
	let loading = $state(true);
	let creating = $state(false);
	let error = $state<string | null>(null);
	let experimental = $state(false);
	const versions = $derived(
		selectedLoader === 'vanilla' && experimental
			? allVersions
			: allVersions.filter((v) => v.type === 'release')
	);
	const selection = $derived(loaders.find(([id]) => id === selectedLoader)?.[1] ?? 'Vanilla');

	const displayName = $derived(name ?? selectedVersion + ' ' + selection);
	onMount(async () => {
		try {
			allVersions = await getAvailableVersions();
			selectedVersion = allVersions.find((v) => v.type === 'release')?.id ?? '';
		} catch (e) {
			error = String(e);
		} finally {
			loading = false;
		}
	});
	async function handleCreate() {
		if (!displayName.trim() || !selectedVersion || creating) return;
		creating = true;
		error = null;
		try {
			onCreated(await createInstance(displayName.trim(), selectedVersion, selectedLoader));
		} catch (e) {
			error = String(e);
		} finally {
			creating = false;
		}
	}
</script>

<VersionPicker
	title={t('createInstance.title')}
	{versions}
	{loading}
	{error}
	busy={creating}
	bind:version={selectedVersion}
	{selection}
	{onClose}
	onBack={() => {
		onClose();
		openModal('createChooser');
	}}
	onCreate={handleCreate}
	enabled={!!displayName.trim()}
	createLabel={t('createInstance.create')}
>
	{#snippet filters()}
		{#if selectedLoader === 'vanilla'}
			<label class="creation-check">
				<input type="checkbox" bind:checked={experimental} />
				{tr('Experimentales', 'Experimental')}
			</label>
		{/if}
	{/snippet}
	{#snippet engines()}
		{#each loaders as [id, label] (id)}
			<button
				type="button"
				aria-pressed={selectedLoader === id}
				onclick={() => (selectedLoader = id)}
			>
				<span class="creation-mark" style:background={'var(--loader-' + id + ')'}></span>{label}
			</button>
		{/each}
	{/snippet}
	{#snippet finish()}
		<label class="creation-field" for="instance-name"
			>{t('createInstance.nameLabel')}
			<input
				id="instance-name"
				type="text"
				value={displayName}
				oninput={(event) => (name = event.currentTarget.value)}
				placeholder={selectedVersion + ' ' + selection}
				autocomplete="off"
				disabled={creating}
			/>
		</label>
		<p>{t('createInstance.loaderHint')}</p>
	{/snippet}
</VersionPicker>
