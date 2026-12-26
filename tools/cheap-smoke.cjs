'use strict';
const assert = require('node:assert/strict');
const {spawn} = require('node:child_process');
const {once} = require('node:events');
const fs = require('node:fs/promises');
const path = require('node:path');
const os = require('node:os');
const maker = require('./maker-client.cjs');

const bin = process.env.SPEEDRUN_MAKER_BIN || path.join(__dirname,'..','target','release',
  process.platform === 'win32' ? 'speedrun-maker.exe' : 'speedrun-maker');
const bytes = v => Buffer.byteLength(JSON.stringify(v));
async function start(project) {
  const child = spawn(bin,['--project',project,'--empty'],{windowsHide:true,stdio:['ignore','pipe','inherit']});
  const timer = setTimeout(() => child.kill(),8000);
  try {
    const url = await new Promise((resolve,reject) => {
      child.once('error',reject);
      child.once('exit',code=>reject(Error('Maker exited at startup: '+code)));
      let text = '';
      child.stdout.on('data',data=>{
        text += data.toString();
        const match=text.match(/http:\/\/127\.0\.0\.1:\d+/);
        if(match)resolve(match[0]);
      });
    });
    return {child,url};
  } finally { clearTimeout(timer); }
}
async function stop(server) {
  if (server && server.child.exitCode === null && server.child.signalCode === null) {
    const exited=once(server.child,'exit');
    server.child.kill();
    await exited;
  }
}
async function project(url) {
  const r=await fetch(url+'/api/project');
  assert(r.ok);
  return r.json();
}
async function run() {
  const dir=await fs.mkdtemp(path.join(os.tmpdir(),'speedrun-cheap-'));
  const sourceFile=path.join(dir,'source.json');
  let source,target;
  try {
    source=await start(sourceFile);
    target=await start(path.join(dir,'target.json'));
    const shortlist=await maker.catalog({entry:source.url,query:'ac'});
    assert.equal(shortlist.matches[0].id,'condenser');
    assert(shortlist.matches.length<=5);
    const full=await (await fetch(source.url+'/api/catalog')).json();
    assert.equal(full.catalog.length,110);
    const seed=[
      {id:'bracket',prefab:'condenser',position:[12,2,-5],yaw:0},
      {id:'glass',prefab:'window-bay',position:[13,2,-5],yaw:0}
    ];
    await maker.apply({entry:source.url,base_revision:0,ops:seed.map(object=>({op:'add',object}))});
    await maker.apply({entry:source.url,base_revision:1,ops:[{op:'remember',id:'facade-pair',name:'Facade Pair',ids:['bracket','glass']}]});
    await stop(source);
    source=await start(sourceFile);
    const found=await maker.catalog({entry:source.url,query:'facade pair'});
    assert.deepEqual(found.matches.map(m=>m.id),['facade-pair']);
    assert.equal(found.matches[0].kind,'assembly');
    const copied=await maker.copyAssembly({source:source.url,entry:target.url,id:'facade-pair',base_revision:0});
    assert.equal(copied.members,2);
    await assert.rejects(maker.copyAssembly({source:source.url,entry:target.url,id:'facade-pair',base_revision:1}),/already exists/);
    await assert.rejects(maker.apply({entry:source.url,base_revision:2,ops:[{op:'clear'},{op:'stamp',id:'bad',assembly:'missing',position:[0,0,0]}]}),/Unknown assembly/);
    assert.equal((await project(source.url)).objects.glass.id,'glass');
    await maker.apply({entry:source.url,base_revision:2,ops:[{op:'clear'}]});
    const compact={base_revision:3,ops:[{op:'stamp',id:'row',assembly:'facade-pair',position:[0,0,0],count:[10,10],spacing:[4,4]}]};
    const explicit={base_revision:1,ops:[]};
    for(let z=0;z<10;z++) for(let x=0;x<10;x++) {
      seed.forEach((m,i)=>explicit.ops.push({op:'add',object:{id:'row-'+x+'-'+z+'-'+i,prefab:m.prefab,position:[4*x+i,0,4*z],yaw:0}}));
    }
    const t1=performance.now();
    const compactResult=await maker.apply({entry:source.url,...compact});
    const compactMs=performance.now()-t1;
    const t2=performance.now();
    const explicitResult=await maker.apply({entry:target.url,...explicit});
    const explicitMs=performance.now()-t2;
    assert.deepEqual((await project(source.url)).objects,(await project(target.url)).objects);
    assert.equal(compactResult.changedCount,200);
    assert.equal(explicitResult.changedCount,200);
    assert.equal(compactResult.changedObjects.length,8);
    assert.equal(compactResult.stats.assemblies,1);
    const undone=await maker.history({entry:source.url,base_revision:4,action:'undo'});
    assert.equal(undone.changedCount,0);
    const final=await project(source.url);
    assert.equal(Object.keys(final.objects).length,0);
    assert.ok(final.assemblies['facade-pair']);
    const summary=await maker.inspect({entry:target.url});
    assert.equal(summary.objects.length,12);
    console.log(JSON.stringify({
      checks:['ranked search','recipe persistence','cross-project transfer','duplicate rejection','rollback','identical stamped scene','undo','bounded replies'],
      objects:200,catalogBytes:bytes(full),shortlistBytes:bytes(shortlist),
      explicitEditBytes:bytes(explicit),stampEditBytes:bytes(compact),
      savedRecipeCommandBytes:bytes({base_revision:1,ops:[{op:'remember',id:'facade-pair',name:'Facade Pair',ids:['bracket','glass']}]}),
      explicitWallMs:Math.round(explicitMs),stampWallMs:Math.round(compactMs)
    },null,2));
  } finally {
    await Promise.all([stop(source),stop(target)]);
  }
}
run().catch(e=>{console.error(e);process.exitCode=1;});
