import { useEffect, useId, useState, type ChangeEvent } from 'react';
import { Tab, TabGroup, TabList, TabPanel, TabPanels } from '@headlessui/react';
import { Check, ImagePlus, Play, Trash2, X } from 'lucide-react';
import { tr } from '$lib/i18n/experience';
import catalog from './catalog.json';
import { AnimatedBackground } from './BackgroundLayer';

import {
	animatedId,
	builtinBackground,
	chooseBackground,
	defaultBackground,
	importBackground,
	loadBackgrounds,
	removeBackground,
	useBackground,
	type BackgroundTab
} from './model';

export function BackgroundSettings({ activeTab }: { activeTab?: BackgroundTab }) {
	const { selection, uploads, ready } = useBackground();
	const [tab, setTab] = useState(0);
	const [preview, setPreview] = useState<string | null>(null);
	const [busy, setBusy] = useState(false);
	const [error, setError] = useState('');
	const uploader = useId();
	useEffect(() => {
		void loadBackgrounds();
	}, []);
	useEffect(() => {
		if (activeTab) setTab(activeTab === 'animated' ? 1 : 0);
	}, [activeTab]);

	async function upload(event: ChangeEvent<HTMLInputElement>) {
		const input = event.currentTarget;
		const file = input.files?.[0];
		if (!file || busy) return;
		setBusy(true);
		setError('');
		try {
			await importBackground(file);
		} catch {
			setError(
				tr(
					'No se pudo abrir la imagen. Prueba otro formato o un archivo de hasta 32 MB.',
					'The image could not be opened. Try a different format or a file up to 32 MB.'
				)
			);
		} finally {
			input.value = '';
			setBusy(false);
		}
	}

	const staticCards = [
		{ id: builtinBackground, name: tr('Atardecer pixel', 'Pixel dusk'), url: defaultBackground },
		...uploads
	];
	const activeAnimation = animatedId(selection);
	return (
		<TabGroup
			className="background-library"
			selectedIndex={tab}
			onChange={(index) => {
				setTab(index);
				setPreview(null);
			}}
		>
			<TabList className="background-tabs" aria-label={tr('Tipo de fondo', 'Background type')}>
				<Tab>{tr('Estáticos', 'Static')}</Tab>
				<Tab>{tr('Animados', 'Animated')}</Tab>
			</TabList>
			<TabPanels className="background-panels">
				<TabPanel className="background-panel" tabIndex={-1} data-setting="background-static">
					<div className="background-grid">
						{staticCards.map((card) => (
							<div className="background-tile" key={card.id}>
								<button
									type="button"
									className="background-card"
									aria-pressed={selection === card.id}
									disabled={!ready || busy}
									onClick={() => chooseBackground(card.id)}
								>
									<span className="background-thumb">
										<img src={card.url} alt="" loading="lazy" />
									</span>
									<span className="background-caption">
										<strong title={card.name}>{card.name}</strong>
										{selection === card.id && <Check size={14} />}
									</span>
								</button>
								{card.id !== builtinBackground && (
									<button
										type="button"
										className="background-tool"
										aria-label={tr('Eliminar fondo', 'Remove background') + ' ' + card.name}
										disabled={busy}
										onClick={() =>
											void removeBackground(card).catch(() =>
												setError(
													tr(
														'No se pudo eliminar el fondo.',
														'The background could not be removed.'
													)
												)
											)
										}
									>
										<Trash2 size={15} />
									</button>
								)}
							</div>
						))}
						<label className="background-upload" htmlFor={uploader}>
							<ImagePlus size={24} />
							<span>
								{busy ? tr('Importando…', 'Importing…') : tr('Subir imagen', 'Upload image')}
							</span>
							<input
								id={uploader}
								type="file"
								accept="image/*,.avif,.bmp,.ico"
								disabled={!ready || busy}
								onChange={upload}
							/>
						</label>
					</div>
					{error && <p role="alert">{error}</p>}
				</TabPanel>
				<TabPanel className="background-panel" tabIndex={-1} data-setting="background-animated">
					<div className="background-grid">
						{catalog.map(({ id, name }) => (
							<div className="background-tile is-animated" key={id}>
								<button
									type="button"
									className="background-card"
									aria-pressed={activeAnimation === id}
									disabled={!ready}
									onClick={() => {
										chooseBackground('animated:' + id);
										setPreview(id);
									}}
								>
									<span className="background-thumb">
										{preview !== id && (
											<span className="background-play-icon">
												<Play size={18} aria-hidden="true" />
											</span>
										)}
									</span>
									<span className="background-caption">
										<strong>{name}</strong>
										{activeAnimation === id && <Check size={14} />}
									</span>
								</button>
								{preview === id && (
									<div className="background-live">
										<AnimatedBackground id={id} />
									</div>
								)}
								{preview === id && (
									<button
										type="button"
										className="background-tool"
										aria-label={tr('Cerrar vista previa', 'Close preview') + ' ' + name}
										onClick={() => setPreview(null)}
									>
										<X size={14} />
									</button>
								)}
							</div>
						))}
					</div>
				</TabPanel>
			</TabPanels>
		</TabGroup>
	);
}
