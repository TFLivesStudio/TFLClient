import { useEffect, useRef, useState } from 'react';
import { useStore } from 'zustand';
import { runtime } from '$lib/visual/runtime.svelte';
import { projectLegacyState } from '../legacy.svelte';
import { animatedId, loadBackgrounds, staticUrl, useBackground } from './model';

const visibility = projectLegacyState(() => ({
	visible: runtime.visible,
	overlay: runtime.overlay
}));

export function BackgroundLayer({ preview = false }: { preview?: boolean }) {
	const { selection, uploads } = useBackground();
	const { visible, overlay } = useStore(visibility, (store) => store.value);
	const animation = animatedId(selection);
	useEffect(() => {
		void loadBackgrounds();
	}, []);
	return (
		<div className={animation ? 'deck-backdrop is-animated' : 'deck-backdrop'} aria-hidden="true">
			{animation ? (
				<AnimatedBackground id={animation} active={visible && (!overlay || preview)} />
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

export function AnimatedBackground({ id, active = true }: { id: string; active?: boolean }) {
	const target = useRef<HTMLDivElement>(null);
	const [inView, setInView] = useState(false);
	const { visible } = useStore(visibility, (store) => store.value);
	useEffect(() => {
		const node = target.current;
		if (!node) return;
		const observer = new IntersectionObserver(([entry]) =>
			setInView(Boolean(entry?.isIntersecting))
		);
		observer.observe(node);
		return () => observer.disconnect();
	}, []);
	return (
		<div className="background-playback" ref={target}>
			{visible && active && inView && (
				<iframe
					key={id}
					title="React Bits"
					tabIndex={-1}
					sandbox="allow-scripts"
					src={`/react-bits/${encodeURIComponent(id)}.html?lang=${encodeURIComponent(document.documentElement.lang)}`}
				/>
			)}
		</div>
	);
}
