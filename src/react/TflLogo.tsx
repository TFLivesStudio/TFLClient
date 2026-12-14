export function TflLogo({ width = 28, height = 28 }: { width?: number; height?: number }) {
	return (
		<svg
			viewBox="0 0 64 64"
			width={width}
			height={height}
			aria-hidden="true"
			xmlns="http://www.w3.org/2000/svg"
		>
			{[
				[18.5, 32],
				[45.5, 32],
				[32, 18.5],
				[32, 45.5]
			].map(([x, y]) => (
				<rect
					key={x + ':' + y}
					x={x - 7.8}
					y={y - 7.8}
					width={15.6}
					height={15.6}
					rx={2}
					fill="currentColor"
					transform={`rotate(45 ${x} ${y})`}
				/>
			))}
		</svg>
	);
}
