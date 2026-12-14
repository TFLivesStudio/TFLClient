// Real layout and backing-buffer checks on the production React build, with isolated IPC.
import assert from 'node:assert/strict';
import { mkdir } from 'node:fs/promises';
import { withFixture } from './fixture.mjs';
const { chromium } = await import(process.env.PLAYWRIGHT_MODULE || 'playwright');
const browser = await chromium.launch({
	headless: true,
	args: ['--enable-unsafe-swiftshader', '--use-angle=swiftshader']
});
const url = process.env.VISUAL_URL || 'http://localhost:1423',
	output = 'artifacts/reimagined-layout';
await mkdir(output, { recursive: true });
const errors = [];
try {
	for (const scale of [1, 2]) {
		const page = await browser.newPage({
			viewport: { width: 1100, height: 700 },
			deviceScaleFactor: scale
		});
		page.on('pageerror', (e) => errors.push(e.message));
		await page.addInitScript(withFixture({ premium: false, skin: true, username: 'Dream' }));
		await page.goto(url);
		const canvas = page.locator('.deck-avatar .react-skin-view canvas');
		await page.waitForFunction(
			() =>
				document.querySelector('.deck-avatar .react-skin-view')?.dataset.characterState === 'ready',
			undefined,
			{ timeout: 30000, polling: 100 }
		);
		const inspect = () =>
			canvas.evaluate((el) => ({
				width: el.width,
				height: el.height,
				cssWidth: el.getBoundingClientRect().width,
				cssHeight: el.getBoundingClientRect().height,
				rendering: getComputedStyle(el).imageRendering
			}));
		await page
			.waitForFunction(
				() => {
					const c = document.querySelector('.deck-avatar .react-skin-view canvas');
					if (!c) return false;
					const r = c.getBoundingClientRect();
					return r.width > 0 && c.width >= r.width * 1.8;
				},
				undefined,
				{ timeout: 10000, polling: 100 }
			)
			.catch(() => {});
		const small = await inspect();
		console.log('avatar initial DPR ' + scale, JSON.stringify(small));
		assert.ok(
			small.width >= small.cssWidth * 1.8,
			'supersampled backing buffer: ' + JSON.stringify(small)
		);
		assert.equal(small.rendering, 'auto');
		await page.evaluate(
			() => (window.__avatarCanvas = document.querySelector('.deck-avatar .react-skin-view canvas'))
		);
		await page.setViewportSize({ width: 1920, height: 1080 });
		await page.waitForFunction(
			(previousHeight) => {
				const el = window.__avatarCanvas;
				return (
					el &&
					el.height > previousHeight &&
					el.getBoundingClientRect().height > 300 &&
					el.height >= el.getBoundingClientRect().height * 1.4
				);
			},
			small.height,
			{ timeout: 15000, polling: 100 }
		);
		const large = await inspect();
		console.log('avatar maximized DPR ' + scale, JSON.stringify(large));
		assert.ok(large.height > small.height, 'actual GPU buffer grows in maximized view');
		const bounds = await page.evaluate(() => {
			const c = document.querySelector('.deck-avatar canvas'),
				h = document.querySelector('.deck-sky h1'),
				a = document.querySelector('.deck-avatar');
			const cr = c.getBoundingClientRect(),
				hr = h.getBoundingClientRect(),
				ar = a.getBoundingClientRect();
			return { top: cr.top, bottom: cr.bottom, name: hr.bottom, slot: ar.bottom };
		});
		assert.ok(
			bounds.top >= bounds.name - 1 && bounds.bottom <= bounds.slot + 1,
			'avatar remains below username and inside its slot: ' + JSON.stringify(bounds)
		);
		assert.ok(large.width >= large.cssWidth * 1.4);
		assert.ok(large.width * large.height <= 2200000);
		assert.equal(
			await page.evaluate(
				() =>
					window.__avatarCanvas === document.querySelector('.deck-avatar .react-skin-view canvas')
			),
			true
		);
		await page.screenshot({ path: output + '/avatar-dpr' + scale + '.png' });
		await page.close();
	}
	for (const [width, height, mode, language] of [
		[960, 920, 'simple', 'es'],
		[620, 540, 'advanced', 'en'],
		[800, 600, 'advanced', 'es'],
		[620, 900, 'advanced', 'en']
	]) {
		const page = await browser.newPage({ viewport: { width, height } });
		page.on('pageerror', (e) => errors.push(e.message));
		await page.addInitScript(
			withFixture(
				{ logWindow: true, telemetry: true, mode, language },
				({ language }) => {
					const invoke = window.__TAURI_INTERNALS__.invoke;
					window.__TAURI_INTERNALS__.invoke = async (cmd, args) => {
						const result = await invoke(cmd, args);
						if (cmd === 'get_settings' && result)
							return { ...result, locale: language === 'en' ? 'en-US' : 'es-419' };
						return result;
					};
				},
				{ language }
			)
		);
		await page.goto(url);
		await page.waitForFunction(
			() =>
				document.querySelectorAll('.react-console-view [data-console-metric]').length === 6 &&
				Number.parseFloat(
					document.querySelector('[data-console-metric="cpu"] .metric-value')?.textContent
				) > 0,
			undefined,
			{ timeout: 30000, polling: 100 }
		);
		const sizes = await page.evaluate(() => {
			const metrics = document.querySelector('.react-console-view .react-metrics'),
				slot = document.querySelector('.charts-slot'),
				layout = document.querySelector('.react-console-layout'),
				log = document.querySelector('.react-log-block');
			const outer = layout.getBoundingClientRect(),
				cards = [...metrics.querySelectorAll('.chart-card')].map((el) => {
					const r = el.getBoundingClientRect();
					return {
						top: r.top,
						bottom: r.bottom,
						left: r.left,
						right: r.right,
						content: el.scrollHeight,
						height: el.clientHeight
					};
				});
			return {
				cards,
				outer: { top: outer.top, bottom: outer.bottom, left: outer.left, right: outer.right },
				metricsOverflow: getComputedStyle(metrics).overflowY,
				slotOverflow: getComputedStyle(slot).overflowY,
				logHeight: log.getBoundingClientRect().height,
				logOverflow: getComputedStyle(log).overflowY
			};
		});
		assert.notEqual(sizes.metricsOverflow, 'auto');
		assert.notEqual(sizes.slotOverflow, 'auto');
		assert.ok(sizes.logHeight >= 55, 'log has usable height: ' + JSON.stringify(sizes));
		for (const card of sizes.cards)
			assert.ok(
				card.top >= sizes.outer.top - 1 &&
					card.bottom <= sizes.outer.bottom + 1 &&
					card.left >= sizes.outer.left - 1 &&
					card.right <= sizes.outer.right + 1 &&
					card.content <= card.height + 3,
				'all charts visible: ' + JSON.stringify(sizes)
			);
		await page.evaluate(() => {
			for (let i = 0; i < 150; i++)
				window.__fixtureEmit('InstanceLogLine', {
					instance: 'Horizontes',
					stream: 'stdout',
					line: '[main/INFO]: test line ' + i
				});
		});
		await page.waitForFunction(() => {
			const l = document.querySelector('.react-log-block');
			return l.scrollHeight > l.clientHeight;
		});
		assert.equal(sizes.logOverflow, 'auto');
		if (mode === 'advanced') {
			await page.locator('.react-metrics [data-console-metric="cpu"] button').first().click();
			await page.locator('.metric-detail-dialog[open]').waitFor();
			await page.keyboard.press('Escape');
		}
		await page.screenshot({
			path: output + '/console-' + width + 'x' + height + '-' + mode + '.png'
		});
		console.log('PASS console ' + width + 'x' + height + ' ' + mode + ' ' + language);
		await page.close();
	}

	// Navigation and layout regressions reported from the installed Windows preview.
	const page = await browser.newPage({ viewport: { width: 1920, height: 1080 } });
	page.on('pageerror', (e) => errors.push(e.message));
	await page.addInitScript(
		withFixture(
			{ premium: false, skin: true, username: 'Dream', theme: 'light', mode: 'advanced' },
			() => {
				localStorage.setItem('tfl-visual-refresh-v1', JSON.stringify({ style: 'pixel' }));
				const invoke = window.__TAURI_INTERNALS__.invoke;
				window.__TAURI_INTERNALS__.invoke = async (cmd, args) => {
					if (cmd === 'mcp_status')
						return {
							enabled: false,
							sidecar_path: 'tflclient-mcp.exe',
							clients: [],
							plans: [],
							audit: []
						};
					return invoke(cmd, args);
				};
			}
		)
	);
	await page.goto(url);
	const rail = page.locator('.deck-rail button');
	await page.waitForFunction(
		() =>
			document.querySelector('.deck-avatar .react-skin-view')?.dataset.characterState === 'ready',
		undefined,
		{ timeout: 30000, polling: 100 }
	);
	const profiles = () =>
		page.evaluate(
			() => window.__fixtureCommands.filter((x) => x.cmd === 'get_character_profile').length
		);
	const first = await profiles();
	await page.evaluate(() => {
		window.__studioFallback = false;
		new MutationObserver(() => {
			if (document.querySelector('.react-studio-scope .animated-fallback'))
				window.__studioFallback = true;
		}).observe(document, { subtree: true, childList: true });
	});
	await rail.nth(3).click();
	await page.waitForFunction(
		() =>
			document.querySelector('.react-studio-scope .react-skin-view')?.dataset.characterState ===
			'ready',
		undefined,
		{ timeout: 30000, polling: 100 }
	);
	assert.equal(await profiles(), first, 'Studio reuses the resolved Home profile');
	assert.equal(
		await page.evaluate(() => window.__studioFallback),
		false,
		'No temporary 2D avatar in Studio'
	);
	await page.screenshot({ path: output + '/studio-light-pixel.png' });
	await rail.nth(1).click();
	await page.locator('.deck-library').waitFor();
	const width = await page.locator('.deck-library').evaluate((el) => ({
		library: el.getBoundingClientRect().width,
		available: el.parentElement.clientWidth
	}));
	assert.ok(
		Math.abs(width.library - width.available) < 4,
		'Library fills the complete workspace: ' + JSON.stringify(width)
	);
	await page.screenshot({ path: output + '/library-maximized-light.png' });
	await page.locator('.deck-library .instance-open').first().click();
	await page.locator('.instance-detail .tab-btn').first().waitFor();
	const tabs = page.locator('.instance-detail .tab-btn');
	assert.ok((await tabs.count()) > 1);
	await tabs.nth(1).click();
	const active = page.locator('.instance-detail .tab-btn.active');
	await active.waitFor();
	assert.ok(await active.locator('span').isVisible());
	assert.ok(await active.locator('svg').isVisible());
	// Sample the selected colors after the transition from the transparent idle state.
	await active.evaluate(async (el) => {
		await new Promise((resolve) => requestAnimationFrame(resolve));
		await Promise.all(
			el
				.getAnimations()
				.filter((a) => a.transitionProperty)
				.map((a) => a.finished)
		);
	});
	const contrast = await active.evaluate((el) => {
		const ctx = document.createElement('canvas').getContext('2d');
		function lum(color) {
			ctx.clearRect(0, 0, 1, 1);
			ctx.fillStyle = color;
			ctx.fillRect(0, 0, 1, 1);
			const d = ctx.getImageData(0, 0, 1, 1).data;
			return [...d]
				.slice(0, 3)
				.map((v) => v / 255)
				.map((v) => (v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4))
				.reduce((s, v, i) => s + v * [0.2126, 0.7152, 0.0722][i], 0);
		}
		const a = lum(getComputedStyle(el).color),
			b = lum(getComputedStyle(el).backgroundColor);
		return (Math.max(a, b) + 0.05) / (Math.min(a, b) + 0.05);
	});
	assert.ok(contrast >= 4.5, 'Selected instance tab contrast ' + contrast);
	await rail.nth(4).click();
	await page.locator('.settings-refresh.workspace-panel').waitFor();
	await page.locator('.panel-tabs .ptab').nth(1).click();
	const preview = page.locator('.home-organization-preview');
	await preview.waitFor();
	await page.setViewportSize({ width: 1100, height: 700 });
	await page.waitForTimeout(350);
	const short = await preview.boundingBox();
	await page.setViewportSize({ width: 1100, height: 1000 });
	await page.waitForTimeout(350);
	const tall = await preview.boundingBox();
	assert.ok(tall.height > short.height, 'Home organization preview grows vertically');
	await preview.scrollIntoViewIfNeeded();
	await page.screenshot({ path: output + '/organization-tall.png' });
	await page.locator('.settings-search input').fill('MCP');
	const result = page.locator('.settings-result').first();
	await result.waitFor();
	await result.click();
	const switches = page.locator('.integrations input[role="switch"]');
	await switches.first().waitFor();
	assert.ok((await switches.count()) >= 4);
	const appearance = await switches.first().evaluate((el) => ({
		appearance: getComputedStyle(el).appearance,
		width: el.getBoundingClientRect().width,
		height: el.getBoundingClientRect().height
	}));
	assert.equal(appearance.appearance, 'none');
	assert.ok(appearance.width >= appearance.height * 1.5, 'MCP control is a switch, not a marker');
	await page.screenshot({ path: output + '/mcp-switches.png' });
	await page.close();
	console.log(
		'PASS Studio cache, maximized library, selected-tab contrast, vertical organization and MCP switches'
	);

	assert.deepEqual(errors, []);
	console.log('PASS responsive avatar supersampling and live console layouts');
} finally {
	await browser.close();
}
