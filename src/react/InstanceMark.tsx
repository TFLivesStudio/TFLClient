import { Box, Server } from 'lucide-react';
import type { InstanceData } from '$lib/types/types';
import { useInstanceIcon } from './useInstanceIcon';

export function InstanceMark({ instance }: { instance: InstanceData }) {
	const url = useInstanceIcon(instance);
	return (
		<span className="tfl-instance-mark" data-instance-artwork={instance.uuid} aria-hidden="true">
			{url ? (
				<img src={url} alt="" loading="lazy" />
			) : instance.server_type ? (
				<Server size={19} />
			) : (
				<Box size={19} />
			)}
		</span>
	);
}
