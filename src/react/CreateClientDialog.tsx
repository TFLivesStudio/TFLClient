import { type ReactNode } from 'react';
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
import { Boxes, Package, SlidersHorizontal, X } from 'lucide-react';
import { tr } from '$lib/i18n/experience';
import { closeModal } from '$lib/state/uiState.svelte';

const choices = [
	['create', SlidersHorizontal, 'Personalizada', 'Custom'],
	['modrinthModpacks', Package, 'Modpack', 'Modpack'],
	['tflSelection', Boxes, 'TFL Selection', 'TFL Selection']
] as const;

export function CreateClientDialog({
	panels
}: {
	panels: Record<(typeof choices)[number][0], ReactNode>;
}) {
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
					<TabGroup manual>
						<TabList
							className="background-tabs"
							aria-label={tr('Tipo de instancia', 'Instance type')}
						>
							{choices.map(([id, Icon, es, en]) => (
								<Tab key={id}>
									<Icon size={16} />
									{tr(es, en)}
								</Tab>
							))}
						</TabList>
						<TabPanels>
							{choices.map(([id]) => (
								<TabPanel className="client-create-content" key={id} tabIndex={-1}>
									{panels[id]}
								</TabPanel>
							))}
						</TabPanels>
					</TabGroup>
				</DialogPanel>
			</div>
		</Dialog>
	);
}
