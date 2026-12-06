import { Listbox, ListboxButton, ListboxOption, ListboxOptions } from '@headlessui/react';
import { Check, ChevronDown, SlidersHorizontal } from 'lucide-react';
import { tr } from '$lib/i18n/experience';
import { instanceDisplayName, instanceEdition } from '$lib/selection-identity';
import type { InstanceData } from '$lib/types/types';
import { InstanceMark } from './InstanceMark';

export function InstancePicker({
	games,
	selected,
	onChange
}: {
	games: InstanceData[];
	selected: InstanceData;
	onChange: (uuid: string) => void;
}) {
	const label = tr('Elegir instancia', 'Choose instance');
	return (
		<Listbox value={selected.uuid} onChange={onChange}>
			<ListboxButton className="deck-picker" aria-label={label} title={label}>
				<SlidersHorizontal size={17} aria-hidden="true" />
				<ChevronDown size={11} aria-hidden="true" />
			</ListboxButton>
			<ListboxOptions
				anchor={{ to: 'top end', gap: 8, padding: 12 }}
				transition
				modal={false}
				className="deck-flyout deck-instance-options focus:outline-none"
			>
				{games.map((game) => (
					<ListboxOption key={game.uuid} value={game.uuid} className="deck-option">
						<InstanceMark instance={game} />
						<span className="deck-option-copy">
							<strong>{instanceDisplayName(game)}</strong>
							<span>
								{game.mc_version} · {instanceEdition(game)}
							</span>
						</span>
						<Check size={16} className="deck-option-check" aria-hidden="true" />
					</ListboxOption>
				))}
			</ListboxOptions>
		</Listbox>
	);
}
