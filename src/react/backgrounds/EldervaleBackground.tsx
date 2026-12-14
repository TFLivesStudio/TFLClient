import { useEffect, useRef } from 'react';
import { mountEldervale } from './scene.js';

/** Fixed, self-contained 80-second day/night background. Parent must be positioned. */
export default function EldervaleBackground({ active = true }: { active?: boolean }) {
	const canvas = useRef<HTMLCanvasElement>(null);
	const visible = useRef(active);
	visible.current = active;
	useEffect(() => {
		const element = canvas.current;
		if (element) return mountEldervale(element, () => visible.current);
	}, []);
	return (
		<canvas
			ref={canvas}
			aria-hidden="true"
			style={{
				position: 'absolute',
				inset: 0,
				width: '100%',
				height: '100%',
				display: 'block',
				pointerEvents: 'none',
				imageRendering: 'pixelated',
				objectFit: 'cover'
			}}
		/>
	);
}
