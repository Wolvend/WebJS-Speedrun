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
 const views=[];
 for(const [kind,finish] of [['apartment','limestone'],['hotel','brick'],['retail','limestone'],['office','graphite'],['mixed','brick']]){
  const image=await page.evaluate(async ({kind,finish})=>{
   const m=speedrunMaker;
   await m.apply([{op:'scheme',kind,id:'wing',bays:5,floors:4,window:kind==='hotel'?'arch':kind==='office'?'grid':'wildcard',finish,seed:42,spiral:true,yaw:180,position:[12,0,3]},
    {op:'define_model',id:'plaza',definition:{version:1,nodes:[{id:'ground',shape:'box',offset:[0,-.11,0],size:[140,.2,140],color:'#9a9489'}]}},
    {op:'add',object:{id:'base',prefab:'plaza',position:[0,0,0]}}]);
   const img=m.capturePair(864,510,{eye:[-6,8,-26],target:[1,6,2],far:100}).color;
   await m.undo();
   return img;
  },{kind,finish});
  views.push([kind,finish,image]);
 }
 const sheet=await browser.newPage({viewport:{width:1296,height:605}});
 await sheet.setContent('<style>body{margin:0;background:#18202b;color:#eedfc7;display:grid;grid-template-columns:repeat(3,1fr);font:600 17px Segoe UI}div{padding:10px;text-transform:capitalize}img{width:410px;display:block;margin-top:8px}h1{font:500 32px Georgia;margin-top:80px}</style><div><h1>Phanes Speedrun</h1>Five façades · Seed 42</div>'+views.map(([kind,finish,img])=>'<div>'+kind+' · '+finish+'<img src="data:image/png;base64,'+img+'"></div>').join(''));
 await sheet.screenshot({path:'artifacts/building-families.png'});
 }finally{await browser.close()}
})();