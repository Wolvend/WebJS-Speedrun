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
  if(health.engine!=='speedrun-maker'||health.format!==1)throw Error('The listener did not identify as Speedrun Maker format 1.');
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
function definitions(runtime){
  const text=description=>({type:'string',description});
  const schema=(fields,required)=>({type:'object',properties:fields,required,additionalProperties:false});
  const entry=text('Running Speedrun Maker http://127.0.0.1:PORT URL.');
  const rev={type:'integer',minimum:0,description:'Revision returned by maker_inspect.'};
  return [
    ['maker_catalog','Search a ranked shortlist of built-in prefabs and saved assemblies. Returns five matches by default.',schema({entry,query:text('Optional name, category or prefab ID.'),limit:{type:'integer',minimum:1,maximum:24}},['entry']),catalog],
    ['maker_inspect','Read the current native scene revision and find object transforms by ID or prefab.',schema({entry,query:text('Optional object query.'),limit:{type:'integer',minimum:1,maximum:300}},['entry']),inspect],
    ['maker_apply','Apply an atomic typed Rust scene batch and optionally return a fresh viewport screenshot.',schema({entry,base_revision:rev,ops:{type:'array',minItems:1,maxItems:256,items:{type:'object'},description:'Operations: add, set, remove, duplicate, pattern, snap, remember, import_assembly, stamp or clear. Inspect AGENT-EDITING.md for field shapes.'},preview:{type:'boolean'}},['entry','base_revision','ops']),async args=>{
      const committed=await apply(args);
      if(!args.preview)return committed;
      try{const frame=await runtime.observe({entry:args.entry,width:1200,height:760});return {result:{...committed,preview:frame.result},image:frame.image};}
      catch(e){return {...committed,previewError:e.message};}
    }],
    ['maker_look','See one model at a pinned revision. Returns a small three-view JPEG and the exact transform, bounds and primitive count.',schema({entry,id:text('Scene object ID to isolate.'),revision:rev},['entry','id']),async args=>{
      await confirmed(args.entry);
      if(typeof args.id!=='string'||args.id.length>64)throw Error('Use an exact scene object ID.');
      return runtime.withPage({entry:origin(args.entry),width:720,height:510},async(page,issues)=>{
        const packet=await page.evaluate(({id,revision})=>window.speedrunMaker.lookPacket(id,revision),args);
        const {jpeg,...result}=packet;
        return {result:{...result,issues},image:Buffer.from(jpeg,'base64')};
      });
    }],
    ['maker_copy_assembly','Transfer a saved assembly directly between two local Maker projects. The tool only returns a summary.',schema({source:text('Source Maker URL.'),entry,id:text('Saved source assembly ID.'),new_id:text('Optional renamed destination ID.'),base_revision:rev},['source','entry','id','base_revision']),copyAssembly],
    ['maker_history','Undo or redo a native revision. The resulting scene gets a new revision number.',schema({entry,base_revision:rev,action:{type:'string',enum:['undo','redo']}},['entry','base_revision','action']),history]
  ];
}
module.exports={catalog,inspect,apply,history,copyAssembly,definitions};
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
