import assert from 'node:assert/strict';
import { mkdir } from 'node:fs/promises';
import { withFixture } from './fixture.mjs';
const { chromium } = await import(process.env.PLAYWRIGHT_MODULE || 'playwright');
const browser = await chromium.launch({
	headless: true,
	args: ['--enable-unsafe-swiftshader', '--use-angle=swiftshader']
});
const output = 'artifacts/pixel-reference';
await mkdir(output, { recursive: true });
async function sample(page, selector, label, theme) {
	const el = page.locator(selector).first();
	await el.waitFor();
	const read = () =>
		el.evaluate((node) => {
			const s = getComputedStyle(node);
			return {
				cut: s.clipPath,
				frame: s.borderImageSource,
				shadow: s.boxShadow,
				outline: s.outlineStyle,
				border: s.borderTopColor,
				background: s.backgroundColor
			};
		});
	await el.evaluate((node) => {
		node.style.setProperty('transition-property', 'none', 'important');
	});
	const normal = await read();
	assert.match(normal.cut, /polygon\(/, label + ' stepped corners');
	assert.match(
		normal.frame,
		new RegExp('pixel-frame-' + theme + '\\.svg'),
		label + ' neutral edge'
	);
	assert.equal(normal.shadow, 'none', label + ' no colored shadow');
	await el.hover();
	const hover = await read();
	await page.mouse.move(1, 1);
	await el.focus();
	const focus = await read();
	for (const state of [hover, focus]) {
		assert.equal(state.border, normal.border, label + ' fixed neutral border');
		assert.equal(state.frame, normal.frame, label + ' fixed frame');
		assert.equal(state.outline, 'none', label + ' no focus ring');
		assert.equal(state.shadow, 'none', label + ' no focus shadow');
	}
}
try {
	for (const theme of ['dark', 'light', 'oled']) {
		const page = await browser.newPage({
			viewport: { width: 1280, height: 820 },
			deviceScaleFactor: 1
		});
		// UI chrome test: software character only. Separate motion and backing-buffer
		// tests cover WebGL. Avoid a saturated GPU blocking screenshot capture here.
		await page.addInitScript(() => {
			const native = HTMLCanvasElement.prototype.getContext;
			HTMLCanvasElement.prototype.getContext = function (type, ...args) {
				if (type === 'webgl' || type === 'webgl2' || type === 'experimental-webgl') return null;
				return native.call(this, type, ...args);
			};
		});
		await page.addInitScript(
			withFixture({
				language: 'en',
				theme: theme === 'light' ? 'light' : 'dark',
				mode: 'advanced',
				skin: true
			})
		);
		await page.addInitScript((t) => {
			localStorage.setItem(
				'tfl-visual-refresh-v1',
				JSON.stringify({ style: 'pixel', pixelType: 'readable', customAccent: '#ff00ff' })
			);
			localStorage.setItem('tfl-surface', t === 'oled' ? 'oled' : 'obsidian');
		}, theme);
		await page.goto(process.env.VISUAL_URL || 'http://localhost:1423');
		await page.waitForFunction(() => document.documentElement.dataset.visual === 'pixel');
		await sample(page, '.titlebar-controls .titlebar-btn', theme + ' window key', theme);
		const launch = page.locator('.deck-launch .vr-control.primary');
		const picker = page.locator('.deck-launch .deck-picker');
		const launchStyle = await launch.evaluate((el) => {
			const s = getComputedStyle(el);
			return {
				cut: s.clipPath,
				color: s.color,
				image: s.backgroundImage,
				border: s.borderTopColor
			};
		});
		assert.match(launchStyle.cut, /polygon\(/);
		assert.equal(launchStyle.color, 'rgb(8, 12, 21)');
		assert.match(launchStyle.image, /linear-gradient/);
		const left = await launch.boundingBox(),
			right = await picker.boundingBox();
		assert.ok(Math.abs(left.x + left.width - right.x) < 1, 'Split action has no gap');
		assert.ok(Math.abs(left.height - right.height) < 1, 'Split action shares height');
		await page.locator('.deck-quick button[title="mc.hypixel.net"] img').waitFor();
		assert.match(
			await page.locator('.deck-quick button[title="mc.hypixel.net"] img').getAttribute('src'),
			/^data:image\/png;base64,/
		);
		const stage = page.locator('.deck-stage').first();
		assert.match(
			await stage.evaluate((el) => getComputedStyle(el).borderImageSource),
			/pixel-panel-/
		);
		assert.match(await stage.evaluate((el) => getComputedStyle(el).clipPath), /polygon\(/);
		assert.equal(await stage.evaluate((el) => getComputedStyle(el).borderRadius), '0px');
		const avatar = await page.locator('.deck-avatar').boundingBox();
		assert.ok(avatar.y + avatar.height > left.y, 'Avatar slot overlaps the launch action');
		assert.equal(
			await page.locator('.deck-avatar').evaluate((el) => getComputedStyle(el).borderImageSource),
			'none'
		);
		await page.mouse.move(1, 1);
		await page
			.locator('.titlebar-controls')
			.screenshot({ path: output + '/' + theme + '-window-controls.png', timeout: 60000 });
		await page.screenshot({ path: output + '/' + theme + '-home.png', timeout: 60000 });
		await page.locator('.deck-rail button').nth(1).click();
		const instance = page.locator('.vr-library-row .instance-open').first();
		await instance.waitFor();
		const inner = await instance.evaluate((el) => {
			const s = getComputedStyle(el);
			return {
				borderImage: s.borderImageSource,
				background: s.backgroundColor,
				shadow: s.boxShadow
			};
		});
		assert.deepEqual(
			inner,
			{ borderImage: 'none', background: 'rgba(0, 0, 0, 0)', shadow: 'none' },
			'No nested frame in library'
		);
		const card = page.locator('.compact-library .vr-library-row').first();
		assert.equal(await card.locator('button').count(), 2, 'Exactly two card actions');
		assert.equal(Math.round((await card.boundingBox()).height), 60);
		await instance.click({ button: 'right' });
		const context = page.locator('.react-context-menu');
		await context.waitFor();
		assert.ok((await context.locator('[role="menuitem"]').count()) > 5);
		await page.keyboard.press('Escape');
		await context.waitFor({ state: 'hidden' });
		await instance.focus();
		await page.keyboard.press('Shift+F10');
		await context.waitFor();
		await page.keyboard.press('Escape');
		await page.screenshot({ path: output + '/' + theme + '-library.png', timeout: 60000 });
		await page.locator('.deck-rail button').nth(4).click();
		await sample(page, '.language-select-trigger', theme + ' language', theme);
		const inactive = page.locator('.deck-rail button:not([aria-current]):not(.deck-add)').first();
		await page.mouse.move(1, 1);
		assert.equal(await inactive.evaluate((el) => getComputedStyle(el).borderImageSource), 'none');
		assert.equal(
			await inactive.evaluate((el) => getComputedStyle(el).backgroundColor),
			'rgba(0, 0, 0, 0)'
		);
		const account = page.locator('.deck-account').first();
		await account.focus();
		assert.equal(await account.evaluate((el) => getComputedStyle(el).outlineStyle), 'none');
		assert.equal(await account.evaluate((el) => getComputedStyle(el).clipPath), 'none');
		const tab = page.locator('.panel-tabs .ptab.active').first();
		if (await tab.count())
			assert.equal(await tab.evaluate((el) => getComputedStyle(el).borderImageSource), 'none');
		await page.locator('.language-select-trigger').click();
		await page.locator('.language-select-menu').waitFor();
		assert.match(
			await page.locator('.language-select-menu').evaluate((el) => getComputedStyle(el).clipPath),
			/polygon\(/
		);
		await page.screenshot({ path: output + '/' + theme + '-dropdown.png', timeout: 60000 });
		await page.keyboard.press('Escape');
		await page.close();
	}
	console.log('PASS stepped neutral buttons, frames, hover and focus in dark, light and OLED');
} finally {
	await browser.close();
}
