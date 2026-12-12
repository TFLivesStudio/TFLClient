// Production Vite preview: exercise hostile motion preferences, RAF starvation,
 // software rendering and WebGL absence. Native packaged WebView2 is tested separately.
import assert from 'node:assert/strict';
import { mkdir } from 'node:fs/promises';
import { withFixture } from './fixture.mjs';
const { chromium } = await import(process.env.PLAYWRIGHT_MODULE || 'playwright');
const browser = await chromium.launch({
 headless: true,
 args: ['--enable-unsafe-swiftshader', '--use-angle=swiftshader'],
 ...(process.env.CHROMIUM_PATH ? { executablePath: process.env.CHROMIUM_PATH } : {})
});
const output = process.env.MOTION_OUTPUT || 'artifacts/reimagined-motion';
await mkdir(output, { recursive: true });
const sceneSelector='.deck-stage .deck-backdrop canvas', avatarSelector='.deck-stage .react-skin-view';
async function sample(page, fallback=false) {
 return page.evaluate(({sceneSelector,avatarSelector,fallback})=>{
  const scene=document.querySelector(sceneSelector),avatar=document.querySelector(avatarSelector);
  return {time:Number(scene.dataset.sceneTime),sceneFrame:Number(scene.dataset.sceneFrame),pixels:scene.toDataURL(),
   avatarFrame:Number(fallback?avatar.dataset.characterFallbackFrame:avatar.dataset.characterFrame),
   pose:fallback?avatar.dataset.characterFallbackPose:avatar.dataset.characterPose,
   transform:fallback?getComputedStyle(avatar.querySelector('.head')).transform:null,
   state:avatar.dataset.characterState};
 },{sceneSelector,avatarSelector,fallback});
}
async function assertMotion(page,fallback,label){
 const before=await sample(page,fallback);
 assert.ok(before.pose,label+' pose initialized');
 await page.waitForTimeout(1350);
 const after=await sample(page,fallback);
 assert.ok(after.time>before.time+0.5,label+' world clock advances');
 assert.ok(after.sceneFrame>before.sceneFrame,label+' canvas frames advance');
 assert.notEqual(after.pixels,before.pixels,label+' canvas pixels actually change');
 assert.ok(after.avatarFrame>before.avatarFrame,label+' avatar frames advance');
 assert.notEqual(after.pose,before.pose,label+' avatar joints actually change');
 if(fallback) assert.notEqual(after.transform,before.transform,label+' software fallback transform changes');
}
try {
 for (const {quality,fallback,starved} of [
  {quality:'Lite',fallback:false,starved:false},
  {quality:'Experience',fallback:false,starved:true},
  {quality:'Lite',fallback:true,starved:true}
 ]) {
  const name=quality+(fallback?'-software':'-3d');
  const page=await browser.newPage({viewport:{width:1100,height:700},reducedMotion:'reduce'});
  const errors=[];page.on('pageerror',error=>errors.push(error.message));
  page.on('console',msg=>{if(msg.type()==='error'&&/Shader Error|VALIDATE_STATUS|shader compilation/i.test(msg.text()))errors.push(msg.text());});
  await page.addInitScript(withFixture({quality,premium:false,skin:true,username:'Dream'},({fallback,starved})=>{
   localStorage.setItem('tfl-background-v1','animated:eldervale');
   if(fallback){
    const get=HTMLCanvasElement.prototype.getContext;
    HTMLCanvasElement.prototype.getContext=function(type,...args){
     if(/^webgl|^experimental-webgl/.test(type))return null;
     return get.call(this,type,...args);
    };
   }
   if(starved){
    // Simulate an occluded compositor which never invokes RAF.
    const real=window.requestAnimationFrame.bind(window);
    window.__restoreFrame=()=>{window.requestAnimationFrame=real};
    window.requestAnimationFrame=()=>-1;
   }
  },{fallback,starved}));
  await page.goto(process.env.VISUAL_URL||'http://localhost:1423');
  await page.waitForFunction(s=>document.querySelector(s)?.dataset.sceneState==='running',sceneSelector,{timeout:25000,polling:100});
  await page.waitForFunction(({selector,fallback})=>{
   const d=document.querySelector(selector)?.dataset;
   return fallback?d?.characterState==='fallback'&&Number(d.characterFallbackFrame)>2:d?.characterState==='ready'&&Number(d.characterFrame)>2;
  },{selector:avatarSelector,fallback},{timeout:25000,polling:100});
  assert.equal(await page.evaluate(()=>matchMedia('(prefers-reduced-motion: reduce)').matches),true);
  if(!fallback){
   assert.equal(await page.locator(avatarSelector).getAttribute('data-character-contact'),'12');
   assert.equal(await page.locator(avatarSelector).getAttribute('data-character-fxaa'),'70-percent-interior');
  }
  await page.evaluate(()=>{
   const r=document.documentElement;
   for(const name of ['data-reduce-motion','data-no-infinite-fx','data-visual-paused','data-system-reduce-motion'])r.setAttribute(name,'');
   r.dataset.quality='lite';
  });
  await assertMotion(page,fallback,name+' reduced/legacy flags'+(starved?' / RAF unavailable':''));
  await page.screenshot({path:output+'/'+name+'-reduced.png'});
  await page.emulateMedia({reducedMotion:'no-preference'});
  await page.evaluate(()=>window.__restoreFrame?.());
  await assertMotion(page,fallback,name+' after restore');
  await page.screenshot({path:output+'/'+name+'-restored.png'});
  assert.deepEqual(errors,[]);
  console.log(name+': real scene pixels and avatar poses advance under reduced motion, legacy flags and '+(starved?'RAF starvation.':'normal RAF.'));
  await page.close();
 }
} finally { await browser.close(); }
