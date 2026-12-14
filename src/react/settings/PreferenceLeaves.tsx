import { useState, useEffect, useRef } from 'react';
import { useStore } from 'zustand';
import { Listbox, ListboxButton, ListboxOptions, ListboxOption } from '@headlessui/react';
import {
	Check,
	Pipette,
	Globe2,
	RotateCcw,
	Monitor,
	Moon,
	Sun,
	ChevronDown,
	Loader2
} from 'lucide-react';
import { projectState } from '$lib/state/observable';
import { tr } from '$lib/i18n/experience';
import { vr } from '$lib/i18n/refresh';
import { i18nState, languageOptions, languageState, setLocale } from '$lib/i18n/index';
import { visual, setVisual, preferenceStatus } from '$lib/visual/preferences';
import { addonState, addonThemes, selectAddonTheme } from '$lib/addons/state';
import { accentText } from '$lib/visual/policy';
import { appState } from '$lib/state/state';
import { experience } from '$lib/state/experience';
import { patchSettings } from '$lib/api';
import type { JavaStatus } from '$lib/types/types';
import { SettingGroup } from '../console/SettingGroup';
import { HomeOrganization } from '../HomeOrganization';
import './preferences-leaves.css';
const localeStore = projectState(() => ({
	locale: i18nState.locale,
	options: languageOptions(),
	saving: languageState.saving,
	error: languageState.error,
	retry: languageState.retryLocale
}));
const appearanceStore = projectState(() => ({
	style: visual.style,
	pixelType: visual.pixelType,
	customAccent: visual.customAccent,
	theme: appState.settings?.theme,
	addonTheme: addonState.theme,
	themes: addonThemes(),
	addonError: addonState.error,
	saveError: preferenceStatus.error
}));
const modeStore = projectState(() => experience.mode);
export function LanguagePicker() {
	const s = useStore(localeStore, (x) => x.value);
	const selected = s.options.find((option) => option.locale === s.locale);
	const label = tr('Idioma del launcher', 'Launcher language');
	return (
		<div className="language-picker">
			<Listbox
				value={s.locale}
				onChange={(locale: string) => {
					if (locale !== s.locale) void setLocale(locale);
				}}
				disabled={s.saving}
			>
				<ListboxButton
					className="language-select-trigger"
					aria-label={label}
					aria-busy={s.saving}
					onKeyDown={(event) => {
						// Headless UI treats Enter as form submission. This standalone picker opens like a button.
						if (event.key === 'Enter') {
							event.preventDefault();
							// Use its keyboard path even after a pointer press (the listbox ignores subsequent synthetic clicks).
							if (!event.repeat)
								event.currentTarget.dispatchEvent(
									new KeyboardEvent('keydown', {
										key: 'ArrowDown',
										bubbles: true,
										cancelable: true
									})
								);
						}
					}}
				>
					{({ open }) => (
						<>
							<span className="language-select-value">
								{selected?.flag ? (
									<img src={selected.flag} alt="" width={24} height={18} />
								) : (
									<Globe2 size={18} aria-hidden="true" />
								)}
								<strong lang={selected?.locale} dir={selected?.direction}>
									{selected?.name ?? s.locale}
								</strong>
							</span>
							{s.saving ? (
								<Loader2 size={16} className="language-select-spinner" aria-hidden="true" />
							) : (
								<ChevronDown
									size={16}
									className={open ? 'language-chevron open' : 'language-chevron'}
									aria-hidden="true"
								/>
							)}
						</>
					)}
				</ListboxButton>
				<ListboxOptions
					anchor={{ to: 'bottom end', gap: 6, padding: 12 }}
					portal
					modal={false}
					className="language-select-menu"
					aria-label={label}
				>
					{s.options.map((option) => (
						<ListboxOption key={option.locale} value={option.locale} className="language-option">
							{({ selected: checked }) => (
								<>
									{option.flag ? (
										<img src={option.flag} alt="" width={24} height={18} />
									) : (
										<Globe2 size={18} aria-hidden="true" />
									)}
									<span className="language-option-name">
										<strong lang={option.locale} dir={option.direction}>
											{option.name}
										</strong>
										{option.packageId && <small>{tr('Complemento', 'Extension')}</small>}
									</span>
									{checked && (
										<Check size={16} className="language-option-check" aria-hidden="true" />
									)}
								</>
							)}
						</ListboxOption>
					))}
				</ListboxOptions>
			</Listbox>
			{s.saving && (
				<span className="language-sr-only" role="status">
					{tr('Guardando idioma…', 'Saving language…')}
				</span>
			)}
			{s.error && (
				<div className="language-error" role="alert">
					<p>{s.error}</p>
					{s.retry && (
						<button type="button" onClick={() => void setLocale(s.retry!)}>
							<RotateCcw size={14} />
							{tr('Reintentar', 'Retry')}
						</button>
					)}
				</div>
			)}
		</div>
	);
}
const colors = [
	['TFL Blue', '#3b82f6'],
	['Orange', '#ff7a2e'],
	['Apricot', '#fb923c'],
	['Ruby', '#ef4444'],
	['Coral', '#fb7185'],
	['Rose', '#f43f5e'],
	['Pink', '#ec4899'],
	['Orchid', '#d946ef'],
	['Plum', '#ab4aba'],
	['Violet', '#8b5cf6'],
	['Iris', '#5b5bd6'],
	['Indigo', '#6366f1'],

	['Sky', '#38bdf8'],
	['Cyan', '#00a2c7'],
	['Teal', '#14b8a6'],
	['Jade', '#29a383'],
	['Emerald', '#10b981'],
	['Grass', '#46a758'],
	['Lime', '#84cc16'],
	['Lemon', '#eab308'],
	['Gold', '#d4a044'],
	['Copper', '#b77952'],
	['Ice', '#a5dcff'],
	['Glacier', '#77aafd'],
	['Cobalt', '#264fec'],
	['Navy', '#293f91'],
	['Periwinkle', '#a1a7ff'],
	['Lavender', '#c5b3fb'],
	['Amethyst', '#b175f0'],
	['Grape', '#7836a4'],
	['Mulberry', '#973472'],
	['Fuchsia', '#ff44bb'],
	['Bubblegum', '#ffa9d8'],
	['Petal', '#ffd1df'],
	['Cranberry', '#bd2548'],
	['Vermilion', '#fa5638'],
	['Salmon', '#ff8c77'],
	['Terracotta', '#cb735a'],
	['Amber', '#ffbb54'],
	['Buttercream', '#ffe490'],
	['Sand', '#d9bd94'],
	['Olive', '#8c9f49'],
	['Chartreuse', '#b8ed46'],
	['Sage', '#97b985'],
	['Mint', '#84e8ae'],
	['Pine', '#29755a'],
	['Lagoon', '#2394a4'],
	['Aquamarine', '#60e6dd'],
	['Pearl', '#e4ecf1'],
	['Steel', '#7e96b4'],
	['Silver', '#94a3b8'],
	['Graphite', '#6b7280']
];
function getLegacy() {
	const key = typeof localStorage !== 'undefined' ? localStorage.getItem('tfl-accent') : '';
	const map: Record<string, string> = {
		orange: '#ff7a2e',
		violet: '#8b5cf6',
		teal: '#14b8a6',
		blue: '#3b82f6',
		rose: '#f43f5e',
		lime: '#84cc16',
		iris: '#5b5bd6',
		jade: '#29a383',
		crimson: '#e93d82',
		cyan: '#00a2c7',
		grass: '#46a758',
		plum: '#ab4aba'
	};
	return map[key || 'blue'] ?? '#3b82f6';
}
export function AccentPalette() {
	const s = useStore(appearanceStore, (x) => x.value);
	const active = s.customAccent || getLegacy();
	const [custom, setCustom] = useState(false),
		[hex, setHex] = useState(active);
	function apply(value: string) {
		setHex(value);
		if (/^#[\da-f]{6}$/i.test(value)) {
			selectAddonTheme('');
			setVisual('customAccent', value);
		}
	}
	return (
		<div className="react-accent">
			<div className="palette" aria-label={tr('Colores de acento', 'Accent colors')}>
				{colors.map(([name, color]) => (
					<button
						key={color}
						type="button"
						className="accent-swatch"
						aria-label={name}
						title={name}
						aria-pressed={active.toLowerCase() === color}
						style={{ background: color, color: accentText(color) }}
						onClick={() => {
							setCustom(false);
							apply(color);
						}}
					>
						{active.toLowerCase() === color && <Check size={18} />}
					</button>
				))}
				<button
					type="button"
					className="accent-swatch custom"
					aria-label={tr('Acento personalizado', 'Custom accent')}
					aria-expanded={custom}
					onClick={() => {
						setCustom(!custom);
						setHex(active);
					}}
				>
					<Pipette size={19} />
				</button>
			</div>
			{custom && (
				<div className="custom-editor">
					<input
						type="color"
						aria-label={tr('Elegir color', 'Pick a color')}
						value={/^#[\da-f]{6}$/i.test(hex) ? hex : active}
						onChange={(e) => apply(e.target.value)}
					/>
					<label>
						HEX
						<input
							aria-label={tr('Color hexadecimal', 'Hex color')}
							value={hex}
							maxLength={7}
							spellCheck={false}
							aria-invalid={!/^#[\da-f]{6}$/i.test(hex)}
							onChange={(e) => apply(e.target.value)}
						/>
					</label>
				</div>
			)}
		</div>
	);
}
type AppearanceProps = {
	onTheme: (t: 'dark' | 'light') => Promise<void>;
	onSurface: (id: string) => void;
	onFont: (id: string) => void;
	onDensity: (id: string) => void;
	onCards: (id: string) => void;
	font: string;
	surface: string;
	density: string;
	cards: string;
};
export function AppearanceSettings(p: AppearanceProps) {
	const s = useStore(appearanceStore, (x) => x.value);
	async function theme(v: 'dark' | 'light' | 'oled') {
		selectAddonTheme('');
		if (v === 'oled') {
			await p.onTheme('dark');
			p.onSurface('oled');
		} else {
			if (p.surface === 'oled') p.onSurface('obsidian');
			await p.onTheme(v);
		}
	}
	return (
		<div className="appearance-settings">
			<SettingGroup
				id="style"
				hint={tr(
					'Dos identidades completas. Tus mundos y ajustes se conservan.',
					'Two complete identities. Your worlds and settings stay with you.'
				)}
			>
				<div className="style-options">
					{(['modern', 'pixel'] as const).map((v) => (
						<button
							key={v}
							type="button"
							className={'style-option' + (v === 'pixel' ? ' pixel-demo' : '')}
							aria-pressed={s.style === v}
							onClick={() => setVisual('style', v)}
						>
							<span className="style-art">
								<span />
								<i />
								<b />
							</span>
							<strong>{vr(v)}</strong>
							<small>{vr(v === 'modern' ? 'modernHint' : 'pixelHint')}</small>
							{s.style === v && <Check size={16} className="chosen" />}
						</button>
					))}
				</div>
			</SettingGroup>
			<SettingGroup id="theme">
				<div className="theme-options">
					{(['dark', 'light', 'oled'] as const).map((v) => (
						<button
							key={v}
							type="button"
							className="theme-card"
							aria-pressed={
								v === 'oled' ? p.surface === 'oled' : p.surface !== 'oled' && s.theme === v
							}
							onClick={() => void theme(v)}
						>
							<span className={'theme-art ' + v}>
								<i />
								<b />
							</span>
							<span>
								{v === 'light' ? (
									<Sun size={15} />
								) : v === 'oled' ? (
									<Monitor size={15} />
								) : (
									<Moon size={15} />
								)}{' '}
								{v === 'light'
									? tr('Claro', 'Light')
									: v === 'oled'
										? 'OLED'
										: tr('Oscuro', 'Dark')}
							</span>
						</button>
					))}
				</div>
			</SettingGroup>
			<SettingGroup id="accent">
				<AccentPalette />
			</SettingGroup>
			{(s.themes.length > 0 || s.addonTheme) && (
				<div className="addon-theme-picker">
					<label className="field">
						{tr('Tema de addon', 'Addon theme')}
						<select
							aria-label={tr('Tema de addon', 'Addon theme')}
							value={s.addonTheme}
							onChange={(e) => selectAddonTheme(e.target.value)}
						>
							<option value="">{tr('Tema de TFL Client', 'TFL Client theme')}</option>
							{s.themes.map((t) => (
								<option key={t.id} value={t.id}>
									{t.name} · {t.packageName}
								</option>
							))}
						</select>
					</label>
					<small>
						{tr(
							'Desactivar o eliminar el addon restaura el tema de TFL Client.',
							'Disabling or removing the addon restores the TFL Client theme.'
						)}
					</small>
					{s.addonError && <p role="alert">{s.addonError}</p>}
				</div>
			)}
			<SettingGroup id="font">
				<label className="field">
					{tr('Fuente de la interfaz', 'Interface font')}
					<select
						aria-label={tr('Fuente de la interfaz', 'Interface font')}
						value={p.font}
						onChange={(e) => p.onFont(e.target.value)}
					>
						{[
							['system', tr('Sistema', 'System')],
							['nunito', 'Nunito'],
							['inter', 'Inter'],
							['poppins', 'Poppins'],
							['jetbrains-mono', 'JetBrains Mono']
						].map(([id, label]) => (
							<option key={id} value={id}>
								{label}
							</option>
						))}
					</select>
				</label>
				{s.style === 'pixel' && (
					<div className="choice-row" style={{ marginTop: 12 }}>
						{(['readable', 'classic'] as const).map((v) => (
							<button
								key={v}
								type="button"
								className="vr-control"
								aria-pressed={s.pixelType === v}
								onClick={() => setVisual('pixelType', v)}
							>
								{vr(v)}
							</button>
						))}
					</div>
				)}
			</SettingGroup>
			<SettingGroup id="density">
				<div className="choice-row">
					{['comfortable', 'compact'].map((v) => (
						<button
							key={v}
							type="button"
							className="vr-control"
							aria-pressed={p.density === v}
							onClick={() => p.onDensity(v)}
						>
							{v === 'compact' ? tr('Compacta', 'Compact') : tr('Cómoda', 'Comfortable')}
						</button>
					))}
				</div>
				<div className="choice-row" style={{ marginTop: 12 }}>
					{['rich', 'minimal'].map((v) => (
						<button
							key={v}
							type="button"
							className="vr-control"
							aria-pressed={p.cards === v}
							onClick={() => p.onCards(v)}
						>
							{v === 'rich'
								? tr('Tarjetas con información', 'Detailed cards')
								: tr('Tarjetas mínimas', 'Minimal cards')}
						</button>
					))}
				</div>
			</SettingGroup>
			<SettingGroup id="home">
				<HomeOrganization />
			</SettingGroup>
			{s.saveError && <p role="alert">{vr('saveError')}</p>}
		</div>
	);
}
const majors = [8, 17, 21, 25] as const;
type JavaKey = 'jre8_path' | 'jre17_path' | 'jre21_path' | 'jre25_path';
export function LaunchSettings({
	statuses,
	onSaved
}: {
	statuses: JavaStatus[];
	onSaved: () => Promise<void>;
}) {
	const mode = useStore(modeStore, (s) => s.value);
	const [paths, setPaths] = useState<Record<JavaKey, string>>(() => ({
		jre8_path: appState.settings?.jre8_path ?? '',
		jre17_path: appState.settings?.jre17_path ?? '',
		jre21_path: appState.settings?.jre21_path ?? '',
		jre25_path: appState.settings?.jre25_path ?? ''
	}));
	const [jvm, setJvm] = useState(appState.settings?.jvm_args ?? ''),
		[environment, setEnvironment] = useState(() =>
			Object.entries(appState.settings?.env_vars ?? {})
				.map(([k, v]) => k + '=' + v)
				.join('\n')
		);
	const [error, setError] = useState(''),
		[busy, setBusy] = useState(false),
		[saved, setSaved] = useState(false);
	const draft = useRef({ paths, jvm, environment });
	const timer = useRef<ReturnType<typeof setTimeout> | undefined>(undefined);
	async function save() {
		clearTimeout(timer.current);
		timer.current = undefined;
		const { paths, jvm, environment } = draft.current;
		if (!appState.settings) return;
		const env: Record<string, string> = {};
		for (const line of environment.split(/\r?\n/).filter((l) => l.trim())) {
			const equal = line.indexOf('='),
				key = line.slice(0, equal).trim();
			if (
				equal < 1 ||
				!/^[A-Za-z_][A-Za-z0-9_]*$/.test(key) ||
				Object.hasOwn(env, key) ||
				line.includes('\0')
			) {
				setError(
					tr(
						'Usa una variable NOMBRE=valor por línea, sin nombres repetidos.',
						'Use one NAME=value variable per line, without duplicate names.'
					)
				);
				return;
			}
			Object.defineProperty(env, key, { value: line.slice(equal + 1), enumerable: true });
		}
		for (const value of Object.values(paths))
			if (value && !/^(?:\/|[A-Za-z]:[\\/]|\\\\)/.test(value)) {
				setError(
					tr(
						'Introduce una ruta absoluta a Java o deja el campo vacío.',
						'Enter an absolute Java path or leave the field empty.'
					)
				);
				return;
			}
		if (jvm.includes('\0')) {
			setError(
				tr(
					'Los argumentos contienen un carácter no válido.',
					'Arguments contain an invalid character.'
				)
			);
			return;
		}
		setBusy(true);
		setError('');
		setSaved(false);
		try {
			await patchSettings({ ...paths, jvm_args: jvm, env_vars: env });
			await onSaved();
			setSaved(true);
		} catch (e) {
			setError(String(e));
		} finally {
			setBusy(false);
		}
	}
	function schedule() {
		setSaved(false);
		if (mode === 'simple') {
			clearTimeout(timer.current);
			timer.current = setTimeout(() => void save(), 500);
		}
	}
	useEffect(
		() => () => {
			if (timer.current) void save();
		},
		[]
	);
	return (
		<div className="launch-settings">
			<SettingGroup
				id="java"
				hint={tr(
					'El launcher instala automáticamente la versión necesaria. Deja las rutas vacías para usar esa selección; una ruta propia se comprobará al iniciar el juego.',
					'The launcher installs the required runtime automatically. Leave paths empty to use it; custom paths are checked when launching the game.'
				)}
			>
				<div className="java-paths">
					{majors.map((major) => {
						const key = ('jre' + major + '_path') as JavaKey;
						return (
							<label key={major}>
								<span>
									Java {major}
									<small>
										{statuses.find((s) => s.major === major)?.installed
											? tr('Disponible', 'Available')
											: tr('Se instalará cuando haga falta', 'Installed when needed')}
									</small>
								</span>
								<input
									value={paths[key]}
									placeholder={tr('Automático', 'Automatic')}
									aria-label={'Java ' + major + ' · ' + tr('Ruta', 'Path')}
									spellCheck={false}
									onChange={(e) => {
										const next = { ...draft.current.paths, [key]: e.target.value };
										draft.current.paths = next;
										setPaths(next);
										schedule();
									}}
								/>
							</label>
						);
					})}
				</div>
			</SettingGroup>
			<SettingGroup
				id="jvm"
				hint={tr(
					'Opciones adicionales para Java, sin ejecutar una consola del sistema.',
					'Additional Java options, without executing a system shell.'
				)}
			>
				<textarea
					aria-label={tr('Argumentos de Java', 'Java arguments')}
					rows={3}
					value={jvm}
					placeholder="-XX:+UseG1GC"
					spellCheck={false}
					onChange={(e) => {
						draft.current.jvm = e.target.value;
						setJvm(e.target.value);
						schedule();
					}}
				/>
			</SettingGroup>
			<SettingGroup
				id="environment"
				hint={tr(
					'Una variable NOMBRE=valor por línea. No compartas capturas con valores privados.',
					'One NAME=value variable per line. Avoid sharing screenshots with private values.'
				)}
			>
				<textarea
					aria-label={tr('Variables de entorno', 'Environment variables')}
					rows={3}
					value={environment}
					placeholder="NOMBRE=valor"
					spellCheck={false}
					onChange={(e) => {
						draft.current.environment = e.target.value;
						setEnvironment(e.target.value);
						schedule();
					}}
				/>
			</SettingGroup>
			<div className="launch-actions">
				{mode === 'advanced' && (
					<button
						data-pixel-control="primary"
						type="button"
						className="vr-control primary"
						disabled={busy}
						onClick={() => void save()}
					>
						{busy
							? tr('Guardando…', 'Saving…')
							: tr('Guardar opciones de inicio', 'Save launch options')}
					</button>
				)}
				{saved && <span role="status">{tr('Guardado', 'Saved')}</span>}
			</div>
			{error && <p role="alert">{error}</p>}
		</div>
	);
}
