'use strict';
const assert=require('node:assert/strict');
const {chromium}=require(process.env.WEBJS_PLAYWRIGHT||'playwright');
(async()=>{
 const browser=await chromium.launch({channel:'chrome',args:['--enable-gpu']});
 const p=await browser.newPage({viewport:{width:1440,height:940}});
 const errors=[];
 p.on('pageerror',e=>errors.push(e.message));
 p.setDefaultTimeout(5500);
 try{
 await p.goto(process.argv[2]);await p.waitForFunction(()=>window.speedrunMaker?.readState().ready);
 const rev=()=>p.evaluate(()=>speedrunMaker.readState().revision);
 assert.equal(await rev(),0,'Use an empty disposable project');
 const build=async()=>{await p.click('#menus summary:text-is("Build")');await p.click('#menus button:text-is("Model builder")')};
 const ready=async()=>{await p.waitForSelector('#builder[open] #mb-save:enabled')};
 const save=async n=>{await ready();await p.click('#mb-save');await p.waitForFunction(n=>speedrunMaker.readState().revision===n,n)};
 await build();await ready();
 await p.fill('[aria-label="rotation Z"]','43');await ready();
 await p.locator('#builder').screenshot({path:'artifacts/model-builder.png'});
 await save(1);
 await p.click('#mb-edit');await ready();
 await p.selectOption('#mb-part',{label:'boom'});
 await p.fill('[aria-label="size X"]','4.75');await save(2);
 await p.reload();await p.waitForFunction(()=>window.speedrunMaker?.readState().ready);
 const project=await p.evaluate(async()=>await (await fetch('/api/scene')).json());
 assert.equal(Object.values(project.objects)[0].overrides.boom.size[0],4.75);
 await build();await p.selectOption('#mb-family',':blank');await p.click('#mb-add');await p.selectOption('#mb-shape','cone');await save(3);
 await p.click('#undo');await p.waitForFunction(()=>speedrunMaker.readState().revision===4);
 await p.click('#redo');await p.waitForFunction(()=>speedrunMaker.readState().revision===5);
 assert.deepEqual(errors,[]);
 console.log('Chrome: family, hinge, one-instance override, reload, blank model, undo and redo passed.');
 }catch(e){console.error(errors,await p.locator('#mb-note').textContent());throw e}
 finally{await browser.close()}
})();