// Real packaged Tauri/WebView2 process, no mocked IPC.
// The Windows workflow enables a loopback CDP endpoint ONLY in the isolated smoke-test process.
import assert from 'node:assert/strict';
import { mkdir, writeFile } from 'node:fs/promises';
const out = 'artifacts/native-motion';
await mkdir(out, { recursive: true });
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
async function wait(check, label, timeout = 60000) {
	const end = Date.now() + timeout;
	let last;
	while (Date.now() < end) {
		try {
			const result = await check();
			if (result) return result;
		} catch (e) {
			last = e;
		}
		await sleep(300);
	}
	throw Error(label + (last ? ' · ' + last : ''));
}
let target;
try {
	target = await wait(async () => {
		const r = await fetch('http://127.0.0.1:9222/json/list');
		const targets = await r.json();
		return targets.find(
			(t) =>
				t.type === 'page' &&
				/tauri\.localhost|tauri:\/\/localhost/.test(t.url) &&
				t.webSocketDebuggerUrl
		);
	}, 'No packaged WebView2 target');
} catch (error) {
	const result = { status: 'inconclusive', reason: String(error), stage: 'cdp-discovery' };
	await writeFile(out + '/native-status.json', JSON.stringify(result, null, 2));
	console.warn(JSON.stringify(result));
	process.exit(77);
}
const socket = new WebSocket(target.webSocketDebuggerUrl);
await new Promise((resolve, reject) => {
	socket.addEventListener('open', resolve, { once: true });
	socket.addEventListener('error', reject, { once: true });
});
let id = 0;
const pending = new Map();
socket.addEventListener('message', (e) => {
	const msg = JSON.parse(e.data);
	const p = pending.get(msg.id);
	if (!p) return;
	pending.delete(msg.id);
	clearTimeout(p.timer);
	if (msg.error) p.reject(Error(msg.error.message));
	else p.resolve(msg.result);
});
function send(method, params = {}) {
	return new Promise((resolve, reject) => {
		const request = ++id;
		const timer = setTimeout(() => {
			pending.delete(request);
			reject(Error('CDP timed out: ' + method));
		}, 15000);
		pending.set(request, { resolve, reject, timer });
		socket.send(JSON.stringify({ id: request, method, params }));
	});
}
async function evaluate(expression) {
	const r = await send('Runtime.evaluate', { expression, returnByValue: true, awaitPromise: true });
	if (r.exceptionDetails)
		throw Error(r.exceptionDetails.exception?.description ?? r.exceptionDetails.text);
	return r.result.value;
}
const scene = '.deck-stage .deck-backdrop canvas',
	avatar = '.deck-stage .react-skin-view';
const inspect = () =>
	evaluate(`(()=>{
 const s=document.querySelector(${JSON.stringify(scene)}),a=document.querySelector(${JSON.stringify(avatar)});
 if(!s||!a)return null;
 const software=a.dataset.characterState!=='ready';
 const r=s.getBoundingClientRect(),ar=a.getBoundingClientRect();
 return {scene:s.dataset.sceneState,sceneReason:s.dataset.sceneReason,time:Number(s.dataset.sceneTime),frames:Number(s.dataset.sceneFrame),pixels:s.toDataURL(),sceneVisible:getComputedStyle(s).visibility==='visible'&&r.width>0&&r.height>0,avatar:a.dataset.characterState,avatarReason:a.dataset.characterReason,avatarFrames:Number(software?a.dataset.characterFallbackFrame:a.dataset.characterFrame),pose:software?a.dataset.characterFallbackPose:a.dataset.characterPose,avatarVisible:ar.width>0&&ar.height>0,software};
 })()`);
try {
	await send('Runtime.enable');
	await send('Page.enable');
	await send('Emulation.setEmulatedMedia', {
		features: [{ name: 'prefers-reduced-motion', value: 'reduce' }]
	});
	await wait(
		() =>
			evaluate(
				"!!document.querySelector('.react-onboarding .option-card:not(.primary), .deck-stage')"
			),
		'Launcher onboarding did not render'
	);
	if (await evaluate("!!document.querySelector('.react-onboarding .option-card:not(.primary)')")) {
		await evaluate(
			"document.querySelector('.react-onboarding .option-card:not(.primary)').click()"
		);
		await wait(
			() => evaluate("!!document.querySelector('#offline-username')"),
			'Offline account form missing'
		);
		await evaluate(
			`(()=>{const input=document.querySelector('#offline-username');Object.getOwnPropertyDescriptor(HTMLInputElement.prototype,'value').set.call(input,'TFLMotionTest');input.dispatchEvent(new Event('input',{bubbles:true}));return true;})()`
		);
		await wait(
			() =>
				evaluate("!!document.querySelector('.offline-form button[type=submit]:not(:disabled)')"),
			'Offline account form did not accept username'
		);
		await evaluate("document.querySelector('.offline-form button[type=submit]').click()");
	}
	await wait(
		async () => {
			const r = await inspect();
			return (
				r &&
				r.scene === 'running' &&
				r.sceneVisible &&
				r.avatarVisible &&
				r.avatarFrames > 3 &&
				r.pose &&
				(r.avatar === 'ready' || r.avatar === 'fallback')
			);
		},
		'Native animation surfaces not ready',
		90000
	);
	assert.equal(await evaluate("matchMedia('(prefers-reduced-motion: reduce)').matches"), true);
	await evaluate(
		`(()=>{const r=document.documentElement;for(const name of ['data-reduce-motion','data-no-infinite-fx','data-visual-paused','data-system-reduce-motion'])r.setAttribute(name,'');r.dataset.quality='lite';return true;})()`
	);
	async function verify(label) {
		const a = await inspect();
		await sleep(1800);
		const b = await inspect();
		assert.ok(b.sceneVisible && b.avatarVisible, label + ' visible surfaces');
		assert.ok(b.time > a.time + 0.5 && b.frames > a.frames, label + ' scene clock advances');
		assert.notEqual(a.pixels, b.pixels, label + ' actual Canvas2D pixels change');
		assert.ok(b.avatarFrames > a.avatarFrames, label + ' avatar frames advance');
		assert.notEqual(a.pose, b.pose, label + ' avatar joint changes');
		const shot = await send('Page.captureScreenshot', { format: 'png', fromSurface: true });
		await writeFile(out + '/' + label + '.png', Buffer.from(shot.data, 'base64'));
		const meta = { ...b, pixels: undefined };
		await writeFile(out + '/' + label + '.json', JSON.stringify(meta, null, 2));
		console.log(label, JSON.stringify(meta));
	}
	await sleep(2500);
	await verify('native-reduced-motion');
	await evaluate(
		'window.__nativeOriginalRaf=window.requestAnimationFrame.bind(window);window.requestAnimationFrame=()=>-1;true'
	);
	await verify('native-raf-starvation');
	await evaluate('window.requestAnimationFrame=window.__nativeOriginalRaf;true');
	await send('Emulation.setEmulatedMedia', {
		features: [{ name: 'prefers-reduced-motion', value: 'no-preference' }]
	});
	await verify('native-restored');
} finally {
	socket.close();
}
