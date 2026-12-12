import { Dialog, DialogBackdrop, DialogPanel, DialogTitle } from '@headlessui/react';
import { Boxes, ChevronRight, FolderInput, Package, SlidersHorizontal, X } from 'lucide-react';
import { tr } from '$lib/i18n/experience';
import { closeModal, openModal } from '$lib/state/uiState.svelte';
import './creation.css';

const choices = [
	[
		'create',
		SlidersHorizontal,
		'Personalizada',
		'Custom instance',
		'Elige Minecraft y el loader.',
		'Pick Minecraft and a loader.'
	],
	[
		'modrinthModpacks',
		Package,
		'Modpack',
		'Modpack',
		'Explora el catálogo de Modrinth.',
		'Browse the Modrinth catalog.'
	],
	[
		'tflSelection',
		Boxes,
		'TFL Selection',
		'TFL Selection',
		'Clientes preparados por TFL.',
		'Clients curated by TFL.'
	],
	[
		'importInstance',
		FolderInput,
		'Importar',
		'Import',
		'Desde otro launcher, carpeta, ZIP o .mrpack.',
		'From another launcher, folder, ZIP or .mrpack.'
	]
] as const;

export function CreateClientDialog() {
	const close = () => closeModal('createChooser');
	return (
		<Dialog open onClose={close} className="launcher-dialog">
			<DialogBackdrop className="launcher-dialog-backdrop" />
			<div className="launcher-dialog-position">
				<DialogPanel className="launcher-dialog-panel creation-chooser">
					<header>
						<DialogTitle>{tr('Nueva instancia', 'New instance')}</DialogTitle>
						<button
							type="button"
							className="vr-control"
							aria-label={tr('Cerrar', 'Close')}
							onClick={close}
						>
							<X size={18} />
						</button>
					</header>
					<div className="creation-options">
						{choices.map(([id, Icon, es, en, descriptionEs, descriptionEn]) => (
							<button
								key={id}
								type="button"
								onClick={() => {
									close();
									openModal(id);
								}}
							>
								<span className="creation-symbol">
									<Icon size={21} />
								</span>
								<span>
									<strong>{tr(es, en)}</strong>
									<small>{tr(descriptionEs, descriptionEn)}</small>
								</span>
								<ChevronRight size={16} aria-hidden="true" />
							</button>
						))}
					</div>
				</DialogPanel>
			</div>
		</Dialog>
	);
}
