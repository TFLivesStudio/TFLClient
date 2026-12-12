// Runs against the production Vite preview. The IPC fixture is not native Windows certification.
import assert from 'node:assert/strict';
import { mkdir } from 'node:fs/promises';
import { withFixture } from './fixture.mjs';

const { chromium } = await import(process.env.PLAYWRIGHT_MODULE || 'playwright');
const browser = await chromium.launch({
	headless: true,
	args: ['--enable-unsafe-swiftshader', '--use-angle=swiftshader'],
	...(process.env.CHROMIUM_PATH ? { executablePath: process.env.CHROMIUM_PATH } : {})
});
const output = process.env.MOTION_OUTPUT || 'artifacts/reimagined-motion';
await mkdir(output, { recursive: true });
try {
	for (const quality of ['Lite', 'Experience']) {
		const page = await browser.newPage({
			viewport: { width: 1100, height: 700 },
			reducedMotion: 'no-preference'
		});
		const errors = [];
		page.on('pageerror', (error) => errors.push(error.message));
		await page.addInitScript(withFixture({ quality, premium: false, skin: true, username: 'Dream' }, () => {
			localStorage.setItem('tfl-background-v1', 'animated:eldervale');
		}));
		await page.goto(process.env.VISUAL_URL || 'http://localhost:1423');
		const scene = page.locator('.deck-stage .deck-backdrop canvas');
		const avatar = page.locator('.deck-stage .react-skin-view');
		await page.waitForFunction(() => document.querySelector('.deck-stage .deck-backdrop canvas')?.dataset.sceneState === 'running', undefined, { timeout: 20000 });
		await page.waitForFunction(() => document.querySelector('.deck-stage .react-skin-view')?.dataset.characterState === 'ready', undefined, { timeout: 20000 });
		const initial = await scene.evaluate((node) => ({
			time: Number(node.dataset.sceneTime),
			frame: Number(node.dataset.sceneFrame),
			pixels: node.toDataURL()
		}));
		const pose = await avatar.getAttribute('data-character-pose');
		const frame = Number(await avatar.getAttribute('data-character-frame'));
		assert.ok(pose);
		await page.waitForTimeout(1200);
		assert.ok(Number(await scene.getAttribute('data-scene-time')) > initial.time);
		assert.ok(Number(await scene.getAttribute('data-scene-frame')) > initial.frame);
		assert.notEqual(await scene.evaluate((node) => node.toDataURL()), initial.pixels, 'scene pixels change');
		assert.ok(Number(await avatar.getAttribute('data-character-frame')) > frame);
		assert.notEqual(await avatar.getAttribute('data-character-pose'), pose, 'pose changes over time');
		await page.screenshot({ path: output + '/' + quality + '-animated.png' });

		await page.emulateMedia({ reducedMotion: 'reduce' });
		await page.waitForFunction(() => document.querySelector('.deck-stage .deck-backdrop canvas')?.dataset.sceneReason === 'reduced-motion');
		await page.waitForFunction(() => document.querySelector('.deck-stage .react-skin-view')?.dataset.characterReason === 'reduced-motion');
		const pausedScene = await scene.getAttribute('data-scene-time');
		const pausedAvatar = await avatar.getAttribute('data-character-frame');
		await page.waitForTimeout(500);
		assert.equal(await scene.getAttribute('data-scene-time'), pausedScene);
		assert.equal(await avatar.getAttribute('data-character-frame'), pausedAvatar);
		await page.emulateMedia({ reducedMotion: 'no-preference' });
		await page.waitForFunction(() => document.querySelector('.deck-stage .deck-backdrop canvas')?.dataset.sceneState === 'running');
		await page.waitForTimeout(1000);
		assert.ok(Number(await scene.getAttribute('data-scene-time')) > Number(pausedScene));
		assert.ok(Number(await avatar.getAttribute('data-character-frame')) > Number(pausedAvatar));
		assert.deepEqual(errors, []);
		console.log(quality + ': actual canvas pixels and character poses change; reduced motion pauses and resumes.');
		await page.close();
	}
} finally {
	await browser.close();
}
