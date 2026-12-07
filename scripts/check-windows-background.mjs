import { spawn } from 'node:child_process';
import { mkdtemp, rm } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';

const edge = process.argv[2];
if (!edge) throw new Error('Pass the path to Microsoft Edge.');
const profile = await mkdtemp(join(tmpdir(), 'tfl-media-'));
const completion = Promise.withResolvers();
const token = crypto.randomUUID();
const policy = "default-src 'none'; script-src 'self'; connect-src 'self'; media-src blob:";
const server = Bun.serve({
	hostname: '127.0.0.1',
	port: 0,
	async fetch(request) {
		const { pathname, searchParams } = new URL(request.url);
		if (pathname === '/') {
			return new Response(
				`<!doctype html><title>TFL media smoke</title><body><script defer src="/probe.js?token=${token}"></script></body>`,
				{ headers: { 'Content-Type': 'text/html', 'Content-Security-Policy': policy } }
			);
		}
		if (pathname === '/probe.js' && searchParams.get('token') === token)
			return new Response(`(${probe.toString()})(${JSON.stringify(token)})`, {
				headers: { 'Content-Type': 'text/javascript' }
			});
		if (pathname === '/background.webm')
			return new Response(Bun.file('static/background-loops/SoftAurora.webm'));
		if (
			pathname === '/result' &&
			request.method === 'POST' &&
			searchParams.get('token') === token
		) {
			completion.resolve(await request.json());
			return new Response(null, { status: 204 });
		}
		return new Response('Not found', { status: 404 });
	}
});
const browser = spawn(
	edge,
	[
		'--headless',
		'--no-first-run',
		'--no-proxy-server',
		'--disable-gpu',
		'--disable-webgl',
		`--user-data-dir=${profile}`,
		`http://127.0.0.1:${server.port}/`
	],
	{ stdio: 'ignore' }
);
browser.on('error', completion.reject);
const timeout = setTimeout(
	() => completion.reject(new Error('Edge playback probe timed out.')),
	40_000
);
try {
	const result = await completion.promise;
	if (result.error) throw new Error(result.error);
	if (result.width !== 960 || result.height !== 540 || result.time < 0.3)
		throw new Error(
			`Background did not play at the expected resolution: ${JSON.stringify(result)}`
		);
	console.log(
		`Windows Edge played ${result.width}×${result.height} WebM without GPU or WebGL (${result.time.toFixed(2)}s).`
	);
} finally {
	clearTimeout(timeout);
	browser.kill();
	server.stop(true);
	await rm(profile, { recursive: true, force: true }).catch(() => {});
}

async function probe(token) {
	let result;
	try {
		const response = await fetch('/background.webm');
		if (!response.ok) throw new Error('Bundled clip could not be loaded.');
		const src = URL.createObjectURL(
			new Blob([await response.arrayBuffer()], { type: 'video/webm' })
		);
		const video = document.createElement('video');
		video.muted = true;
		video.playsInline = true;
		video.src = src;
		document.body.append(video);
		try {
			await video.play();
			await new Promise((resolve) => setTimeout(resolve, 800));
			result = { width: video.videoWidth, height: video.videoHeight, time: video.currentTime };
		} finally {
			video.remove();
			URL.revokeObjectURL(src);
		}
	} catch (error) {
		result = { error: String(error) };
	}
	await fetch('/result?token=' + token, {
		method: 'POST',
		headers: { 'Content-Type': 'application/json' },
		body: JSON.stringify(result)
	});
}
