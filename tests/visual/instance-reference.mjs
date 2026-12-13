import assert from 'node:assert/strict';
import {mkdir} from 'node:fs/promises';
import {withFixture} from './fixture.mjs';
const {chromium}=await import(process.env.PLAYWRIGHT_MODULE||'playwright');
const browser=await chromium.launch({headless:true});
const output='artifacts/instance-reference';await mkdir(output,{recursive:true});
try{
 for(const style of ['modern','pixel']){
  const page=await browser.newPage({viewport:{width:1440,height:900}});
  const errors=[];page.on('pageerror',e=>errors.push(e.message));
  await page.addInitScript(()=>{const native=HTMLCanvasElement.prototype.getContext;HTMLCanvasElement.prototype.getContext=function(type,...args){if(type.startsWith('webgl')||type==='experimental-webgl')return null;return native.call(this,type,...args);};});
  await page.addInitScript(withFixture({language:'en',theme:'dark',mode:'advanced'}));
  await page.addInitScript(s=>localStorage.setItem('tfl-visual-refresh-v1',JSON.stringify({style:s,pixelType:'readable'})),style);
  await page.goto(process.env.VISUAL_URL||'http://localhost:1423');
  await page.locator('.deck-rail button').nth(1).click();
  await page.locator('.deck-library input[type=search]').fill('Horizontes');
  await page.locator('.deck-library .instance-open').first().click();
  const detail=page.locator('.reference-instance');await detail.waitFor();
  await detail.locator('.reference-overview').waitFor();
  assert.equal(await detail.locator('.reference-overview>.react-instance-panel').count(),5);
  await page.screenshot({path:output+'/'+style+'-overview.png'});
  await detail.locator('.tab-btn').filter({hasText:/^Mods$/}).click();
  await detail.getByRole('button',{name:'Browse',exact:true}).click();
  await detail.locator('.inline-explorer .result-row').first().waitFor();
  assert.ok(await detail.locator('.browse-categories').count());
  await page.screenshot({path:output+'/'+style+'-modrinth.png'});
  await detail.getByRole('button',{name:'CurseForge',exact:true}).click();
  await detail.locator('.curse-result').first().waitFor();
  await detail.getByRole('button',{name:'Versions',exact:true}).click();
  await detail.getByRole('button',{name:'Install',exact:true}).click();
  await detail.getByText('Mod installed.',{exact:true}).waitFor();
  const invoked=await page.evaluate(()=>window.__fixtureCommands.find(v=>v.cmd==='install_curseforge_mod'));
  assert.equal(invoked.args.projectId,123);assert.equal(invoked.args.fileId,456);
  await page.screenshot({path:output+'/'+style+'-curseforge.png'});
  await detail.getByRole('button',{name:'Installed',exact:true}).click();
  await detail.locator('.installed-entry').first().waitFor();
  await page.screenshot({path:output+'/'+style+'-installed.png'});
  await detail.locator('.tab-btn').filter({hasText:/^Servers$/}).click();
  await detail.locator('.instance-server-card').first().waitFor();
  await page.screenshot({path:output+'/'+style+'-servers.png'});
  await detail.locator('.tab-btn').filter({hasText:/^Settings$/}).click();
  await detail.locator('.instance-setting-row').first().waitFor();
  assert.ok(await detail.getByRole('searchbox',{name:'Search settings'}).isVisible());
  await page.screenshot({path:output+'/'+style+'-settings.png'});
  assert.deepEqual(errors,[]);
  await page.close();
 }
 console.log('PASS instance layout and mocked provider routing in Modern and Pixel');
}finally{await browser.close();}
