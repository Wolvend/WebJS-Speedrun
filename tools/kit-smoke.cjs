// Requires an empty disposable project.
const {chromium}=require(process.env.WEBJS_PLAYWRIGHT||'playwright');
const assert=require('node:assert/strict');
(async()=>{
 const browser=await chromium.launch({channel:'chrome'});
 try{
 const page=await browser.newPage({viewport:{width:1440,height:1000}});
 page.setDefaultTimeout(5000); page.on('pageerror',e=>console.error(e.message));
 let requests=0;page.on('request',r=>{if(r.url().endsWith('/api/elevations'))requests++});
 await page.goto(process.argv[2]);
 await page.waitForFunction(()=>window.speedrunMaker?.readState().ready);
 assert.equal(await page.evaluate(()=>speedrunMaker.readState().revision),0);
 const show=async()=>page.evaluate(async()=>{
   const t=performance.now();
   await speedrunMaker.command('facades');
   return performance.now()-t;
 });
 console.log('First open ms',await show());
 assert.equal(await page.locator('#elev-grid canvas').count(),9);
 await page.locator('#elevations').screenshot({path:'artifacts/elevations.png'});
 for(const n of ['1','2']){
   await page.selectOption('#elev-page',n);
   await page.locator('#elev-grid button').last().waitFor();
   await page.locator('#elevations').screenshot({path:'artifacts/windows'+n+'.png'});
 }
 await page.selectOption('#elev-page','0');
 await page.click('#elev-close');
 console.log('Repeat open ms',await show());
 assert.equal(requests,1);
 await page.selectOption('#elev-finish','brick');
 await page.fill('#elev-count','4');
 await page.locator('#elev-grid button').filter({hasText:'Balcony'}).click();
 await page.waitForFunction(()=>speedrunMaker.readState().revision===1);
 assert.equal(await page.evaluate(()=>speedrunMaker.readState().stats.objects),4);
 await page.evaluate(()=>speedrunMaker.undo());
 assert.equal(await page.evaluate(()=>speedrunMaker.readState().stats.objects),0);
 }finally{await browser.close()}
})();