import { readdir, readFile } from 'node:fs/promises';
import { join } from 'node:path';
import assert from 'node:assert/strict';
const pkg = JSON.parse(await readFile('package.json', 'utf8'));
for (const name of Object.keys({ ...pkg.dependencies, ...pkg.devDependencies })) assert(!/svelte/i.test(name), 'Unexpected framework dependency: ' + name);
async function scan(dir) {
	for (const entry of await readdir(dir, { withFileTypes: true })) {
		const path = join(dir, entry.name);
		if (entry.isDirectory()) await scan(path);
		else {
			assert(!/\.svelte(?:\.|$)/i.test(path), 'Obsolete component: ' + path);
			if (/\.(?:tsx?|jsx?)$/.test(path)) {
				const source = await readFile(path, 'utf8');
				assert(!/(?:from\s*|import\s*\()\s*['"][^'"]*svelte[^'"]*['"]/i.test(source), 'Obsolete framework import: ' + path);
			}
		}
	}
}
await scan('src');
console.log('React-only source and dependency check passed.');
