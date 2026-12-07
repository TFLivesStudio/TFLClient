import { createRoot } from 'react-dom/client';
import { Component, useState } from 'react';
import './frame.css';

const lang = new URLSearchParams(location.search).get('lang');
const spanish = (lang || navigator.language).startsWith('es');

function Unavailable({ webgpu }) {
	return (
		<p className="render-status" role="status">
			{webgpu
				? spanish
					? 'Este fondo requiere WebGPU.'
					: 'This background requires WebGPU.'
				: spanish
					? 'No se pudo inicializar el fondo.'
					: 'Could not start this background.'}
		</p>
	);
}

class RenderingBoundary extends Component {
	state = { failed: false };
	static getDerivedStateFromError() {
		return { failed: true };
	}
	render() {
		return this.state.failed ? <Unavailable webgpu={this.props.webgpu} /> : this.props.children;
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
	SoftAurora: { intro: false },
	Prism: { resolution: 1 },
	Threads: { enableMouseInteraction: true },
	MagicRings: { followMouse: true },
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

export function mountBackground(id, Background) {
	const webgpu = id === 'AeroShards' || id === 'ShapeWaves';
	function Scene() {
		const [failed, setFailed] = useState(false);
		if (failed) return <Unavailable webgpu={webgpu} />;
		return <Background {...presets[id]} onError={() => setFailed(true)} />;
	}
	createRoot(document.getElementById('background')).render(
		<RenderingBoundary webgpu={webgpu}>
			<Scene />
		</RenderingBoundary>
	);
}
