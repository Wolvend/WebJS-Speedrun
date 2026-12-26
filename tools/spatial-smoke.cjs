// Use an empty editor
const {chromium}=require(process.env.WEBJS_PLAYWRIGHT||'playwright');
(async()=>{
 const b=await chromium.launch({channel:'chrome'});
 try{
 const p=await b.newPage();
 p.on('pageerror',e=>console.error(e.message));
 await p.goto(process.argv[2]);
 await p.waitForFunction(()=>window.speedrunMaker?.readState().ready,null,{timeout:5500});
 const result=await p.evaluate(async()=>{
 const m=speedrunMaker;
 await m.command('a lake between 2 cities');
 const {color}=m.capturePair(1100,680,{eye:[24,245,277],target:[0,0,0],far:800});
 return {color,state:m.readState()};
 });
 console.log(result.state.stats);
 require('fs').writeFileSync('artifacts/lake.png',Buffer.from(result.color,'base64'));
 }finally{await b.close()}
})();