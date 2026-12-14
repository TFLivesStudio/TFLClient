import { useEffect, useRef } from 'react';
import { fallbackSkin, characterTexture } from '$lib/visual/offlineSkin';
import type { MinecraftUser } from '$lib/types/types';
import { useCharacter } from './useCharacter';

function ctxClear(canvas: HTMLCanvasElement) {
	canvas.getContext('2d')?.clearRect(0, 0, canvas.width, canvas.height);
}

// Static three-quarter portrait. One draw per texture change, no extra WebGL context.
function paint(canvas: HTMLCanvasElement, image: HTMLImageElement, slim: boolean) {
	const context = canvas.getContext('2d');
	if (!context) return;
	const ctx: CanvasRenderingContext2D = context;
	ctx.clearRect(0, 0, canvas.width, canvas.height);
	ctx.imageSmoothingEnabled = false;
	// The full body spans ~20 × 36 model units. Fit it without cropping feet,
	// then downsample the dense raster at display size.
	const density = Math.min(canvas.width / 21, canvas.height / 37);
	const originX = (canvas.width - 21 * density) / 2 + 0.5 * density;
	const originY = (canvas.height - 37 * density) / 2 + 1 * density;
	const scale = image.naturalWidth / 64;
	const legacy = image.naturalWidth === image.naturalHeight * 2;
	function box(
		x: number,
		y: number,
		w: number,
		h: number,
		d: number,
		u: number,
		v: number,
		overlayU: number,
		overlayV: number
	) {
		function face(
			sx: number,
			sy: number,
			sw: number,
			sh: number,
			a: number,
			b: number,
			c: number,
			e: number,
			tx: number,
			ty: number,
			shade: number
		) {
			ctx!.setTransform(
				a * density,
				b * density,
				c * density,
				e * density,
				originX + tx * density,
				originY + ty * density
			);
			const patch = (ox: number, oy: number) =>
				ctx!.drawImage(
					image,
					(ox + sx) * scale,
					(oy + sy) * scale,
					sw * scale,
					sh * scale,
					0,
					0,
					sw,
					sh
				);
			patch(u, v);
			if (!legacy || v === 0) patch(overlayU, overlayV);
			if (shade) {
				ctx!.fillStyle =
					shade > 0 ? 'rgba(12,19,41,' + shade + ')' : 'rgba(255,246,225,' + -shade + ')';
				ctx!.fillRect(0, 0, sw, sh);
			}
		}
		face(d, 0, w, d, 1, -0.09, -0.42, 0.28, x + 0.42 * d, y - 0.28 * d, -0.075);
		face(d + w, d, d, h, 0.42, -0.28, 0, 1, x + w, y - 0.09 * w, 0.25);
		face(d, d, w, h, 1, -0.09, 0, 1, x, y, 0);
		// A narrow contact gradient under the head/arms makes the tiny portrait legible.
		if (v !== 0) {
			const shadow = ctx.createLinearGradient(0, 0, 0, Math.min(3, h));
			shadow.addColorStop(0, '#111a3540');
			shadow.addColorStop(1, '#111a3500');
			ctx.fillStyle = shadow;
			ctx.fillRect(0, 0, w, Math.min(3, h));
		}
	}
	const arm = slim ? 3 : 4;
	box(5, 23, 4, 12, 4, 0, 16, 0, 32);
	box(9, 22.64, 4, 12, 4, legacy ? 0 : 16, legacy ? 16 : 48, 0, 48);
	box(5 - arm, 11 + 0.09 * arm, arm, 12, 4, 40, 16, 40, 32);
	box(5, 11, 8, 12, 4, 16, 16, 16, 32);
	box(13, 10.28, arm, 12, 4, legacy ? 40 : 32, legacy ? 16 : 48, 48, 48);
	box(4, 3, 8, 8, 8, 0, 0, 32, 0);
	ctx.resetTransform();
}

export function PlayerPortrait({ account }: { account: MinecraftUser }) {
	const ref = useRef<HTMLCanvasElement>(null);
	const profile = useCharacter(account);
	const skin = profile?.skins.find((s) => s.state === 'ACTIVE');
	useEffect(() => {
		const canvas = ref.current;
		if (!canvas) return;
		const fallback = fallbackSkin(account.username);
		let alive = true;
		ctxClear(canvas);
		if (!skin?.url) return;
		const image = characterTexture(skin.url);
		void image
			.decode()
			.then(() => {
				if (alive) paint(canvas, image, skin.variant === 'SLIM');
			})
			.catch(async () => {
				const local = characterTexture(fallback.url);
				try {
					await local.decode();
					if (alive) paint(canvas, local, fallback.model === 'slim');
				} catch {
					/* keep empty */
				}
			});
		return () => {
			alive = false;
		};
	}, [account.username, skin?.url, skin?.variant]);
	return (
		<canvas className="player-portrait" ref={ref} width={240} height={348} aria-hidden="true" />
	);
}
