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
 const corner=process.argv[4]==="corner";
 await page.evaluate(corner=>speedrunMaker.apply([
  {op:'define_model',id:'plaza',definition:{version:1,nodes:[{id:'ground',shape:'box',offset:[0,-.11,0],size:[140,.2,140],color:'#9a9489'}]}},
  {op:'add',object:{id:'base',prefab:'plaza',position:[0,0,0]}},
  {op:'scheme',kind:'apartment',id:'home',bays:8,floors:4,bend:corner?-32:12,corner:corner?4:undefined,spiral:corner,seed:42,yaw:0,sides:2,hall_density:1,window:'wildcard'}
 ]),corner);
 for(const [name,eye,target] of [
  ['hall',[-1.8,1.65,-3.2],[10,1.5,-3.2]],
  ['roof',corner?[22,76,6]:[25,84,-17],corner?[22,6,5]:[18,6,-18]],
  ['front',corner?[7,26,56]:[64,27,38],corner?[22,6,4]:[19,6,-17]],
  ['stairs',corner?[52,9,6]:[50,9,-44],corner?[42,6,9]:[37,6,-37]]
 ]){
  const data=await page.evaluate(({eye,target})=>speedrunMaker.capturePair(1080,720,{eye,target,far:100}).color,{eye,target});
  fs.writeFileSync('artifacts/'+process.argv[3]+'-'+name+'.png',Buffer.from(data,'base64'));
 }
 }finally{await browser.close()}
})();