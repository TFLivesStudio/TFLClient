import { spawn, execFileSync } from 'node:child_process';
import { mkdir } from 'node:fs/promises';
import { join } from 'node:path';
import catalog from '../src/react/backgrounds/catalog.json' with { type: 'json' };

const { chromium } = await import(process.env.PLAYWRIGHT_MODULE || 'playwright');
const url = process.env.BACKGROUND_CAPTURE_URL || 'http://127.0.0.1:1494';
const target = process.env.BACKGROUND_CAPTURE_OUTPUT || 'static/background-loops';
const width = 960;
const height = 540;
const rate = 8;
const frames = 20;
const overlap = 4;
const filter = `split[a][b];[a]trim=start_frame=${overlap}:end_frame=${frames - overlap},setpts=PTS-STARTPTS[body];[b]split[h][t];[h]trim=end_frame=${overlap},setpts=PTS-STARTPTS[head];[t]trim=start_frame=${frames - overlap},setpts=PTS-STARTPTS[tail];[tail][head]blend=all_expr='A*(1-N/${overlap})+B*(N/${overlap})'[seam];[body][seam]concat=n=2:v=1:a=0,minterpolate=fps=15:mi_mode=blend`;
const requested = process.argv.slice(2);
const queue = requested.length
	? catalog
			.filter(({ id }) => requested.includes(id))
			.sort((a, b) => requested.indexOf(a.id) - requested.indexOf(b.id))
	: catalog.slice();
await mkdir(target, { recursive: true });

const browser = await chromium.launch({
	...(process.env.CHROMIUM_PATH ? { executablePath: process.env.CHROMIUM_PATH } : {}),
	args: [
		'--use-angle=swiftshader',
		'--enable-unsafe-swiftshader',
		'--disable-vulkan-surface',
		'--disable-renderer-backgrounding'
	]
});
try {
	await Promise.all(
		Array.from({ length: Math.min(queue.length, 4) }, async () => {
			const page = await browser.newPage({ viewport: { width, height } });
			const cdp = await page.context().newCDPSession(page);
			await page.addInitScript(() => {
				let time = performance.now();
				let next = 0;
				const scheduled = new Map();
				Object.defineProperty(performance, 'now', { value: () => time });
				window.requestAnimationFrame = (callback) => {
					scheduled.set(++next, callback);
					return next;
				};
				window.cancelAnimationFrame = (id) => scheduled.delete(id);
				window.advanceCapture = (elapsed) => {
					time += elapsed;
					const pending = [...scheduled.keys()];
					for (const id of pending) {
						const callback = scheduled.get(id);
						scheduled.delete(id);
						callback?.(time);
					}
				};
			});
			try {
				while (queue.length) {
					const { id } = queue.shift();
					await page.goto(`${url}/react-bits/index.html?software=1&id=${id}#background=${id}`);
					await page.waitForFunction(() => document.querySelector('#background > *'), null, {
						polling: 50,
						timeout: 15000
					});
					await page.waitForTimeout(500);
					await page.evaluate(() => {
						for (let i = 0; i < 14; i++) window.advanceCapture(1000 / 12);
					});
					console.log('Capturing', id);
					const file = join(target, id + '.webm');
					const encoder = spawn(
						'ffmpeg',
						[
							'-hide_banner',
							'-loglevel',
							'error',
							'-y',
							'-filter_complex_threads',
							'1',
							'-f',
							'image2pipe',
							'-vcodec',
							'mjpeg',
							'-framerate',
							String(rate),
							'-i',
							'pipe:0',
							'-filter_complex',
							filter,
							'-an',
							'-pix_fmt',
							'yuv420p',
							'-c:v',
							'libvpx',
							'-b:v',
							'0',
							'-crf',
							'32',
							'-deadline',
							'good',
							'-cpu-used',
							'4',
							'-threads',
							'1',
							'-metadata',
							`title=${id}`,
							file
						],
						{ stdio: ['pipe', 'ignore', 'inherit'] }
					);
					const encoded = new Promise((resolve, reject) => {
						encoder.once('error', reject);
						encoder.once('exit', (code) =>
							code === 0 ? resolve() : reject(new Error(`${id}: ffmpeg exited with ${code}`))
						);
					});
					try {
						for (let i = 0; i < frames; i++) {
							const phase = (i * 2 * Math.PI) / frames;
							await page.evaluate(
								({ phase, rate }) => {
									const x = innerWidth * (0.49 + 0.25 * Math.sin(phase));
									const y = innerHeight * (0.5 + 0.2 * Math.cos(phase));
									const target = document.elementFromPoint(x, y) ?? document.body;
									target.dispatchEvent(
										new PointerEvent('pointermove', { clientX: x, clientY: y, bubbles: true })
									);
									target.dispatchEvent(
										new MouseEvent('mousemove', { clientX: x, clientY: y, bubbles: true })
									);
									window.advanceCapture(1000 / rate);
								},
								{ phase, rate }
							);
							const base64 = (
								await cdp.send('Page.captureScreenshot', {
									format: 'jpeg',
									quality: 90,
									optimizeForSpeed: true
								})
							).data;
							const image = Buffer.from(base64, 'base64');
							await writeFrame(encoder.stdin, image);
						}
					} catch (error) {
						console.error(id, error);
						throw error;
					} finally {
						encoder.stdin.end();
						await encoded;
					}
					execFileSync('ffmpeg', [
						'-hide_banner',
						'-loglevel',
						'error',
						'-y',
						'-threads',
						'1',
						'-i',
						file,
						'-frames:v',
						'1',
						'-c:v',
						'libwebp',
						'-quality',
						'86',
						join(target, id + '.webp')
					]);
					console.log(id);
				}
			} finally {
				await page.close();
			}
		})
	);
} finally {
	await browser.close();
}

function writeFrame(stream, frame) {
	return new Promise((resolve, reject) =>
		stream.write(frame, (error) => (error ? reject(error) : resolve()))
	);
}
