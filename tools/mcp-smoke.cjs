'use strict';
const assert = require('node:assert/strict');
const {spawn} = require('node:child_process');
const {once} = require('node:events');
const readline = require('node:readline');
const fs = require('node:fs/promises');
const os = require('node:os');
const path = require('node:path');

async function run(){
  const dir=await fs.mkdtemp(path.join(os.tmpdir(),'maker-virtual-'));
  const project=path.join(dir,'locked.json');
  const bin=process.env.SPEEDRUN_MAKER_BIN || path.join(__dirname,'..','target','release',process.platform==='win32'?'speedrun-maker.exe':'speedrun-maker');
  const child=spawn(bin,['--mcp','--empty','--project',project],{stdio:['pipe','pipe','inherit'],windowsHide:true});
  child.on('error',err=>{console.error(err.message);});
  const reader=readline.createInterface({input:child.stdout})[Symbol.asyncIterator]();
  let id=0;
  async function call(method,params){
    const n=++id;
    child.stdin.write(JSON.stringify({jsonrpc:'2.0',id:n,method,params})+'\n');
    const line=await reader.next();
    assert(!line.done,'MCP closed before sending a reply');
    const decoded=JSON.parse(line.value);
    assert.equal(decoded.id,n);
    assert.equal(decoded.error,undefined);
    return decoded.result;
  }
  const rpc=(name,args)=>call('tools/call',{name,arguments:args});
  const data=result=>JSON.parse(result.content[0].text);
  const timeout=setTimeout(()=>child.kill(),15000);
  try{
    assert.equal((await call('initialize',{protocolVersion:'2025-06-18'})).serverInfo.name,'speedrun-maker-virtual');
    assert.deepEqual((await call('tools/list',{})).tools.map(t=>t.name),['maker_catalog','maker_inspect','maker_edit','maker_history','maker_preview']);
    for(const [name,args] of [
      ['shell',{command:'echo nope'}],
      ['maker_inspect',{entry:'http://127.0.0.1:9'}],
      ['maker_preview',{path:'another-project.json'}],
      ['maker_edit',{base_revision:0,ops:[{op:'read_file',path:'elsewhere'}]}]
    ])assert.equal((await rpc(name,args)).isError,true);
    assert.equal(data(await rpc('maker_inspect',{})).revision,0);
    const result=await rpc('maker_edit',{base_revision:0,ops:[{op:'add',object:{id:'bench-a',prefab:'bench',position:[0,0,0]}}]});
    assert.equal(result.isError,false);
    assert.equal(data(result).revision,1);
    const {viewport}=data(await rpc('maker_preview',{revision:1,id:'bench-a'}));
    assert.match(viewport,/^http:\/\/127\.0\.0\.1:[0-9]+$/);
    const health=await (await fetch(viewport+'/api/health')).json();
    assert.equal(health.revision,1);
    const crossSite=await fetch(viewport+'/api/edit',{method:'POST',headers:{'Content-Type':'application/json','X-Speedrun-Maker':'1',Origin:'https://example.invalid'},body:JSON.stringify({base_revision:1,ops:[{op:'clear'}]})});
    assert.equal(crossSite.status,403);
    assert.equal(JSON.parse(await fs.readFile(project,'utf8')).objects['bench-a'].prefab,'bench');
    console.log('Native virtual MCP passed: five tools; blocked shell, URL and path; shared browser revision; foreign origin rejected.');
  }finally{
    clearTimeout(timeout);
    child.stdin.end();
    if(child.exitCode===null&&child.signalCode===null)await once(child,'exit');
  }
}
run().catch(e=>{console.error(e);process.exitCode=1;});
