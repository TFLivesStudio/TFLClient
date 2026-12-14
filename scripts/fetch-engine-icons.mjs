// Bundle original MCJars project icons. Source:
// https://github.com/mcjars/www/blob/main/backend/src/models/type.rs
import { mkdir, writeFile } from 'node:fs/promises';
const ids = [
	'vanilla',
	'paper',
	'purpur',
	'folia',
	'divinemc',
	'leaf',
	'mohist',
	'arclight',
	'fabric',
	'neoforge',
	'forge',
	'quilt'
];
await mkdir('static/engine-icons', { recursive: true });
await Promise.all(
	ids.map(async (id) => {
		try {
			const r = await fetch('https://s3.mcjars.app/icons/' + id + '.png', {
				signal: AbortSignal.timeout(15000)
			});
			if (!r.ok) throw new Error('HTTP ' + r.status);
			const bytes = new Uint8Array(await r.arrayBuffer());
			if (
				bytes.length > 2 * 1024 * 1024 ||
				bytes.length < 24 ||
				![137, 80, 78, 71, 13, 10, 26, 10].every((v, i) => bytes[i] === v)
			)
				throw new Error('Not a PNG');
			await writeFile('static/engine-icons/' + id + '.png', bytes);
			// PNG IHDR color types 4 and 6 carry an alpha channel; indexed/RGB
			// images may instead carry a tRNS chunk. Preserve the original artwork.
			const view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
			let transparency = bytes[25] === 4 || bytes[25] === 6;
			for (let p = 8; p + 12 <= bytes.length;) {
				const n = view.getUint32(p);
				if (n > bytes.length - p - 12) break;
				if (String.fromCharCode(...bytes.subarray(p + 4, p + 8)) === 'tRNS') transparency = true;
				p += n + 12;
			}
			console.log(
				'Engine icon ' +
					id +
					': ' +
					(transparency ? 'alpha-capable PNG' : 'opaque PNG (original artwork preserved)')
			);
		} catch (e) {
			console.warn('Engine icon ' + id + ' unavailable; runtime HTTPS fallback: ' + e.message);
		}
	})
);
