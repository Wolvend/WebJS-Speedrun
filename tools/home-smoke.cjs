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
  const images=await page.evaluate(async suites=>{
   const m=speedrunMaker;
   await m.apply([{op:'scheme',kind:'apartment',id:'home',bays:5,floors:3,spiral:true,seed:42,balconies:0,suites:true,prop_density:suites?1:0}]);

   const shot=[
      [[0.5,4.85,0.6],[-1.6,4.32,-0.51]],
      [[5.25,4.77,1.02],[4.65,4.39,-1.7]],
      [[6.4,4.9,1.43],[4.2,4.45,2.94]],
      [[0.15,4.51,2.4],[-1.7,4.25,2.35]],
      [[6.72,4.93,-0.36],[7.18,4.98,-1.63]]
    ].map(([eye,target])=>m.capturePair(960,720,{eye,target,far:40}).color);

   if(!suites)await m.undo();
   return shot;
  },suites);
  images.forEach((image,i)=>fs.writeFileSync('artifacts/home'+i+(suites?'after':'before')+'.png',Buffer.from(image,'base64')));
 }
 }finally{await browser.close()}
})();