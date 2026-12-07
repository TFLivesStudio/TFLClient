import { spawn } from 'node:child_process';
import { mkdtemp, rm } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';

const edge = process.argv[2];
if (!edge) throw new Error('Pass the path to Microsoft Edge.');
const profile = await mkdtemp(join(tmpdir(), 'tfl-media-'));
const port = 9339;
const server = Bun.serve({
	hostname: '127.0.0.1',
	port: 0,
	fetch(request) {
		const { pathname } = new URL(request.url);
		if (pathname === '/')
			return new Response('<!doctype html><title>TFL media smoke</title>', {
				headers: {
					'Content-Type': 'text/html',
					'Content-Security-Policy': "default-src 'self'; media-src blob:"
				}
			});
		if (pathname === '/background-loops/SoftAurora.webm')
			return new Response(Bun.file('build/background-loops/SoftAurora.webm'));
		return new Response('Not found', { status: 404 });
	}
});
const url = `http://127.0.0.1:${server.port}/`;
const browser = spawn(
	edge,
	[
		'--headless',
		'--no-first-run',
		'--disable-gpu',
		'--disable-webgl',
		`--remote-debugging-port=${port}`,
		`--user-data-dir=${profile}`,
		url
	],
	{ stdio: 'ignore' }
);
let socket;
try {
	const target = await getTarget();
	socket = new WebSocket(target.webSocketDebuggerUrl);
	const result = await new Promise((resolve, reject) => {
		const timeout = setTimeout(
			() => reject(new Error('Windows Edge playback probe timed out.')),
			25_000
		);
		socket.addEventListener('open', () =>
			socket.send(
				JSON.stringify({
					id: 1,
					method: 'Runtime.evaluate',
					params: { expression: `(${probe.toString()})()`, awaitPromise: true, returnByValue: true }
				})
			)
		);
		socket.addEventListener('error', () => reject(new Error('Edge CDP socket error.')));
		socket.addEventListener('message', ({ data }) => {
			const message = JSON.parse(data);
			if (message.id !== 1) return;
			clearTimeout(timeout);
			const error =
				message.result?.exceptionDetails?.exception?.description ?? message.error?.message;
			if (error) reject(new Error(error));
			else resolve(message.result?.result?.value);
		});
	});
	if (result?.width !== 960 || result.height !== 540 || result.time < 0.3)
		throw new Error(
			`Background did not play at the expected resolution: ${JSON.stringify(result)}`
		);
	console.log(
		`Windows Edge played ${result.width}×${result.height} WebM without GPU or WebGL (${result.time.toFixed(2)}s).`
	);
} finally {
	socket?.close();
	browser.kill();
	server.stop(true);
	await rm(profile, { recursive: true, force: true }).catch(() => {});
}

async function getTarget() {
	const deadline = Date.now() + 25_000;
	while (Date.now() < deadline) {
		try {
			const targets = await (await fetch(`http://127.0.0.1:${port}/json/list`)).json();
			const target = targets.find((entry) => entry.type === 'page' && entry.url === url);
			if (target) return target;
		} catch {
			// Edge may still be starting.
		}
		await new Promise((resolve) => setTimeout(resolve, 500));
	}
	throw new Error('The isolated Edge page was not available over localhost CDP.');
}

async function probe() {
	const response = await fetch('/background-loops/SoftAurora.webm');
	if (!response.ok) throw new Error('Bundled clip could not be loaded.');
	const src = URL.createObjectURL(new Blob([await response.arrayBuffer()], { type: 'video/webm' }));
	const video = document.createElement('video');
	video.muted = true;
	video.playsInline = true;
	video.src = src;
	document.body.append(video);
	try {
		await video.play();
		await new Promise((resolve) => setTimeout(resolve, 800));
		return { width: video.videoWidth, height: video.videoHeight, time: video.currentTime };
	} finally {
		video.remove();
		URL.revokeObjectURL(src);
	}
}
