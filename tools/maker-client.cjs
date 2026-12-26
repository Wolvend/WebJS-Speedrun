#!/usr/bin/env node
'use strict';

function origin(entry){
  if(typeof entry!=='string')throw Error('entry must be a local Maker URL.');
  const url=new URL(entry);
  if(url.protocol!=='http:'||url.hostname!=='127.0.0.1'||!url.port||url.username||url.password)
    throw Error('Use the Maker’s printed http://127.0.0.1:PORT address.');
  return url.origin;
}
async function request(host,endpoint,payload){
  const response=await fetch(host+endpoint,{
    method:payload===undefined?'GET':'POST',
    headers:{'Content-Type':'application/json','X-Speedrun-Maker':'1'},
    body:payload===undefined?undefined:JSON.stringify(payload),
    redirect:'error',
    signal:AbortSignal.timeout(16000)
  });
  const v=await response.json();
  if(!response.ok)throw Object.assign(Error(v.error??('HTTP '+response.status)),{status:response.status});
  return v;
}
async function confirmed(entry){
  const host=origin(entry);
  const health=await request(host,'/api/health');
  if(health.engine!=='speedrun-maker'||health.format!==1)throw Error('The listener did not identify as Phanes Speedrun format 1.');
  return host;
}
const bounded=(n,max,fallback)=>Math.min(Math.max(1,Number(n)||fallback),max);
async function catalog({entry,query='',limit=5}){
  const host=await confirmed(entry);
  limit=bounded(limit,24,5);
  try{return await request(host,'/api/search?'+new URLSearchParams({q:query,limit}));}
  catch(e){if(e.status!==404)throw e;}
  const {catalog:rows}=await request(host,'/api/catalog');
  const q=String(query).trim().toLowerCase();
  const matches=rows.filter(x=>(x.id+' '+x.name+' '+x.category).toLowerCase().includes(q));
  return {total:rows.length,matchCount:matches.length,matches:matches.slice(0,limit).map(x=>({
    id:x.id,name:x.name,kind:'prefab',count:x.parts,size_m:x.bounds.max.map((v,i)=>Number((v-x.bounds.min[i]).toFixed(2)))
  }))};
}
async function inspect({entry,query='',limit=12}){
  const host=await confirmed(entry);
  limit=bounded(limit,300,12);
  try{return await request(host,'/api/objects?'+new URLSearchParams({q:query,limit}));}
  catch(e){if(e.status!==404)throw e;}
  const scene=await request(host,'/api/project');
  const q=String(query).trim().toLowerCase(),objects=Object.values(scene.objects);
  const hits=objects.filter(x=>(x.id+' '+x.prefab).toLowerCase().includes(q));
  return {revision:scene.revision,total:objects.length,matchCount:hits.length,objects:hits.slice(0,limit)};
}
async function copyAssembly({source,entry,id,new_id,base_revision}){
  const host=await confirmed(source);
  const {assembly}=await request(host,'/api/assembly?'+new URLSearchParams({id}));
  const saved=await apply({entry,base_revision,ops:[{op:'import_assembly',id:new_id??id,assembly}]});
  return {...saved,assembly:new_id??id,members:assembly.members.length};
}
function compact(v){
  const changed=Object.keys(v.diff.objects), removed=v.diff.removed;
  return {revision:v.revision,stats:v.stats,changedCount:changed.length,removedCount:removed.length,
    changedObjects:changed.slice(0,8),removedObjects:removed.slice(0,8),undo:v.undo,redo:v.redo};
}
async function apply({entry,base_revision,ops}){
  if(!Number.isSafeInteger(base_revision)||base_revision<0)throw Error('Supply the current scene revision.');
  if(!Array.isArray(ops)||ops.length<1||ops.length>256)throw Error('Supply 1–256 engine operations.');
  const host=await confirmed(entry);
  const v=await request(host,'/api/edit',{base_revision,ops});
  return {...compact(v),updatedBatches:Object.keys(v.diff.batches).length,removedBatches:v.diff.removed_batches.length,commit_ms:v.commit_ms};
}
async function history({entry,base_revision,action}){
  if(!['undo','redo'].includes(action))throw Error('Choose undo or redo.');
  if(!Number.isSafeInteger(base_revision)||base_revision<0)throw Error('Supply the current scene revision.');
  const host=await confirmed(entry);
  const v=await request(host,'/api/'+action,{base_revision});
  return compact(v);
}
module.exports={catalog,inspect,apply,history,copyAssembly};
if(require.main===module){
  (async()=>{
    const [mode,entry,extra]=process.argv.slice(2);
    let data;
    if(mode==='catalog')data=await catalog({entry,query:extra});
    else if(mode==='inspect')data=await inspect({entry,query:extra});
    else if(mode==='apply')data=await apply({entry,...JSON.parse(extra)});
    else if(mode==='copy')data=await copyAssembly({entry,...JSON.parse(extra)});
    else if(mode==='undo'||mode==='redo')data=await history({entry,base_revision:Number(extra),action:mode});
    else throw Error('Usage: maker-client.cjs (catalog|inspect|apply|copy|undo|redo) LOOPBACK_URL [argument]');
    console.log(JSON.stringify(data,null,2));
  })().catch(e=>{console.error(e.message);process.exitCode=1;});
}
