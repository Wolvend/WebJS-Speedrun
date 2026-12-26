const {chromium}=require(process.env.WEBJS_PLAYWRIGHT||'playwright');
const fs=require('node:fs'),assert=require('node:assert/strict');
const ocean=process.argv[3]==='coast';
(async()=>{
 const browser=await chromium.launch({channel:'chrome'});
 try{
 const page=await browser.newPage({viewport:{width:1440,height:900}});
 await page.goto(process.argv[2]);
 await page.waitForFunction(()=>window.speedrunMaker?.readState().ready);
 if(!await page.evaluate(()=>speedrunMaker.readState().revision))await page.evaluate(ocean=>speedrunMaker.apply([
 {op:'basin',id:'line',ocean,seed:42,density:0.85}
 ]),ocean);
 const p=await page.evaluate(()=>fetch('/api/project').then(r=>r.json()));
 const [x,y,z]=p.objects['line-tram'].position;
 console.log(x,y,z,p.timeline.frames,p.objects['line-stop1'].position);
 assert(p.timeline.frames>500);
 const a=p.objects['line-tram'].yaw*Math.PI/180;
 assert.equal(Object.values(p.objects).filter(o=>o.prefab==='quay-apron').length,ocean?2:0);
 assert.equal(Object.values(p.objects).filter(o=>o.prefab==='line-freighter').length,ocean?2:0);
 // Count prominent samples on a common 20 m lattice, including shared tile edges.
 const terrain=Object.values(p.objects).filter(o=>o.heights);
 console.log('terrain tiles',terrain.length,'peak metres',Math.max(...terrain.map(o=>Math.max(...o.heights)*o.scale)));
 if(ocean){
   const g=new Map(),water=new Map();
   for(const o of terrain)for(const [i,width,y] of o.streams||[]){
     const x=o.position[0]+(i%33-16)*20,z=o.position[2]+(Math.floor(i/33)-16)*20;
     const key=x+10000*z;
     if(water.has(key))assert.deepEqual(water.get(key),[width,y]);
     water.set(key,[width,y]);
   }
   assert.ok(water.size>0);
   const steps=[20,-20,200000,-200000,199980,-199980];
   for(const [key,[w,h]] of water){
     if(h>0)assert(steps.some(d=>{
       const next=water.get(key+d);
       return next&&next[0]>=w&&next[1]<h;
     }),'Trapped reach '+key);
   }
   console.log('Checked downstream paths at',water.size,'river samples');
   for(const o of terrain.filter(o=>o.scale<10)){
     const n=Math.sqrt(o.heights.length),step=100*o.scale/(n-1);
     o.heights.forEach((v,i)=>{
       const x=Math.round(o.position[0]+(i%n-(n-1)/2)*step);
       const z=Math.round(o.position[2]+(Math.floor(i/n)-(n-1)/2)*step);
       if(x%20===0&&z%20===0)g.set(x+z*10000,v*o.scale);
     });
   }
   const offsets=[1,-1,10000,-10000,10001,-10001,9999,-9999];
   const spikes=[...g].filter(([pos,h])=>h>300&&offsets.every(d=>h>8+(g.get(pos+40*d)??Infinity))).length;
   console.log('Isolated high samples',spikes);
   assert(spikes<25,'Seed 42 peak prominence regression');
 }
 await page.click('#motion-open',{force:true});
 await page.waitForFunction(()=>+document.querySelector('#motion-frame').max>500);
 for(const [name,eye,target] of [
  ['station',[x+19*Math.sin(a)-14*Math.cos(a),y+5,z+19*Math.cos(a)+14*Math.sin(a)],[x,y+1,z]],
  ...(ocean?[['horizon',[1350,1180,-3220],[0,330,1020]],['beach',[1210,245,-550],[980,24,20]],['estuary',[-781,273,-288],[-657,23,111]],['headwaters',[-440,1480,180],[-360,240,865]],['route',[45,196,-491],[0,38,0]],['town',[-93,64,-225],[x,9,-115]],['range',[260,415,-1080],[0,260,300]]]:[['route',[15,280,Math.sign(z)*342],[0,10,0]],['town',[-96,83,Math.sign(z)*112],[-205,6,0]]])
 ]){
 const data=await page.evaluate(({eye,target,ocean})=>speedrunMaker.capturePair(1440,810,{eye,target,far:ocean?13500:895}).color,{eye,target,ocean});
 fs.writeFileSync('artifacts/'+(ocean?'ocean-':'basin-')+name+'.png',Buffer.from(data,'base64'));
 }
 const keys=p.timeline.tracks['line-tram'].keys;
 const frame=keys[10][0];
 await page.evaluate(f=>{const s=document.querySelector('#motion-frame');s.value=f;s.dispatchEvent(new Event('input'))},frame);
 await page.waitForFunction(f=>document.querySelector('#motion-info').textContent.startsWith(f+' /'),frame);
 }finally{await browser.close()}
})();