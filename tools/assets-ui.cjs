'use strict';
// Requires an empty disposable project and a disposable --asset-db.
const assert=require('node:assert/strict');
const {chromium}=require(process.env.WEBJS_PLAYWRIGHT||'playwright');
(async()=>{
 const browser=await chromium.launch({channel:'chrome'});
 try{
 const p=await browser.newPage({viewport:{width:1440,height:990}});
 const errors=[];
 p.on('pageerror',e=>errors.push(e.message));
 p.setDefaultTimeout(7000);
 await p.goto(process.argv[2]);
 await p.waitForFunction(()=>window.speedrunMaker?.readState().ready);
 assert.equal(await p.evaluate(()=>speedrunMaker.readState().revision),0);
 await p.click('#menus summary:text-is("Build")');
 await p.click('#menus button:text-is("Model builder")');
 await p.fill('#mb-name','dock-crane');
 await p.click('#mb-library summary');
 await p.fill('#mb-library-tags','cargo handling port');
 await p.click('#mb-library-save');
 await p.waitForFunction(()=>document.querySelector('#mb-library-status').textContent.startsWith('Saved'));
 await p.selectOption('#mb-family',':blank');
 await p.fill('#mb-library-search','port hand');
 await p.waitForFunction(()=>document.querySelector('#mb-library-results').options.length===2&&!document.querySelector('#mb-library-results').disabled);
 await p.selectOption('#mb-library-results',{index:1});
 await p.click('#mb-library-load');
 await p.waitForFunction(()=>document.querySelector('#mb-family').value===':library'&&!document.querySelector('#mb-save').disabled);
 assert.equal(await p.inputValue('#mb-name'),'dock-crane');
 await p.locator('#builder').screenshot({path:'artifacts/library.png'});
 await p.click('#mb-save');
 await p.waitForFunction(()=>speedrunMaker.readState().revision===1);
 const project=await p.evaluate(()=>fetch('/api/project').then(r=>r.json()));
 assert.equal(project.models['dock-crane'].nodes.length,45);
 assert.deepEqual(errors,[]);
 console.log('Library UI saved, found, loaded and placed the 45-part family');
 }finally{await browser.close()}
})().catch(e=>{console.error(e);process.exitCode=1});