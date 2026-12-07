import { useState } from 'react';
import {
	Dialog,
	DialogBackdrop,
	DialogPanel,
	DialogTitle,
	Tab,
	TabGroup,
	TabList,
	TabPanel,
	TabPanels
} from '@headlessui/react';
import { ArrowRight, Boxes, Package, SlidersHorizontal, X } from 'lucide-react';
import { tr } from '$lib/i18n/experience';
import { closeModal, openModal } from '$lib/state/uiState.svelte';

const choices = [
	[
		'create',
		SlidersHorizontal,
		'Personalizada',
		'Custom',
		'Configurar instancia',
		'Configure instance'
	],
	['modrinthModpacks', Package, 'Modpack', 'Modpack', 'Buscar en Modrinth', 'Browse Modrinth'],
	[
		'tflSelection',
		Boxes,
		'TFL Selection',
		'TFL Selection',
		'Ver TFL Selection',
		'Open TFL Selection'
	]
] as const;

export function CreateClientDialog() {
	const [index, setIndex] = useState(0);
	const close = () => closeModal('createChooser');
	return (
		<Dialog open onClose={close} className="launcher-dialog">
			<DialogBackdrop className="launcher-dialog-backdrop" />
			<div className="launcher-dialog-position">
				<DialogPanel className="launcher-dialog-panel">
					<header>
						<DialogTitle>{tr('Crear instancia de cliente', 'Create client instance')}</DialogTitle>
						<button
							type="button"
							className="vr-control"
							aria-label={tr('Cerrar', 'Close')}
							onClick={close}
						>
							<X size={18} />
						</button>
					</header>
					<TabGroup selectedIndex={index} onChange={setIndex}>
						<TabList className="background-tabs">
							{choices.map(([id, Icon, es, en]) => (
								<Tab key={id}>
									<Icon size={16} />
									{tr(es, en)}
								</Tab>
							))}
						</TabList>
						<TabPanels>
							{choices.map(([id, Icon, es, en, actionEs, actionEn]) => (
								<TabPanel className="client-create-action" key={id}>
									<span className="client-create-icon">
										<Icon size={27} />
									</span>
									<strong>{tr(es, en)}</strong>
									<button
										type="button"
										className="vr-control primary"
										onClick={() => {
											close();
											openModal(id);
										}}
									>
										{tr(actionEs, actionEn)} <ArrowRight size={16} />
									</button>
								</TabPanel>
							))}
						</TabPanels>
					</TabGroup>
				</DialogPanel>
			</div>
		</Dialog>
	);
}
