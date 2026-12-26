const fs=require('node:fs'),{chromium}=require(process.env.WEBJS_PLAYWRIGHT || "playwright"),assert=require('node:assert/strict');
(async()=>{
const browser=await chromium.launch({channel:'chrome',args:['--enable-gpu']});
try{
const p=await browser.newPage({viewport:{width:1440,height:900}});
p.on('pageerror',e=>console.error(e.message));
p.on('console',m=>{if(m.type()==='error')console.error(m.text().slice(0,360))});
if(process.env.ROUTE)for(const f of ['app.js','style.css'])await p.route('**/'+f,r=>r.fulfill({path:'web/'+f,contentType:f.endsWith('js')?'text/javascript':'text/css'}));
await p.goto(process.argv[2]);await p.waitForFunction(()=>window.speedrunMaker?.readState().ready);
await p.click('#menus summary:text-is("Build")');await p.click('#menus button:text-is("World generator")');
const wait=async()=>{await p.waitForFunction(()=>document.querySelector('#gen-summary').innerText!=='Growing preview…');console.log(await p.innerText('#gen-summary'));assert.equal(await p.isDisabled('#gen-apply'),false)};
for(let i=0;i<5;i++){
 if(i)await p.click('#gen-next');await wait();
 const shot=await p.evaluate(()=>document.getElementById('gen-view').toDataURL().split(',')[1]);
 fs.writeFileSync('artifacts/habitat'+i+'.png',Buffer.from(shot,'base64'));
 if(i===1)await p.locator('#generator').screenshot({path:'artifacts/wild-ui.png'});
}
await p.click('#gen-prev');await wait();
assert.equal(await p.evaluate(()=>document.getElementById('gen-view').toDataURL().split(',')[1]),fs.readFileSync('artifacts/habitat3.png').toString('base64'));
await p.selectOption('#gen-style','highway');await wait();
await p.selectOption('#gen-bend','100');await wait();
await p.fill('#gen-paint','68');await wait();
fs.writeFileSync('artifacts/highway.png',Buffer.from(await p.evaluate(()=>document.getElementById('gen-view').toDataURL().split(',')[1]),'base64'));
await p.selectOption('#gen-style','auto');await wait();
async function save(name){
 const text=await p.evaluate(()=>document.getElementById('gen-view').toDataURL().split(',')[1]);
 fs.writeFileSync('artifacts/'+name+'.png',Buffer.from(text,'base64'));
}
await p.selectOption('#gen-parking','retail');
await p.fill('#gen-circle','100');await wait();await save('district');
await p.selectOption('#gen-layout','mountain');await wait();
for(const profile of ['ridge','canyon','mesa','alpine','glacial','gorge','caldera','spires']){
 await p.selectOption('#gen-profile',profile);await wait();await save(profile);
}
await p.fill('#gen-steep','86');await wait();
for(const [profile,bio] of [['gorge','desert'],['ridge','snow'],['mesa','volcanic']]){
 await p.selectOption('#gen-profile',profile);await p.selectOption('#gen-bio',bio);await wait();await save(bio);
}
await p.selectOption('#gen-bio','auto');await wait();
if(process.env.WATER)for(const type of ['river','coast','port']){
 await p.selectOption('#gen-layout',type);await wait();await save(type);
}
await p.selectOption('#gen-layout',process.env.FINAL_LAYOUT||'fringe');await wait();
await p.fill('#gen-seed','41');await wait();
if(process.env.COMMIT){
 assert.equal(await p.evaluate(()=>speedrunMaker.readState().revision),0);
 await p.click('#gen-apply');await p.waitForFunction(()=>speedrunMaker.readState().revision===1);
 const shot=await p.evaluate(()=>speedrunMaker.capturePair(1088,608,{eye:[-46,46,-73],target:[0,2,0],far:170}).color);
 fs.writeFileSync('artifacts/edge.png',Buffer.from(shot,'base64'));
 if(process.env.FINAL_LAYOUT==='port'){
 const capture=await p.evaluate(()=>speedrunMaker.capturePair(1320,740,{eye:[-30,14,-38],target:[2,3,-6],far:160}));
 for(const type of ['color','depth'])fs.writeFileSync('artifacts/quay-'+type+'.png',Buffer.from(capture[type],'base64'));
 }
}
}finally{await browser.close()}
})();