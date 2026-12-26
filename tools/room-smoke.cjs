const {chromium}=require(process.env.WEBJS_PLAYWRIGHT),fs=require('fs');
(async()=>{const b=await chromium.launch({channel:'chrome'});try{const p=await b.newPage();await p.goto(process.argv[2]);await p.waitForFunction(()=>window.speedrunMaker?.readState().ready);
await p.evaluate(async()=>{
if(speedrunMaker.readState().revision!==0)throw Error("Use an empty disposable project");
const context=[{op:'define_model',id:'plaza',definition:{version:1,nodes:[{id:'ground',shape:'box',offset:[0,-.11,0],size:[120,.2,120],color:'#8b867c'}]}},{op:'add',object:{id:'base',prefab:'plaza',position:[0,0,0]}}];
for(const side of [-1,1]){
for(let i=-3;i<=3;i++){
const add=(prefab,z,x,scale)=>context.push({op:'add',object:{id:'row'+context.length,prefab,position:[x,0,z*side],scale,yaw:side===1?180:0}});
add('apartment-stack',20,i*10,1+(i%3)*.09);
add(i%2?'citrus-tree':'small-tree',10,i*5,1.3);
add('street-lamp',12,i*8+2,.9);
}}
await speedrunMaker.apply([...context,{op:'loft',id:'demo',seed:42,density:.32,twist:80}]);});
for(const phase of ["before","after"]){if(phase==="after")await p.evaluate(()=>speedrunMaker.apply([{op:"arrange",id:"demo-0-0",seed:42,lifestyle:"cinema"}]));for(const s of [-1,1]){
const data=await p.evaluate(s=>speedrunMaker.capturePair(720,480,{eye:s<0?[-4.05,2.7,3.58]:[5.68,3.02,-3.85],target:s<0?[-4,0.88,-1.38]:[4.14,.72,.47],far:20}).color,s);fs.writeFileSync('artifacts/'+'seed42-'+phase+s+'.png',Buffer.from(data,'base64'))}
}
await p.evaluate(()=>speedrunMaker.apply([{op:"scheme",id:"wing",kind:"mixed",spiral:true,floors:4,bays:5,position:[-8,0,-35],seed:42},{op:"lift",id:"wing",floor:1}]));
for(const [name,eye,target] of [
 ['hall',[-8.8,4.86,-38.2],[5,4.7,-38.2]],
 ['stairs',[16.11,1.83,-36.6],[18.04,1.71,-38.38]],
 ['lift',[-7.6,4.9,-38.3],[-12.1,4.6,-38.2]],
 ['wing',[14,9,-22.85],[4.4,5,-35]]
]){
 const data=await p.evaluate(({eye,target})=>speedrunMaker.capturePair(720,480,{eye,target,far:90}).color,{eye,target});
 fs.writeFileSync('artifacts/'+name+'.png',Buffer.from(data,'base64'));
}
await p.evaluate(()=>speedrunMaker.command('walk demo-0-0'));
console.log(await p.textContent('#walk-west'),await p.textContent('#walk-east'));
await p.selectOption('#room-life','reader');
await Promise.all([p.waitForResponse(r=>r.url().endsWith('/api/walk')),p.click('#walk-arrange')]);
await p.click('#walk-close');
await p.evaluate(()=>speedrunMaker.undo());
}finally{await b.close()}})()