import assert from 'node:assert/strict';
import { mkdir } from 'node:fs/promises';
import { withFixture } from './fixture.mjs';
const {chromium}=await import(process.env.PLAYWRIGHT_MODULE||'playwright');
const browser=await chromium.launch({headless:true,args:['--enable-unsafe-swiftshader','--use-angle=swiftshader']});
const page=await browser.newPage({viewport:{width:1200,height:820}});
const locales=['en-US','es-419','pt-BR','de-DE','ru-RU','hi-IN','ja-JP','fr-FR','tr-TR','ko-KR'];
const names=['English','Español','Português','Deutsch','Русский','हिन्दी','日本語','Français','Türkçe','한국어'];
const errors=[];
page.on('pageerror',error=>errors.push(error.message));
try {
 await page.addInitScript(withFixture({language:'en',skin:true}));
 await page.goto(process.env.VISUAL_URL||'http://localhost:1423');
 await page.locator('.deck-rail button').nth(4).click();
 await page.locator('.settings-refresh.workspace-panel').waitFor();
 const options=page.locator('.language-option');
 assert.equal(await options.count(),10);
 assert.deepEqual(await options.locator('strong').allTextContents(),names);
 await page.waitForFunction(()=>[...document.querySelectorAll('.language-option img')].every(img=>img.complete&&img.naturalWidth>0));
 await mkdir('artifacts/reimagined-languages',{recursive:true});
 for(let i=0;i<locales.length;i++){
  await options.nth(i).click();
  await page.waitForFunction(locale=>document.documentElement.lang===locale,locales[i]);
  await page.waitForFunction(index=>document.querySelectorAll('.language-option')[index]?.getAttribute('aria-pressed')==='true',i);
  await page.screenshot({path:'artifacts/reimagined-languages/'+locales[i]+'.png'});
 }
 assert.deepEqual(errors,[]);
 console.log('All ten built-in language options switched successfully.');
}finally{await browser.close();}
