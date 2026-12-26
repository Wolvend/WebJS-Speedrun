'use strict';
// Disposable empty project.
const assert=require('node:assert/strict');
const {chromium}=require(process.env.WEBJS_PLAYWRIGHT||'playwright');
(async()=>{
 const browser=await chromium.launch({channel:'chrome'});
 const p=await browser.newPage({viewport:{width:1560,height:980}});
 const errors=[];
 p.on('pageerror',e=>errors.push(e.message));
 p.setDefaultTimeout(6500);
 try{
 await p.goto(process.argv[2]);
 await p.waitForFunction(()=>window.speedrunMaker?.readState().ready);
 assert.equal(await p.evaluate(()=>speedrunMaker.readState().revision),0);
 const blocks=()=>p.click('[data-tool=blocks]');
 const apply=async n=>{
   await p.click('#commit-draft:enabled');
   await p.waitForFunction(n=>speedrunMaker.readState().revision===n,n);
 };
 const project=()=>p.evaluate(()=>fetch('/api/project').then(r=>r.json()));
 await blocks();
 await p.fill('#block-plan','SES/WBW/GWG/RTR');
 await apply(1);
 const a=await project();
 assert.equal(Object.keys(a.objects).length,12);
 await p.waitForTimeout(250);
 await p.screenshot({path:'artifacts/blocks.png'});
 await blocks();
 await p.selectOption('#block-piece','bay-roof');
 await p.fill('#block-count','2');
 await apply(2);
 assert.equal(Object.keys((await project()).objects).length,14);
 await p.click('#undo');
 await p.waitForFunction(()=>speedrunMaker.readState().revision===3);
 assert.equal(Object.keys((await project()).objects).length,12);
 await p.evaluate(()=>select('block-1-1-1'));
 await blocks();
 await p.selectOption('#block-mode','refit');
 await p.selectOption('#block-room','office');
 await apply(4);
 const b=await project();
 const room=b.objects['block-1-1-1'];
 assert(room.variant>=8&&room.variant<=11);
 assert.deepEqual(a.objects['block-1-1-0'],b.objects['block-1-1-0']);
 await p.click('#room-view');
 await p.waitForTimeout(300);
 await p.screenshot({path:'artifacts/block-room.png'});
 assert.deepEqual(errors,[]);
 console.log('Building plan, row extension, undo and refit passed');
 }catch(e){console.error(errors,await p.locator('#draft-status').textContent());throw e}
 finally{await browser.close()}
})().catch(e=>{console.error(e);process.exitCode=1});