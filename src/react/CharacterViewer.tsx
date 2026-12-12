import { useEffect, useRef, useState, type CSSProperties, type PointerEvent, type KeyboardEvent } from 'react';
import { UserRound, Hand, RotateCcw } from 'lucide-react';
import type { SkinViewer } from 'skinview3d';
import { subscribeFrame } from '$lib/scenes/frameClock';
import { CharacterController, applyCharacterPose, type CharacterEvent } from '$lib/visual/character';
import { tr } from '$lib/i18n/experience';
import './character-view.css';

type Props = {
	skinUrl: string | null;
	capeUrl?: string | null;
	model?: 'default' | 'slim' | 'auto-detect';
	width: number;
	height: number;
	zoom?: number;
	event?: CharacterEvent;
	backView?: boolean;
	interactive?: boolean;
	showControls?: boolean;
	onSkinError?: (error: unknown) => void;
	onCapeError?: (error: unknown) => void;
};

const parts = ['head', 'body', 'arm left', 'arm right', 'leg left', 'leg right'];

export function CharacterViewer({
	skinUrl, capeUrl = null, model = 'auto-detect', width, height, zoom = 0.9,
	event = 'idle', backView = false, interactive = true, showControls = false,
	onSkinError, onCapeError
}: Props) {
	const canvas = useRef<HTMLCanvasElement>(null);
	const root = useRef<HTMLDivElement>(null);
	const [controller] = useState(() => new CharacterController());
	const viewer = useRef<SkinViewer | null>(null);
	const options = useRef({ event, backView, zoom, onSkinError, onCapeError });
	const [status, setStatus] = useState<'loading' | 'ready' | 'fallback'>('loading');
	const [legacy, setLegacy] = useState(false);
	const [reduced, setReduced] = useState(false);
	const [attempt, retry] = useState(0);
	const drag = useRef<{ pointer: number; x: number; start: number } | null>(null);
	const dragged = useRef(false);
	options.current = { event, backView, zoom, onSkinError, onCapeError };

	function apply(current: SkinViewer) {
		applyCharacterPose(current, controller);
		current.playerWrapper.rotation.y += options.current.backView ? Math.PI + 0.19 : -0.14;
	}
	function draw() {
		const current = viewer.current;
		if (current && status === 'ready') {
			try {
				apply(current);
				current.render();
			} catch (error) {
				console.error('[CharacterViewer] Interaction render failed', error);
			}
		}
	}
	useEffect(() => {
		controller.setEvent(event);
	}, [controller, event]);
	useEffect(() => {
		const media = window.matchMedia('(prefers-reduced-motion: reduce)');
		const sync = () => setReduced(media.matches);
		sync();
		media.addEventListener('change', sync);
		return () => media.removeEventListener('change', sync);
	}, []);
	useEffect(() => {
		setLegacy(false);
		if (!skinUrl) return;
		const image = new Image();
		image.onload = () => setLegacy(image.naturalHeight === 32);
		image.src = skinUrl;
		return () => { image.onload = null; };
	}, [skinUrl]);
	useEffect(() => {
		const node = canvas.current;
		const element = root.current;
		if (!node || !element || !skinUrl) {
			setStatus('fallback');
			return;
		}
		let disposed = false;
		let current: SkinViewer | null = null;
		let stop: (() => void) | undefined;
		let intersecting = true;
		let frames = 0;
		let sampleStarted = performance.now();
		let sampleFrames = 0;
		let lastError = false;
		let observer: IntersectionObserver | undefined;
		const media = window.matchMedia('(prefers-reduced-motion: reduce)');
		controller.resetView();
		setStatus('loading');
		element.dataset.characterReason = '';
		element.dataset.characterFrame = '0';
		const fail = (reason: string, error?: unknown) => {
			if (disposed) return;
			lastError = true;
			stop?.();
			stop = undefined;
			element.dataset.characterReason = reason;
			console.error('[CharacterViewer]', reason, error);
			setStatus('fallback');
		};
		const paint = () => {
			if (!current || lastError) return;
			apply(current);
			current.render();
			element.dataset.characterFrame = String(++frames);
			element.dataset.characterPose = [controller.pose.chest, controller.pose.headY, controller.pose.rightArmX].map((v) => v.toFixed(5)).join(',');
			const now = performance.now();
			sampleFrames++;
			if (now - sampleStarted >= 1000) {
				element.dataset.characterFps = (sampleFrames * 1000 / (now - sampleStarted)).toFixed(1);
				sampleStarted = now;
				sampleFrames = 0;
			}
		};
		const sync = () => {
			stop?.();
			stop = undefined;
			if (!current || disposed || lastError) return;
			const reason = document.hidden ? 'document-hidden' : !intersecting ? 'offscreen' : media.matches ? 'reduced-motion' : '';
			element.dataset.characterReason = reason;
			sampleStarted = performance.now();
			sampleFrames = 0;
			if (reason) {
				element.dataset.characterFps = '0';
				if (reason === 'reduced-motion') {
					controller.step(0, false, false, false);
					try { paint(); } catch (error) { fail('render-error', error); }
				}
				return;
			}
			stop = subscribeFrame((delta) => {
				try {
					if (!current) return;
					controller.setEvent(options.current.event);
					controller.step(delta, true, current.playerObject.cape.visible, true);
					paint();
				} catch (error) { fail('render-error', error); }
			}, 30);
		};
		const lost = (e: Event) => {
			e.preventDefault();
			fail('webgl-context-lost');
		};
		const restored = () => { if (!disposed) retry((n) => n + 1); };
		node.addEventListener('webglcontextlost', lost);
		node.addEventListener('webglcontextrestored', restored);
		document.addEventListener('visibilitychange', sync);
		media.addEventListener('change', sync);
		if (typeof IntersectionObserver === 'function') {
			observer = new IntersectionObserver(([entry]) => {
				if (!entry) return;
				intersecting = entry.isIntersecting;
				sync();
			});
			observer.observe(element);
		}
		void (async () => {
			try {
				const { SkinViewer } = await import('skinview3d');
				if (disposed) return;
				current = new SkinViewer({
					canvas: node, width, height,
					pixelRatio: Math.min(2, Math.max(1, window.devicePixelRatio || 1)),
					renderPaused: true
				});
				viewer.current = current;
				current.zoom = options.current.zoom;
				current.controls.enabled = false;
				current.autoRotate = false;
				current.fxaaPass.enabled = true;
				current.animation = null;
				try {
					await current.loadSkin(skinUrl, { model });
				} catch (error) {
					if (!disposed) {
						fail('skin-load-error', error);
						options.current.onSkinError?.(error);
					}
					return;
				}
				if (disposed || lastError) return;
				if (capeUrl) {
					try { await current.loadCape(capeUrl); }
					catch (error) { if (!disposed) options.current.onCapeError?.(error); }
				}
				if (disposed || lastError) return;
				paint();
				setStatus('ready');
				sync();
			} catch (error) {
				fail('viewer-initialization-error', error);
			}
		})();
		return () => {
			disposed = true;
			stop?.();
			observer?.disconnect();
			node.removeEventListener('webglcontextlost', lost);
			node.removeEventListener('webglcontextrestored', restored);
			document.removeEventListener('visibilitychange', sync);
			media.removeEventListener('change', sync);
			if (viewer.current === current) viewer.current = null;
			current?.dispose();
		};
	}, [skinUrl, capeUrl, model, width, height, attempt, controller]);

	function move(e: PointerEvent<HTMLCanvasElement>) {
		if (!interactive) return;
		if (drag.current?.pointer === e.pointerId) {
			controller.yaw += (e.clientX - drag.current.x) * 0.012;
			drag.current.x = e.clientX;
			dragged.current ||= Math.abs(e.clientX - drag.current.start) > 4;
			draw();
		} else if (!reduced) {
			const r = e.currentTarget.getBoundingClientRect();
			controller.look((e.clientX - r.left) / r.width - 0.5, (e.clientY - r.top) / r.height - 0.5);
		}
	}
	function release() {
		drag.current = null;
		controller.dragging = false;
	}
	function greet() { if (!reduced) controller.greet(); }
	function reset() { controller.resetView(); draw(); }
	function key(e: KeyboardEvent<HTMLCanvasElement>) {
		if (!interactive) return;
		if (e.key === 'Enter' || e.key === ' ') { e.preventDefault(); greet(); }
		else if (e.key === 'ArrowLeft' || e.key === 'ArrowRight') {
			e.preventDefault(); controller.yaw += e.key === 'ArrowLeft' ? -0.2 : 0.2; draw();
		} else if (e.key === 'Home') { e.preventDefault(); reset(); }
	}
	return (
		<div ref={root} className="skin-view react-skin-view" style={{ width }} data-character-state={status}>
			<canvas ref={canvas} role={interactive ? 'button' : 'img'}
				tabIndex={interactive && status === 'ready' ? 0 : -1}
				aria-label={tr('Personaje 3D', '3D character')}
				aria-hidden={status !== 'ready'}
				style={{ height, width, display: status === 'ready' ? 'block' : 'none' }}
				onPointerMove={move}
				onPointerDown={(e) => {
					if (!interactive || e.button !== 0) return;
					drag.current = { pointer: e.pointerId, x: e.clientX, start: e.clientX };
					dragged.current = false;
					controller.dragging = true;
					e.currentTarget.setPointerCapture(e.pointerId);
				}}
				onPointerUp={release} onPointerCancel={release} onLostPointerCapture={release}
				onPointerEnter={() => { if (interactive && !reduced) controller.hover(); }}
				onPointerLeave={() => controller.releaseLook()}
				onClick={(e) => { if (interactive && (e.detail === 0 || !dragged.current)) greet(); }}
				onKeyDown={key} />
			{status !== 'ready' && <div className={'static-view' + (!reduced ? ' breathing' : '')} style={{ height }}
				role="img" aria-label={tr('Vista alternativa del personaje', 'Alternative character view')}>
				{skinUrl ? <div className={'pixel-person' + (model === 'slim' ? ' slim' : '') + (legacy ? ' legacy' : '')}
					style={{ '--skin': 'url(' + JSON.stringify(skinUrl) + ')' } as CSSProperties}>
					{parts.flatMap((part) => [<span key={part} className={part} />, <span key={part + '-outer'} className={part + ' outer'} />])}
				</div> : <UserRound size={64} strokeWidth={1} />}
			</div>}
			{showControls && status === 'ready' && <div className="character-actions">
				<button type="button" className="vr-control" onClick={greet} disabled={reduced} aria-label={tr('Saludar', 'Wave')}><Hand size={14} /></button>
				<button type="button" className="vr-control" onClick={reset} aria-label={tr('Vista frontal', 'Front view')}><RotateCcw size={14} /></button>
			</div>}
		</div>
	);
}
