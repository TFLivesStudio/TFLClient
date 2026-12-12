// Real layout and backing-buffer checks on the production React build, with isolated IPC.
import assert from 'node:assert/strict';
import { mkdir } from 'node:fs/promises';
import { withFixture } from './fixture.mjs';
const {chromium}=await import(process.env.PLAYWRIGHT_MODULE||'playwright');
const browser=await chromium.launch({headless:true,args:['--enable-unsafe-swiftshader','--use-angle=swiftshader']});
const url=process.env.VISUAL_URL||'http://localhost:1423',output='artifacts/reimagined-layout';
await mkdir(output,{recursive:true});
const errors=[];
try{
 for(const scale of [1,2]){
  const page=await browser.newPage({viewport:{width:1100,height:700},deviceScaleFactor:scale});
  page.on('pageerror',e=>errors.push(e.message));
  await page.addInitScript(withFixture({premium:false,skin:true,username:'Dream'}));
  await page.goto(url);
  const canvas=page.locator('.deck-avatar .react-skin-view canvas');
  await page.waitForFunction(()=>document.querySelector('.deck-avatar .react-skin-view')?.dataset.characterState==='ready',undefined,{timeout:30000,polling:100});
  const inspect=()=>canvas.evaluate(el=>({width:el.width,height:el.height,cssWidth:el.getBoundingClientRect().width,cssHeight:el.getBoundingClientRect().height,rendering:getComputedStyle(el).imageRendering}));
  await page.waitForFunction(()=>{const c=document.querySelector('.deck-avatar .react-skin-view canvas');if(!c)return false;const r=c.getBoundingClientRect();return r.width>0&&c.width>=r.width*1.8;},undefined,{timeout:10000,polling:100}).catch(()=>{});
  const small=await inspect();
  console.log('avatar initial DPR '+scale,JSON.stringify(small));
  assert.ok(small.width>=small.cssWidth*1.8,'supersampled backing buffer: '+JSON.stringify(small));
  assert.equal(small.rendering,'auto');
  await page.evaluate(()=>window.__avatarCanvas=document.querySelector('.deck-avatar .react-skin-view canvas'));
  await page.setViewportSize({width:1920,height:1080});
  await page.waitForFunction(()=>{const el=window.__avatarCanvas;return el&&el.getBoundingClientRect().height>300&&el.height>=el.getBoundingClientRect().height*1.4;},undefined,{timeout:15000,polling:100});
  const large=await inspect();console.log('avatar maximized DPR '+scale,JSON.stringify(large));
  assert.ok(large.height>small.height,'actual GPU buffer grows in maximized view');
  const bounds=await page.evaluate(()=>{const c=document.querySelector('.deck-avatar canvas'),h=document.querySelector('.deck-sky h1'),a=document.querySelector('.deck-avatar');const cr=c.getBoundingClientRect(),hr=h.getBoundingClientRect(),ar=a.getBoundingClientRect();return {top:cr.top,bottom:cr.bottom,name:hr.bottom,slot:ar.bottom};});assert.ok(bounds.top>=bounds.name-1&&bounds.bottom<=bounds.slot+1,'avatar remains below username and inside its slot: '+JSON.stringify(bounds));
  assert.ok(large.width>=large.cssWidth*1.4);
  assert.ok(large.width*large.height<=2200000);
  assert.equal(await page.evaluate(()=>window.__avatarCanvas===document.querySelector('.deck-avatar .react-skin-view canvas')),true);
  await page.screenshot({path:output+'/avatar-dpr'+scale+'.png'});
  await page.close();
 }
 for(const [width,height,mode,language] of [[960,920,'simple','es'],[620,540,'advanced','en'],[800,600,'advanced','es'],[620,900,'advanced','en']]){
  const page=await browser.newPage({viewport:{width,height}});
  page.on('pageerror',e=>errors.push(e.message));
  await page.addInitScript(withFixture({logWindow:true,telemetry:true,mode,language},({language})=>{
    const invoke=window.__TAURI_INTERNALS__.invoke;
    window.__TAURI_INTERNALS__.invoke=async(cmd,args)=>{
     const result=await invoke(cmd,args);
     if(cmd==='get_settings'&&result)return {...result,locale:language==='en'?'en-US':'es-419'};
     return result;
    };
  },{language}));
  await page.goto(url);
  await page.waitForFunction(()=>document.querySelectorAll('.react-console-view [data-console-metric]').length===6&&Number.parseFloat(document.querySelector('[data-console-metric="cpu"] .metric-value')?.textContent)>0,undefined,{timeout:30000,polling:100});
  const sizes=await page.evaluate(()=>{
   const metrics=document.querySelector('.react-console-view .react-metrics'),slot=document.querySelector('.charts-slot'),layout=document.querySelector('.react-console-layout'),log=document.querySelector('.react-log-block');
   const outer=layout.getBoundingClientRect(),cards=[...metrics.querySelectorAll('.chart-card')].map(el=>{const r=el.getBoundingClientRect();return {top:r.top,bottom:r.bottom,left:r.left,right:r.right,content:el.scrollHeight,height:el.clientHeight};});
   return {cards,outer:{top:outer.top,bottom:outer.bottom,left:outer.left,right:outer.right},metricsOverflow:getComputedStyle(metrics).overflowY,slotOverflow:getComputedStyle(slot).overflowY,logHeight:log.getBoundingClientRect().height,logOverflow:getComputedStyle(log).overflowY};
  });
  assert.notEqual(sizes.metricsOverflow,'auto');
  assert.notEqual(sizes.slotOverflow,'auto');
  assert.ok(sizes.logHeight>=55,'log has usable height: '+JSON.stringify(sizes));
  for(const card of sizes.cards)assert.ok(card.top>=sizes.outer.top-1&&card.bottom<=sizes.outer.bottom+1&&card.left>=sizes.outer.left-1&&card.right<=sizes.outer.right+1&&card.content<=card.height+3,'all charts visible: '+JSON.stringify(sizes));
  await page.evaluate(()=>{for(let i=0;i<150;i++)window.__fixtureEmit('InstanceLogLine',{instance:'Horizontes',stream:'stdout',line:'[main/INFO]: test line '+i});});
  await page.waitForFunction(()=>{const l=document.querySelector('.react-log-block');return l.scrollHeight>l.clientHeight;});
  assert.equal(sizes.logOverflow,'auto');
  if(mode==='advanced'){
   await page.locator('.react-metrics [data-console-metric="cpu"] button').first().click();
   await page.locator('.metric-detail-dialog[open]').waitFor();
   await page.keyboard.press('Escape');
  }
  await page.screenshot({path:output+'/console-'+width+'x'+height+'-'+mode+'.png'});
  console.log('PASS console '+width+'x'+height+' '+mode+' '+language);
  await page.close();
 }
 assert.deepEqual(errors,[]);
 console.log('PASS responsive avatar supersampling and live console layouts');
}finally{await browser.close();}
