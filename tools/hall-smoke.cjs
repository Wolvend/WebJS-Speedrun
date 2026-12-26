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
 await page.evaluate(()=>speedrunMaker.apply([
  {op:'define_model',id:'plaza',definition:{version:1,nodes:[{id:'ground',shape:'box',offset:[0,-.11,0],size:[140,.2,140],color:'#9a9489'}]}},
  {op:'add',object:{id:'base',prefab:'plaza',position:[0,0,0]}},
  {op:'scheme',kind:'apartment',id:'home',bays:5,floors:5,spiral:true,seed:42,yaw:0,sides:2,hall_density:1,window:'wildcard'}
 ]));
 for(const [name,eye,target] of [
  ['hall',[-1.8,1.65,-3.2],[10,1.5,-3.2]],
  ['rear',[-5,8,-42],[11,7,-5]],['front',[27,8,36],[11,7,-1]]
 ]){
  const data=await page.evaluate(({eye,target})=>speedrunMaker.capturePair(1080,720,{eye,target,far:100}).color,{eye,target});
  fs.writeFileSync('artifacts/'+process.argv[3]+'-'+name+'.png',Buffer.from(data,'base64'));
 }
 }finally{await browser.close()}
})();