// Same isolated browser fixture as RC8's own visual tests.
// Dusk is deterministic, so it is the comparison baseline for both renderers.
// Supports VIEWPORT_WIDTH / VIEWPORT_HEIGHT env vars to match the Windows runner working area.
import { mkdir } from 'node:fs/promises';
import { withFixture } from '../tests/visual/fixture.mjs';
// Prevent a stalled external font request from hanging the entire visual job.
// Explicitly await document.fonts with a timeout and record its result.
process.env.PW_TEST_SCREENSHOT_NO_FONTS_READY = '1';
const { chromium } = await import(process.env.PLAYWRIGHT_MODULE || 'playwright');
const out = 'artifacts/gpui-reference';
const width = Number(process.env.VIEWPORT_WIDTH || 1008);
const height = Number(process.env.VIEWPORT_HEIGHT || 711);
await mkdir(out, { recursive: true });
const browser = await chromium.launch({
	headless: true,
	args: ['--enable-unsafe-swiftshader', '--use-angle=swiftshader']
});

async function waitStable(page, selector) {
	await page.locator(selector).first().waitFor({ state: 'visible', timeout: 30000 });
	await page
		.waitForFunction(
			(sel) => {
				const el = document.querySelector(sel);
				if (!el) return false;
				let cur = el;
				while (cur && cur !== document.documentElement) {
					const cs = getComputedStyle(cur);
					if (parseFloat(cs.opacity || '1') < 0.99) return false;
					cur = cur.parentElement;
				}
				return el.getBoundingClientRect().height > 10;
			},
			selector,
			{ timeout: 10000 }
		)
		.catch(() => {});
	await page.waitForTimeout(350);
}

async function shot(page, name) {
	await page.screenshot({ path: `${out}/${name}.png`, animations: 'disabled', timeout: 60000 });
}

try {
	for (const [style, theme] of [
		['pixel', 'dark'],
		['modern', 'light'],
		['pixel', 'oled']
	]) {
		const page = await browser.newPage({ viewport: { width, height }, deviceScaleFactor: 1 });
		await page.route('**/*', (route) => {
			const url = new URL(route.request().url());
			if (url.protocol === 'http:' || url.protocol === 'https:') {
				const base = new URL(process.env.VISUAL_URL || 'http://localhost:1423');
				if (url.host !== base.host) return route.abort();
			}
			return route.continue();
		});
		await page.addInitScript(
			withFixture({ username: 'Alex', theme: theme === 'light' ? 'light' : 'dark', mode: 'advanced' })
		);
		await page.addInitScript(
			({ style, theme }) => {
				localStorage.setItem(
					'tfl-visual-refresh-v1',
					JSON.stringify({ style, pixelType: 'readable', customAccent: '#3b82f6' })
				);
				localStorage.setItem('tfl-surface', theme === 'oled' ? 'oled' : 'obsidian');
				localStorage.setItem('tfl-background-v1', 'static:dusk');
			},
			{ style, theme }
		);
		await page.goto(process.env.VISUAL_URL || 'http://localhost:1423');
		await waitStable(page, '.deck-home');
		console.log(
			`Font status (${style}-${theme} @ ${width}x${height}):`,
			await page.evaluate(() =>
				Promise.race([
					document.fonts.ready.then(() => document.fonts.status),
					new Promise((resolve) => setTimeout(() => resolve('font timeout'), 5000))
				])
			)
		);
		await shot(page, `home-${style}-${theme}`);

		await page.locator('.deck-rail button').nth(1).click();
		await waitStable(page, '.compact-library .instance-open');
		await shot(page, `library-${style}-${theme}`);

		await page.locator('.compact-library .instance-open').first().click();
		await waitStable(page, '.reference-instance');
		await shot(page, `detail-${style}-${theme}`);

		await page.locator('.deck-rail button').nth(3).click();
		await waitStable(page, '.studio-refresh');
		await shot(page, `studio-${style}-${theme}`);

		await page.locator('.deck-rail button').nth(4).click();
		await waitStable(page, '.settings-refresh');
		const appearance = page.locator('.panel-tabs .ptab').filter({ hasText: /apariencia|appearance/i });
		await appearance.first().click();
		await waitStable(page, '.style-option');
		await shot(page, `settings-${style}-${theme}`);
		await page.close();
	}
} finally {
	await browser.close();
}
