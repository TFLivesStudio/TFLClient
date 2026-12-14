import {
	useEffect,
	useLayoutEffect,
	useRef,
	useState,
	type CSSProperties,
	type PointerEvent,
	type KeyboardEvent
} from 'react';
import { UserRound, Hand, RotateCcw } from 'lucide-react';
import { SkinViewer } from 'skinview3d';
import { cursorPosition, getCurrentWindow } from '@tauri-apps/api/window';
import { restoreCape } from '$lib/visual/capeCloth';
import { subscribeFrame } from '$lib/scenes/frameClock';
import {
	CharacterController,
	applyCharacterPose,
	HOME_FACING,
	type CharacterEvent
} from '$lib/visual/character';
import { tr } from '$lib/i18n/experience';
import './character-view.css';
import { characterTexture } from '$lib/visual/offlineSkin';
import { characterSurface } from '$lib/visual/characterSurface';
import { configureCharacterLighting, configureCharacterFxaa } from '$lib/visual/characterLighting';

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
	fit?: 'home' | 'studio';
	showControls?: boolean;
	active?: boolean;
	onSkinError?: (error: unknown) => void;
	onCapeError?: (error: unknown) => void;
};

const parts = ['head', 'body', 'arm left', 'arm right', 'leg left', 'leg right'];

export function CharacterViewer({
	skinUrl,
	capeUrl = null,
	model = 'auto-detect',
	width,
	height,
	zoom = 0.9,
	event = 'idle',
	backView = false,
	interactive: requestedInteraction = true,
	showControls = false,
	active = true,
	fit,
	onSkinError,
	onCapeError
}: Props) {
	const interactive = requestedInteraction && fit !== 'home';
	const canvas = useRef<HTMLCanvasElement>(null);
	const root = useRef<HTMLDivElement>(null);
	const [controller] = useState(() => new CharacterController(fit === 'home' ? 'home' : 'studio'));
	const viewer = useRef<SkinViewer | null>(null);
	const [surface, setSurface] = useState(() =>
		characterSurface(width, height, width, height, window.devicePixelRatio || 1)
	);
	const surfaceRef = useRef(surface);
	surfaceRef.current = surface;
	useLayoutEffect(() => {
		const host = root.current?.parentElement;
		if (!host) return;
		const measure = () => {
			const bounds = { width: host.clientWidth, height: host.clientHeight };
			if (!bounds.width || !bounds.height) return;
			const roomW = fit ? Math.max(1, bounds.width - (fit === 'home' ? 8 : 24)) : width;
			const roomH = fit ? Math.max(1, bounds.height - (fit === 'studio' ? 48 : 0)) : height;
			const next = characterSurface(width, height, roomW, roomH, window.devicePixelRatio || 1);
			setSurface((old) =>
				old.width === next.width &&
				old.height === next.height &&
				Math.abs(old.ratio - next.ratio) < 0.01
					? old
					: next
			);
		};
		const observer = new ResizeObserver(measure);
		observer.observe(host);
		window.addEventListener('resize', measure);
		measure();
		return () => {
			observer.disconnect();
			window.removeEventListener('resize', measure);
		};
	}, [width, height, fit, active]);
	useLayoutEffect(() => {
		const current = viewer.current;
		if (!current) return;
		try {
			// Explicit physical-pixel dimensions keep Three's drawing buffer and FXAA
			// render targets at exactly the requested resolution. CSS controls presentation.
			current.setSize(
				Math.round(surface.width * surface.ratio),
				Math.round(surface.height * surface.ratio)
			);
			current.render();
		} catch (error) {
			console.warn('[CharacterViewer] Resize', error);
		}
	}, [surface]);
	const options = useRef({ event, backView, zoom, onSkinError, onCapeError, active });
	const [status, setStatus] = useState<'loading' | 'ready' | 'fallback'>('loading');
	const [legacy, setLegacy] = useState(false);
	const fallback = useRef<HTMLDivElement>(null);
	const retryCount = useRef(0);
	const fallbackFrames = useRef(0);
	const showFallback = status === 'fallback';
	const [attempt, retry] = useState(0);
	const drag = useRef<{ pointer: number; x: number; start: number } | null>(null);
	const dragged = useRef(false);
	options.current = { event, backView, zoom, onSkinError, onCapeError, active };

	// Passive gaze across the window; native polling only outside it.
	useEffect(() => {
		if (!active || !interactive || fit !== 'studio') return;
		let live = true,
			inside = false,
			pending = false,
			nativeAvailable = true,
			revision = 0;
		const host = root.current;
		const aim = (x: number, y: number) => {
			if (
				!live ||
				document.hidden ||
				controller.dragging ||
				options.current.backView ||
				!host?.getClientRects().length
			)
				return;
			const r = host.getBoundingClientRect();
			if (!r.width || !r.height) return;
			controller.look(
				(x - r.left - r.width * 0.5) / Math.max(r.width, window.innerWidth * 0.48),
				(y - r.top - r.height * 0.22) / Math.max(r.height, window.innerHeight * 0.64)
			);
		};
		const move = (e: globalThis.PointerEvent) => {
			if (e.pointerType === 'touch') return;
			inside = true;
			revision++;
			aim(e.clientX, e.clientY);
		};
		const leave = () => {
			inside = false;
			revision++;
		};
		const visibility = () => {
			if (document.hidden) {
				controller.releaseLook();
				inside = false;
				revision++;
			}
		};
		window.addEventListener('pointermove', move, { passive: true, capture: true });
		document.documentElement.addEventListener('pointerleave', leave);
		window.addEventListener('blur', leave);
		document.addEventListener('visibilitychange', visibility);
		const poll = async () => {
			if (
				!live ||
				inside ||
				pending ||
				document.hidden ||
				!nativeAvailable ||
				controller.dragging ||
				options.current.backView
			)
				return;
			pending = true;
			const token = revision;
			try {
				const win = getCurrentWindow();
				const [cursor, origin, scale] = await Promise.all([
					cursorPosition(),
					win.innerPosition(),
					win.scaleFactor()
				]);
				if (live && !inside && revision === token && Number.isFinite(scale) && scale > 0) {
					const x = (cursor.x - origin.x) / scale,
						y = (cursor.y - origin.y) / scale;
					if (Number.isFinite(x) && Number.isFinite(y)) aim(x, y);
				}
			} catch {
				nativeAvailable = false;
				if (live && !inside) controller.releaseLook();
			} finally {
				pending = false;
			}
		};
		const timer = window.setInterval(() => void poll(), 90);
		void poll();
		return () => {
			live = false;
			clearInterval(timer);
			window.removeEventListener('pointermove', move, true);
			document.documentElement.removeEventListener('pointerleave', leave);
			window.removeEventListener('blur', leave);
			document.removeEventListener('visibilitychange', visibility);
			controller.releaseLook();
		};
	}, [active, interactive, fit, controller, backView]);
	function apply(current: SkinViewer) {
		applyCharacterPose(current, controller);
		current.playerWrapper.rotation.y += options.current.backView ? Math.PI + 0.19 : HOME_FACING;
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
		setLegacy(false);
		if (!skinUrl) return;
		const image = new Image();
		image.onload = () => setLegacy(image.naturalHeight === 32);
		image.src = skinUrl;
		return () => {
			image.onload = null;
		};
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
		let frames = 0;
		let sampleStarted = performance.now();
		let sampleFrames = 0;
		let lastError = false;
		let retryTimer: ReturnType<typeof setTimeout> | undefined;
		controller.resetView();
		setStatus('loading');
		element.dataset.characterReason = '';
		element.dataset.characterFrame = '0';
		const fail = (reason: string, error?: unknown) => {
			if (disposed || lastError) return;
			lastError = true;
			stop?.();
			stop = undefined;
			element.dataset.characterReason = reason;
			console.error('[CharacterViewer]', reason, error);
			setStatus('fallback');
			clearTimeout(loadTimer);
			if (reason !== 'skin-load-error' && retryCount.current < 2) {
				const attempt = ++retryCount.current;
				retryTimer = setTimeout(() => {
					if (!disposed) retry((n) => n + 1);
				}, 4000 * attempt);
			}
		};
		const paint = () => {
			if (!current || lastError) return;
			apply(current);
			current.render();
			element.dataset.characterFrame = String(++frames);
			element.dataset.characterCape =
				current.playerObject.cape.visible && controller.cloth ? 'cloth' : 'none';
			element.dataset.capeHem = controller.cloth
				? [controller.cloth.x[16], controller.cloth.y[16], controller.cloth.z[16]]
						.map((n) => n.toFixed(3))
						.join(',')
				: '';
			element.dataset.characterGaze = controller.pointerTracking ? 'pointer' : 'autonomous';
			element.dataset.characterPose = [
				controller.pose.chest,
				controller.pose.headY,
				controller.pose.rightArmX
			]
				.map((v) => v.toFixed(5))
				.join(',');
			const now = performance.now();
			sampleFrames++;
			if (now - sampleStarted >= 1000) {
				element.dataset.characterFps = ((sampleFrames * 1000) / (now - sampleStarted)).toFixed(1);
				sampleStarted = now;
				sampleFrames = 0;
			}
		};
		const sync = () => {
			stop?.();
			stop = undefined;
			if (!current || disposed || lastError) return;
			element.dataset.characterReason = '';
			sampleStarted = performance.now();
			sampleFrames = 0;
			stop = subscribeFrame((delta) => {
				try {
					if (!current || !options.current.active) return;
					controller.setEvent(options.current.event);
					controller.step(delta, true, current.playerObject.cape.visible, true);
					paint();
				} catch (error) {
					fail('render-error', error);
				}
			}, 30);
		};
		const lost = (e: Event) => {
			e.preventDefault();
			fail('webgl-context-lost');
		};
		const restored = () => {
			if (!disposed) retry((n) => n + 1);
		};
		node.addEventListener('webglcontextlost', lost);
		node.addEventListener('webglcontextrestored', restored);
		const loadTimer = setTimeout(() => fail('viewer-load-timeout'), 15000);
		void (async () => {
			try {
				if (disposed || lastError) return;
				current = new SkinViewer({
					canvas: node,
					width: Math.round(surfaceRef.current.width * surfaceRef.current.ratio),
					height: Math.round(surfaceRef.current.height * surfaceRef.current.ratio),
					pixelRatio: 1,
					renderPaused: true
				});
				viewer.current = current;
				current.zoom = options.current.zoom;
				current.controls.enabled = false;
				current.autoRotate = false;
				element.dataset.characterFxaa = configureCharacterFxaa(current)
					? '70-percent-interior'
					: 'standard';
				current.animation = null;
				try {
					const image = characterTexture(skinUrl);
					await image.decode();
					if (disposed || lastError) return;
					await current.loadSkin(image, { model });
				} catch (error) {
					if (!disposed) {
						fail('skin-load-error', error);
						options.current.onSkinError?.(error);
					}
					return;
				}
				if (disposed || lastError) return;
				element.dataset.characterContact = String(configureCharacterLighting(current));
				clearTimeout(loadTimer);
				retryCount.current = 0;
				paint();
				setStatus('ready');
				sync();
				if (capeUrl) {
					const cape = characterTexture(capeUrl);
					void cape
						.decode()
						.then(() => {
							if (!disposed && !lastError) return current?.loadCape(cape);
						})
						.catch((error) => {
							if (!disposed) options.current.onCapeError?.(error);
						});
				}
			} catch (error) {
				fail('viewer-initialization-error', error);
			}
		})();
		return () => {
			disposed = true;
			stop?.();
			clearTimeout(retryTimer);
			clearTimeout(loadTimer);
			node.removeEventListener('webglcontextlost', lost);
			node.removeEventListener('webglcontextrestored', restored);
			if (viewer.current === current) viewer.current = null;
			try {
				if (current) restoreCape(current.playerObject.cape.cape);
				current?.dispose();
			} catch (error) {
				console.warn('[CharacterViewer] Renderer disposal', error);
			}
		};
	}, [skinUrl, capeUrl, model, width, height, attempt, controller]);

	// The software fallback uses the same pose controller, not CSS keyframes.
	// Global CSS accessibility/quality rules cannot stop these transforms.
	useEffect(() => {
		if (!showFallback || !fallback.current || !root.current) return;
		const el = fallback.current,
			host = root.current;
		return subscribeFrame((delta) => {
			if (!options.current.active) return;
			controller.setEvent(options.current.event);
			const p = controller.step(delta, true, false, true);
			el.style.setProperty('--pose-chest', String(1 + p.chest / 12));
			el.style.setProperty('--pose-head-y', (-p.chest * 8).toFixed(2) + 'px');
			el.style.setProperty('--pose-head-r', p.headZ.toFixed(4) + 'rad');
			el.style.setProperty('--pose-head-look', p.headY.toFixed(4) + 'rad');
			el.style.setProperty('--pose-head-pitch', p.headX.toFixed(4) + 'rad');
			el.style.setProperty('--pose-shift', (p.shift * 8).toFixed(2) + 'px');
			el.style.setProperty('--pose-left', (p.leftArmZ + p.leftArmX * 0.65).toFixed(4) + 'rad');
			el.style.setProperty('--pose-right', (p.rightArmZ - p.rightArmX * 0.65).toFixed(4) + 'rad');
			el.style.setProperty('--pose-left-leg', p.leftLegX.toFixed(4) + 'rad');
			el.style.setProperty('--pose-right-leg', p.rightLegX.toFixed(4) + 'rad');
			host.dataset.characterFallbackFrame = String(++fallbackFrames.current);
			host.dataset.characterGaze = controller.pointerTracking ? 'pointer' : 'autonomous';
			host.dataset.characterFallbackPose = [p.chest, p.headY, p.rightArmX]
				.map((x) => x.toFixed(5))
				.join(',');
		}, 30);
	}, [showFallback, controller, skinUrl]);

	function move(e: PointerEvent<HTMLCanvasElement>) {
		if (!interactive) return;
		if (drag.current?.pointer === e.pointerId) {
			controller.yaw += (e.clientX - drag.current.x) * 0.012;
			drag.current.x = e.clientX;
			dragged.current ||= Math.abs(e.clientX - drag.current.start) > 4;
			draw();
		} else if (fit !== 'studio') {
			const r = e.currentTarget.getBoundingClientRect();
			controller.look((e.clientX - r.left) / r.width - 0.5, (e.clientY - r.top) / r.height - 0.5);
		}
	}
	function release() {
		drag.current = null;
		controller.dragging = false;
	}
	function greet() {
		controller.greet();
	}
	function reset() {
		controller.resetView();
		draw();
	}
	function key(e: KeyboardEvent<HTMLCanvasElement>) {
		if (!interactive) return;
		if (e.key === 'Enter' || e.key === ' ') {
			e.preventDefault();
			greet();
		} else if (e.key === 'ArrowLeft' || e.key === 'ArrowRight') {
			e.preventDefault();
			controller.yaw += e.key === 'ArrowLeft' ? -0.2 : 0.2;
			draw();
		} else if (e.key === 'Home') {
			e.preventDefault();
			reset();
		}
	}
	return (
		<div
			ref={root}
			className="skin-view react-skin-view"
			style={
				{
					width: surface.width,
					'--character-width': surface.width + 'px',
					'--character-height': surface.height + 'px'
				} as CSSProperties
			}
			data-character-state={status}
			data-character-profile={controller.profile}
			data-character-interactive={interactive}
			data-character-render-size={surface.width + 'x' + surface.height}
			data-character-render-ratio={surface.ratio.toFixed(2)}
		>
			<canvas
				key={attempt}
				ref={canvas}
				role={interactive ? 'button' : 'img'}
				tabIndex={interactive && status === 'ready' ? 0 : -1}
				aria-label={tr('Personaje 3D', '3D character')}
				aria-hidden={status !== 'ready'}
				style={{
					height: surface.height,
					width: surface.width,
					display: status === 'ready' ? 'block' : 'none'
				}}
				onPointerMove={move}
				onPointerDown={(e) => {
					if (!interactive || e.button !== 0) return;
					drag.current = { pointer: e.pointerId, x: e.clientX, start: e.clientX };
					dragged.current = false;
					controller.dragging = true;
					e.currentTarget.setPointerCapture(e.pointerId);
				}}
				onPointerUp={release}
				onPointerCancel={release}
				onLostPointerCapture={release}
				onPointerEnter={() => {
					if (interactive) controller.hover();
				}}
				onPointerLeave={() => {
					if (fit !== 'home' && fit !== 'studio') controller.releaseLook();
				}}
				onClick={(e) => {
					if (interactive && (e.detail === 0 || !dragged.current)) greet();
				}}
				onKeyDown={key}
			/>
			{status === 'loading' && (
				<div
					className="character-loading-space"
					style={{ height: surface.height, width: surface.width }}
					aria-busy="true"
					aria-label={tr('Cargando personaje', 'Loading character')}
				/>
			)}
			{showFallback && (
				<div
					ref={fallback}
					className="static-view animated-fallback"
					style={
						{
							height: surface.height,
							'--fallback-scale':
								Math.min(surface.width / 128, surface.height / 256) * (fit === 'home' ? 0.97 : 0.85)
						} as CSSProperties
					}
					role="img"
					aria-label={tr('Vista alternativa del personaje', 'Alternative character view')}
				>
					{skinUrl ? (
						<div
							className={
								'pixel-person' + (model === 'slim' ? ' slim' : '') + (legacy ? ' legacy' : '')
							}
							style={{ '--skin': 'url(' + JSON.stringify(skinUrl) + ')' } as CSSProperties}
						>
							{parts.flatMap((part) => [
								<span key={part} className={part} />,
								<span key={part + '-outer'} className={part + ' outer'} />
							])}
						</div>
					) : (
						<UserRound size={64} strokeWidth={1} />
					)}
				</div>
			)}
			{interactive && showControls && status === 'ready' && (
				<div className="character-actions">
					<button
						type="button"
						className="vr-control"
						onClick={greet}
						aria-label={tr('Saludar', 'Wave')}
					>
						<Hand size={14} />
					</button>
					<button
						type="button"
						className="vr-control"
						onClick={reset}
						aria-label={tr('Vista frontal', 'Front view')}
					>
						<RotateCcw size={14} />
					</button>
				</div>
			)}
		</div>
	);
}
