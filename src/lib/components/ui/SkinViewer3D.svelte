<script lang="ts">
	import { subscribeFrame } from '$lib/scenes/frameClock';
	import { untrack } from 'svelte';
	import { CharacterController, applyCharacterPose } from '$lib/visual/character';
	import { scenes } from '$lib/scenes/preferences.svelte';
	import { reaction } from '$lib/scenes/reactions.svelte';
	import type { SkinViewer } from 'skinview3d';
	import { effects, runtime } from '$lib/visual/runtime.svelte';
	import { vr } from '$lib/i18n/refresh';
	import { Box, UserRound, Hand, RotateCcw } from 'lucide-svelte';
	import { tr } from '$lib/i18n/experience';
	let {
		skinUrl = null,
		capeUrl = null,
		model = 'auto-detect',
		width,
		height,
		zoom = 0.9,
		onSkinError,
		onCapeError,
		priority = 'studio',
		interactive = true,
		showControls = true,
		launching = false,
		backView = false,
		working = false
	}: {
		skinUrl?: string | null;
		capeUrl?: string | null;
		model?: 'default' | 'slim' | 'auto-detect';
		width: number;
		height: number;
		zoom?: number;
		onSkinError?: (error: unknown) => void;
		onCapeError?: (error: unknown) => void;
		priority?: 'hero' | 'studio';
		interactive?: boolean;
		showControls?: boolean;
		launching?: boolean;
		backView?: boolean;
		working?: boolean;
	} = $props();
	let canvas = $state<HTMLCanvasElement>(),
		container = $state<HTMLDivElement>(),
		viewer = $state.raw<SkinViewer | null>(null);
	let manual = $state(false),
		intersecting = $state(true),
		failed = $state(false),
		skinMissing = $state(false),
		legacySkin = $state(false);
	const character = new CharacterController();
	function pixelRatio() {
		const scale =
			priority === 'hero'
				? Math.max(1, (container?.getBoundingClientRect().height ?? height) / height)
				: 1;
		const cap = effects.current.cinematic ? 2.5 : effects.current.viewer ? 2 : 1;
		return Math.min(cap, Math.max(1.5, window.devicePixelRatio || 1) * scale);
	}
	let dragPointer: number | null = null,
		dragX = 0,
		dragStartX = 0,
		dragged = false;
	const studioViewer = $derived(priority === 'studio' && interactive && !showControls);
	const enabled = $derived(
		!!skinUrl && !failed && (effects.current.viewer || manual || studioViewer)
	);
	const visible = $derived(
		intersecting &&
			runtime.visible &&
			runtime.focused &&
			!(priority === 'hero' && (runtime.overlay || runtime.modalDepth > 0))
	);
	$effect(() => {
		void skinUrl;
		failed = false;
		skinMissing = false;
		character.resetView();
	});
	$effect(() => {
		const url = skinUrl;
		legacySkin = url === '/skins/steve.png';
		if (!url) return;
		let disposed = false;
		const image = new Image();
		image.onload = () => {
			if (!disposed) legacySkin = image.naturalHeight === 32;
		};
		image.onerror = () => {
			if (!disposed) {
				failed = true;
				skinMissing = true;
				onSkinError?.(new Error('Skin image unavailable'));
			}
		};
		image.src = url;
		return () => {
			disposed = true;
			image.onload = image.onerror = null;
		};
	});
	$effect(() => {
		if (!container) return;
		const observer = new IntersectionObserver(
			(entries) => {
				intersecting = entries[0]?.isIntersecting ?? false;
			},
			{ threshold: 0.05 }
		);
		observer.observe(container);
		return () => observer.disconnect();
	});
	$effect(() => {
		if (!canvas || !enabled) return;
		void skinUrl;
		const node = canvas,
			w = width,
			h = height;
		const lost = () => {
			failed = true;
		};
		node.addEventListener('webglcontextlost', lost);
		let disposed = false;
		let created: SkinViewer | null = null;
		import('skinview3d')
			.then(({ SkinViewer }) => {
				if (disposed) return;
				try {
					created = new SkinViewer({
						canvas: node,
						width: w,
						height: h,
						pixelRatio: pixelRatio(),
						renderPaused: true
					});
					created.zoom = zoom;
					created.fxaaPass.enabled = true;
					created.renderer.domElement.style.imageRendering = 'auto';
					created.controls.enableZoom = false;
					created.controls.enablePan = false;
					created.controls.enabled = false;
					created.autoRotate = false;
					created.playerWrapper.rotation.y = character.yaw;
					viewer = created;
				} catch {
					failed = true;
				}
			})
			.catch(() => {
				if (!disposed) failed = true;
			});
		return () => {
			disposed = true;
			node.removeEventListener('webglcontextlost', lost);
			if (viewer === created) viewer = null;
			created?.dispose();
		};
	});
	$effect(() => {
		const current = viewer,
			url = skinUrl;
		if (!current) return;
		let stale = false;
		Promise.resolve(url ? current.loadSkin(url, { model }) : current.loadSkin(null))
			.then(() => {
				if (!stale) current.render();
			})
			.catch((error) => {
				if (!stale) {
					failed = true;
					onSkinError?.(error);
				}
			});
		return () => {
			stale = true;
		};
	});
	$effect(() => {
		const current = viewer,
			url = capeUrl;
		if (!current) return;
		let stale = false;
		Promise.resolve(url ? current.loadCape(url) : current.loadCape(null))
			.then(() => {
				if (!stale) current.render();
			})
			.catch((error) => {
				if (!stale) onCapeError?.(error);
			});
		return () => {
			stale = true;
		};
	});
	$effect(() => {
		const current = viewer;
		if (!current) return;
		const animate = visible && effects.current.animateViewer;
		void backView;
		current.renderPaused = true;
		current.autoRotate = false;
		current.pixelRatio = pixelRatio();
		current.zoom = zoom;
		const full = effects.current.cinematic,
			fps = full ? 60 : 30;
		current.animation = null;
		untrack(() => {
			character.step(0, false, false, false);
			applyPose(current);
			current.render();
		});
		const resize = () => {
			const ratio = pixelRatio();
			if (current.pixelRatio !== ratio) {
				current.pixelRatio = ratio;
				current.render();
			}
		};
		window.addEventListener('resize', resize);
		const stop = animate
			? subscribeFrame((delta) => {
					character.step(delta, true, current.playerObject.cape.visible, full);
					applyPose(current);
					current.render();
				}, fps)
			: undefined;
		return () => {
			stop?.();
			window.removeEventListener('resize', resize);
		};
	});
	$effect(() => {
		const kind = priority !== 'hero' || scenes.global.reactive ? reaction.kind : 'idle';
		void reaction.sequence;
		character.setEvent(launching || kind === 'launch' ? 'launch' : working ? 'prepare' : kind);
	});
	function applyPose(current: SkinViewer) {
		applyCharacterPose(current, character);
		current.playerWrapper.rotation.y += backView
			? Math.PI + 0.19
			: priority === 'hero'
				? -0.14
				: -0.22;
	}
	function look(e: PointerEvent) {
		if (!interactive) return;
		if (dragPointer === e.pointerId) {
			character.yaw += (e.clientX - dragX) * 0.012;
			dragX = e.clientX;
			dragged ||= Math.abs(e.clientX - dragStartX) > 4;
		} else if (effects.current.animateViewer && e.currentTarget instanceof HTMLElement) {
			const rect = e.currentTarget.getBoundingClientRect();
			character.look(
				(e.clientX - rect.left) / rect.width - 0.5,
				(e.clientY - rect.top) / rect.height - 0.5
			);
		}
		if (dragPointer === e.pointerId) draw();
	}
	function pointerDown(e: PointerEvent) {
		if (!interactive || e.button !== 0) return;
		dragPointer = e.pointerId;
		dragX = dragStartX = e.clientX;
		dragged = false;
		character.dragging = true;
		(e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
	}
	function pointerUp(e: PointerEvent) {
		if (dragPointer !== e.pointerId) return;
		dragPointer = null;
		character.dragging = false;
	}
	function greet() {
		if (effects.current.animateViewer) character.greet();
	}
	function resetView() {
		character.resetView();
		draw();
	}
	function key(e: KeyboardEvent) {
		if (e.key === 'Enter' || e.key === ' ') {
			e.preventDefault();
			greet();
		} else if (e.key === 'ArrowLeft' || e.key === 'ArrowRight') {
			e.preventDefault();
			character.yaw += e.key === 'ArrowLeft' ? -0.2 : 0.2;
			draw();
		} else if (e.key === 'Home') {
			e.preventDefault();
			resetView();
		}
	}
	function draw() {
		if (viewer?.renderPaused && !effects.current.animateViewer) {
			applyPose(viewer);
			viewer.render();
		}
	}
</script>

<div class="skin-view" bind:this={container} style:width={`${width}px`}>
	{#if enabled}<canvas
			bind:this={canvas}
			role={interactive ? 'button' : 'img'}
			tabindex={interactive ? 0 : -1}
			aria-label={interactive
				? tr(
						'Personaje 3D: Enter para saludar, flechas para girar, Inicio para vista frontal',
						'3D character: Enter to wave, arrows to turn, Home for front view'
					)
				: tr('Personaje 3D', '3D character')}
			onpointermove={look}
			onpointerdown={pointerDown}
			onpointerup={pointerUp}
			onpointercancel={pointerUp}
			onclick={(event) => {
				if (interactive && (event.detail === 0 || !dragged)) greet();
			}}
			onlostpointercapture={() => {
				dragPointer = null;
				character.dragging = false;
			}}
			onpointerenter={() => {
				if (interactive && effects.current.animateViewer) character.hover();
			}}
			onpointerleave={() => character.releaseLook()}
			onkeydown={(e) => {
				if (interactive) key(e);
			}}
			style:height={`${height}px`}
		></canvas>
	{:else}<div
			class="static-view"
			class:breathing={visible && effects.current.animateViewer}
			style:height={`${height}px`}
			role="img"
			aria-label={skinUrl ? vr('skinStatic') : vr('noSkin')}
		>
			{#if skinUrl}<div
					class="pixel-person"
					class:slim={model === 'slim'}
					class:legacy={legacySkin}
					style={`--skin:url("${skinUrl}")`}
				>
					<span class="head"></span><span class="head outer"></span>
					<span class="body"></span><span class="body outer"></span>
					<span class="arm left"></span><span class="arm left outer"></span>
					<span class="arm right"></span><span class="arm right outer"></span>
					<span class="leg left"></span><span class="leg left outer"></span>
					<span class="leg right"></span><span class="leg right outer"></span>
				</div>{:else}<UserRound size={64} strokeWidth={1} />{/if}
		</div>{/if}
	{#if showControls && !effects.current.viewer && skinUrl}<button
			class="viewer-toggle"
			onclick={() => (manual = !manual)}
			><Box size={14} />{manual ? vr('disable3d') : vr('enable3d')}</button
		>{/if}
	{#if skinMissing}<p class="vr-muted">{vr('noSkin')}</p>{/if}
	{#if showControls && enabled && viewer}<div class="character-actions">
			<button
				type="button"
				class="vr-control"
				onclick={greet}
				disabled={!effects.current.animateViewer}
				title={tr('Saludar', 'Wave')}
				aria-label={tr('Saludar', 'Wave')}><Hand size={14} /></button
			>
			<span>{tr('Arrastra para girar', 'Drag to turn')}</span>
			<button
				type="button"
				class="vr-control"
				onclick={resetView}
				title={tr('Vista frontal', 'Front view')}
				aria-label={tr('Vista frontal', 'Front view')}><RotateCcw size={14} /></button
			>
		</div>{/if}
</div>

<style>
	.skin-view {
		display: flex;
		flex-direction: column;
		align-items: center;
		max-width: 100%;
	}
	.skin-view canvas {
		max-width: 100%;
		object-fit: contain;
		cursor: grab;
		touch-action: none;
	}
	.skin-view canvas:active {
		cursor: grabbing;
	}
	.skin-view canvas:focus-visible {
		outline: 2px solid var(--accent);
		outline-offset: -3px;
	}
	.character-actions {
		display: flex;
		align-items: center;
		justify-content: center;
		gap: 6px;
		width: 100%;
	}
	.character-actions span {
		font-size: 10px;
		color: var(--text-muted);
		text-align: center;
	}
	.character-actions button {
		min-width: 28px;
		min-height: 28px;
		padding: 4px;
	}
	.static-view {
		display: grid;
		place-items: center;
		width: 100%;
		color: var(--text-muted);
	}
	.viewer-toggle {
		display: flex;
		align-items: center;
		justify-content: center;
		gap: 7px;
		padding: 8px 10px;
		background: var(--surface-card);
		color: var(--text-primary);
		border: 1px solid var(--border);
		border-radius: var(--border-radius-sm);
		font-size: var(--text-caption);
	}
	.pixel-person {
		position: relative;
		width: 128px;
		height: 256px;
		image-rendering: pixelated;
	}
	.pixel-person span {
		position: absolute;
		background-image: var(--skin);
		background-size: 512px auto;
		image-rendering: pixelated;
	}
	.head {
		width: 64px;
		height: 64px;
		left: 32px;
		top: 0;
		background-position: -64px -64px;
	}
	.head.outer {
		background-position: -320px -64px;
	}
	.body {
		width: 64px;
		height: 96px;
		left: 32px;
		top: 64px;
		background-position: -160px -160px;
	}
	.body.outer {
		background-position: -160px -288px;
	}
	.arm {
		width: 32px;
		height: 96px;
		top: 64px;
		background-position: -352px -160px;
	}
	.arm.left {
		left: 0;
	}
	.arm.left.outer {
		background-position: -352px -288px;
	}
	.arm.right {
		right: 0;
		background-position: -288px -416px;
	}
	.arm.right.outer {
		background-position: -416px -416px;
	}
	.pixel-person.slim .arm.left {
		left: 8px;
	}
	.pixel-person.slim .arm.right {
		right: 8px;
	}
	.pixel-person.slim .arm {
		width: 24px;
	}
	.leg {
		width: 32px;
		height: 96px;
		top: 160px;
		background-position: -32px -160px;
	}
	.leg.left {
		left: 32px;
	}
	.leg.left.outer {
		background-position: -32px -288px;
	}
	.leg.right {
		left: 64px;
		background-position: -160px -416px;
	}
	.leg.right.outer {
		background-position: -32px -416px;
	}
	.legacy .body.outer,
	.legacy .arm.outer,
	.legacy .leg.outer {
		display: none;
	}
	.legacy .arm.right {
		background-position: -352px -160px;
		transform: scaleX(-1);
	}
	.legacy .leg.right {
		background-position: -32px -160px;
		transform: scaleX(-1);
	}
	.breathing .body {
		transform-origin: bottom;
		animation: ribcage 4.3s ease-in-out infinite;
	}
	.breathing .head {
		animation: inhale 4.3s ease-in-out infinite;
	}
	.breathing .arm {
		transform-origin: top;
		animation: inhale 4.3s 0.17s ease-in-out infinite;
	}
	@keyframes ribcage {
		0%,
		94%,
		100% {
			transform: scaleY(1);
		}
		39% {
			transform: scaleY(1.04);
		}
	}
	@keyframes inhale {
		0%,
		94%,
		100% {
			translate: 0 0;
		}
		39% {
			translate: 0 -4px;
		}
	}
</style>
