import assert from 'node:assert/strict';
import { mkdir } from 'node:fs/promises';
import { withFixture } from './fixture.mjs';
const { chromium } = await import(process.env.PLAYWRIGHT_MODULE || 'playwright');
const browser = await chromium.launch({ headless: true });
const output = 'artifacts/library-reference';
await mkdir(output, { recursive: true });
try {
	for (const style of ['modern', 'pixel']) {
		const page = await browser.newPage({
			viewport: { width: 1366, height: 820 },
			deviceScaleFactor: 1
		});
		await page.addInitScript(() => {
			const native = HTMLCanvasElement.prototype.getContext;
			HTMLCanvasElement.prototype.getContext = function (type, ...args) {
				if (type.startsWith('webgl') || type === 'experimental-webgl') return null;
				return native.call(this, type, ...args);
			};
		});
		await page.addInitScript(withFixture({ language: 'en', theme: 'dark', mode: 'simple' }));
		await page.addInitScript(
			(s) =>
				localStorage.setItem(
					'tfl-visual-refresh-v1',
					JSON.stringify({ style: s, pixelType: 'readable' })
				),
			style
		);
		await page.goto(process.env.VISUAL_URL || 'http://localhost:1423');
		await page.locator('.deck-rail button').nth(1).click();
		const library = page.locator('.deck-library'),
			cards = library.locator('.vr-library-row');
		await cards.first().waitFor();
		assert.equal(await cards.count(), 4);
		assert.equal(
			await library.locator('.library-mode').count(),
			0,
			'No Easy/Expert toggle even in simple global mode'
		);
		assert.equal(await cards.first().locator('button').count(), 2);
		assert.equal(Math.round((await cards.first().boundingBox()).height), 60);
		// The whole page translates during entry. Read a single layout frame after it settles.
		await library.evaluate(async (el) => {
			await document.fonts.ready;
			await new Promise((resolve) => requestAnimationFrame(resolve));
			await Promise.all(
				el
					.getAnimations()
					.filter((a) => Number.isFinite(a.effect.getComputedTiming().endTime))
					.map((a) => a.finished)
			);
		});
		const [a, b, c] = await cards.evaluateAll((rows) =>
			rows.slice(0, 3).map((row) => row.getBoundingClientRect().toJSON())
		);
		const geometry = await library.locator('.compact-items').evaluate((el) => ({
			width: el.clientWidth,
			columns: getComputedStyle(el).gridTemplateColumns,
			display: getComputedStyle(el).display,
			scrollport: el.parentElement.clientWidth
		}));
		console.log(style, 'library geometry', JSON.stringify(geometry), JSON.stringify([a, b, c]));
		await page.screenshot({ path: output + '/' + style + '-initial.png' });
		assert.ok(
			Math.abs(a.y - b.y) < 1 && Math.abs(a.y - c.y) < 1,
			'Three cards in one row: ' + JSON.stringify(geometry)
		);
		await page.mouse.move(1, 1);
		const read = () =>
			cards.first().evaluate((el) => ({
				background: getComputedStyle(el).backgroundColor,
				frame: getComputedStyle(el, '::after').borderImageSource,
				border: getComputedStyle(el).borderTopColor,
				cut: getComputedStyle(el).clipPath
			}));
		const normal = await read();
		if (style === 'pixel') {
			assert.match(normal.frame, /pixel-frame-dark/);
			assert.match(normal.cut, /polygon/);
		}
		await page.screenshot({ path: output + '/' + style + '-library.png' });
		const play = cards.first().locator('.row-actions > button');
		await play.hover();
		const hovered = await read();
		assert.notEqual(hovered.background, normal.background, 'Hover on Play repaints entire card');
		if (style === 'pixel') assert.match(hovered.frame, /pixel-frame-hover/);
		else assert.notEqual(hovered.border, normal.border);
		assert.equal(
			await play.evaluate((el) => getComputedStyle(el).borderImageSource),
			'none',
			'No nested play frame'
		);
		await page.screenshot({ path: output + '/' + style + '-play-hover.png' });
		await cards.first().locator('.instance-open').hover();
		assert.equal((await read()).background, hovered.background, 'Both halves share card hover');
		await page.mouse.move(1, 1);
		assert.equal((await read()).background, normal.background, 'Hover clears when pointer leaves');
		await page.setViewportSize({ width: 840, height: 600 });
		assert.equal(Math.round((await cards.first().boundingBox()).height), 60);
		assert.ok(
			await library.evaluate((el) => el.scrollWidth <= el.clientWidth + 1),
			'No horizontal overflow in compact window'
		);
		await page.setViewportSize({ width: 1366, height: 820 });
		await library.locator('input[type=search]').fill('Horizontes');
		assert.equal(await cards.count(), 1);
		await cards.first().locator('.instance-open').click({ button: 'right' });
		const menu = page.locator('.react-context-menu');
		await menu.waitFor();
		await menu.getByRole('menuitem', { name: 'Pin to top', exact: true }).click();
		await menu.waitFor({ state: 'hidden' });
		assert.equal(await cards.first().locator('.instance-pin').count(), 1);
		await library.locator('input[type=search]').fill('');
		assert.match(await cards.first().innerText(), /Horizontes/);
		await cards.first().locator('.instance-open').focus();
		await page.keyboard.press('Shift+F10');
		await menu.waitFor();
		await page.screenshot({ path: output + '/' + style + '-context.png' });
		await page.keyboard.press('Escape');
		await menu.waitFor({ state: 'hidden' });
		assert.equal(
			await cards
				.first()
				.locator('.instance-open')
				.evaluate((el) => document.activeElement === el),
			true
		);
		await cards.first().locator('.instance-open').click({ button: 'right' });
		await menu.getByRole('menuitem', { name: 'Edit', exact: true }).click();
		await page.locator('.instance-management').waitFor();
		await page.locator('.instance-detail .tab-btn').first().click();
		await page.locator('.overview-summary').waitFor();
		assert.equal(await page.locator('.instance-detail .quick-actions').count(), 0);
		await page.screenshot({ path: output + '/' + style + '-client-overview.png' });
		await page.locator('.deck-rail button').nth(2).click();
		await page.getByRole('tab', { name: 'My instances' }).click();
		await page.locator('.deck-servers .instance-open').first().click();
		await page.locator('.server-overview-layout').waitFor();
		assert.equal(await page.locator('.instance-detail .quick-actions').count(), 0);
		await page.screenshot({ path: output + '/' + style + '-server-overview.png' });
		await page.close();
	}
	console.log(
		'PASS compact cards, filtering, contextual pin/edit, keyboard dismissal and client/server overviews in Modern and Pixel'
	);
} finally {
	await browser.close();
}
