import assert from 'node:assert/strict';
import { mkdir, readFile } from 'node:fs/promises';
import { withFixture } from './fixture.mjs';

const { chromium } = await import(process.env.PLAYWRIGHT_MODULE || 'playwright');
const browser = await chromium.launch({
	headless: true,
	args: ['--disable-gpu', '--disable-webgl'],
	...(process.env.CHROMIUM_PATH ? { executablePath: process.env.CHROMIUM_PATH } : {})
});
const output = process.env.VISUAL_OUTPUT || 'artifacts/background-settings';
await mkdir(output, { recursive: true });
try {
	const page = await browser.newPage({ viewport: { width: 800, height: 600 } });
	page.setDefaultTimeout(12000);
	const failures = [];
	page.on('pageerror', (error) => failures.push(error.message));
	await page.addInitScript(withFixture({ quality: 'Lite', theme: 'light' }));
	await page.goto(process.env.VISUAL_URL || 'http://localhost:1423');
	const rail = page.getByRole('navigation', { name: 'Espacios de trabajo' });
	const settings = page.getByRole('region', { name: 'Ajustes' });
	await rail.getByRole('button', { name: 'Configuración' }).click();
	await settings.waitFor();
	const main = page.locator('main.main-content');
	assert.equal(await main.evaluate((node) => getComputedStyle(node).overflowY), 'hidden');

	await settings.getByRole('button', { name: 'Fondos', exact: true }).click();
	const staticTab = page.getByRole('tab', { name: 'Estáticos' });
	assert.equal(await staticTab.getAttribute('aria-selected'), 'true');
	assert.equal(await page.locator('.background-card').count(), 1);
	const fileName = 'custom-background';
	const png = await readFile(new URL('../../static/scenes/lobby-dusk.png', import.meta.url));
	await page
		.locator('.background-upload input')
		.setInputFiles({ name: fileName + '.png', mimeType: 'image/png', buffer: png });
	const custom = page.getByRole('button', { name: fileName, exact: true });
	await custom.waitFor();
	assert.equal(await custom.getAttribute('aria-pressed'), 'true');
	await page.reload();
	await rail.getByRole('button', { name: 'Configuración' }).click();
	await settings.getByRole('button', { name: 'Fondos', exact: true }).click();
	await custom.waitFor();
	assert.equal(await custom.getAttribute('aria-pressed'), 'true');
	await page.getByRole('button', { name: 'Eliminar fondo ' + fileName }).click();
	await custom.waitFor({ state: 'detached' });
	await page.getByRole('tab', { name: 'Animados' }).click();
	assert.equal(await page.locator('.background-card').count(), 68);
	const threeColumns = await page
		.locator('.background-grid')
		.evaluate((element) => getComputedStyle(element).gridTemplateColumns.split(' ').length);
	assert.equal(threeColumns, 3);
	await page.screenshot({ path: `${output}/animated-800.png`, animations: 'disabled' });
	const aurora = page.getByRole('button', { name: 'Soft Aurora', exact: true });
	await aurora.click();
	assert.equal(await aurora.getAttribute('aria-pressed'), 'true');
	await checkPlayback(page, '.background-live video');
	const aero = page.getByRole('button', { name: 'Aero Shards', exact: true });
	await aero.click();
	await checkPlayback(page, '.background-live video');
	assert.equal(await page.locator('.background-live video').count(), 1);
	await page.getByRole('button', { name: 'Pausar Aero Shards', exact: true }).click();
	await page.locator('.background-live video').waitFor({ state: 'detached' });

	await settings.getByRole('button', { name: 'Apariencia', exact: true }).click();
	await settings.getByRole('button', { name: /^Pixel/ }).click();
	await page.locator('html[data-visual="pixel"]').waitFor({ state: 'attached' });
	await settings.getByRole('button', { name: 'OLED', exact: true }).click();
	await page.locator('html[data-surface="oled"]').waitFor({ state: 'attached' });
	const quickPlay = settings.getByRole('switch', { name: 'Acceso rápido' });
	await quickPlay.click();
	assert.equal(await page.locator('.home-organization-preview .deck-quick').count(), 0);
	await quickPlay.click();
	assert.equal(await page.locator('.home-organization-preview .deck-quick').count(), 1);
	await page.screenshot({ path: `${output}/home-organization-800.png`, animations: 'disabled' });
	await rail.getByRole('button', { name: 'Inicio', exact: true }).click();
	await checkPlayback(page, '.deck-backdrop video');
	assert.notEqual(
		await page.locator('.deck-stage').evaluate((element) => getComputedStyle(element).clipPath),
		'none'
	);
	await page.screenshot({ path: `${output}/pixel-oled-800.png`, animations: 'disabled' });
	await page.getByRole('button', { name: 'Pausar fondo', exact: true }).click();
	await page.locator('.deck-backdrop video').waitFor({ state: 'detached' });
	const dimensions = await page
		.locator('.deck-backdrop img')
		.evaluate((image) => [image.naturalWidth, image.naturalHeight]);
	assert.deepEqual(dimensions, [960, 540]);
	await page.getByRole('button', { name: 'Reproducir fondo', exact: true }).click();
	await checkPlayback(page, '.deck-backdrop video');
	const launch = page.locator('.deck-launch .vr-control.primary');
	const picker = page.locator('.deck-launch .deck-picker');
	const cuts = await launch.evaluate((node) => getComputedStyle(node).clipPath);
	assert.match(cuts, /^polygon\(2px 0px,/);
	const launchBounds = await launch.boundingBox();
	const pickerBounds = await picker.boundingBox();
	assert.ok(pickerBounds.x - (launchBounds.x + launchBounds.width) >= 6);

	await rail.getByRole('button', { name: 'Configuración' }).click();
	await settings.getByRole('button', { name: 'Apariencia', exact: true }).click();
	await settings.getByRole('button', { name: 'Claro', exact: true }).click();
	await page.locator('html[data-theme="light"]').waitFor({ state: 'attached' });
	await page.screenshot({ path: `${output}/pixel-light-settings-800.png`, animations: 'disabled' });
	await rail.getByRole('button', { name: 'Inicio', exact: true }).click();
	await checkPlayback(page, '.deck-backdrop video');
	await page.screenshot({ path: `${output}/pixel-light-800.png`, animations: 'disabled' });
	assert.deepEqual(failures, []);
	console.log(
		'PASS: images persist, gallery and Home play 960×540 loops without WebGL, only one clip plays, Pixel actions are spaced, Light and OLED render.'
	);
} finally {
	await browser.close();
}

async function checkPlayback(page, selector) {
	await page.waitForFunction((query) => {
		const video = document.querySelector(query);
		return video?.videoWidth === 960 && video.videoHeight === 540 && video.currentTime > 0.12;
	}, selector);
}
