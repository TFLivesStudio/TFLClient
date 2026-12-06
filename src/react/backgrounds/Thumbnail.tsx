import { ImageIcon } from 'lucide-react';
import { thumbnailOrder } from './thumbnail-order';

export function Thumbnail({ id }: { id: string }) {
	const index = thumbnailOrder.indexOf(id);
	if (index < 0)
		return (
			<span className="background-thumb-placeholder">
				<ImageIcon aria-hidden="true" size={24} />
			</span>
		);
	const columns = 8;
	const rows = Math.ceil(thumbnailOrder.length / columns);
	return (
		<span
			className="background-atlas"
			aria-hidden="true"
			style={{
				backgroundPosition: `${((index % columns) * 100) / (columns - 1)}% ${(Math.floor(index / columns) * 100) / (rows - 1)}%`,
				backgroundSize: `${columns * 100}% ${rows * 100}%`
			}}
		/>
	);
}
