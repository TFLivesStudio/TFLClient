import assert from 'node:assert/strict';
import { mkdir } from 'node:fs/promises';
import { withFixture } from './fixture.mjs';

const { chromium } = await import(process.env.PLAYWRIGHT_MODULE || 'playwright');
const browser = await chromium.launch({
	headless: true,
	args: ['--enable-unsafe-swiftshader', '--use-angle=swiftshader'],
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
		await page.addInitScript(
			withFixture({ quality, mode: 'advanced', premium: true }, () => {
				window.__fixtureRunning = [{ name: 'Vanilla stories', account_uuid: 'fixture-account' }];
			})
		);
		await page.goto(process.env.VISUAL_URL || 'http://localhost:1423');
		await page.getByRole('heading', { name: 'Alex', exact: true }).waitFor();
		await page.screenshot({ path: `${output}/home-${width}.png` });
		const picker = page.getByRole('button', { name: 'Elegir instancia' });
		await picker.focus();
		await page.keyboard.press('Space');
		const options = page.getByRole('listbox');
		await options.waitFor();
		assert.equal(await options.getByRole('option').count(), 4);
		await page.screenshot({
			path: `${output}/instance-picker-${width}.png`,
			animations: 'disabled'
		});
		await page.keyboard.press('End');
		await page.keyboard.press('Enter');
		await page.getByRole('button', { name: 'Jugar TFL Client 1.8.9' }).waitFor();
		assert.ok(await picker.evaluate((element) => element === document.activeElement));

		await page.getByRole('button', { name: 'Jugar TFL Client 1.8.9' }).click();
		const warning = page.getByRole('alertdialog');
		await warning.getByRole('heading', { name: 'Ya hay otra instancia corriendo' }).waitFor();
		await page.keyboard.press('Escape');
		await warning.waitFor({ state: 'hidden' });
		assert.ok(
			!(await page.evaluate(() => window.__fixtureCommands.some(({ cmd }) => cmd === 'launch')))
		);

		const account = page.getByRole('button', { name: 'Alex', exact: true });
		await account.focus();
		await page.keyboard.press('ArrowDown');
		await page.getByRole('menuitem', { name: 'Gestionar cuentas' }).waitFor();
		await page.keyboard.press('Escape');
		assert.ok(await account.evaluate((element) => element === document.activeElement));

		await page.getByText('Información del equipo', { exact: true }).waitFor();
		const navigation = page.getByRole('navigation', { name: 'Espacios de trabajo' });
		await navigation.getByRole('button', { name: 'Servidores' }).click();
		await page.getByRole('heading', { name: 'Servidores', exact: true }).waitFor();
		assert.equal(
			await navigation.getByRole('button', { name: 'Servidores' }).getAttribute('aria-current'),
			'page'
		);
		const directory = page.getByRole('tabpanel');
		const search = directory.getByRole('searchbox');
		await search.fill('hypixel');
		await directory.getByRole('button', { name: /Hypixel.*42 ms.*12003/ }).click();
		await page.getByRole('dialog').waitFor();
		assert.equal(await page.locator('#join-address').inputValue(), 'mc.hypixel.net');
		await page.keyboard.press('Escape');
		await page.getByRole('dialog').waitFor({ state: 'hidden' });
		await search.fill('');
		await directory
			.locator('.public-server-card')
			.filter({ hasText: 'Hypixel' })
			.locator('.public-server-icon img')
			.waitFor();
		const next = directory.getByRole('button', { name: 'Página siguiente' });
		await next.click();
		assert.equal(
			await directory.locator('.public-server-card').filter({ hasText: 'Hypixel' }).count(),
			0
		);
		await page.screenshot({ path: `${output}/servers-${width}.png` });
		await page.getByRole('tab', { name: 'Mis instancias' }).click();
		assert.equal(await page.locator('.vr-library-row').count(), 1);
		await page.locator('.deck-servers .library-toolbar').waitFor();
		assert.equal(
			await page
				.locator('.deck-servers')
				.getByRole('button', { name: 'Crear servidor', exact: true })
				.count(),
			1
		);
		await navigation.getByRole('button', { name: 'Biblioteca' }).click();
		await page.locator('.deck-library').waitFor();
		await page.waitForFunction(() => document.querySelectorAll('.vr-library-row').length === 4);
		await page.getByRole('button', { name: 'Crear instancia', exact: true }).click();
		const dialog = page.getByRole('dialog');
		await dialog.locator('.creation-options').waitFor();
		assert.deepEqual(await dialog.locator('.creation-options strong').allTextContents(), [
			'Personalizada',
			'Modpack',
			'TFL Selection',
			'Importar'
		]);
		await dialog.getByRole('button', { name: /Modpack/ }).click();
		const modpackDialog = page.getByRole('dialog');
		await modpackDialog.getByRole('textbox', { name: 'Buscar modpacks en Modrinth' }).waitFor();
		await page.keyboard.press('Escape');
		await modpackDialog.waitFor({ state: 'hidden' });
		await page.screenshot({ path: `${output}/library-${width}.png` });
		const tile = page
			.locator('.library-items.compact-items .vr-library-row')
			.filter({ hasText: 'Horizontes' });
		await tile.waitFor();
		assert.equal(await tile.locator('button').count(), 2);
		assert.equal(await page.getByRole('button', { name: 'Cuadrícula', exact: true }).count(), 0);
		await page.getByRole('button', { name: 'Jugar Horizontes', exact: true }).click();
		await page.getByRole('alertdialog').getByRole('button', { name: 'Abrir igual' }).click();
		await page.waitForFunction(() =>
			window.__fixtureCommands.some(
				(entry) => entry.cmd === 'launch' && entry.args.instanceName === 'Horizontes'
			)
		);
		assert.equal(await navigation.getByRole('button', { name: 'Explorar' }).count(), 0);
		await navigation.getByRole('button', { name: 'Estudio de personaje' }).click();
		const studio = page.getByRole('region', { name: 'Estudio de personaje' });
		await studio.waitFor();
		assert.equal(await page.getByRole('dialog').count(), 0);
		const studioCanvas = studio.locator('canvas');
		await studioCanvas.waitFor();
		assert.equal(
			await studioCanvas.evaluate((element) => getComputedStyle(element).cursor),
			'grab'
		);
		assert.equal(await studio.getByText('Arrastra para girar').count(), 0);
		assert.equal(
			await page.locator('main:visible').evaluate((element) => getComputedStyle(element).overflowY),
			'hidden'
		);
		await page.screenshot({ path: `${output}/studio-${width}.png` });
		await navigation.getByRole('button', { name: 'Configuración' }).click();
		await page.locator('.settings-refresh.workspace-panel').waitFor();
		assert.equal(await page.getByRole('dialog').count(), 0);
		await page.getByRole('button', { name: 'Apariencia', exact: true }).click();
		await page.screenshot({ path: `${output}/settings-${width}.png` });
		assert.equal(
			await page
				.getByRole('button', { name: 'Configuración', exact: true })
				.getAttribute('aria-current'),
			'page'
		);
		await page
			.locator('html[data-quality="experience"][data-material="soft-glass"]')
			.waitFor({ state: 'attached' });
		assert.equal(await page.getByText('Calidad visual del launcher', { exact: true }).count(), 0);
		assert.ok(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth));
		assert.deepEqual(errors, []);
		await page.close();
	}
	console.log(
		'PASS: Headless UI picker, account menu and launch warning, server join, workspaces and visual defaults.'
	);
} finally {
	await browser.close();
}
