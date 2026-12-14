import {
	Blocks,
	FileOutput,
	FolderOpen,
	Play,
	Rocket,
	Pencil,
	Pin,
	Copy,
	ShieldCheck,
	Trash2,
	FolderPlus,
	Folder
} from 'lucide-react';
import { openInstanceFolder, duplicateInstance } from '$lib/api';
import type { ContextMenuItem } from '../../react/ContextMenu';
import { t } from '$lib/i18n/index';
import { tr } from '$lib/i18n/experience';
import { openInstanceTab, refreshInstances } from '$lib/state/instanceState';
import type { InstanceData } from '$lib/types/types';
import { isSelectionInstance } from '$lib/selection-identity';
import { instanceVisual, setInstanceVisual, visual } from '$lib/visual/preferences';

export function buildInstanceContextMenuItems(
	instance: InstanceData,
	options: { play?: () => unknown; newGroup?: () => unknown } = {}
): ContextMenuItem[] {
	const managed = isSelectionInstance(instance),
		server = !!instance.server_type,
		meta = instanceVisual(instance.uuid);
	const items: ContextMenuItem[] = [
		{
			id: 'play',
			label: server ? tr('Abrir servidor', 'Open server') : tr('Jugar', 'Play'),
			icon: Play,
			run: options.play ?? (() => openInstanceTab(instance, 'details'))
		},
		{
			id: 'edit',
			label: tr('Editar', 'Edit'),
			icon: Pencil,
			separator: true,
			run: () => openInstanceTab(instance, 'settings')
		},
		{
			id: 'pin',
			label: meta.favorite ? tr('Desfijar', 'Unpin') : tr('Fijar arriba', 'Pin to top'),
			icon: Pin,
			run: () => setInstanceVisual(instance.uuid, { favorite: !meta.favorite })
		}
	];
	if (!managed) {
		items.push({
			id: 'duplicate',
			label: t('instanceDetail.duplicate'),
			icon: Copy,
			run: async () => {
				await duplicateInstance(instance.name);
				await refreshInstances();
			}
		});
		items.push({
			id: 'export',
			label: tr('Exportar', 'Export'),
			icon: FileOutput,
			run: () => openInstanceTab(instance, 'export')
		});
	}
	items.push({
		id: 'integrity',
		label: t('instanceDetail.verifyIntegrity'),
		icon: ShieldCheck,
		run: () => openInstanceTab(instance, 'verify')
	});
	if (!server) {
		if (!managed)
			items.push({
				id: 'mods',
				label: t('instanceDetail.tabs.mods'),
				icon: Blocks,
				run: () => openInstanceTab(instance, 'mods')
			});
		items.push({
			id: 'shortcut',
			label: t('instanceDetail.createShortcut'),
			icon: Rocket,
			run: () => openInstanceTab(instance, 'shortcut')
		});
	}
	items.push({
		id: 'folder',
		label: t('instanceDetail.folder'),
		icon: FolderOpen,
		run: () => openInstanceFolder(instance.name)
	});
	if (options.newGroup)
		items.push({
			id: 'new-group',
			label: tr('Nuevo grupo', 'New group'),
			icon: FolderPlus,
			run: options.newGroup
		});
	for (const group of visual.groups)
		if (group !== meta.group)
			items.push({
				id: 'group:' + group,
				label: tr('Mover a', 'Move to') + ' ' + group,
				icon: Folder,
				run: () => setInstanceVisual(instance.uuid, { group })
			});
	if (meta.group)
		items.push({
			id: 'ungroup',
			label: tr('Quitar del grupo', 'Remove from group'),
			icon: Folder,
			run: () => setInstanceVisual(instance.uuid, { group: '' })
		});
	items.push({
		id: 'delete',
		label: t('instanceDetail.delete'),
		icon: Trash2,
		danger: true,
		separator: true,
		run: () => openInstanceTab(instance, 'delete')
	});
	return items;
}
