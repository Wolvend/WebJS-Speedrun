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
   await m.apply([{op:'scheme',kind:'apartment',id:'home',bays:5,floors:3,spiral:true,seed:42,suites}]);
   await m.command('section home 1 0');
   const shot=m.capturePair(960,720,{eye:[2.9,15.6,-3.2],target:[2.9,3.7,.25],far:40});
   await m.command('section off');
   if(!suites)await m.undo();
   return shot.color;
  },suites);
  fs.writeFileSync('artifacts/suite-'+(suites?'after':'before')+'.png',Buffer.from(image,'base64'));
 }
 const sheet=await browser.newPage({viewport:{width:1280,height:532}});
 const panels=['before','after'].map((phase,i)=>{
  const src=fs.readFileSync('artifacts/suite-'+phase+'.png').toString('base64');
  return '<div>'+(i?'After · One apartment, one entrance':'Before · Independent bays')+'<img src="data:image/png;base64,'+src+'"></div>';
 });
 await sheet.setContent('<style>body{display:flex;margin:14px;gap:12px;background:#151e28;color:#f9e3c7;font:600 19px Segoe UI}img{display:block;margin-top:10px;width:620px}</style>'+panels.join(''));
 await sheet.screenshot({path:'artifacts/seed42-suites.png'});
 }finally{await browser.close()}
})();