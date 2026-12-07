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
for (const file of ['frame.jsx', 'frame.css', 'software-preview.jsx'])
	cpSync(resolve(templates, file), resolve(work, file));
const imports = catalog.map(({ id }) => `${id}: () => import('./backgrounds/${id}/${id}.jsx')`);
const backgroundSource = resolve(source, 'src/content/Backgrounds');
cpSync(backgroundSource, resolve(work, 'backgrounds'), { recursive: true });
writeFileSync(
	resolve(work, 'registry.js'),
	`export const backgrounds = {\n${imports.join(',\n')}\n};\n`
);

mkdirSync(out, { recursive: true });
const result = await Bun.build({
	entrypoints: [resolve(work, 'frame.jsx')],
	outdir: out,
	target: 'browser',
	format: 'iife',
	minify: true,
	define: { 'process.env.NODE_ENV': '"production"' }
});
if (!result.success) throw new AggregateError(result.logs, 'React Bits renderer build failed');
cpSync(resolve(templates, 'index.html'), resolve(out, 'index.html'));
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
