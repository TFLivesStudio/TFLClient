import assert from 'node:assert/strict';
import { mkdir } from 'node:fs/promises';
import { withFixture } from './fixture.mjs';

const { chromium } = await import(process.env.PLAYWRIGHT_MODULE || 'playwright');
const browser = await chromium.launch({
	headless: true,
	...(process.env.CHROMIUM_PATH ? { executablePath: process.env.CHROMIUM_PATH } : {})
});
const output = process.env.VISUAL_OUTPUT || 'artifacts/reimagined';
await mkdir(output, { recursive: true });
try {
	for (const [width, height, quality] of [
		[800, 600, 'Lite'],
		[1280, 720, 'Balanced']
	]) {
		const page = await browser.newPage({ viewport: { width, height } });
		const errors = [];
		page.on('pageerror', (error) => errors.push(error.message));
		await page.addInitScript(withFixture({ quality, mode: 'advanced', premium: true }));
		await page.goto(process.env.VISUAL_URL || 'http://localhost:1423');
		await page.getByRole('heading', { name: 'Horizontes', exact: true }).waitFor();
		await page.screenshot({ path: `${output}/home-${width}.png` });
		const navigation = page.getByRole('navigation', { name: 'Espacios de trabajo' });
		await navigation.getByRole('button', { name: 'Servidores' }).click();
		await page.getByRole('heading', { name: 'Servidores', exact: true }).waitFor();
		assert.equal(
			await navigation.getByRole('button', { name: 'Servidores' }).getAttribute('aria-current'),
			'page'
		);
		assert.equal(await page.locator('.vr-library-row').count(), 1);
		await page.screenshot({ path: `${output}/servers-${width}.png` });

		const toolbar = page.locator('[data-tfl-material="toolbar"]');
		const blur = await toolbar.evaluate((element) => getComputedStyle(element).backdropFilter);
		assert.equal(blur !== 'none', quality === 'Balanced');

		const search = page.getByRole('searchbox');
		await search.fill('No existing server');
		await page.getByRole('heading', { name: 'No hay servidores en esta vista' }).waitFor();
		await page.getByRole('button', { name: 'Restablecer filtros' }).click();
		await page.locator('.vr-library-row').waitFor();
		assert.equal(await search.inputValue(), '');

		await page
			.getByRole('region', { name: 'Servidores guardados' })
			.getByRole('button')
			.first()
			.click();
		await page.getByRole('dialog').waitFor();
		assert.equal(await page.locator('#join-address').inputValue(), 'play.example.test');
		await page.keyboard.press('Escape');
		await page.getByRole('dialog').waitFor({ state: 'hidden' });

		await navigation.getByRole('button', { name: 'Biblioteca' }).click();
		await page.getByRole('heading', { name: 'Biblioteca', exact: true }).waitFor();
		assert.equal(await page.locator('.vr-library-row').count(), 5);
		await page.screenshot({ path: `${output}/library-${width}.png` });
		await page.getByRole('button', { name: 'Cuadrícula', exact: true }).click();
		const tile = page
			.locator('.library-items.grid .vr-library-row')
			.filter({ hasText: 'Horizontes' });
		await tile.waitFor();
		const wallpaper = await tile.evaluate((card) => getComputedStyle(card).backgroundImage);
		assert.match(wallpaper, /minecraft-1\.21\.1\.webp/);
		await page.getByRole('button', { name: 'Jugar Horizontes', exact: true }).click();
		await page.waitForFunction(() =>
			window.__fixtureCommands.some(
				(entry) => entry.cmd === 'launch' && entry.args.instanceName === 'Horizontes'
			)
		);
		await navigation.getByRole('button', { name: 'Explorar' }).click();
		await page.locator('.tfl-editorial-art').evaluate((image) => image.decode());
		await page.screenshot({ path: `${output}/discover-${width}.png` });
		await navigation.getByRole('button', { name: 'Estudio de personaje' }).click();
		const studio = page.getByRole('region', { name: 'Estudio de personaje' });
		await studio.waitFor();
		assert.equal(await page.getByRole('dialog').count(), 0);
		await page.screenshot({ path: `${output}/studio-${width}.png` });
		await navigation.getByRole('button', { name: 'Configuración' }).click();
		await page.getByRole('region', { name: 'Ajustes' }).waitFor();
		assert.equal(await page.getByRole('dialog').count(), 0);
		await page.getByRole('button', { name: 'Apariencia', exact: true }).click();
		await page.screenshot({ path: `${output}/settings-${width}.png` });
		assert.equal(
			await page
				.getByRole('button', { name: 'Configuración', exact: true })
				.getAttribute('aria-current'),
			'page'
		);
		await page.emulateMedia({ reducedMotion: 'reduce' });
		const automatic = page.getByRole('button', { name: /^Automático/ });
		await automatic.click();
		await page.locator('html[data-quality="lite"]').waitFor({ state: 'attached' });
		assert.equal(await automatic.getAttribute('aria-pressed'), 'true');
		assert.equal(
			await page.evaluate(
				() => JSON.parse(localStorage.getItem('tfl-visual-refresh-v1')).autoQuality
			),
			true
		);
		await page.getByRole('button', { name: /^Balanced/ }).click();
		await page.locator('html[data-quality="balanced"]').waitFor({ state: 'attached' });
		assert.equal(await automatic.getAttribute('aria-pressed'), 'false');
		assert.ok(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth));
		assert.deepEqual(errors, []);
		await page.close();
	}
	console.log(
		'PASS: React workspaces, server filter, join dialog, character studio and glass fallback.'
	);
} finally {
	await browser.close();
}
