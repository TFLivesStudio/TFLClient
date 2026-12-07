import { execFileSync } from 'node:child_process';
import { cpSync, existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import catalog from '../src/react/backgrounds/catalog.json' with { type: 'json' };

const revision = '5427a690fb5f489113f83cbfbde0f29e7f345e0c';
const upstream = 'https://github.com/DavidHDev/react-bits.git';
const cache = resolve('.react-bits-cache');
const source = resolve(cache, 'upstream');
const work = resolve(cache, 'renderer');
const out = resolve('static/react-bits');
const templates = resolve('extensions/react-bits');
const git = (cwd, args) =>
	execFileSync('git', args, { cwd, stdio: ['ignore', 'pipe', 'inherit'] })
		.toString()
		.trim();

mkdirSync(cache, { recursive: true });
if (!existsSync(source)) {
	mkdirSync(source);
	git(source, ['init']);
	git(source, ['remote', 'add', 'origin', upstream]);
}
if (!existsSync(resolve(source, 'LICENSE.md')) || git(source, ['rev-parse', 'HEAD']) !== revision) {
	git(source, ['fetch', '--depth=1', 'origin', revision]);
	git(source, ['checkout', '--detach', 'FETCH_HEAD']);
}
if (git(source, ['rev-parse', 'HEAD']) !== revision)
	throw new Error('Unexpected React Bits revision');

rmSync(work, { recursive: true, force: true });
mkdirSync(work);
for (const file of ['frame.jsx', 'frame.css'])
	cpSync(resolve(templates, file), resolve(work, file));
const backgroundSource = resolve(source, 'src/content/Backgrounds');
cpSync(backgroundSource, resolve(work, 'backgrounds'), { recursive: true });
// Use the window's backing resolution for the final canvas. Keep the original
// shaders, artwork, and any intermediate simulation/post-processing buffers.
function useNativeCanvas(source) {
	const pixelRatio = '(window.devicePixelRatio || 1)';
	return source
		.replace(
			/Math\.min\(\s*window\.devicePixelRatio \|\| 1,\s*s\.maxRatio,\s*(?:sampling,\s*)?Math\.sqrt\(PIXEL_BUDGET \/ \(cssWidth \* cssHeight\)\)\s*\)/g,
			pixelRatio
		)
		.replace(
			/Math\.min\(window\.devicePixelRatio \|\| 1, 2, Math\.sqrt\(PIXEL_BUDGET \/ \(width \* height\)\)\)/g,
			pixelRatio
		)
		.replace(
			/longest > MAX_RENDER_DIM \? \(base(Dpr)? \* MAX_RENDER_DIM\) \/ longest : base(?:Dpr)?/g,
			'base$1'
		)
		.replace(
			/Math\.min\((?:s\.dpr \|\| |(?:settingsRef\.current\.dpr|s\.dpr) \?\? )?window\.devicePixelRatio (?:\|\||\?\?) 1, (?:2|MAX_DPR|s\.dpr|s\.maxRatio|settingsRef\.current\.dpr)\)/g,
			pixelRatio
		)
		.replace('clamp(0.35 + 0.04 * s.noiseFrequency * s.scale, 0.5, 1)', pixelRatio)
		.replace(
			'Math.max(s.pixelSize > 0 ? Math.round(s.pixelSize * dpr) : 1, budget, 1)',
			'Math.max(s.pixelSize > 0 ? Math.round(s.pixelSize * dpr) : 1, 1)'
		)
		.replace(
			'new Renderer({ alpha: true, premultipliedAlpha: false })',
			`new Renderer({ dpr: ${pixelRatio}, alpha: true, premultipliedAlpha: false })`
		);
}

const entrypoints = catalog.map(({ id }) => {
	const component = resolve(work, 'backgrounds', id, id + '.jsx');
	writeFileSync(component, useNativeCanvas(readFileSync(component, 'utf8')));
	const entry = resolve(work, id + '.jsx');
	writeFileSync(
		entry,
		`import Background from './backgrounds/${id}/${id}.jsx';
import { mountBackground } from './frame.jsx';
mountBackground(${JSON.stringify(id)}, Background);
`
	);
	return entry;
});

rmSync(out, { recursive: true, force: true });
mkdirSync(out, { recursive: true });
const result = await Bun.build({
	entrypoints,
	naming: '[name].[ext]',
	outdir: out,
	target: 'browser',
	format: 'iife',
	minify: true,
	define: { 'process.env.NODE_ENV': '"production"' }
});
if (!result.success) throw new AggregateError(result.logs, 'React Bits renderer build failed');
const template = readFileSync(resolve(templates, 'index.html'), 'utf8');
for (const { id } of catalog)
	writeFileSync(resolve(out, id + '.html'), template.replaceAll('frame.', id + '.'));
cpSync(resolve(source, 'LICENSE.md'), resolve(out, 'LICENSE-react-bits.md'));
for (const [dependency, file] of [
	['react', 'LICENSE'],
	['react-dom', 'LICENSE'],
	['ogl', 'LICENSE'],
	['three', 'LICENSE'],
	['vgpu', 'LICENSE']
]) {
	const path = resolve('node_modules', dependency, file);
	if (existsSync(path))
		writeFileSync(resolve(out, `LICENSE-${dependency}.txt`), readFileSync(path));
}
console.log(`React Bits background renderer built with ${catalog.length} backgrounds.`);
