// Size the actual drawing buffer, not a CSS-scaled preview.
export function characterSurface(
	baseWidth: number,
	baseHeight: number,
	availableWidth: number,
	availableHeight: number,
	dpr: number
) {
	const scale = Math.max(
		0.25,
		Math.min(availableWidth / baseWidth, availableHeight / baseHeight, 2.6)
	);
	const width = Math.max(1, Math.round(baseWidth * scale)),
		height = Math.max(1, Math.round(baseHeight * scale));
	// At least 2x sampling on a 1x screen when possible, with a bounded GPU budget.
	const ratio = Math.max(
		1,
		Math.min(3, Math.max(2, dpr * 1.5), Math.sqrt(2100000 / (width * height)))
	);
	return { width, height, ratio };
}
