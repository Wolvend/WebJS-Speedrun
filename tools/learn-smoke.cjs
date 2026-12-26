// Disposable empty editor only. Synthetic choices never touch a user's project.
const {chromium}=require(process.env.WEBJS_PLAYWRIGHT||'playwright');
const assert=require('node:assert/strict');
(async()=>{
 const towers=process.argv.includes('--towers');
 const b=await chromium.launch({channel:'chrome'});
 try{
 const p=await b.newPage({viewport:{width:1440,height:900}});
 p.setDefaultTimeout(8000);
 p.on('pageerror',e=>console.error(e.message));
 await p.goto(process.argv[2]);
 const open=async()=>{
 await p.waitForFunction(()=>window.speedrunMaker?.readState().ready);
 await p.evaluate(t=>speedrunMaker.command(t?'explore towers':'explore a lake between two cities'),towers);
 console.log(await p.textContent('#study-status'));
 assert.equal(await p.locator('#studies canvas').count(),3);
 };
 await open();
 const project=()=>p.evaluate(()=>fetch('/api/project').then(r=>r.json()));
 assert.equal((await project()).revision,0);
 await p.locator('#explore').screenshot({path:'artifacts/'+(towers?'tower':'choice')+'-before.png'});
 if(towers){
   const plans=p.getByText('Floor plan',{exact:true});
   assert.equal(await plans.count(),3);
   for(let i=0;i<3;i++)await plans.first().click();
   await p.getByText('Reroll rooms',{exact:true}).nth(1).click();
   await p.getByText('Rooms · 43',{exact:true}).waitFor();
   await p.locator('#explore').screenshot({path:'artifacts/floor-plans.png'});
   await p.getByRole('button',{name:'Prefer these rooms',exact:true}).click();
   await p.getByText('Preference saved',{exact:true}).waitFor();
   assert.equal((await project()).room_taste.votes,1);
   await p.locator('#studies').getByText('Tower',{exact:true}).first().click();
 }
 await p.getByText('Prefer',{exact:true}).nth(1).click();
 await p.waitForFunction(()=>document.querySelector('#study-status').textContent.includes('2 comparisons'));
 const key=towers?'architecture_taste':'taste';
 assert.equal((await project())[key].votes,2);
 assert.equal((await project())[towers?'taste':'architecture_taste'].votes,0);
 await p.reload();await open();
 await p.locator('#explore').screenshot({path:'artifacts/'+(towers?'tower':'choice')+'-after.png'});
 await p.locator('#studies').getByText('Build',{exact:true}).first().click();
 await p.waitForFunction(n=>speedrunMaker.readState().revision===n,towers?3:2);
 const state=await project();assert.equal(state[key].votes,2);
 assert.ok(Object.keys(state.objects).length>3);
 console.log('Built',Object.keys(state.objects).length);
 }finally{await b.close()}
})();