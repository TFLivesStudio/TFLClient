// Production Vite preview: exercise hostile motion preferences, RAF starvation,
// software rendering and WebGL absence. Native packaged WebView2 is tested separately.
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
const sceneSelector = '.deck-stage .deck-backdrop canvas',
	avatarSelector = '.deck-stage .react-skin-view';
async function sample(page, fallback = false) {
	return page.evaluate(
		({ sceneSelector, avatarSelector, fallback }) => {
			const scene = document.querySelector(sceneSelector),
				avatar = document.querySelector(avatarSelector);
			return {
				time: Number(scene.dataset.sceneTime),
				sceneFrame: Number(scene.dataset.sceneFrame),
				pixels: scene.toDataURL(),
				avatarFrame: Number(
					fallback ? avatar.dataset.characterFallbackFrame : avatar.dataset.characterFrame
				),
				pose: fallback ? avatar.dataset.characterFallbackPose : avatar.dataset.characterPose,
				transform: fallback ? getComputedStyle(avatar.querySelector('.head')).transform : null,
				state: avatar.dataset.characterState
			};
		},
		{ sceneSelector, avatarSelector, fallback }
	);
}
async function assertMotion(page, fallback, label) {
	const before = await sample(page, fallback);
	assert.ok(before.pose, label + ' pose initialized');
	await page.waitForTimeout(1350);
	const after = await sample(page, fallback);
	assert.ok(after.time > before.time + 0.5, label + ' world clock advances');
	assert.ok(after.sceneFrame > before.sceneFrame, label + ' canvas frames advance');
	assert.notEqual(after.pixels, before.pixels, label + ' canvas pixels actually change');
	assert.ok(after.avatarFrame > before.avatarFrame, label + ' avatar frames advance');
	assert.notEqual(after.pose, before.pose, label + ' avatar joints actually change');
	if (fallback)
		assert.notEqual(
			after.transform,
			before.transform,
			label + ' software fallback transform changes'
		);
}
try {
	for (const { quality, fallback, starved } of [
		{ quality: 'Lite', fallback: false, starved: false },
		{ quality: 'Experience', fallback: false, starved: true },
		{ quality: 'Lite', fallback: true, starved: true }
	]) {
		const name = quality + (fallback ? '-software' : '-3d');
		const page = await browser.newPage({
			viewport: { width: 1100, height: 700 },
			reducedMotion: 'reduce'
		});
		const errors = [];
		page.on('pageerror', (error) => errors.push(error.message));
		page.on('console', (msg) => {
			if (
				msg.type() === 'error' &&
				/Shader Error|VALIDATE_STATUS|shader compilation/i.test(msg.text())
			)
				errors.push(msg.text());
		});
		await page.addInitScript(
			withFixture(
				{ quality, premium: false, skin: true, username: 'Dream' },
				({ fallback, starved }) => {
					localStorage.setItem('tfl-background-v1', 'animated:eldervale');
					if (fallback) {
						const get = HTMLCanvasElement.prototype.getContext;
						HTMLCanvasElement.prototype.getContext = function (type, ...args) {
							if (/^webgl|^experimental-webgl/.test(type)) return null;
							return get.call(this, type, ...args);
						};
					}
					if (starved) {
						// Simulate an occluded compositor which never invokes RAF.
						const real = window.requestAnimationFrame.bind(window);
						window.__restoreFrame = () => {
							window.requestAnimationFrame = real;
						};
						window.requestAnimationFrame = () => -1;
					}
				},
				{ fallback, starved }
			)
		);
		await page.goto(process.env.VISUAL_URL || 'http://localhost:1423');
		await page.waitForFunction(
			(s) => document.querySelector(s)?.dataset.sceneState === 'running',
			sceneSelector,
			{ timeout: 25000, polling: 100 }
		);
		await page.waitForFunction(
			({ selector, fallback }) => {
				const d = document.querySelector(selector)?.dataset;
				return fallback
					? d?.characterState === 'fallback' && Number(d.characterFallbackFrame) > 2
					: d?.characterState === 'ready' && Number(d.characterFrame) > 2;
			},
			{ selector: avatarSelector, fallback },
			{ timeout: 25000, polling: 100 }
		);
		assert.equal(
			await page.evaluate(() => matchMedia('(prefers-reduced-motion: reduce)').matches),
			true
		);
		if (!fallback) {
			assert.equal(await page.locator(avatarSelector).getAttribute('data-character-contact'), '12');
			assert.equal(
				await page.locator(avatarSelector).getAttribute('data-character-fxaa'),
				'70-percent-interior'
			);
		}
		await page.evaluate(() => {
			const r = document.documentElement;
			for (const name of [
				'data-reduce-motion',
				'data-no-infinite-fx',
				'data-visual-paused',
				'data-system-reduce-motion'
			])
				r.setAttribute(name, '');
			r.dataset.quality = 'lite';
		});
		const avatar = page.locator(avatarSelector);
		assert.equal(await avatar.getAttribute('data-character-profile'), 'home');
		assert.equal(await avatar.getAttribute('data-character-interactive'), 'false');
		assert.equal(await avatar.locator('canvas').getAttribute('role'), 'img');
		assert.equal(await avatar.locator('canvas').getAttribute('tabindex'), '-1');
		await page.mouse.move(30, 40);
		await page.mouse.move(1000, 650, { steps: 8 });
		await avatar.evaluate((el) =>
			el.querySelector('canvas').dispatchEvent(new PointerEvent('pointerenter', { bubbles: true }))
		);
		await assertMotion(
			page,
			fallback,
			name + ' reduced/legacy flags' + (starved ? ' / RAF unavailable' : '')
		);
		assert.equal(
			await avatar.getAttribute('data-character-gaze'),
			'autonomous',
			'Home never tracks the pointer'
		);
		await page.screenshot({ path: output + '/' + name + '-reduced.png' });
		await page.emulateMedia({ reducedMotion: 'no-preference' });
		await page.evaluate(() => window.__restoreFrame?.());
		await assertMotion(page, fallback, name + ' after restore');
		// The WebGL canvas keeps repainting while the browser captures the page.
		// Disable CSS transitions for the evidence frame and allow the software
		// compositor more time; motion assertions above still measure live frames.
		await page.screenshot({
			path: output + '/' + name + '-restored.png',
			animations: 'disabled',
			timeout: 60000
		});
		assert.deepEqual(errors, []);
		console.log(
			name +
				': real scene pixels and avatar poses advance under reduced motion, legacy flags and ' +
				(starved ? 'RAF starvation.' : 'normal RAF.')
		);
		await page.close();
	}
	// The activity center must never obscure the previous workspace or recreate the home avatar.
	const page = await browser.newPage({
		viewport: { width: 1100, height: 700 },
		reducedMotion: 'reduce'
	});
	const errors = [];
	page.on('pageerror', (error) => errors.push(error.message));
	await page.addInitScript(
		withFixture({ quality: 'Experience', premium: false, skin: true, username: 'Dream' }, () => {
			localStorage.setItem('tfl-background-v1', 'animated:eldervale');
			// Observe first paint: a normal 3D-capable launch must never insert the 2D placeholder.
			window.__fallbackFlashes = 0;
			new MutationObserver(() => {
				if (document.querySelector('.deck-stage .animated-fallback')) window.__fallbackFlashes++;
			}).observe(document, { subtree: true, childList: true });
		})
	);
	await page.goto(process.env.VISUAL_URL || 'http://localhost:1423');
	await page.waitForFunction(
		() =>
			document.querySelector('.deck-stage .react-skin-view')?.dataset.characterState === 'ready',
		undefined,
		{ timeout: 25000, polling: 100 }
	);
	assert.equal(
		await page.evaluate(() => window.__fallbackFlashes),
		0,
		'No provisional 2D avatar during successful initialization'
	);
	await page.evaluate(() => {
		window.__homeCanvas = document.querySelector('.deck-stage .react-skin-view canvas');
		window.__fixtureEmit('DownloadProgress', {
			task: 'fabric:1.21.1',
			stage: 'downloading',
			item_current: 3,
			item_total: 10,
			bytes_current: 5242880,
			bytes_total: 10485760,
			current_item: 'test.jar'
		});
		window.__fixtureEmit('DownloadProgress', {
			task: 'java:25',
			stage: 'resolving',
			item_current: 0,
			item_total: 0,
			bytes_current: 0,
			bytes_total: 0,
			current_item: null
		});
	});
	await page.waitForFunction(
		() => document.querySelector('#notification-trigger .activity-count')?.textContent === '2'
	);
	assert.equal(
		await page.locator('.notice-toasts,.notice-toast,.progress-stack,.update-badge').count(),
		0,
		'No floating progress or toast when workspace is closed'
	);
	await page.locator('#notification-trigger').click();
	await page.locator('#notification-workspace').waitFor();
	assert.equal(await page.locator('.activity-live .progress-card').count(), 2);
	assert.equal(await page.locator('.activity-live .progress-percent').first().textContent(), '50%');
	assert.equal(
		await page.locator('.activity-live .progress-track[aria-valuenow]').count(),
		1,
		'Unknown size remains indeterminate'
	);
	assert.equal(
		await page.locator('.deck-home').isVisible(),
		true,
		'Notifications preserve the current workspace'
	);
	const drawer = await page.locator('.notification-drawer').boundingBox();
	assert.ok(drawer.width < page.viewportSize().width * 0.55, 'Right drawer is not full-screen');
	assert.equal(
		await page
			.locator('.activity-live .progress-stack')
			.evaluate((el) => getComputedStyle(el).position),
		'static'
	);
	await page.screenshot({ path: output + '/activity-running.png' });
	await page.evaluate(() => {
		window.__fixtureEmit('DownloadFinished', { task: 'fabric:1.21.1' });
		window.__fixtureEmit('DownloadFailed', { task: 'java:25', error: 'Test failure' });
	});
	await page.waitForFunction(
		() =>
			document.querySelectorAll('.activity-history .activity-notice').length === 2 &&
			document.querySelectorAll('.activity-live .progress-card').length === 0
	);
	assert.equal(await page.locator('.activity-history [data-kind="success"]').count(), 1);
	assert.equal(await page.locator('.activity-history [data-kind="error"]').count(), 1);
	await page.screenshot({ path: output + '/activity-history.png' });
	await page.locator('.activity-back').click();
	await page.locator('.deck-home').waitFor({ state: 'visible' });
	assert.equal(
		await page.evaluate(
			() => window.__homeCanvas === document.querySelector('.deck-stage .react-skin-view canvas')
		),
		true,
		'Returning home retains the same 3D renderer'
	);
	await page.locator('.deck-rail button').nth(1).click();
	await page.locator('.deck-rail button').first().click();
	await page.locator('.deck-home').waitFor({ state: 'visible' });
	assert.equal(
		await page.evaluate(
			() => window.__homeCanvas === document.querySelector('.deck-stage .react-skin-view canvas')
		),
		true,
		'Navigation preserves avatar GPU resources'
	);
	await page.evaluate(() => window.__fixtureEmit('DownloadFinished', { task: 'minecraft:1.21.1' }));
	await page.waitForFunction(
		() => document.querySelector('#notification-trigger .notice-dot')?.textContent === '1'
	);
	assert.equal(await page.locator('.notice-toasts,.notice-toast,.progress-stack').count(), 0);
	await page.locator('#notification-trigger').click();
	await page.waitForFunction(
		() => document.querySelectorAll('.activity-history .activity-notice').length === 3
	);
	await page.locator('.activity-clear').click();
	await page.waitForFunction(
		() => document.querySelectorAll('.activity-history .activity-notice').length === 0
	);
	await page.keyboard.press('Escape');
	await page.locator('.deck-home').waitFor({ state: 'visible' });
	assert.deepEqual(errors, []);
	await page.close();
	console.log(
		'Activity workspace: no overlay; live progress pinned; terminal history; clear and unread; persistent 3D avatar without a 2D loading flash.'
	);
} finally {
	await browser.close();
}
