// Run against an empty disposable editor.
const {chromium}=require(process.env.WEBJS_PLAYWRIGHT||'playwright');
const fs=require('node:fs');
(async()=>{
 const b=await chromium.launch({channel:'chrome'});
 try{
 const p=await b.newPage();
 p.on('pageerror',e=>console.error(e.message));
 await p.goto(process.argv[2]);
 await p.waitForFunction(()=>window.speedrunMaker?.readState().ready,null,{timeout:5000});
 for(const [name,op] of Object.entries({before:{op:'skyline',style:'ribbon'},after:{op:'loft'}})){
 const result=await p.evaluate(async op=>{
 const m=speedrunMaker;
 if(m.readState().stats.objects)throw Error('empty scene required');
 await m.apply([{...op,id:'test',density:.8,seed:5,room:'auto'}]);
 const {color}=m.capturePair(720,840,{eye:[37,34,57],target:[9,20,0],far:180});
 return {color,state:m.readState()};
 },op);
 console.log(name,result.state.stats,result.state.render);
 fs.writeFileSync('artifacts/loft-'+name+'.png',Buffer.from(result.color,'base64'));
 if(name==='before')await p.evaluate(()=>speedrunMaker.undo());
 }
 }finally{await b.close()}
})();