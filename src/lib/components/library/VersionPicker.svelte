<script lang="ts">
	import { tr } from '$lib/i18n/experience';
	import { t } from '$lib/i18n/index.svelte';
	import { minecraftFamily, resolveBanner } from '$lib/visual/banners';
	import {
		ArrowLeft,
		ArrowRight,
		Check,
		LayoutGrid,
		List,
		Loader2,
		Search,
		X
	} from 'lucide-svelte';
	import type { Snippet } from 'svelte';
	import { modalFocus } from '$lib/visual/modalFocus';

	let {
		title,
		versions,
		loading,
		error,
		busy,
		selection,
		version = $bindable(''),
		onClose,
		onBack,
		onCreate,
		enabled,
		createLabel,
		grid = false,
		filters,
		engines,
		finish
	}: {
		title: string;
		versions: { id: string; release_time?: string }[];
		loading: boolean;
		error: string | null;
		busy: boolean;
		selection: string;
		version: string;
		onClose: () => void;
		onBack?: () => void;
		onCreate: () => void;
		enabled: boolean;
		createLabel: string;
		grid?: boolean;
		filters?: Snippet;
		engines: Snippet;
		finish: Snippet;
	} = $props();

	let query = $state('');
	let layout = $state<'grid' | 'list' | null>(null);
	let reviewing = $state(false);
	const isGrid = $derived(layout ? layout === 'grid' : grid);
	const visible = $derived(
		versions.filter((v) => v.id.toLowerCase().includes(query.trim().toLowerCase()))
	);
	const canContinue = $derived(!loading && visible.some((v) => v.id === version));
	const groups = $derived.by(() => {
		const grouped = new Map<string, string[]>();
		if (isGrid)
			for (const { id } of visible) {
				const family = minecraftFamily(id) ?? id;
				const children = grouped.get(family) ?? [];
				children.push(id);
				grouped.set(family, children);
			}
		return [...grouped].map(([family, ids]) => ({
			family,
			ids,
			image: resolveBanner(ids[0]).thumbnail
		}));
	});
	$effect(() => {
		if (!loading && visible.length && !visible.some((v) => v.id === version))
			version = visible[0].id;
	});
	function formatDate(date: string) {
		const time = Date.parse(date);
		return Number.isNaN(time)
			? ''
			: new Date(time).toLocaleDateString(document.documentElement.lang || undefined, {
					month: 'short',
					year: 'numeric',
					timeZone: 'UTC'
				});
	}
	function requestClose() {
		if (!busy) onClose();
	}
</script>

<div class="creation-shade">
	<button
		type="button"
		class="creation-dismiss"
		tabindex="-1"
		aria-label={t('settings.close')}
		onclick={requestClose}
	></button>
	<div
		class="creation-wizard"
		role="dialog"
		aria-modal="true"
		aria-label={title}
		use:modalFocus={requestClose}
	>
		<header class="creation-top">
			<h2>{title}</h2>
			<ol class="creation-steps">
				{#if onBack}<li class="complete">{tr('Tipo', 'Type')}</li>{/if}
				<li class:complete={reviewing} class:current={!reviewing}>{tr('Versión', 'Version')}</li>
				<li class:current={reviewing}>{tr('Configuración', 'Setup')}</li>
			</ol>
			<button
				type="button"
				class="vr-control"
				aria-label={t('settings.close')}
				onclick={requestClose}
				disabled={busy}><X size={16} /></button
			>
		</header>
		{#if reviewing}
			<div class="creation-review">
				<div class="creation-form">
					<div class="creation-summary">
						<img src={resolveBanner(version).thumbnail} alt="" />
						<strong>{selection} · {version}</strong>
						<button class="vr-control" disabled={busy} onclick={() => (reviewing = false)}
							>{tr('Cambiar', 'Change')}</button
						>
					</div>
					{@render finish()}
				</div>
			</div>
		{:else}
			<div class="creation-tools">
				<label data-search-control class="creation-search">
					<Search size={16} />
					<input
						type="search"
						bind:value={query}
						placeholder={tr('Buscar versión…', 'Search versions…')}
						aria-label={tr('Buscar versión', 'Search versions')}
					/>
				</label>
				{@render filters?.()}
				<div class="creation-segment">
					<button
						type="button"
						aria-label={tr('Cuadrícula', 'Grid')}
						aria-pressed={isGrid}
						onclick={() => (layout = 'grid')}><LayoutGrid size={16} /></button
					>
					<button
						type="button"
						aria-label={tr('Lista', 'List')}
						aria-pressed={!isGrid}
						onclick={() => (layout = 'list')}><List size={16} /></button
					>
				</div>
			</div>
			<div class="creation-scroll">
				{#if loading}
					<p role="status">
						<Loader2 size={18} class="spin" />{t('createInstance.loadingVersions')}
					</p>
				{:else if !visible.length}
					<p role="status">{tr('No hay versiones que coincidan.', 'No matching versions.')}</p>
				{:else if isGrid}
					<div class="creation-gallery">
						{#each groups as group (group.family)}
							<article class:chosen={group.ids.includes(version)}>
								<button
									type="button"
									class="creation-cover"
									aria-pressed={group.ids.includes(version)}
									onclick={() => (version = group.ids[0])}
								>
									<img src={group.image} alt="" loading="lazy" />
									<strong>{group.family}</strong>
								</button>
								{#if group.ids.length > 1 || group.ids[0] !== group.family}
									<div class="creation-patches">
										{#each group.ids as id (id)}
											<button
												type="button"
												aria-pressed={version === id}
												onclick={() => (version = id)}>{id}</button
											>
										{/each}
									</div>
								{/if}
							</article>
						{/each}
					</div>
				{:else}
					<div class="creation-list">
						{#each visible as v (v.id)}
							<button
								type="button"
								aria-pressed={version === v.id}
								onclick={() => (version = v.id)}
							>
								<strong>{v.id}</strong>
								{#if v.release_time}<small>{formatDate(v.release_time)}</small>{/if}
								{#if version === v.id}<Check size={16} />{/if}
							</button>
						{/each}
					</div>
				{/if}
			</div>
		{/if}
		{#if error}<p class="creation-error" role="alert">{error}</p>{/if}
		<footer class="creation-actions">
			<button
				type="button"
				class="vr-control"
				disabled={busy}
				onclick={() => {
					if (reviewing) reviewing = false;
					else (onBack ?? onClose)();
				}}
			>
				<ArrowLeft size={15} />{reviewing || onBack ? t('common.back') : t('common.cancel')}
			</button>
			{#if !reviewing}
				<div class="creation-segment creation-engines">{@render engines()}</div>
				<button
					type="button"
					class="vr-control primary"
					disabled={!canContinue}
					onclick={() => (reviewing = true)}
				>
					{tr('Siguiente', 'Next')}<ArrowRight size={15} />
				</button>
			{:else}
				<button
					type="button"
					class="vr-control primary"
					disabled={busy || !enabled || !canContinue}
					onclick={onCreate}
				>
					{#if busy}<Loader2 size={16} class="spin" />{:else}<Check size={16} />{/if}
					{createLabel}
				</button>
			{/if}
		</footer>
	</div>
</div>
