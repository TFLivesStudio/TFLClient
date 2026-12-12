<script lang="ts">
	import { readInstanceTextFile, writeInstanceTextFile } from '$lib/api';
	import { tr } from '$lib/i18n/experience';
	import { t } from '$lib/i18n/index.svelte';
	import { Save } from 'lucide-svelte';

	let { name, running }: { name: string; running: boolean } = $props();
	const file = 'server.properties';
	const defaults = {
		difficulty: 'easy',
		gamemode: 'survival',
		'view-distance': '10',
		'max-players': '20',
		pvp: 'true',
		'white-list': 'false'
	};
	type Property = keyof typeof defaults;
	const keys = Object.keys(defaults) as Property[];
	let original = $state<string | null>(null);
	let values = $state({ ...defaults });
	let initial = $state({ ...defaults });
	let busy = $state(false);
	let message = $state('');
	let error = $state('');
	let reload = $state(0);
	const changed = $derived(keys.filter((key) => values[key] !== initial[key]));
	$effect(() => {
		void reload;
		const target = name;
		let current = true;
		original = null;
		error = '';
		message = '';
		readInstanceTextFile(target, file)
			.then((text) => {
				if (!current) return;
				const loaded = { ...defaults };
				for (const key of keys) {
					const matches = [
						...text.matchAll(new RegExp('^[ \\t]*' + key + '[ \\t]*[=:][ \\t]*(.*)$', 'gm'))
					];
					const value = matches.at(-1)?.[1]?.trim();
					if (value !== undefined) loaded[key] = value;
				}
				original = text;
				initial = loaded;
				values = { ...loaded };
			})
			.catch((reason) => {
				if (current) error = String(reason);
			});
		return () => {
			current = false;
		};
	});

	export function canLeave() {
		return (
			!busy &&
			(!changed.length ||
				confirm(tr('¿Descartar los cambios sin guardar?', 'Discard unsaved changes?')))
		);
	}

	async function save() {
		if (busy || running || original === null || !changed.length) return;
		busy = true;
		message = '';
		error = '';
		try {
			const current = await readInstanceTextFile(name, file);
			if (current !== original)
				throw new Error(
					tr(
						'El archivo cambió. Recárgalo antes de guardar.',
						'The file changed. Reload before saving.'
					)
				);
			let updated = current;
			const newline = current.includes('\r\n') ? '\r\n' : '\n';
			for (const key of changed) {
				const pattern = new RegExp('^[ \\t]*' + key + '[ \\t]*[=:].*$', 'gm');
				const line = key + '=' + values[key];
				if (updated.match(pattern)) updated = updated.replace(pattern, () => line);
				else updated += (updated.endsWith('\n') ? '' : newline) + line + newline;
			}
			await writeInstanceTextFile(name, file, updated);
			original = updated;
			initial = { ...values };
			message = tr('Cambios guardados.', 'Changes saved.');
		} catch (reason) {
			error = String(reason);
		} finally {
			busy = false;
		}
	}
</script>

<section class="properties">
	<h3>server.properties</h3>
	{#if original !== null}
		<form
			onsubmit={(e) => {
				e.preventDefault();
				void save();
			}}
		>
			<fieldset disabled={running || busy}>
				{#each [{ key: 'difficulty', title: tr('Dificultad', 'Difficulty'), options: [['peaceful', tr('Pacífico', 'Peaceful')], ['easy', tr('Fácil', 'Easy')], ['normal', 'Normal'], ['hard', tr('Difícil', 'Hard')]] }, { key: 'gamemode', title: tr('Modo de juego', 'Game mode'), options: [['survival', tr('Supervivencia', 'Survival')], ['creative', tr('Creativo', 'Creative')], ['adventure', tr('Aventura', 'Adventure')], ['spectator', tr('Espectador', 'Spectator')]] }] as const as group (group.key)}
					<div class="setting-line">
						<span>{group.title}</span>
						<div class="property-options" role="group" aria-label={group.title}>
							{#each group.options as [value, caption] (value)}
								<button
									type="button"
									aria-pressed={values[group.key] === value}
									onclick={() => (values[group.key] = value)}>{caption}</button
								>
							{/each}
						</div>
					</div>
				{/each}
				{#each [{ key: 'view-distance', title: tr('Distancia de visión', 'View distance'), min: 2, max: 32 }, { key: 'max-players', title: tr('Máximo de jugadores', 'Player limit'), min: 1, max: 100 }] as const as option (option.key)}
					<div class="setting-line">
						<span>{option.title}</span>
						<div class="number-setting">
							<input
								type="number"
								aria-label={option.title}
								min={option.min}
								max={option.key === 'view-distance' ? 32 : undefined}
								required
								value={values[option.key]}
								oninput={(e) => (values[option.key] = e.currentTarget.value)}
							/>
							<input
								type="range"
								aria-label={option.title}
								min={option.min}
								max={Math.max(option.max, Number(values[option.key]) || 0)}
								value={values[option.key]}
								oninput={(e) => (values[option.key] = e.currentTarget.value)}
							/>
						</div>
					</div>
				{/each}
				{#each ['pvp', 'white-list'] as const as key (key)}
					<label
						>{key === 'pvp' ? 'PvP' : tr('Lista blanca', 'Whitelist')}
						<input
							type="checkbox"
							checked={values[key] === 'true'}
							onchange={(e) => (values[key] = String(e.currentTarget.checked))}
						/>
					</label>
				{/each}
				<button class="vr-control primary" type="submit" disabled={!changed.length}
					><Save size={14} />{t('serverFileManager.save')}</button
				>
			</fieldset>
		</form>
		{#if running}<p>
				{tr('Detén el servidor para editar el archivo.', 'Stop the server to edit this file.')}
			</p>{/if}
	{:else if !error}<p>{t('instanceDetail.loading')}</p>{/if}
	{#if error}<p role="alert">{error}</p>
		<button type="button" class="vr-control" onclick={() => reload++}
			>{tr('Recargar', 'Reload')}</button
		>
	{:else if message && !changed.length}<p role="status">{message}</p>{/if}
</section>

<style>
	.properties {
		min-width: 0;
		padding: 16px;
		background: var(--surface-card);
		border: 1px solid var(--border);
		border-radius: var(--border-radius);
	}
	h3 {
		font-size: 14px;
		color: var(--text-secondary);
		margin: 0 0 8px;
	}
	fieldset {
		display: grid;
		gap: 4px;
		min-width: 0;
		border: 0;
		padding: 0;
		margin: 0;
	}
	label,
	.setting-line {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 8px;
		border-top: 1px solid var(--border);
		padding: 6px 0;
		font-size: var(--text-small);
	}
	input[type='number'] {
		width: 78px;
		min-width: 0;
		padding: 6px;
		color: var(--text-primary);
		background: var(--bg-input);
		border: 1px solid var(--border);
	}
	.number-setting,
	.property-options {
		display: flex;
		align-items: center;
		gap: 4px;
		width: 68%;
		min-width: 0;
	}
	input[type='range'] {
		width: 0;
		flex: 1;
		accent-color: var(--accent);
	}
	.property-options {
		flex-wrap: wrap;
		background: var(--bg-input);
		padding: 3px;
	}
	.property-options button {
		flex: 1;
		background: transparent;
		border: 0;
		font-size: 12px;
		padding: 6px;
		color: var(--text-secondary);
		cursor: pointer;
	}
	.property-options button[aria-pressed='true'] {
		background: var(--accent);
		color: var(--accent-text);
		font-weight: 600;
	}
	.property-options button:hover:not(:disabled) {
		outline: 1px solid var(--accent);
		outline-offset: -2px;
	}
	.property-options button:disabled {
		cursor: default;
	}
	input[type='checkbox'] {
		appearance: none;
		background: var(--bg-input);
		border: 2px solid var(--rim, var(--border));
		width: 41px;
		height: 23px;
		display: flex;
		align-items: center;
		padding: 3px;
		border-radius: var(--border-radius);
	}
	input[type='checkbox']:before {
		content: '';
		width: 13px;
		height: 13px;
		box-shadow: inset 0 -3px #aac;
		background: #fff;
		border-radius: var(--border-radius-sm);
	}
	input[type='checkbox']:checked {
		background: var(--accent);
		justify-content: flex-end;
	}
	button {
		justify-self: end;
	}
	p {
		font-size: var(--text-small);
		color: var(--text-secondary);
		overflow-wrap: anywhere;
		margin-top: 8px;
	}
	p[role='alert'] {
		color: var(--color-error);
	}
	:global(html[data-visual='pixel']) .properties {
		border-radius: 0;
		clip-path: var(--pixel-cut);
	}
</style>
