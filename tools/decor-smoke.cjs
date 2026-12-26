// Disposable empty editor only.
const {chromium}=require(process.env.WEBJS_PLAYWRIGHT||'playwright');
const fs=require('node:fs'),assert=require('node:assert/strict');
(async()=>{
 const browser=await chromium.launch({channel:'chrome'});
 try{
 const page=await browser.newPage({viewport:{width:1440,height:900}});
 await page.goto(process.argv[2]);
 await page.waitForFunction(()=>window.speedrunMaker?.readState().ready);
 assert.equal(await page.evaluate(()=>speedrunMaker.readState().revision),0);
 for(const suites of [false,true]){
  const image=await page.evaluate(async suites=>{
   const m=speedrunMaker;
   await m.apply([{op:'scheme',kind:'apartment',id:'home',bays:5,floors:3,spiral:true,seed:42,suites:true,prop_density:suites?1:0}]);
   await m.command('section home 1 0');
   const shot=m.capturePair(960,720,{eye:[1.65,5.2,-0.55],target:[2.36,4.22,-1.39],far:40});
   await m.command('section off');
   if(!suites)await m.undo();
   return shot.color;
  },suites);
  fs.writeFileSync('artifacts/decor-'+(suites?'after':'before')+'.png',Buffer.from(image,'base64'));
 }
 }finally{await browser.close()}
})();