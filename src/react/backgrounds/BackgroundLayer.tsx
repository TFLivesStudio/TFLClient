import { useEffect } from 'react';
import EldervaleBackground from './EldervaleBackground';
import { eldervale, loadBackgrounds, staticUrl, useBackground } from './model';


export function BackgroundLayer(_props: { preview?: boolean }) {
	const { selection, uploads } = useBackground();
	const animation = selection === eldervale;
	useEffect(() => {
		void loadBackgrounds();
	}, []);
	return (
		<div className={animation ? 'deck-backdrop is-animated' : 'deck-backdrop'} aria-hidden="true">
			{animation ? (
				<>
					<img className="pixel-artwork" src="/scenes/eldervale.png" alt="" />
					<AnimatedBackground />
				</>
			) : (
				<img
					className={selection === 'static:dusk' ? 'pixel-artwork' : undefined}
					src={staticUrl(selection, uploads)}
					alt=""
				/>
			)}
		</div>
	);
}

export function AnimatedBackground({ active = true }: { active?: boolean }) {
	return active ? <EldervaleBackground /> : null;
}
