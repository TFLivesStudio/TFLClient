import { useEffect, useRef, useState } from 'react';
import { ChevronLeft, ChevronRight } from 'lucide-react';
import { tr } from '$lib/i18n/experience';

export function useCapacity(minWidth: number, rowHeight: number, gap: number) {
	const container = useRef<HTMLDivElement>(null);
	const [size, setSize] = useState({ width: 0, height: 0 });
	useEffect(() => {
		if (!container.current) return;
		const observer = new ResizeObserver(([entry]) => {
			if (entry) setSize({ width: entry.contentRect.width, height: entry.contentRect.height });
		});
		observer.observe(container.current);
		return () => observer.disconnect();
	}, []);
	const columns = Math.max(1, Math.floor((size.width + gap) / (minWidth + gap)));
	const rows = Math.max(1, Math.floor((size.height + gap) / (rowHeight + gap)));
	return { container, capacity: columns * rows, columns };
}

export function Pagination({
	page,
	pages,
	total,
	change
}: {
	page: number;
	pages: number;
	total: number;
	change: (page: number) => void;
}) {
	return (
		<footer className="workspace-pager">
			<span>
				{total} {tr('resultados', 'results')}
			</span>
			{pages > 1 && (
				<nav aria-label={tr('Páginas', 'Pages')}>
					<button
						type="button"
						className="vr-control"
						aria-label={tr('Página anterior', 'Previous page')}
						disabled={!page}
						onClick={() => change(page - 1)}
					>
						<ChevronLeft size={16} />
					</button>
					<span aria-live="polite">
						{page + 1} / {pages}
					</span>
					<button
						type="button"
						className="vr-control"
						aria-label={tr('Página siguiente', 'Next page')}
						disabled={page + 1 >= pages}
						onClick={() => change(page + 1)}
					>
						<ChevronRight size={16} />
					</button>
				</nav>
			)}
		</footer>
	);
}
