import assert from 'node:assert/strict';
import { mkdir } from 'node:fs/promises';
import { withFixture } from './fixture.mjs';
const { chromium } = await import(process.env.PLAYWRIGHT_MODULE || 'playwright');
const browser = await chromium.launch({ headless: true });
const output = 'artifacts/instance-reference';
await mkdir(output, { recursive: true });
try {
	for (const style of ['modern', 'pixel']) {
		const page = await browser.newPage({ viewport: { width: 1440, height: 900 } });
		const errors = [];
		page.on('pageerror', (e) => errors.push(e.message));
		await page.addInitScript(() => {
			const native = HTMLCanvasElement.prototype.getContext;
			HTMLCanvasElement.prototype.getContext = function (type, ...args) {
				if (type.startsWith('webgl') || type === 'experimental-webgl') return null;
				return native.call(this, type, ...args);
			};
		});
		await page.addInitScript(withFixture({ language: 'en', theme: 'dark', mode: 'advanced' }));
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
		await page.locator('.deck-library input[type=search]').fill('Horizontes');
		await page.locator('.deck-library .instance-open').first().click();
		const detail = page.locator('.reference-instance');
		await detail.waitFor();
		await detail.locator('.reference-overview').waitFor();
		assert.equal(
			await detail
				.locator('.tab-btn')
				.filter({ hasText: /^Modpacks$/ })
				.count(),
			0
		);
		assert.equal(await detail.locator('.name-row button').count(), 0);
		assert.equal(await detail.locator('.reference-overview>.react-instance-panel').count(), 5);
		await page.screenshot({ path: output + '/' + style + '-overview.png' });
		await detail
			.locator('.tab-btn')
			.filter({ hasText: /^Mods$/ })
			.click();
		await detail.getByRole('button', { name: 'Browse', exact: true }).click();
		await detail.locator('.inline-explorer .result-row').first().waitFor();
		assert.ok(await detail.locator('.browse-categories').count());
		await detail.getByRole('checkbox', { name: 'Adventure', exact: true }).waitFor();
		await page.screenshot({ path: output + '/' + style + '-modrinth.png' });
		await page.setViewportSize({ width: 800, height: 600 });
		const tabs = detail.locator('.detail-workspace .tabs');
		assert.ok(
			await tabs.evaluate((el) => el.scrollWidth <= el.clientWidth + 1),
			'All tabs fit the compact workspace'
		);
		assert.equal(
			await detail
				.locator('.browse-categories h4')
				.filter({ hasText: /^Categories$/i })
				.count(),
			0
		);
		const provider = detail.locator('.content-providers button');
		await page.waitForFunction(() => {
			const [selected, idle] = document.querySelectorAll('.content-providers button');
			return (
				selected?.getAttribute('aria-pressed') === 'true' &&
				getComputedStyle(selected).backgroundColor !== getComputedStyle(idle).backgroundColor
			);
		});
		assert.equal(await provider.count(), 2);
		await page.screenshot({ path: output + '/' + style + '-modrinth-compact.png' });
		await detail.getByRole('button', { name: 'CurseForge', exact: true }).click();
		await detail.locator('.curse-result').first().waitFor();
		await detail.getByRole('checkbox', { name: 'Adventure and RPG' }).waitFor();
		assert.ok(
			await detail
				.locator('.curse-result')
				.first()
				.evaluate((el) => {
					const title = el.querySelector('strong').getBoundingClientRect();
					return title.right <= el.querySelector('.curse-actions').getBoundingClientRect().left;
				}),
			'Provider action buttons do not overlap the title'
		);
		await page.screenshot({ path: output + '/' + style + '-curse-compact.png' });
		await page.setViewportSize({ width: 1440, height: 900 });
		await detail.getByRole('checkbox', { name: 'Adventure and RPG' }).check();
		await page.waitForFunction(() =>
			window.__fixtureCommands.some(
				(v) => v.cmd === 'search_curseforge_mods' && v.args.categoryId === 1
			)
		);
		await detail.locator('.curse-result').first().waitFor();
		await detail.getByRole('button', { name: 'Versions', exact: true }).click();
		await detail.getByRole('button', { name: 'Install', exact: true }).click();
		await detail.getByText('Mod installed.', { exact: true }).waitFor();
		const invoked = await page.evaluate(() =>
			window.__fixtureCommands.find((v) => v.cmd === 'install_curseforge_mod')
		);
		assert.equal(invoked.args.projectId, 123);
		assert.equal(invoked.args.fileId, 456);
		await page.screenshot({ path: output + '/' + style + '-curseforge.png' });
		await detail.getByRole('combobox', { name: 'Version' }).selectOption('457');
		await detail.getByRole('button', { name: 'Manual download', exact: true }).click();
		await detail
			.getByRole('region', { name: 'Manual download' })
			.getByRole('button', { name: 'Select file' })
			.click();
		await page.waitForFunction(() =>
			window.__fixtureCommands.some((v) => v.cmd === 'import_curseforge_mod')
		);
		await detail.getByRole('region', { name: 'Manual download' }).waitFor({ state: 'hidden' });
		const imported = await page.evaluate(() =>
			window.__fixtureCommands.find((v) => v.cmd === 'import_curseforge_mod')
		);
		assert.equal(imported.args.fileId, 457);
		await detail.getByRole('button', { name: 'Installed', exact: true }).click();
		await detail.locator('.installed-entry').first().waitFor();
		await page.screenshot({ path: output + '/' + style + '-installed.png' });
		await detail
			.locator('.tab-btn')
			.filter({ hasText: /^Servers$/ })
			.click();
		await detail.locator('.instance-server-card').first().waitFor();
		await page.screenshot({ path: output + '/' + style + '-servers.png' });
		await detail
			.locator('.tab-btn')
			.filter({ hasText: /^Settings$/ })
			.click();
		await detail.locator('.instance-setting-row').first().waitFor();
		assert.ok(await detail.getByRole('searchbox', { name: 'Search settings' }).isVisible());
		await page.screenshot({ path: output + '/' + style + '-settings.png' });
		assert.deepEqual(errors, []);
		await page.close();
	}
	console.log('PASS instance layout and mocked provider routing in Modern and Pixel');
} finally {
	await browser.close();
}
