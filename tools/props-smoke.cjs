// Run against a disposable empty editor. Same cameras on baseline and current binaries.
const {chromium}=require(process.env.WEBJS_PLAYWRIGHT||'playwright');
const fs=require('node:fs'),assert=require('node:assert/strict');
(async()=>{
 const browser=await chromium.launch({channel:'chrome'});
 try{
 const page=await browser.newPage({viewport:{width:1440,height:900}});
 await page.goto(process.argv[2]);
 await page.waitForFunction(()=>window.speedrunMaker?.readState().ready);
 assert.equal(await page.evaluate(()=>speedrunMaker.readState().revision),0);
 await page.evaluate(()=>speedrunMaker.command('models'));
 await page.waitForSelector('#book-grid canvas');
 assert.equal(await page.locator('#book-grid button').count(),9);
 await page.selectOption('#book-style','medieval');
 await page.waitForFunction(()=>document.querySelector('#book-grid button')?.textContent.includes('18'));
 for(const [index,name] of [[2,'stall'],[3,'desk']]){
   await page.selectOption('#book-page',String(index));
   await page.waitForFunction(name=>document.querySelector('#book-grid button')?.textContent.startsWith(name),name);
   assert.equal(await page.locator('#book-grid button').count(),9);
   await page.locator('#book-grid').screenshot({path:'artifacts/prop-list-'+index+'.png'});
   await page.locator('#book-grid button').first().click();
 }
 assert.equal(await page.inputValue('#book-plan'),'stall desk');
 await page.locator('#book-form button').click();
 await page.waitForSelector('#module-book',{state:'hidden',timeout:3500});
 await page.evaluate(()=>speedrunMaker.undo());
 await page.evaluate(()=>speedrunMaker.apply([
 {op:'define_model',id:'plaza',definition:{version:1,nodes:[{id:'ground',shape:'box',offset:[0,-.11,0],size:[180,.2,140],color:'#9a9489'}]}},
 {op:'add',object:{id:'base',prefab:'plaza',position:[0,0,0]}},
 ...['medieval barrel stall crate well','modern bench planter sign lamp','scifi generator terminal tank barricade'].map((text,i)=>({op:'kit',id:'group'+i,text,position:[-6,0,-12*i]}))
 ]));
 for(const [name,eye,target] of ['market','park','service'].map((key,i)=>[key,[3,3.4,13-12*i],[0,1.2,-12*i]])){
  const data=await page.evaluate(({eye,target})=>speedrunMaker.capturePair(1080,720,{eye,target,far:100}).color,{eye,target});
  fs.writeFileSync('artifacts/'+process.argv[3]+'-'+name+'.png',Buffer.from(data,'base64'));
 }
 }finally{await browser.close()}
})();