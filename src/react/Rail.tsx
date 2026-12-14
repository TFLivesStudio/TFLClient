import { Gamepad2, Boxes, Globe2, Shirt, Settings2 } from 'lucide-react';
import { navigate, type Section } from '$lib/visual/navigation';
import { tr } from '$lib/i18n/experience';
import { vr } from '$lib/i18n/refresh';
import { TflLogo } from './TflLogo';

const routes = [
	['home', Gamepad2],
	['library', Boxes],
	['servers', Globe2],
	['studio', Shirt],
	['preferences', Settings2]
] as const;

export function Rail({
	current,
	onNavigate
}: {
	current: Section | null;
	onNavigate?: () => void;
}) {
	return (
		<nav className="deck-rail" aria-label={tr('Espacios de trabajo', 'Workspaces')}>
			{routes.map(([id, Icon]) => (
				<button
					key={id}
					type="button"
					aria-label={vr(id)}
					aria-current={current === id ? 'page' : undefined}
					onClick={() => {
						onNavigate?.();
						navigate(id);
					}}
				>
					<Icon size={20} />
					<span>
						{id === 'home'
							? tr('Jugar', 'Play')
							: id === 'studio'
								? tr('Personaje', 'Character')
								: id === 'preferences'
									? tr('Ajustes', 'Settings')
									: vr(id)}
					</span>
				</button>
			))}
			<div className="deck-footer-logo" aria-label="TFL Client">
				<TflLogo />
			</div>
		</nav>
	);
}
