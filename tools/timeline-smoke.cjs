'use strict';
const assert=require('node:assert/strict');
const {chromium}=require(process.env.WEBJS_PLAYWRIGHT||'playwright');
(async()=>{
 const browser=await chromium.launch({channel:'chrome'});
 try{
 const p=await browser.newPage({viewport:{width:1440,height:900}});
 const errors=[];
 p.on('pageerror',e=>errors.push(e.message));
 p.setDefaultTimeout(9000);
 await p.goto(process.argv[2]);
 await p.waitForFunction(()=>window.speedrunMaker?.readState().ready);
 const result=await p.evaluate(async()=>{
   const r=await fetch('/api/scene').then(r=>r.json());
   if(r.revision!==0||!r.objects.bridge)throw Error('Requires a fresh example');
   return fetch('/api/edit',{method:'POST',headers:{'Content-Type':'application/json','X-Speedrun-Maker':'1'},body:JSON.stringify({base_revision:0,ops:[{op:'timeline',tracks:{
    '@eye':{keys:[[0,[-4,12,-19]],[119,[-3,6,-9]]],ease:'smooth'},
    '@aim':{keys:[[0,[0,3,10]]]},
    bridge:{keys:[[0,[0,0,0]],[60,[0,3,0]],[119,[0,0,0]]]}
   }}]})}).then(r=>r.json())
 });
 assert.equal(result.revision,1);
 await p.reload();await p.waitForFunction(()=>window.speedrunMaker?.readState().revision===1);
 await p.click('#motion-open');
 await p.waitForFunction(()=>document.querySelector('#motion-info').textContent.includes('119'));
 await p.locator('#motion-frame').fill('60');
 await p.waitForFunction(()=>document.querySelector('#motion-info').textContent.startsWith('60 /'));
 assert.equal(await p.evaluate(()=>motion.parts.length>0&&motion.parts.every(({mesh,index,original})=>{
   const a=original.clone();mesh.getMatrixAt(index,a);return Math.abs(a.elements[13]-original.elements[13]-3)<.001;
 })),true);
 await p.screenshot({path:'artifacts/timeline.png'});
 await p.click('#motion-key');
 await p.waitForFunction(()=>window.speedrunMaker.readState().revision===2&&document.querySelector('#motion').open);
 await p.click('#motion-play');
 await p.waitForFunction(()=>document.querySelector('#motion-info').textContent.startsWith('119 /'));
 await p.click('#motion-close');
 assert.deepEqual(errors,[]);
 console.log('Timeline scrub, matrices, camera key and playback passed');
 }finally{await browser.close()}
})().catch(e=>{console.error(e);process.exitCode=1});