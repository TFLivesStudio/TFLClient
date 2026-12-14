import assert from 'node:assert/strict';
import { mkdir } from 'node:fs/promises';
import { withFixture } from './fixture.mjs';
const { chromium } = await import(process.env.PLAYWRIGHT_MODULE || 'playwright');
const browser = await chromium.launch({
	headless: true,
	args: ['--enable-unsafe-swiftshader', '--use-angle=swiftshader']
});
const page = await browser.newPage({ viewport: { width: 1200, height: 820 } });
const locales = [
	'en-US',
	'es-419',
	'pt-BR',
	'de-DE',
	'ru-RU',
	'hi-IN',
	'ja-JP',
	'fr-FR',
	'tr-TR',
	'ko-KR'
];
const names = [
	'English',
	'Español',
	'Português',
	'Deutsch',
	'Русский',
	'हिन्दी',
	'日本語',
	'Français',
	'Türkçe',
	'한국어'
];
const errors = [];
page.on('pageerror', (error) => errors.push(error.message));
try {
	await page.addInitScript(withFixture({ language: 'en', skin: true }));
	await page.goto(process.env.VISUAL_URL || 'http://localhost:1423');
	await page.locator('.deck-rail button').nth(4).click();
	await page.locator('.settings-refresh.workspace-panel').waitFor();
	const trigger = page.locator('.language-select-trigger');
	const menu = page.locator('.language-select-menu');
	const options = menu.getByRole('option');
	await trigger.waitFor();
	assert.equal(await menu.count(), 0, 'Collapsed by default');
	const row = page.locator('.language-preference');
	const before = await row.boundingBox();
	assert.ok(before.height < 90, 'Compact settings row');
	await mkdir('artifacts/reimagined-languages', { recursive: true });
	await trigger.click();
	await menu.waitFor();
	assert.equal(await options.count(), 10);
	assert.deepEqual(await options.locator('strong').allTextContents(), names);
	await page.waitForFunction(() =>
		[...document.querySelectorAll('.language-select-menu img')].every(
			(img) => img.complete && img.naturalWidth > 0
		)
	);
	const after = await row.boundingBox();
	assert.equal(after.height, before.height, 'Opening menu does not expand the settings row');
	const bounds = await menu.boundingBox();
	assert.ok(
		bounds.x >= 0 &&
			bounds.y >= 0 &&
			bounds.x + bounds.width <= 1201 &&
			bounds.y + bounds.height <= 821,
		'Dropdown stays in viewport'
	);
	await page.screenshot({ path: 'artifacts/reimagined-languages/dropdown-open.png' });
	await page.keyboard.press('Escape');
	await menu.waitFor({ state: 'hidden' });
	await trigger.focus();
	await page.keyboard.press('Enter');
	await menu.waitFor();
	await page.keyboard.press('End');
	await page.keyboard.press('Enter');
	await page.waitForFunction(() => document.documentElement.lang === 'ko-KR');
	await menu.waitFor({ state: 'hidden' });
	// A locale switch persists asynchronously; don't click the disabled listbox.
	await page.waitForFunction(
		() =>
			!document.querySelector('.language-select-trigger')?.hasAttribute('disabled') &&
			document.querySelector('.language-select-trigger')?.getAttribute('aria-busy') !== 'true'
	);
	for (let i = 0; i < locales.length; i++) {
		await page.waitForFunction(
			() =>
				!document.querySelector('.language-select-trigger')?.hasAttribute('disabled') &&
				document.querySelector('.language-select-trigger')?.getAttribute('aria-busy') !== 'true'
		);
		await trigger.click();
		await menu.waitFor();
		await options.nth(i).click();
		await page.waitForFunction((locale) => document.documentElement.lang === locale, locales[i]);
		await menu.waitFor({ state: 'hidden' });
		await page.waitForFunction(
			(name) => document.querySelector('.language-select-trigger strong')?.textContent === name,
			names[i]
		);
		await page.waitForFunction(
			() => !document.querySelector('.language-select-trigger')?.hasAttribute('disabled')
		);
		await page.screenshot({ path: 'artifacts/reimagined-languages/' + locales[i] + '.png' });
	}
	await page.setViewportSize({ width: 850, height: 580 });
	await trigger.click();
	await menu.waitFor();
	const compact = await menu.boundingBox();
	assert.ok(
		compact.x >= 0 &&
			compact.y >= 0 &&
			compact.x + compact.width <= 851 &&
			compact.y + compact.height <= 581,
		'Dropdown adapts to a short window'
	);
	await page.screenshot({ path: 'artifacts/reimagined-languages/dropdown-small.png' });
	await page.keyboard.press('Escape');
	await menu.waitFor({ state: 'hidden' });
	assert.deepEqual(errors, []);
	console.log(
		'PASS compact language dropdown, keyboard selection, responsive positioning and ten locales'
	);
} finally {
	await browser.close();
}
