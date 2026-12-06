<script lang="ts">
	import { Monitor, Moon, Sun, Check } from 'lucide-svelte';
	import { appState } from '$lib/state/state.svelte';
	import { visual, setVisual, preferenceStatus } from '$lib/visual/preferences.svelte';
	import { vr } from '$lib/i18n/refresh';
	import { tr } from '$lib/i18n/experience';
	import SettingGroup from './SettingGroup.svelte';
	import { addonState, addonThemes, selectAddonTheme } from '$lib/addons/state.svelte';
	import AccentPalette from './AccentPalette.svelte';
	import ReactSettings from './ReactSettings.svelte';
	let {
		onTheme,
		onSurface,
		onFont,
		onDensity,
		onCards,
		font,
		surface,
		density,
		cards
	}: {
		onTheme: (t: 'dark' | 'light') => Promise<void>;
		onSurface: (id: string) => void;
		onFont: (id: string) => void;
		onDensity: (id: string) => void;
		onCards: (id: string) => void;
		font: string;
		surface: string;
		density: string;
		cards: string;
	} = $props();
	async function theme(value: 'dark' | 'light' | 'oled') {
		selectAddonTheme('');
		if (value === 'oled') {
			await onTheme('dark');
			onSurface('oled');
		} else {
			if (surface === 'oled') onSurface('obsidian');
			await onTheme(value);
		}
	}
</script>

<div class="appearance-settings">
	<SettingGroup
		id="style"
		hint={tr(
			'Dos identidades completas. Tus mundos y ajustes se conservan.',
			'Two complete identities. Your worlds and settings stay with you.'
		)}
		><div class="style-options">
			{#each ['modern', 'pixel'] as style (style)}<button
					type="button"
					class="style-option"
					class:pixel-demo={style === 'pixel'}
					aria-pressed={visual.style === style}
					onclick={() => setVisual('style', style as 'modern' | 'pixel')}
					><span class="style-art"><span></span><i></i><b></b></span><strong
						>{vr(style as 'modern' | 'pixel')}</strong
					><small>{vr(style === 'modern' ? 'modernHint' : 'pixelHint')}</small
					>{#if visual.style === style}<Check size={16} class="chosen" />{/if}</button
				>{/each}
		</div></SettingGroup
	>
	<SettingGroup id="theme"
		><div class="theme-options">
			{#each ['dark', 'light', 'oled'] as value (value)}{@const active =
					value === 'oled'
						? surface === 'oled'
						: surface !== 'oled' && appState.settings?.theme === value}<button
					type="button"
					class="theme-card"
					aria-pressed={active}
					onclick={() => theme(value as 'dark' | 'light' | 'oled')}
					><span class={`theme-art ${value}`}><i></i><b></b></span><span
						>{#if value === 'light'}<Sun size={15} />{tr(
								'Claro',
								'Light'
							)}{:else if value === 'oled'}<Monitor size={15} />OLED{:else}<Moon size={15} />{tr(
								'Oscuro',
								'Dark'
							)}{/if}</span
					></button
				>{/each}
		</div>
	</SettingGroup>
	<SettingGroup id="accent"><AccentPalette /></SettingGroup>
	{#if addonThemes().length || addonState.theme}
		<div class="addon-theme-picker">
			<label class="field"
				>{tr('Tema de addon', 'Addon theme')}<select
					aria-label={tr('Tema de addon', 'Addon theme')}
					value={addonState.theme}
					onchange={(e) => selectAddonTheme(e.currentTarget.value)}
					><option value="">{tr('Tema de TFL Client', 'TFL Client theme')}</option
					>{#each addonThemes() as theme (theme.id)}<option value={theme.id}
							>{theme.name} · {theme.packageName}</option
						>{/each}</select
				></label
			><small
				>{tr(
					'Personalización declarativa instalada. Desactivar o eliminar el addon restaura el tema de TFL Client.',
					'Installed declarative customization. Disabling or removing the addon restores the TFL Client theme.'
				)}</small
			>
		</div>
		{#if addonState.error}<p role="alert">{addonState.error}</p>{/if}
	{/if}
	<SettingGroup id="font"
		><label class="field"
			>{tr('Fuente de la interfaz', 'Interface font')}<select
				aria-label={tr('Fuente de la interfaz', 'Interface font')}
				value={font}
				onchange={(e) => onFont(e.currentTarget.value)}
				>{#each [['system', tr('Sistema', 'System')], ['nunito', 'Nunito'], ['inter', 'Inter'], ['poppins', 'Poppins'], ['jetbrains-mono', 'JetBrains Mono']] as [id, label] (id)}<option
						value={id}>{label}</option
					>{/each}</select
			></label
		>{#if visual.style === 'pixel'}<div class="choice-row" style="margin-top:12px">
				{#each ['readable', 'classic'] as type (type)}<button
						type="button"
						class="vr-control"
						aria-pressed={visual.pixelType === type}
						onclick={() => setVisual('pixelType', type as 'readable' | 'classic')}
						>{vr(type as 'readable' | 'classic')}</button
					>{/each}
			</div>{/if}</SettingGroup
	>
	<SettingGroup id="density"
		><div class="choice-row">
			{#each ['comfortable', 'compact'] as d (d)}<button
					type="button"
					class="vr-control"
					aria-pressed={density === d}
					onclick={() => onDensity(d)}
					>{tr(
						d === 'compact' ? 'Compacta' : 'Cómoda',
						d === 'compact' ? 'Compact' : 'Comfortable'
					)}</button
				>{/each}
		</div>
		<div class="choice-row" style="margin-top:12px">
			{#each ['rich', 'minimal'] as c (c)}<button
					type="button"
					class="vr-control"
					aria-pressed={cards === c}
					onclick={() => onCards(c)}
					>{tr(
						c === 'rich' ? 'Tarjetas con información' : 'Tarjetas mínimas',
						c === 'rich' ? 'Detailed cards' : 'Minimal cards'
					)}</button
				>{/each}
		</div></SettingGroup
	>
	<SettingGroup id="home"><ReactSettings page="home" /></SettingGroup>
	{#if preferenceStatus.error}<p role="alert">{vr('saveError')}</p>{/if}
</div>

<style>
	.appearance-settings {
		display: grid;
		gap: 28px;
	}
	.style-options,
	.theme-options {
		display: grid;
		grid-template-columns: repeat(2, minmax(0, 1fr));
		gap: 12px;
	}
	.theme-options {
		grid-template-columns: repeat(3, minmax(0, 1fr));
	}
	button {
		cursor: pointer;
		color: var(--text-primary);
	}
	.style-option,
	.theme-card {
		position: relative;
		display: flex;
		flex-direction: column;
		align-items: start;
		text-align: left;
		gap: 10px;
		padding: 16px;
		background: var(--surface-card);
		border: 1px solid var(--border);
		border-radius: var(--border-radius);
	}
	button[aria-pressed='true'] {
		border-color: var(--accent);
		box-shadow: 0 0 0 1px var(--accent);
	}
	small {
		font-size: 12px;
		color: var(--text-secondary);
		line-height: 1.6;
	}
	.style-option :global(.chosen) {
		position: absolute;
		top: 16px;
		right: 16px;
		color: var(--accent);
	}
	.style-art {
		display: block;
		width: 100%;
		height: 70px;
		position: relative;
		border: 1px solid var(--border);
		border-radius: 10px;
		background: var(--bg-main);
		overflow: hidden;
	}
	.style-art span {
		position: absolute;
		top: 10px;
		left: 10px;
		width: 20px;
		height: 50px;
		background: var(--surface-interactive);
		border-radius: 4px;
	}
	.style-art i {
		position: absolute;
		left: 40px;
		right: 14px;
		top: 15px;
		height: 20px;
		background: var(--surface-interactive);
		border-radius: 4px;
	}
	.style-art b {
		position: absolute;
		bottom: 12px;
		left: 40px;
		background: var(--accent);
		height: 9px;
		width: 40px;
		border-radius: 4px;
	}
	.pixel-demo .style-art,
	.pixel-demo .style-art * {
		border-radius: 0;
		box-shadow:
			inset 2px 2px #fff2,
			inset -2px -2px #0008;
	}
	.pixel-demo .style-art {
		background-image: repeating-linear-gradient(0deg, #ffffff08 0 2px, transparent 2px 8px);
	}
	.theme-card {
		padding: 10px;
	}
	.theme-card > span:last-child {
		display: flex;
		align-items: center;
		gap: 6px;
		font-size: 12px;
	}
	.theme-art {
		display: block;
		width: 100%;
		height: 55px;
		background: #171a20;
		border: 1px solid #ffffff18;
		position: relative;
		border-radius: 4px;
	}
	.theme-art i {
		position: absolute;
		inset: 8px auto 8px 8px;
		width: 15%;
		background: #323640;
	}
	.theme-art b {
		position: absolute;
		inset: 8px 8px 8px 29%;
		background: #252932;
		border-radius: 3px;
	}
	.theme-art.light {
		background: #eef1f5;
	}
	.theme-art.light i {
		background: #d1d7e0;
	}
	.theme-art.light b {
		background: white;
	}
	.theme-art.oled {
		background: #000;
	}
	.theme-art.oled i,
	.theme-art.oled b {
		background: #131313;
	}
	.choice-row {
		display: flex;
		gap: 8px;
		flex-wrap: wrap;
	}
	.field {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 14px;
		font-size: 13px;
	}
	select {
		padding: 10px;
		min-width: 150px;
		background: var(--bg-input);
		color: var(--text-primary);
		border: 1px solid var(--border);
		border-radius: var(--border-radius-sm);
	}
	@media (max-width: 900px) {
		.style-option {
			padding: 12px;
		}
	}
</style>
