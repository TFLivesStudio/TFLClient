import { createRoot } from 'react-dom/client';
import { Component, lazy, Suspense } from 'react';
import { backgrounds } from './registry.js';
import './frame.css';
import { SoftwarePreview } from './software-preview.jsx';

const id = new URLSearchParams(location.hash.slice(1)).get('background');
const loader = Object.hasOwn(backgrounds, id) ? backgrounds[id] : null;
const needsGpu = id === 'AeroShards' || id === 'ShapeWaves';

class RenderingBoundary extends Component {
	state = { failed: false };
	static getDerivedStateFromError() {
		return { failed: true };
	}
	render() {
		return this.state.failed ? null : this.props.children;
	}
}

const images = [
	'pack-mountain-vista.jpg',
	'pack-copper-age.jpg',
	'pack-wilderness-bound.jpg',
	'pack-chase-skies.jpg',
	'pack-bee-sky.jpg',
	'pack-forest-adventure.jpg',
	'pack-chaos-cubed.jpg'
].map((name) => '/wallpapers/' + name);

const presets = {
	Heatwave: { intro: false, source: 'center', fill: 0.53 },
	FluxLines: { intro: false, colors: ['#3653a9', '#9781f5', '#6ee7ff'] },
	ShapeWaves: { intro: false, color: '#8776ea', brightness: 0.8 },
	AeroShards: { intro: false, count: 650 },
	MicroSlats: { intro: false, color: '#a57aff', backgroundColor: '#101622' },
	MoltenMetal: { intro: false },
	LightTunnel: { intro: false, cableColor: '#79acff', pulseColor: '#dad9ff', tunnelOpacity: 0.2 },
	Ferrofluid: { intro: false, colors: ['#8947cd', '#d188ff', '#48bbf0'] },
	LineWaves: { intro: false, color1: '#87bdff', color2: '#b192f8', color3: '#9ff6df' },
	Radar: { intro: false },
	Particles: { particleColors: ['#95aaff', '#e2a6ff', '#8ce1fc'], particleBaseSize: 140 },
	PixelSnow: { intro: false },
	Dither: { intro: false, waveColor: [0.31, 0.51, 0.85], backgroundColor: [0.03, 0.05, 0.09] },
	FaultyTerminal: { pageLoadAnimation: false, tint: '#75e3c9' },
	RippleGrid: { intro: false },
	WebThreads: { intro: false, glow: 0.08, brightness: 0.8 },
	Waves: { intro: false, lineColor: '#728dde', accentColor: '#bca8ff' },
	DotGrid: { baseColor: '#365075', activeColor: '#add7ff' },
	GridDistortion: { imageSrc: images[0] },
	GridMotion: { items: Array.from({ length: 28 }, (_, index) => images[index % images.length]) }
};

const captureFallback = new URLSearchParams(location.search).get('software') === '1';
if (loader && needsGpu && (captureFallback || !navigator.gpu)) {
	createRoot(document.getElementById('background')).render(<SoftwarePreview id={id} />);
} else if (loader) {
	const Background = lazy(loader);
	createRoot(document.getElementById('background')).render(
		<RenderingBoundary>
			<Suspense fallback={null}>
				<Background {...presets[id]} />
			</Suspense>
		</RenderingBoundary>
	);
}
