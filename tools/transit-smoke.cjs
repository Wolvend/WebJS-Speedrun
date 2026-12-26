const {chromium}=require(process.env.WEBJS_PLAYWRIGHT||'playwright');
const fs=require('node:fs'),assert=require('node:assert/strict');
(async()=>{
 const browser=await chromium.launch({channel:'chrome'});
 try{
 const page=await browser.newPage({viewport:{width:1440,height:900}});
 await page.goto(process.argv[2]);
 await page.waitForFunction(()=>window.speedrunMaker?.readState().ready);
 if(!await page.evaluate(()=>speedrunMaker.readState().revision))await page.evaluate(()=>speedrunMaker.apply([
 {op:'generate',id:'valley',layout:'mountain',origin:[0,0,0],seed:42,cells:32,spacing:16,relief:32,rockiness:0.05,density:0.1,profile:'glacial',greenery:0.1},
 {op:'transit',id:'line',terrain:'valley-ground',density:0.85}
 ]));
 const p=await page.evaluate(()=>fetch('/api/project').then(r=>r.json()));
 const [x,y,z]=p.objects['line-tram'].position;
 console.log(x,y,z,p.timeline.frames,p.objects['line-stop1'].position);
 assert(p.timeline.frames>500);
 const a=p.objects['line-tram'].yaw*Math.PI/180;
 console.log(a);
 await page.click('#motion-open',{force:true});
 await page.waitForFunction(()=>+document.querySelector('#motion-frame').max>500);
 for(const [name,eye,target] of [
  ['station',[x+19*Math.sin(a)-14*Math.cos(a),y+5,z+19*Math.cos(a)+14*Math.sin(a)],[x,y+1,z]],
  ['route',[-265,147,210],[0,10,0]]
 ]){
 const data=await page.evaluate(({eye,target})=>speedrunMaker.capturePair(960,540,{eye,target,far:450}).color,{eye,target});
 fs.writeFileSync('artifacts/rail-'+name+'.png',Buffer.from(data,'base64'));
 }
 const keys=p.timeline.tracks['line-tram'].keys;
 const frame=keys[10][0];
 await page.evaluate(f=>{const s=document.querySelector('#motion-frame');s.value=f;s.dispatchEvent(new Event('input'))},frame);
 await page.waitForFunction(f=>document.querySelector('#motion-info').textContent.startsWith(f+' /'),frame);
 }finally{await browser.close()}
})();