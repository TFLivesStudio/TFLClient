import assert from 'node:assert/strict';
import { mkdir, readFile } from 'node:fs/promises';
import { withFixture } from './fixture.mjs';

const { chromium } = await import(process.env.PLAYWRIGHT_MODULE || 'playwright');
const browser = await chromium.launch({
	headless: true,
	args: ['--enable-unsafe-swiftshader', '--use-angle=swiftshader'],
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
	await page.addInitScript(() => {
		if (window === window.top) return;
		window.addEventListener('pointermove', (event) => {
			if (event.isTrusted) window.__pointer = [event.clientX, event.clientY];
		});
		const locations = new WeakMap();
		const proto = WebGL2RenderingContext.prototype;
		const getUniformLocation = proto.getUniformLocation;
		const uniform4f = proto.uniform4f;
		proto.getUniformLocation = function (program, name) {
			const location = getUniformLocation.call(this, program, name);
			if (location) locations.set(location, name);
			return location;
		};
		proto.uniform4f = function (location, ...values) {
			if (locations.get(location) === 'uCursor') window.__shaderCursor = values;
			return uniform4f.call(this, location, ...values);
		};
		const drawArrays = proto.drawArrays;
		proto.drawArrays = function (...args) {
			drawArrays.apply(this, args);
			if (!window.__shaderCursor || window.__painted) return;
			const center = new Uint8Array(4);
			this.readPixels(
				Math.floor(this.drawingBufferWidth / 2),
				Math.floor(this.drawingBufferHeight / 2),
				1,
				1,
				this.RGBA,
				this.UNSIGNED_BYTE,
				center
			);
			window.__painted = center[3] > 25;
		};
	});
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
	assert.equal(await page.locator('iframe').count(), 0);
	const aurora = page.getByRole('button', { name: 'Soft Aurora', exact: true });
	await aurora.click();
	assert.equal(await aurora.getAttribute('aria-pressed'), 'true');
	await checkPlayback(page, '.background-live iframe');
	await page.getByRole('button', { name: 'Cerrar vista previa Soft Aurora', exact: true }).click();
	await page.locator('.background-live iframe').waitFor({ state: 'detached' });
	await aurora.click();
	await checkPlayback(page, '.background-live iframe');
	await page.locator('.background-panels').evaluate((node) => {
		node.scrollTop = 0;
	});
	await page.locator('.background-live iframe').waitFor({ state: 'detached' });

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
	await checkPlayback(page, '.deck-backdrop iframe');
	assert.notEqual(
		await page.locator('.deck-stage').evaluate((element) => getComputedStyle(element).clipPath),
		'none'
	);
	await page.screenshot({ path: `${output}/pixel-oled-800.png`, animations: 'disabled' });
	assert.equal(await page.locator('video').count(), 0);
	assert.equal(await page.getByRole('button', { name: 'Pausar fondo', exact: true }).count(), 0);
	const launch = page.locator('.deck-launch .vr-control.primary');
	const picker = page.locator('.deck-launch .deck-picker');
	const cuts = await launch.evaluate((node) => getComputedStyle(node).clipPath);
	assert.match(cuts, /^polygon\(0px 6px, 3px 6px, 3px 3px, 6px 3px, 6px 0px,/);
	const launchBounds = await launch.boundingBox();
	const pickerBounds = await picker.boundingBox();
	assert.ok(pickerBounds.x - (launchBounds.x + launchBounds.width) >= 6);

	await rail.getByRole('button', { name: 'Configuración' }).click();
	await settings.getByRole('button', { name: 'Apariencia', exact: true }).click();
	await settings.getByRole('button', { name: 'Claro', exact: true }).click();
	await page.locator('html[data-theme="light"]').waitFor({ state: 'attached' });
	await page.screenshot({ path: `${output}/pixel-light-settings-800.png`, animations: 'disabled' });
	await rail.getByRole('button', { name: 'Inicio', exact: true }).click();
	await checkPlayback(page, '.deck-backdrop iframe');
	await page.screenshot({ path: `${output}/pixel-light-800.png`, animations: 'disabled' });
	assert.deepEqual(failures, []);
	console.log(
		'PASS: uploads persist, the original Soft Aurora shader resizes and reacts to a trusted pointer in the gallery and Home, hidden effects unmount, Pixel and Light render.'
	);
} finally {
	await browser.close();
}

async function checkPlayback(page, selector) {
	const iframe = page.locator(selector);
	const effect = page.frameLocator(selector);
	const canvas = effect.locator('canvas');
	await canvas.waitFor();
	const frame = await (await iframe.elementHandle()).contentFrame();
	await frame.waitForFunction(() => {
		const canvas = document.querySelector('canvas');
		return canvas?.width >= innerWidth && canvas?.height >= innerHeight && window.__painted;
	});
	const rect = await iframe.boundingBox();
	await page.mouse.move(rect.x + rect.width * 0.24, rect.y + rect.height * 0.3);
	await frame.waitForFunction(() => window.__pointer && window.__shaderCursor?.[2] > 0.03);
}
