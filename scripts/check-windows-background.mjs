const port = process.argv[2] || '9339';
const deadline = Date.now() + 25_000;

let target;
while (!target && Date.now() < deadline) {
	try {
		const targets = await (await fetch(`http://127.0.0.1:${port}/json/list`)).json();
		target = targets.find(({ type, url }) => type === 'page' && /tauri\.localhost/.test(url));
	} catch {
		// WebView2 may still be starting.
	}
	if (!target) await new Promise((resolve) => setTimeout(resolve, 500));
}
if (!target) throw new Error('The packaged WebView2 was not available over localhost CDP.');

const socket = new WebSocket(target.webSocketDebuggerUrl);
try {
	const result = await new Promise((resolve, reject) => {
		const timeout = setTimeout(
			() => reject(new Error('WebView2 playback probe timed out.')),
			25_000
		);
		socket.addEventListener('open', () => {
			socket.send(
				JSON.stringify({
					id: 1,
					method: 'Runtime.evaluate',
					params: { expression: `(${probe.toString()})()`, awaitPromise: true, returnByValue: true }
				})
			);
		});
		socket.addEventListener('error', () => reject(new Error('WebView2 CDP socket error.')));
		socket.addEventListener('message', ({ data }) => {
			const message = JSON.parse(data);
			if (message.id !== 1) return;
			clearTimeout(timeout);
			const value = message.result?.result?.value;
			if (value) resolve(value);
			else reject(new Error(JSON.stringify(message.result?.exceptionDetails ?? message.error)));
		});
	});
	if (result.width !== 960 || result.height !== 540 || result.time < 0.3)
		throw new Error(
			`Background did not play at the expected resolution: ${JSON.stringify(result)}`
		);
	console.log(
		`Packaged WebView2 played ${result.width}×${result.height} WebM without WebGL (${result.time.toFixed(2)}s).`
	);
} finally {
	socket.close();
}

async function probe() {
	const video = document.createElement('video');
	video.muted = true;
	video.playsInline = true;
	video.style.cssText = 'position:fixed;inset:0;width:100%;height:100%';
	const response = await fetch('/background-loops/SoftAurora.webm');
	if (!response.ok) throw new Error('Embedded clip could not be loaded.');
	const src = URL.createObjectURL(new Blob([await response.arrayBuffer()], { type: 'video/webm' }));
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
