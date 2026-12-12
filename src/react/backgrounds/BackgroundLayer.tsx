import { lazy, Suspense, useEffect } from 'react';
import { useStore } from 'zustand';
import { runtime } from '$lib/visual/runtime.svelte';
import { projectLegacyState } from '../legacy.svelte';
import { eldervale, loadBackgrounds, staticUrl, useBackground } from './model';

const EldervaleBackground = lazy(() => import('./EldervaleBackground'));

const visibility = projectLegacyState(() => ({
	visible: runtime.visible,
	overlay: runtime.overlay
}));

export function BackgroundLayer({ preview = false }: { preview?: boolean }) {
	const { selection, uploads } = useBackground();
	const { visible, overlay } = useStore(visibility, (store) => store.value);
	const animation = selection === eldervale;
	useEffect(() => {
		void loadBackgrounds();
	}, []);
	return (
		<div className={animation ? 'deck-backdrop is-animated' : 'deck-backdrop'} aria-hidden="true">
			{animation ? (
				<>
					<img className="pixel-artwork" src="/scenes/eldervale.png" alt="" />
					<AnimatedBackground active={visible && (!overlay || preview)} />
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
