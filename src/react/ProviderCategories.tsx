import { useEffect, useState } from 'react';
import { invoke } from '$lib/api/invoke';
import { tr } from '$lib/i18n/experience';
export type CategoryGroup = { label: string; items: { id: string; name: string }[] };
type Tag = { name: string; header: string; project_type: string };
const label = (s: string) =>
	s
		.split('-')
		.map((v) => v.charAt(0).toUpperCase() + v.slice(1))
		.join(' ');
export function useModrinthCategories(kind: string) {
	const [groups, setGroups] = useState<CategoryGroup[]>([]);
	useEffect(() => {
		let active = true;
		setGroups([]);
		void invoke<Tag[]>('get_modrinth_categories')
			.then((tags) => {
				if (!active) return;
				const map = new Map<string, CategoryGroup>();
				for (const tag of tags.filter((t) => t.project_type === kind)) {
					const key = tag.header || 'categories';
					if (!map.has(key)) map.set(key, { label: label(key), items: [] });
					map.get(key)!.items.push({ id: tag.name, name: label(tag.name) });
				}
				const rows = [...map.values()];
				for (const group of rows) group.items.sort((a, b) => a.name.localeCompare(b.name));
				setGroups(rows);
			})
			.catch(() => {
				if (active) setGroups([]);
			});
		return () => {
			active = false;
		};
	}, [kind]);
	return groups;
}
export function VerticalCategories({
	groups,
	selected,
	onToggle,
	onClear
}: {
	groups: CategoryGroup[];
	selected: Set<string>;
	onToggle: (id: string) => void;
	onClear: () => void;
}) {
	return (
		<aside
			className="browse-categories vertical-categories"
			aria-label={tr('Categorías', 'Categories')}
		>
			<h3>{tr('Categorías', 'Categories')}</h3>
			{groups.map((group) => (
				<section key={group.label}>
					{group.label.toLowerCase() !== 'categories' &&
						group.label !== tr('Categorías', 'Categories') && <h4>{group.label}</h4>}
					<div>
						{group.items.map((item) => (
							<label key={item.id} className="provider-category">
								<input
									type="checkbox"
									checked={selected.has(item.id)}
									onChange={() => onToggle(item.id)}
								/>
								<span>{item.name}</span>
							</label>
						))}
					</div>
				</section>
			))}
			{!groups.length && (
				<p className="hint">{tr('Categorías no disponibles', 'Categories unavailable')}</p>
			)}
			{selected.size > 0 && (
				<button className="vr-control" onClick={onClear}>
					{tr('Limpiar filtros', 'Clear filters')}
				</button>
			)}
		</aside>
	);
}
