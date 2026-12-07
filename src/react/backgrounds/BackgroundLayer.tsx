import { useEffect, useRef, useState } from 'react';
import { useStore } from 'zustand';
import { Pause, Play } from 'lucide-react';
import { tr } from '$lib/i18n/experience';
import { runtime } from '$lib/visual/runtime.svelte';
import { projectLegacyState } from '../legacy.svelte';
import { animatedId, loadBackgrounds, staticUrl, useBackground } from './model';

const playback = projectLegacyState(() => ({ visible: runtime.visible, overlay: runtime.overlay }));

export function BackgroundLayer({ preview = false }: { preview?: boolean }) {
	const { selection, uploads } = useBackground();
	const { visible, overlay } = useStore(playback, (store) => store.value);
	const animation = animatedId(selection);
	const paused = useBackground((state) => state.paused);
	useEffect(() => {
		void loadBackgrounds();
	}, []);
	return (
		<>
			<div className={`deck-backdrop${animation ? ' is-animated' : ''}`} aria-hidden="true">
				{animation ? (
					<AnimatedBackground id={animation} active={!preview && visible && !overlay && !paused} />
				) : (
					<img
						className={selection === 'static:dusk' ? 'pixel-artwork' : undefined}
						src={staticUrl(selection, uploads)}
						alt=""
					/>
				)}
			</div>
			{animation && !preview && (
				<button
					type="button"
					className="deck-motion-toggle"
					aria-label={
						paused
							? tr('Reproducir fondo', 'Play background')
							: tr('Pausar fondo', 'Pause background')
					}
					onClick={() => useBackground.setState({ paused: !paused })}
				>
					{paused ? <Play size={16} /> : <Pause size={16} />}
				</button>
			)}
		</>
	);
}

export function AnimatedBackground({ id, active = true }: { id: string; active?: boolean }) {
	return <BackgroundPlayback key={id} id={id} active={active} />;
}

function BackgroundPlayback({ id, active }: { id: string; active: boolean }) {
	const stage = useRef<HTMLDivElement>(null);
	const [inView, setInView] = useState(false);
	const [failed, setFailed] = useState(false);
	const { visible } = useStore(playback, (store) => store.value);
	const playing = visible && active && inView;
	const clip = `/background-loops/${id}`;

	useEffect(() => {
		const element = stage.current;
		if (!element) return;
		const observer = new IntersectionObserver(
			([entry]) => setInView(Boolean(entry?.isIntersecting)),
			{ threshold: 0.05 }
		);
		observer.observe(element);
		return () => observer.disconnect();
	}, []);

	return (
		<div ref={stage} className="background-playback" aria-hidden="true">
			<img
				src={clip + '.webp'}
				alt=""
				className={failed && playing ? 'background-motion-fallback' : undefined}
			/>
			{playing && !failed && <VideoLoop src={clip + '.webm'} onFailure={setFailed} />}
		</div>
	);
}

function VideoLoop({ src, onFailure }: { src: string; onFailure: (failed: boolean) => void }) {
	const player = useRef<HTMLVideoElement>(null);
	const [started, setStarted] = useState(false);
	useEffect(() => {
		const video = player.current;
		if (!video) return;
		const controller = new AbortController();
		let objectUrl: string | undefined;
		// Embedded Tauri assets are read once. The browser can seek and loop the
		// small Blob locally without issuing media range requests to Tauri.
		void (async () => {
			try {
				const response = await fetch(src, { signal: controller.signal });
				if (!response.ok) throw new Error('Background clip unavailable');
				const bytes = await response.arrayBuffer();
				if (controller.signal.aborted) return;
				objectUrl = URL.createObjectURL(new Blob([bytes], { type: 'video/webm' }));
				video.muted = true;
				video.src = objectUrl;
				await video.play();
			} catch {
				if (!controller.signal.aborted) onFailure(true);
			}
		})();
		return () => {
			controller.abort();
			video.pause();
			video.removeAttribute('src');
			video.load();
			if (objectUrl) URL.revokeObjectURL(objectUrl);
		};
	}, [src, onFailure]);
	return (
		<video
			ref={player}
			muted
			loop
			playsInline
			className={started ? 'is-playing' : undefined}
			onPlaying={() => setStarted(true)}
			onError={() => onFailure(true)}
		/>
	);
}
