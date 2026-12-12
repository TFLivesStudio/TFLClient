import { lazy, Suspense, useEffect } from 'react';
import { eldervale, loadBackgrounds, staticUrl, useBackground } from './model';

const EldervaleBackground = lazy(() =>
	import('./EldervaleBackground').catch((error) => {
		console.error('[Eldervale] Scene module failed to load', error);
		return { default: () => <></> };
	})
);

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
	return active ? (
		<Suspense fallback={null}>
			<EldervaleBackground />
		</Suspense>
	) : null;
}
