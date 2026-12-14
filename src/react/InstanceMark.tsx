import { Box, Server } from 'lucide-react';
import type { InstanceData } from '$lib/types/types';
import { useInstanceIcon } from './useInstanceIcon';
import { EngineIcon } from './EngineIcon';
import { engineIcon } from './engineIcons';

export function InstanceMark({ instance }: { instance: InstanceData }) {
	const url = useInstanceIcon(instance);
	return (
		<span className="tfl-instance-mark" data-instance-artwork={instance.uuid} aria-hidden="true">
			{!instance.selection && engineIcon(instance.server_type ?? instance.loader) ? (
				<EngineIcon id={instance.server_type ?? instance.loader} />
			) : url ? (
				<img src={url} alt="" loading="lazy" />
			) : instance.server_type ? (
				<Server size={19} />
			) : (
				<Box size={19} />
			)}
		</span>
	);
}
