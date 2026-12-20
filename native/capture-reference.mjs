// Same isolated browser fixture as RC8's own visual tests.
// Dusk is deterministic, so it is the comparison baseline for both renderers.
import { mkdir } from 'node:fs/promises';
import { withFixture } from '../tests/visual/fixture.mjs';
// Prevent a stalled external font request from hanging the entire visual job.
// Explicitly await document.fonts with a timeout and record its result.
process.env.PW_TEST_SCREENSHOT_NO_FONTS_READY = '1';
const { chromium } = await import(process.env.PLAYWRIGHT_MODULE || 'playwright');
const out = 'artifacts/gpui-reference';
await mkdir(out, {recursive:true});
const browser = await chromium.launch({headless:true,args:['--enable-unsafe-swiftshader','--use-angle=swiftshader']});
try {
  for (const [style, theme] of [['pixel','dark'],['modern','light'],['pixel','oled']]) {
    const page = await browser.newPage({viewport:{width:1280,height:820},deviceScaleFactor:1});
    await page.route('**/*', (route) => {
      const url = new URL(route.request().url());
      if (url.protocol === 'http:' || url.protocol === 'https:') {
        const base = new URL(process.env.VISUAL_URL || 'http://localhost:1423');
        if (url.host !== base.host) return route.abort();
      }
      return route.continue();
    });
    await page.addInitScript(withFixture({username:'Alex',theme:theme==='light'?'light':'dark',mode:'advanced'}));
    await page.addInitScript(({style,theme})=>{
      localStorage.setItem('tfl-visual-refresh-v1',JSON.stringify({style,pixelType:'readable',customAccent:'#3b82f6'}));
      localStorage.setItem('tfl-surface',theme==='oled'?'oled':'obsidian');
      localStorage.setItem('tfl-background-v1','static:dusk');
    },{style,theme});
    await page.goto(process.env.VISUAL_URL||'http://localhost:1423');
    await page.locator('.deck-home').waitFor({timeout:30000});
    await page.waitForTimeout(1300);
    console.log('Font status:', await page.evaluate(() => Promise.race([document.fonts.ready.then(() => document.fonts.status),new Promise(resolve=>setTimeout(()=>resolve('font timeout'),5000))])));

    await page.screenshot({path:out+'/home-'+style+'-'+theme+'.png'});
    await page.locator('.deck-rail button').nth(1).click();
    await page.locator('.compact-library .instance-open').first().waitFor();
    await page.waitForTimeout(400);
    await page.screenshot({path:out+'/library-'+style+'-'+theme+'.png'});
    await page.locator('.compact-library .instance-open').first().click();
    await page.locator('.reference-instance').waitFor();
    await page.waitForTimeout(400);
    await page.screenshot({path:out+'/detail-'+style+'-'+theme+'.png'});
    await page.locator('.deck-rail button').nth(3).click();
    await page.locator('.studio-refresh').waitFor();
    await page.waitForTimeout(400);
    await page.screenshot({path:out+'/studio-'+style+'-'+theme+'.png'});
    await page.locator('.deck-rail button').nth(4).click();
    await page.locator('.settings-refresh').waitFor();
    const appearance=page.locator('.panel-tabs .ptab').filter({hasText:/apariencia|appearance/i});
    await appearance.first().click();
    await page.locator('.style-option').first().waitFor();
    await page.waitForTimeout(400);
    await page.screenshot({path:out+'/settings-'+style+'-'+theme+'.png'});
    await page.close();
  }
} finally { await browser.close(); }
