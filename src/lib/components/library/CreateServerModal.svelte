<script lang="ts">
	import { onMount } from 'svelte';
	import { experience } from '$lib/state/experience.svelte';
	import { tr } from '$lib/i18n/experience';
	import { openExternalUrl } from '$lib/api/system';
	import { getServerVersions, createServerInstance, getRecommendedRam } from '$lib/api';
	import type { InstanceData, ServerType } from '$lib/types/types';
	import { t } from '$lib/i18n/index.svelte';
	import VersionPicker from './VersionPicker.svelte';
	import RamWakeSlider from '../settings/RamWakeSlider.svelte';

	let { onClose, onCreated }: { onClose: () => void; onCreated: (instance: InstanceData) => void } =
		$props();
	const types = [
		['vanilla', 'Vanilla', 'vanillaDesc'],
		['paper', 'Paper', 'paperDesc'],
		['purpur', 'Purpur', 'purpurDesc']
	] as const;
	let name = $state<string | undefined>();
	let selectedType = $state<ServerType>('paper');
	let versions = $state<{ id: string }[]>([]);
	let selectedVersion = $state('');
	let loading = $state(true);
	let creating = $state(false);
	let error = $state<string | null>(null);
	let port = $state<number | undefined>();
	let acceptEula = $state(false);
	let memory = $state(2048);
	let maxMemory = $state(16384);
	const selection = $derived(types.find(([id]) => id === selectedType)?.[1] ?? 'Paper');
	const serverName = $derived(name ?? selection + ' ' + selectedVersion);
	const customPort = $derived(experience.mode === 'advanced' ? port : undefined);
	const valid = $derived(
		!!serverName.trim() &&
			(customPort === undefined ||
				(Number.isInteger(customPort) && customPort > 0 && customPort < 65536))
	);

	onMount(() => {
		void getRecommendedRam()
			.then(({ total_mb }) => {
				if (total_mb > 0) maxMemory = Math.max(2048, Math.floor(total_mb / 256) * 256);
			})
			.catch(() => {});
	});
	$effect(() => {
		let active = true;
		loading = true;
		error = null;
		versions = [];
		selectedVersion = '';
		void getServerVersions(selectedType)
			.then((ids) => {
				if (!active) return;
				versions = ids.map((id) => ({ id }));
				selectedVersion = ids[0] ?? '';
			})
			.catch((reason) => {
				if (active) error = String(reason);
			})
			.finally(() => {
				if (active) loading = false;
			});
		return () => {
			active = false;
		};
	});
	async function handleCreate() {
		if (!valid || !selectedVersion || creating) return;
		creating = true;
		error = null;
		try {
			const instance = await createServerInstance(
				serverName.trim(),
				selectedVersion,
				selectedType,
				customPort ?? null,
				acceptEula,
				memory
			);
			onCreated(instance);
		} catch (e) {
			error = String(e);
		} finally {
			creating = false;
		}
	}
</script>

<VersionPicker
	title={t('createServer.title')}
	{versions}
	{loading}
	{error}
	busy={creating}
	bind:version={selectedVersion}
	{selection}
	{onClose}
	grid
	onCreate={handleCreate}
	enabled={valid}
	createLabel={creating ? t('createServer.creating') : t('createServer.create')}
>
	{#snippet engines()}
		{#each types as [id, label, description] (id)}
			<button
				type="button"
				aria-pressed={selectedType === id}
				title={t(`createServer.${description}`)}
				onclick={() => (selectedType = id)}>{label}</button
			>
		{/each}
	{/snippet}
	{#snippet finish()}
		<label class="creation-field" for="server-name"
			>{tr('Nombre del servidor', 'Server name')}
			<input
				id="server-name"
				type="text"
				value={serverName}
				oninput={(e) => (name = e.currentTarget.value)}
				autocomplete="off"
				disabled={creating}
			/>
		</label>
		<div class="creation-field">
			<span>{tr('Memoria', 'Memory')}</span>
			<RamWakeSlider
				value={memory}
				max={maxMemory}
				label={tr('Memoria del servidor', 'Server memory')}
				onChange={(n) => {
					if (!creating) memory = n;
				}}
			/>
		</div>
		{#if experience.mode === 'advanced'}
			<label class="creation-field" for="server-port"
				>{tr('Puerto TCP', 'TCP port')}
				<input
					id="server-port"
					type="number"
					min="1"
					max="65535"
					placeholder={tr('Automático', 'Automatic')}
					bind:value={port}
					disabled={creating}
				/>
			</label>
		{/if}
		<div class="creation-consent">
			<label class="creation-check">
				<input type="checkbox" bind:checked={acceptEula} disabled={creating} />
				{tr(
					'He leído y acepto la EULA de Minecraft para este servidor.',
					'I have read and accept the Minecraft EULA for this server.'
				)}
			</label>
			<button
				type="button"
				class="vr-control"
				onclick={() => openExternalUrl('https://www.minecraft.net/eula')}
				>{tr('Leer EULA', 'Read EULA')}</button
			>
		</div>
		<p>
			{tr('La descarga continuará en Actividades.', 'The download will continue in Activities.')}
		</p>
	{/snippet}
</VersionPicker>
