// Run only against an empty disposable editor.
const {chromium}=require(process.env.WEBJS_PLAYWRIGHT||'playwright');
const assert=require('node:assert/strict');
(async()=>{
 const b=await chromium.launch({channel:'chrome'});
 try{
 const p=await b.newPage({viewport:{width:1440,height:900}});
 p.setDefaultTimeout(6000);
 p.on('pageerror',e=>console.error(e.message));
 await p.goto(process.argv[2]);
 await p.waitForFunction(()=>window.speedrunMaker?.readState().ready);
 const apply=op=>p.evaluate(op=>speedrunMaker.apply([op]),op);
 assert.equal(await p.evaluate(()=>speedrunMaker.readState().revision),0);
 await apply({op:'loft',id:'demo',seed:42,density:.32,twist:80});
 async function inspect(name){
  const response=p.waitForResponse(r=>r.url().endsWith('/api/walk'));
  await p.evaluate(()=>speedrunMaker.command('walk demo-0-0'));
  const plan=await (await response).json();
  console.log(name,plan.error||plan.rooms.map(r=>r.meters),plan.nearby_obstacles);
  await p.locator('#walk').screenshot({path:'artifacts/'+name+'.png'});
  if(name==='clear'){
   await p.click('#walk-west');
   await p.waitForFunction(()=>Array.from(document.querySelector('#walk-map').getContext('2d').getImageData(0,0,560,560).data).some((v,i,a)=>i%4===0&&v===20&&a[i+1]===91&&a[i+2]===222));
   const next=p.waitForResponse(r=>r.url().endsWith('/api/walk'));
   await p.selectOption('#walk-floor','demo-0-1');
   assert.equal((await (await next).json()).floor,'demo-0-1');
   await p.locator('#walk-map').waitFor({state:'visible'});
  }
  if(name==='blocked'){
   assert.equal(await p.isDisabled('#walk-west'),true);
   assert.match(await p.textContent('#walk-floor option:checked'),/west disconnected/);
  }
  await p.click('#walk-close');
  return plan.rooms;
 }
 const before=await inspect('clear');
 async function probe(name,position,scale,yaw){
  await apply({op:'add',object:{id:'partition',prefab:'wall-panel',position,scale,yaw}});
  try{return await inspect(name)}
  finally{await p.evaluate(()=>speedrunMaker.undo())}
 }
 const around=await probe('detour',[-1,.55,1.9],.06,0);
 const blocked=await probe('blocked',[-2.7,1.42,0],.7,90);
 assert.deepEqual(await inspect('restored'),before);
 assert.ok(around[0].meters>before[0].meters);
 assert.equal(blocked[0].reachable,false);
 assert.deepEqual(blocked[1],before[1]);
 }finally{await b.close()}
})();