import { useEffect, useRef } from 'react';

/** Standalone CPU renderer for artwork whose upstream shader requires WebGPU. */
export function SoftwarePreview({ id }) {
	const canvas = useRef(null);
	useEffect(() => {
		const element = canvas.current;
		const context = element.getContext('2d');
		let job;
		const start = performance.now();
		const paint = (now) => {
			const { clientWidth: width, clientHeight: height } = element;
			if (element.width !== width || element.height !== height) {
				element.width = width;
				element.height = height;
			}
			const t = (now - start) / 1000;
			const background = context.createRadialGradient(
				width * 0.49,
				height * 0.52,
				0,
				width * 0.5,
				height * 0.52,
				width * 0.64
			);
			background.addColorStop(0, id === 'AeroShards' ? '#242246' : '#1d2543');
			background.addColorStop(1, '#0b101b');
			context.fillStyle = background;
			context.fillRect(0, 0, width, height);
			if (id === 'AeroShards') shards(context, width, height, t);
			else shapeWaves(context, width, height, t);
			job = requestAnimationFrame(paint);
		};
		job = requestAnimationFrame(paint);
		return () => cancelAnimationFrame(job);
	}, [id]);
	return <canvas ref={canvas} />;
}

function shards(context, width, height, t) {
	const unit = Math.min(width, height);
	for (let i = 0; i < 230; i++) {
		const phase = i * 2.39996 + t * 0.19;
		const depth = (i * 0.1271) % 1;
		const radius = 0.12 + depth * 0.57;
		const x = width * 0.5 + Math.cos(phase) * unit * radius * 1.7;
		const y = height * 0.51 + Math.sin(phase * 1.08 + t * 0.21) * unit * radius * 0.75;
		const size = ((1.8 + 9 * depth) * unit) / 450;
		context.save();
		context.translate(x, y);
		context.rotate(phase + Math.sin(t * 1.1 + i));
		context.beginPath();
		context.moveTo(-size, -size * 0.28);
		context.lineTo(size * 1.3, -size * 0.45);
		context.lineTo(size * 0.42, size * 0.63);
		context.closePath();
		context.fillStyle = `hsla(${232 + (i % 58)}, 73%, ${47 + (i % 29)}%, ${0.24 + depth * 0.47})`;
		context.fill();
		context.strokeStyle = '#bbbdff4f';
		context.lineWidth = 0.6;
		context.stroke();
		context.restore();
	}
}

function shapeWaves(context, width, height, t) {
	const cell = Math.max(7, height / 52);
	for (let y = cell / 2; y < height; y += cell) {
		for (let x = cell / 2; x < width; x += cell) {
			const wave = Math.sin((x / width) * 10 + (y / height) * 6 - t * 1.5) * 0.5 + 0.5;
			const heightFade = Math.sin((y / height) * Math.PI);
			const size = Math.max(0.7, cell * (0.12 + wave * 0.35) * heightFade);
			context.fillStyle = `hsla(${224 + wave * 44}, 72%, ${51 + wave * 29}%, ${0.2 + 0.64 * wave * heightFade})`;
			context.beginPath();
			if ((Math.round(x / cell) + Math.round(y / cell)) % 3 === 0) {
				context.moveTo(x, y - size);
				context.lineTo(x + size, y);
				context.lineTo(x, y + size);
				context.lineTo(x - size, y);
			} else context.arc(x, y, size * 0.74, 0, Math.PI * 2);
			context.fill();
		}
	}
}
