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
 await page.locator('#module-book').screenshot({path:'artifacts/model-list.png'});
 await page.locator('#book-grid button').first().click();
 assert.equal(await page.inputValue('#book-plan'),'door');
 await page.locator('#book-form button').click();
 await page.waitForSelector('#module-book',{state:'hidden',timeout:3500});
 await page.evaluate(()=>speedrunMaker.undo());
 await page.evaluate(()=>speedrunMaker.apply([
 {op:'define_model',id:'plaza',definition:{version:1,nodes:[{id:'ground',shape:'box',offset:[0,-.11,0],size:[180,.2,140],color:'#9a9489'}]}},
 {op:'add',object:{id:'base',prefab:'plaza',position:[0,0,0]}},
 ...['timber','gothic','deco','scifi'].map((style,i)=>({op:'kit',id:'example'+i,text:style+' shop arch door / window balcony window / 3 roofs',position:[(i-1.5)*30-4,0,0]}))
 ]));
 for(const [name,eye,target] of ['timber','gothic','deco','scifi'].map((key,i)=>[key,[(i-1.5)*30+5,5,16],[(i-1.5)*30,3.55,0]])
 ){
  const data=await page.evaluate(({eye,target})=>speedrunMaker.capturePair(1080,720,{eye,target,far:100}).color,{eye,target});
  fs.writeFileSync('artifacts/'+process.argv[3]+'-'+name+'.png',Buffer.from(data,'base64'));
 }
 }finally{await browser.close()}
})();