'use strict';
const {chromium}=require(process.env.WEBJS_PLAYWRIGHT||'playwright');
const fs=require('node:fs/promises');
async function run(){
 const [url,output]=process.argv.slice(2);
 if(!/^http:\/\/127\.0\.0\.1:\d+$/.test(url)||!output)throw Error('Expected local Maker URL and report prefix');
 const browser=await chromium.launch({channel:'chrome',args:process.env.SPEEDRUN_HARDWARE==='1'?['--enable-gpu']:['--use-angle=swiftshader','--enable-unsafe-swiftshader']});
 try{
  const page=await browser.newPage({viewport:{width:1100,height:960}});
  const errors=[];
  page.on('pageerror',e=>errors.push(e.message));
  page.on('console',m=>{if(m.type()==='error')errors.push(m.text());});
  await page.goto(url+'/lab');
  await page.waitForFunction(()=>!document.querySelector('#run').disabled);
  const report=await page.evaluate(async()=>{
   const r=await benchmark();
   const ext=gl.getExtension('WEBGL_debug_renderer_info');
   r.renderer=ext?gl.getParameter(ext.UNMASKED_RENDERER_WEBGL):'unknown';
   return r;
  });
  if(errors.length)throw Error(errors.join('\n'));
  const [full,indexed,lod]=report.samples;
  if(full.some((a,i)=>a.tri!==indexed[i].tri||a.tri<lod[i].tri)||!lod.some((a,i)=>a.tri<full[i].tri))throw Error('LOD regression');
  await page.screenshot({path:output+'.png'});
  await fs.writeFile(output+'.json',JSON.stringify(report,null,2));
  console.log(report.renderer,report.summary);
  if(process.argv[4]){
    const prior=JSON.parse(await fs.readFile(process.argv[4],'utf8'));
    if(prior.renderer!==report.renderer || prior.width!==report.width ||
       prior.samples[0].length!==full.length || full.some((f,i)=>prior.samples[0][i].hash!==f.hash))
      throw Error('Different renderer, path or scene. Record a matching baseline.');
    for(const [i,row] of report.summary.entries()){
      if(row.median>prior.summary[i].median*1.25+0.5 || row.p95>prior.summary[i].p95*1.5+1)
        throw Error(row.strategy+' timing exceeded regression budget. Repeat on idle hardware.');
    }
  }
 }finally{await browser.close();}
}
run().catch(e=>{console.error(e);process.exitCode=1;});