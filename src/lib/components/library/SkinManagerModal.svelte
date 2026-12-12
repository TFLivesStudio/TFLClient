<script lang="ts">
	import StudioAccounts from '$lib/components/refresh/StudioAccounts.svelte';
	import { vr } from '$lib/i18n/refresh';
	import { tr } from '$lib/i18n/experience';
	import { modalFocus } from '$lib/visual/modalFocus';
	import {
		fallbackSkin,
		resolveOfflineSkin,
		characterProfile,
		type PlayerSkin
	} from '$lib/visual/offlineSkin';
	import { untrack } from 'svelte';
	import {
		getMojangProfile,
		setSkinFromFile,
		resetSkin,
		setActiveCape,
		hideCape,
		pickImageFile
	} from '$lib/api';
	import { appState } from '$lib/state/state.svelte';
	import { t } from '$lib/i18n/index.svelte';
	import { SkinViewer3D } from '$lib/components/ui';
	import type { MojangProfile } from '$lib/types/types';
	import { X, Upload, RotateCcw, Loader2, Ban, Plus, Check, UserRound } from 'lucide-svelte';

	let { onClose, workspace = false }: { onClose: () => void; workspace?: boolean } = $props();
	type Preview = PlayerSkin & { name: string };
	const user = $derived(appState.currentUser);
	const accountKey = $derived(user ? [user.uuid, user.username, user.user_type].join('|') : '');
	const fallback = $derived(fallbackSkin(user?.username ?? ''));
	let profile = $state.raw<MojangProfile | null>(null);
	let offline = $state.raw<PlayerSkin | null>(null);
	let editableUuid = $state<string | null>(null);
	const canEdit = $derived(!!editableUuid && editableUuid === user?.uuid);
	let requestSequence = 0;
	let loading = $state(true);
	let error = $state('');
	let busy = $state(false);
	let tab = $state<'skin' | 'cape' | 'accounts'>('skin');
	let selectedModel = $state<PlayerSkin['model'] | null>(null);
	let selectedCape = $state<string | null | undefined>();
	let brokenUrl = $state('');
	let local = $state.raw<Preview | null>(null);
	let showLocal = $state(false);
	let dragging = $state(false);
	let fileInput = $state<HTMLInputElement>();

	const activeSkin = $derived(profile?.skins.find((s) => s.state === 'ACTIVE'));
	const activeCape = $derived(profile?.capes.find((c) => c.state === 'ACTIVE'));
	const current = $derived<PlayerSkin>(
		offline ??
			(activeSkin
				? { url: activeSkin.url, model: activeSkin.variant === 'SLIM' ? 'slim' : 'default' }
				: fallback)
	);
	const preview = $derived(showLocal && local ? local : current);
	const texture = $derived(brokenUrl === preview.url ? fallback : preview);
	const model = $derived(selectedModel ?? texture.model);
	const cape = $derived(
		selectedCape === undefined ? activeCape : profile?.capes.find((c) => c.id === selectedCape)
	);
	const capeChanged = $derived(cape?.id !== activeCape?.id);

	// A cosmetic lookup never renews a session. Official controls require an explicit request.
	async function load(authorize = false) {
		const account = user;
		const sequence = ++requestSequence;
		error = '';
		loading = !!account;
		if (!account) return;
		try {
			if (account.user_type === 'Cracked') {
				const result = await resolveOfflineSkin(account.username, account.uuid);
				if (sequence !== requestSequence) return;
				offline = result;
				profile = { skins: [], capes: result.capes ?? [] };
			} else {
				const owned = authorize && account.user_type === 'Microsoft';
				const result = owned
					? await getMojangProfile()
					: await characterProfile(account.username, account.uuid);
				if (sequence !== requestSequence || account.uuid !== user?.uuid) return;
				profile = result;
				if (owned) editableUuid = account.uuid;
			}
			selectedCape = undefined;
			brokenUrl = '';
		} catch (e) {
			if (sequence === requestSequence) error = String(e);
		} finally {
			if (sequence === requestSequence) loading = false;
		}
	}

	$effect(() => {
		void accountKey;
		untrack(() => {
			editableUuid = null;
			profile = null;
			offline = null;
			local = null;
			busy = false;
			restorePreview();
			brokenUrl = '';
			if (!user) tab = 'accounts';
			void load();
		});
		return () => {
			requestSequence++;
		};
	});

	function restorePreview() {
		selectedModel = null;
		selectedCape = undefined;
		showLocal = false;
		error = '';
	}

	// Keep preview data in memory only. A preview can never be uploaded implicitly.
	async function previewPng(file?: File) {
		if (!file || busy || loading) return;
		const sequence = requestSequence;
		busy = true;
		error = '';
		try {
			if (file.size > 1024 * 1024 || !/\.png$/i.test(file.name)) throw new Error();
			const header = new DataView(await file.slice(0, 24).arrayBuffer());
			if (
				header.getUint32(0) !== 0x89504e47 ||
				header.getUint32(4) !== 0x0d0a1a0a ||
				header.getUint32(12) !== 0x49484452 ||
				header.getUint32(16) !== 64 ||
				![32, 64].includes(header.getUint32(20))
			)
				throw new Error();
			const reader = new FileReader();
			const url = await new Promise<string>((resolve, reject) => {
				reader.onload = () => resolve(String(reader.result));
				reader.onerror = reject;
				reader.readAsDataURL(file.slice(0, file.size, 'image/png'));
			});
			const image = new Image();
			image.src = url;
			await image.decode();
			if (sequence !== requestSequence) return;
			local = { url, name: file.name, model: image.naturalHeight === 32 ? 'default' : model };
			selectedModel = null;
			showLocal = true;
			brokenUrl = '';
		} catch {
			if (sequence === requestSequence)
				error = tr(
					'Elige una skin PNG de 64 × 64 o 64 × 32, de hasta 1 MB.',
					'Choose a 64 × 64 or 64 × 32 PNG skin, up to 1 MB.'
				);
		} finally {
			if (sequence === requestSequence) busy = false;
		}
	}

	async function apply(kind: 'upload' | 'reset' | 'cape') {
		if (!canEdit || busy || loading) return;
		const uuid = editableUuid;
		const sequence = requestSequence;
		const valid = () => user?.uuid === uuid && editableUuid === uuid;
		busy = true;
		error = '';
		try {
			if (kind === 'upload') {
				const path = await pickImageFile();
				if (!path || !valid() || sequence !== requestSequence) return;
				await setSkinFromFile(path, model === 'slim' ? 'slim' : 'classic');
			} else if (kind === 'reset') {
				await resetSkin();
			} else if (cape) {
				await setActiveCape(cape.id);
			} else {
				await hideCape();
			}
			if (!valid() || sequence !== requestSequence) {
				window.dispatchEvent(new Event('tfl:skin-changed'));
				return;
			}
			if (kind !== 'cape') restorePreview();
			await load(true);
			window.dispatchEvent(new Event('tfl:skin-changed'));
		} catch (e) {
			if (valid()) error = String(e);
		} finally {
			if (valid()) busy = false;
		}
	}
</script>

{#snippet figure(skin: PlayerSkin, back = false, capeUrl = '')}
	<!-- Small inventory cards use the texture atlas directly, keeping a single WebGL viewer. -->
	<span
		class="miniature"
		class:back
		class:slim={skin.model === 'slim'}
		style:--atlas={`url("${skin.url}")`}
		aria-hidden="true"
	>
		<i class="head"></i><i class="body"></i><i class="arm left"></i><i class="arm right"></i><i
			class="leg left"
		></i><i class="leg right"></i>
		{#if capeUrl}<i class="cape" style:background-image={`url("${capeUrl}")`}></i>{/if}
	</span>
{/snippet}

{#snippet content()}
	<div class="studio-head">
		<div class="switcher" role="group" aria-label={vr('studio')}>
			<button
				type="button"
				aria-pressed={tab === 'skin'}
				disabled={busy || !user}
				onclick={() => (tab = 'skin')}>Skins</button
			>
			<button
				type="button"
				aria-pressed={tab === 'cape'}
				disabled={busy || !user}
				onclick={() => (tab = 'cape')}>{tr('Capas', 'Capes')}</button
			>
			<button
				type="button"
				aria-pressed={tab === 'accounts'}
				disabled={busy}
				onclick={() => (tab = 'accounts')}
				><UserRound size={14} />{tr('Cuentas', 'Accounts')}</button
			>
		</div>
		<div class="studio-heading">
			<h2>
				{tab === 'skin'
					? tr('Mis skins', 'My skins')
					: tab === 'cape'
						? tr('Mis capas', 'My capes')
						: vr('account')}
			</h2>
			{#if !workspace}
				<button class="tool" type="button" onclick={onClose} aria-label={t('settings.close')}
					><X size={16} /></button
				>
			{/if}
		</div>
	</div>

	<div class="studio-body">
		<div class="look">
			<div class="stage">
				<h3>
					{showLocal ? tr('Vista previa', 'Preview') : tr('Mi apariencia', 'My current look')}
				</h3>
				{#if user}
					{#key user.uuid}
						<SkinViewer3D
							showControls={false}
							width={260}
							height={258}
							zoom={0.87}
							skinUrl={texture.url}
							{model}
							capeUrl={cape?.url ?? null}
							backView={tab === 'cape'}
							onSkinError={() => (brokenUrl = preview.url)}
						/>
					{/key}
				{:else}<UserRound size={64} strokeWidth={1} />{/if}
				{#if loading || busy}<div class="loading"><Loader2 size={22} class="spin" /></div>{/if}
			</div>
			<div class="look-actions">
				{#if tab === 'skin' && user}
					<div class="switcher model" role="group" aria-label={tr('Modelo', 'Model')}>
						<button
							type="button"
							title={t('skinManager.variantSlim')}
							aria-pressed={model === 'slim'}
							disabled={busy || loading}
							onclick={() => (selectedModel = 'slim')}>Slim</button
						>
						<button
							type="button"
							title={t('skinManager.variantClassic')}
							aria-pressed={model === 'default'}
							disabled={busy || loading}
							onclick={() => (selectedModel = 'default')}>{tr('Ancho', 'Wide')}</button
						>
					</div>
				{/if}
				{#if brokenUrl === preview.url}<p class="error">{t('skinManager.skinLoadError')}</p>{/if}
				{#if showLocal && tab === 'skin'}
					<p>
						{tr(
							'Vista previa local. La imagen se descarta al salir del estudio.',
							'Local preview. The image is discarded when you leave the studio.'
						)}
					</p>
				{/if}
				{#if error}<p class="error" role="alert">{error}</p>{/if}
				<div class="look-footer">
					{#if tab !== 'accounts' && user?.user_type === 'Microsoft' && !canEdit}
						<button
							class="tool primary"
							type="button"
							disabled={busy || loading}
							onclick={() => load(true)}
							>{tr('Administrar skin y capa oficiales', 'Manage official skin and cape')}</button
						>
					{:else if tab === 'skin' && canEdit}
						<button
							class="tool"
							type="button"
							disabled={busy || loading}
							onclick={() => apply('reset')}
							><RotateCcw size={14} />{t('skinManager.resetSkin')}</button
						>
						<button
							class="tool primary"
							type="button"
							disabled={busy || loading}
							onclick={() => apply('upload')}
							><Upload size={14} />{tr(
								'Elegir archivo y subir skin',
								'Choose file and upload skin'
							)}</button
						>
					{:else if tab === 'cape' && canEdit}
						<button
							class="tool primary"
							type="button"
							disabled={busy || loading || !capeChanged}
							onclick={() => apply('cape')}
							><Check size={15} />{tr('Aplicar cambios', 'Apply changes')}</button
						>
					{:else if tab !== 'accounts' && user}
						<button
							class="tool"
							type="button"
							disabled={busy || loading || (!showLocal && model === current.model && !capeChanged)}
							onclick={restorePreview}
							><RotateCcw size={14} />{tr('Restaurar vista', 'Reset preview')}</button
						>
					{/if}
				</div>
			</div>
		</div>

		<div class="wardrobe">
			{#if tab === 'accounts' || !user}
				<StudioAccounts
					onChange={async () => {
						tab = 'skin';
					}}
				/>
			{:else if tab === 'skin'}
				<input
					type="file"
					accept="image/png,.png"
					hidden
					bind:this={fileInput}
					onchange={(e) => {
						void previewPng(e.currentTarget.files?.[0]);
						e.currentTarget.value = '';
					}}
				/>
				<div class="inventory">
					<button
						type="button"
						class="item add"
						class:dragging
						disabled={busy || loading}
						onclick={() => fileInput?.click()}
						ondragover={(e) => {
							e.preventDefault();
							dragging = true;
						}}
						ondragleave={() => (dragging = false)}
						ondrop={(e) => {
							e.preventDefault();
							dragging = false;
							void previewPng(e.dataTransfer?.files[0]);
						}}
					>
						<span class="plus"><Plus size={22} /></span>
						<span>{tr('Probar un PNG', 'Preview a PNG')}</span>
					</button>
					<button
						type="button"
						class="item"
						aria-pressed={!showLocal}
						disabled={busy || loading}
						onclick={() => {
							showLocal = false;
							selectedModel = null;
						}}
					>
						{@render figure(brokenUrl === current.url ? fallback : current)}
						<span>{user.username}</span>
					</button>
					{#if local}
						<button
							type="button"
							class="item"
							aria-pressed={showLocal}
							title={local.name}
							disabled={busy || loading}
							onclick={() => {
								showLocal = true;
								selectedModel = null;
							}}
						>
							{@render figure(local)}
							<span>{local.name}</span>
						</button>
					{/if}
				</div>
			{:else}
				<div class="inventory">
					<button
						type="button"
						class="item"
						aria-pressed={!cape}
						disabled={busy || loading}
						onclick={() => (selectedCape = null)}
					>
						<span>{t('skinManager.noCape')}</span>
						<div class="empty-cape"><Ban size={36} /></div>
					</button>
					{#each profile?.capes ?? [] as option (option.id)}
						<button
							type="button"
							class="item"
							aria-pressed={cape?.id === option.id}
							disabled={busy || loading}
							onclick={() => (selectedCape = option.id)}
						>
							<span>{option.alias ?? t('skinManager.tabCape')}</span>
							{@render figure(texture, true, option.url)}
						</button>
					{/each}
				</div>
				{#if !loading && !profile?.capes.length && (canEdit || user.user_type !== 'Microsoft')}
					<p>{t('skinManager.noCapes')}</p>
				{/if}
			{/if}
		</div>
	</div>
{/snippet}

{#if workspace}
	<section class="studio-refresh workspace-panel character-studio" aria-label={vr('studio')}>
		{@render content()}
	</section>
{:else}
	<div
		class="studio-overlay"
		role="presentation"
		onclick={(e) => {
			if (e.target === e.currentTarget) onClose();
		}}
	>
		<div
			class="character-studio"
			role="dialog"
			use:modalFocus={onClose}
			aria-modal="true"
			aria-label={vr('studio')}
			tabindex="-1"
		>
			{@render content()}
		</div>
	</div>
{/if}

<style>
	.studio-overlay {
		position: fixed;
		inset: 0;
		display: grid;
		place-items: center;
		z-index: 100;
		background: var(--bg-overlay);
	}
	.studio-overlay .character-studio {
		width: min(1100px, calc(100vw - 36px));
		height: min(680px, calc(100vh - 36px));
		border: 1px solid var(--border);
		border-radius: var(--border-radius-lg);
		box-shadow: var(--shadow-lg);
	}
	.character-studio,
	.character-studio.studio-refresh.workspace-panel {
		display: grid;
		grid-template-rows: auto minmax(0, 1fr);
		gap: 12px;
		min-width: 0;
		min-height: 0;
		padding: clamp(12px, 1.6vw, 20px);
		background: var(--surface-workspace);
		color: var(--text-primary);
		overflow: hidden;
	}
	.studio-head,
	.studio-body {
		display: grid;
		grid-template-columns: clamp(255px, 34vw, 420px) minmax(0, 1fr);
		gap: clamp(12px, 1.8vw, 24px);
		min-height: 0;
	}
	.studio-head {
		align-items: center;
	}
	.studio-heading {
		display: flex;
		align-items: center;
		justify-content: space-between;
	}
	h2 {
		font-size: 14px;
		font-weight: 650;
		margin: 0;
	}
	.switcher,
	.tool,
	.switcher button,
	.item {
		display: flex;
		align-items: center;
		justify-content: center;
		gap: 6px;
		border-radius: var(--border-radius-sm);
		font-size: 12px;
		color: var(--text-primary);
		font-weight: 550;
	}
	.switcher {
		width: fit-content;
		padding: 4px;
		gap: 3px;
		border: 1px solid var(--border);
		background: var(--bg-input);
	}
	.switcher button {
		color: var(--text-secondary);
		padding: 0 clamp(8px, 1vw, 15px);
		height: 30px;
		border: none;
		background: transparent;
	}
	.switcher.model button {
		padding: 0 10px;
		height: 24px;
	}
	.switcher button:hover:not(:disabled),
	.tool:hover:not(:disabled) {
		background: var(--surface-interactive);
		color: var(--text-primary);
	}
	.tool {
		background: var(--surface-card);
		padding: 7px 11px;
		min-height: 34px;
		border: 1px solid var(--border);
	}
	.tool.primary,
	.switcher button[aria-pressed='true'],
	.switcher button[aria-pressed='true']:hover:not(:disabled),
	.tool.primary:hover:not(:disabled) {
		background: var(--accent);
		color: var(--accent-text, #fff);
	}
	button:hover:not(:disabled) {
		cursor: pointer;
		filter: brightness(1.1);
	}
	button:focus-visible {
		outline: 2px solid var(--text-accent);
		outline-offset: -3px;
	}
	button:disabled {
		opacity: 0.54;
		cursor: default;
	}
	.look,
	.wardrobe {
		min-width: 0;
		min-height: 0;
		overflow: auto;
		scrollbar-width: thin;
	}
	.look,
	.item {
		border: 1px solid var(--border);
		border-radius: var(--border-radius);
		background: var(--surface-workspace);
	}
	.look {
		display: flex;
		flex-direction: column;
	}
	.stage {
		display: grid;
		place-items: center;
		position: relative;
		min-height: 235px;
		flex: 0 1 clamp(245px, 39vh, 310px);
		background: linear-gradient(to bottom, var(--bg-input), transparent 26%);
		border-bottom: 1px solid var(--border);
	}
	h3 {
		position: absolute;
		top: 11px;
		left: 13px;
		margin: 0;
		font-size: 12px;
		letter-spacing: 1px;
		text-transform: uppercase;
		font-weight: 550;
		pointer-events: none;
	}
	.stage :global(.skin-view) {
		margin-top: 16px;
	}
	.stage :global(canvas) {
		max-height: clamp(210px, 35vh, 276px);
		object-fit: contain;
	}
	.loading {
		position: absolute;
		inset: 0;
		display: grid;
		place-items: center;
		background: color-mix(in srgb, var(--surface-workspace) 45%, transparent);
	}
	.loading :global(.spin) {
		animation: turn 1s linear infinite;
	}
	@keyframes turn {
		to {
			transform: rotate(360deg);
		}
	}
	.look-actions {
		flex: 1;
		display: flex;
		flex-direction: column;
		gap: 12px;
		padding: 12px;
	}
	.look-footer {
		display: grid;
		gap: 6px;
		margin-top: auto;
	}
	p {
		font-size: 12px;
		line-height: 1.45;
		color: var(--text-secondary);
		overflow-wrap: anywhere;
		margin: 0;
	}
	p.error {
		color: var(--color-error);
	}
	.wardrobe {
		display: flex;
		flex-direction: column;
		gap: 12px;
	}
	.wardrobe :global(.studio-accounts) {
		max-width: 450px;
	}
	.inventory {
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(130px, 140px));
		align-content: start;
		gap: 10px;
	}
	.item {
		height: 180px;
		min-width: 0;
		padding: 10px;
		flex-direction: column;
		gap: 9px;
		position: relative;
	}
	.item:hover:not(:disabled),
	.item.dragging {
		background-color: var(--surface-card);
		border-color: var(--text-accent);
	}
	.item[aria-pressed='true'] {
		border-color: var(--accent);
		background: color-mix(in srgb, var(--surface-workspace) 94%, var(--accent));
	}
	.item > span:not(.miniature, .plus) {
		display: block;
		max-width: 100%;
		white-space: nowrap;
		text-overflow: ellipsis;
		overflow: hidden;
	}
	.item.add {
		border: 2px dashed color-mix(in srgb, var(--text-secondary) 40%, transparent);
		color: var(--text-secondary);
		font-size: 11px;
	}
	.add .plus {
		display: grid;
		place-items: center;
		width: 50px;
		height: 50px;
		border-radius: 50%;
		border: 2px dashed color-mix(in srgb, var(--text-secondary) 40%, transparent);
		pointer-events: none;
	}
	.item.add span {
		pointer-events: none;
	}
	.empty-cape {
		display: grid;
		place-items: center;
		height: 128px;
		color: var(--text-muted);
	}
	.miniature {
		position: relative;
		width: 64px;
		height: 128px;
		image-rendering: pixelated;
		filter: drop-shadow(0 7px 4px #0003);
		pointer-events: none;
	}
	.miniature i {
		position: absolute;
		background-image: var(--atlas);
		background-size: 256px auto;
		background-repeat: no-repeat;
	}
	.head {
		width: 32px;
		height: 32px;
		left: 16px;
		top: 0;
	}
	.miniature i:not(.cape) {
		background-image: var(--atlas), var(--atlas);
	}
	.miniature .head {
		background-position:
			-160px -32px,
			-32px -32px;
	}
	.miniature .body {
		width: 32px;
		height: 48px;
		left: 16px;
		top: 32px;
		background-position:
			-80px -144px,
			-80px -80px;
	}
	.arm,
	.leg {
		width: 16px;
		height: 48px;
	}
	.arm {
		top: 32px;
		background-position:
			-176px -144px,
			-176px -80px;
	}
	.slim .arm {
		width: 12px;
	}
	.arm.left {
		right: 48px;
	}
	.arm.right {
		left: 48px;
	}
	.leg {
		top: 80px;
		background-position:
			-16px -144px,
			-16px -80px;
	}
	.leg.left {
		left: 16px;
	}
	.leg.right {
		right: 16px;
	}
	.back .head {
		background-position:
			-224px -32px,
			-96px -32px;
	}
	.back .body {
		background-position:
			-128px -144px,
			-128px -80px;
	}
	.back .arm {
		background-position:
			-208px -144px,
			-208px -80px;
	}
	.back .leg {
		background-position:
			-48px -144px,
			-48px -80px;
	}
	/* The third layer is visible on old 64×32 skins, which lack left limb textures. */
	.miniature:not(.back) i.right,
	.miniature.back i.left {
		background-image: var(--atlas), var(--atlas), var(--atlas);
	}
	.miniature:not(.back) .arm.right {
		background-position:
			-208px -208px,
			-144px -208px,
			-176px -80px;
	}
	.miniature:not(.back) .leg.right {
		background-position:
			-16px -208px,
			-80px -208px,
			-16px -80px;
	}
	.back .arm.left {
		background-position:
			-240px -208px,
			-176px -208px,
			-208px -80px;
	}
	.back .leg.left {
		background-position:
			-48px -208px,
			-112px -208px,
			-48px -80px;
	}
	.miniature .cape {
		width: 40px;
		height: 64px;
		left: 12px;
		top: 32px;
		background-position: -4px -4px;
	}
	:global(html[data-visual='pixel'])
		.character-studio
		:is(.look, .switcher, .tool, .item:not(.add)) {
		border: 2px solid var(--rim);
		box-shadow: var(--panel-relief);
		border-radius: 0;
		clip-path: var(--small-cut);
	}
	:global(html[data-visual='pixel']) .character-studio .item[aria-pressed='true'] {
		border-color: var(--accent);
	}
	:global(html[data-visual='pixel']) .character-studio .item:hover:not(:disabled) {
		border-color: var(--text-accent);
	}
	:global(html[data-visual='pixel']) .character-studio .switcher button[aria-pressed='true'] {
		box-shadow:
			inset 0 1px var(--pixel-highlight),
			inset 0 -2px var(--pixel-shade);
	}
	:global(html[data-visual='pixel']) h3 {
		font:
			400 12px/1.25 DeckPixel,
			monospace;
	}
	@media (max-height: 650px) {
		.look-actions {
			gap: 7px;
			padding: 9px;
		}
		.stage {
			min-height: 205px;
		}
		.stage :global(.static-view) {
			max-height: 186px;
		}
		.stage :global(.pixel-person) {
			transform: scale(0.68);
			transform-origin: center top;
		}
		.stage :global(canvas) {
			max-height: 186px;
		}
		.stage :global(.skin-view) {
			margin-top: 21px;
		}
	}
</style>
