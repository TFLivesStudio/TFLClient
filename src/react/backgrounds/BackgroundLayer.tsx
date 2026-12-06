import { useEffect } from 'react';
import { useStore } from 'zustand';
import { runtime } from '$lib/visual/runtime.svelte';
import { projectLegacyState } from '../legacy.svelte';
import { Thumbnail } from './Thumbnail';
import { animatedId, loadBackgrounds, staticUrl, useBackground } from './model';

const animationAllowed = projectLegacyState(
	() => runtime.visible && !runtime.systemReducedMotion && !runtime.overlay
);

export function BackgroundLayer({ preview = false }: { preview?: boolean }) {
	const { selection, uploads } = useBackground();
	const animate = useStore(animationAllowed, (store) => store.value);
	const animation = animatedId(selection);
	useEffect(() => {
		void loadBackgrounds();
	}, []);
	return (
		<div className={`deck-backdrop${animation ? ' is-animated' : ''}`} aria-hidden="true">
			{animation ? (
				<>
					<Thumbnail id={animation} />
					{animate && !preview && <AnimatedBackground id={animation} />}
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

export function AnimatedBackground({ id }: { id: string }) {
	return (
		<iframe
			key={id}
			title="React Bits"
			tabIndex={-1}
			sandbox="allow-scripts"
			src={`/react-bits/index.html#background=${encodeURIComponent(id)}`}
		/>
	);
}
