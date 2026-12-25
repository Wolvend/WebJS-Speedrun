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
    child.stdin.write(' '.repeat(1_000_020)+'\n');
    const oversized=JSON.parse((await reader.next()).value);
    assert.equal(oversized.error.code,-32700);
    assert.match(oversized.error.message,/exceeds 1 MB/);
    assert.deepEqual(await call('ping',{}),{});
    assert.deepEqual((await call('tools/list',{})).tools.map(t=>t.name),['maker_catalog','maker_inspect','maker_edit','maker_history','maker_preview']);
    for(const [name,args] of [
      ['shell',{command:'echo nope'}],
      ['maker_inspect',{entry:'http://127.0.0.1:9'}],
      ['maker_preview',{path:'another-project.json'}],
      ['maker_edit',{base_revision:0,ops:[{op:'read_file',path:'elsewhere'}]}]
    ])assert.equal((await rpc(name,args)).isError,true);
    assert.equal(data(await rpc('maker_inspect',{})).revision,0);
    const result=await rpc('maker_edit',{base_revision:0,view:'iso',ops:[{op:'add',object:{id:'bench-a',prefab:'bench',position:[0,0,0]}}]});
    assert.equal(result.isError,false);
    assert.equal(data(result).revision,1);
    function checkImage(reply){
      assert.equal(reply.isError,false);
      assert.equal(reply.content[1].type,'image');
      assert.equal(reply.content[1].mimeType,'image/jpeg');
      const bytes=Buffer.from(reply.content[1].data,'base64');
      assert.equal(bytes.length,data(reply).jpeg_bytes);
      assert.equal(bytes.readUInt16BE(0),0xffd8);
      assert.equal(bytes.readUInt16BE(bytes.length-2),0xffd9);
      return bytes;
    }
    checkImage(result);
    assert.deepEqual(data(result).visible_ids,['bench-a']);
    const sheet=await rpc('maker_catalog',{query:'air conditioner',sheet:true});
    checkImage(sheet);
    assert(data(sheet).matches.some(m=>m.id==='condenser'));
    const top=await rpc('maker_preview',{id:'bench-a',revision:1,view:'top'});
    checkImage(top);
    assert.notEqual(top.content[1].data,result.content[1].data);
    const lit=await rpc('maker_preview',{id:'bench-a',revision:1,view:'top',lighting:true});
    checkImage(lit);
    assert.equal(data(lit).lighting,true);
    assert.equal(data(top).lighting,false);
    assert.notEqual(lit.content[1].data,top.content[1].data);
    assert.deepEqual(data(lit).visible_ids,data(top).visible_ids);
    const skip=await rpc('maker_preview',{view:'top',id:'bench-a',since:1});
    assert.equal(skip.content.length,1);
    assert.equal(data(skip).unchanged,true);
    assert.equal((await rpc('maker_preview',{view:'iso',revision:0})).isError,true);
    assert.equal((await rpc('maker_edit',{view:'unsupported',base_revision:1,ops:[{op:'clear'}]})).isError,true);
    assert.equal((await rpc('maker_catalog',{sheet:true,url:'https://example.invalid'})).isError,true);
    const {viewport}=data(await rpc('maker_preview',{revision:1,id:'bench-a'}));
    assert.match(viewport,/^http:\/\/127\.0\.0\.1:[0-9]+$/);
    const health=await (await fetch(viewport+'/api/health')).json();
    assert.equal(health.revision,1);
    const crossSite=await fetch(viewport+'/api/edit',{method:'POST',headers:{'Content-Type':'application/json','X-Speedrun-Maker':'1',Origin:'https://example.invalid'},body:JSON.stringify({base_revision:1,ops:[{op:'clear'}]})});
    assert.equal(crossSite.status,403);
    const crossSiteRead=await fetch(viewport+'/api/project',{headers:{'Sec-Fetch-Site':'cross-site'}});
    assert.equal(crossSiteRead.status,403);
    assert.equal(crossSiteRead.headers.get('Cross-Origin-Resource-Policy'),'same-origin');
    const nonJson=await fetch(viewport+'/api/edit',{
      method:'POST',headers:{'Content-Type':'application/json-extra','X-Speedrun-Maker':'1'},
      body:JSON.stringify({base_revision:1,ops:[]})
    });
    assert.equal(nonJson.status,403);
    const draft=await fetch(viewport+'/api/draft',{
      method:'POST',headers:{'Content-Type':'application/json','X-Speedrun-Maker':'1'},
      body:JSON.stringify({base_revision:1,ops:[{op:'add',object:{id:'draft-bench',prefab:'bench',position:[2,0,0]}}]})
    });
    assert.equal(draft.status,200);
    assert.equal((await draft.json()).objects,1);
    const saved=await (await fetch(viewport+'/api/project')).json();
    assert.equal(saved.revision,1);
    assert.equal(saved.objects['draft-bench'],undefined);
    assert.equal(JSON.parse(await fs.readFile(project,'utf8')).objects['bench-a'].prefab,'bench');
    console.log('Native virtual MCP passed: five tools; blocked shell, URL and path; shared browser revision; foreign origin rejected.');
  }finally{
    clearTimeout(timeout);
    child.stdin.end();
    if(child.exitCode===null&&child.signalCode===null)await once(child,'exit');
  }
}
run().catch(e=>{console.error(e);process.exitCode=1;});
