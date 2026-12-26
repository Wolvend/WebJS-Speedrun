'use strict';
// Run tools/basin-smoke.cjs URL coast on an empty project first (seed 42).
// node tools/far-bench.cjs URL [--software] [--moving]
// Use a dedicated local instance. Measures rendered rAF cadence, not display
// presentation. Run serially with the same viewport and Chrome version.
// --moving exercises the navigation resolution policy during the same orbit.
const {chromium}=require(process.env.WEBJS_PLAYWRIGHT||'playwright');
const assert=require('node:assert/strict');
(async()=>{
 const browser=await chromium.launch({channel:'chrome',args:process.argv.includes('--software')?['--use-angle=swiftshader','--enable-unsafe-swiftshader']:[]});
 try{
  const page=await browser.newPage({viewport:{width:1600,height:1000}});
  await page.addInitScript(()=>localStorage.setItem('maker-quality','eco'));
  await page.goto(process.argv[2]);
  await page.waitForFunction(()=>window.speedrunMaker?.readState().ready);
  const session=await page.context().newCDPSession(page);
  const stats=await page.evaluate(async moving=>{
    if(!objects['line-far3']||quality!=='eco')throw Error('Load seed 42 coast in Eco');
    const gl=renderer.getContext(),ext=gl.getExtension('WEBGL_debug_renderer_info');
    const next=()=>new Promise(resolve=>requestAnimationFrame(()=>resolve(performance.now())));
    target.set(0,330,1020);
    const times=[],tri=[],draw=[];
    let start,last;
    for(let i=-12;i<72;i++){
      const now=await next();
      if(i===0)start=now;
      if(i>0)times.push(now-last);
      last=now;
      camera.position.set(1350+700*Math.sin(i*Math.PI/36),1180,-3220);
      if(moving)navigating();
      render();
      if(i>=0){tri.push(renderer.info.render.triangles);draw.push(renderer.info.render.calls);}
    }
    const end=await next();
    times.push(end-last);
    const size=[gl.drawingBufferWidth,gl.drawingBufferHeight];
    if(moving){
      await new Promise(resolve=>setTimeout(resolve,650));
      if(renderer.getPixelRatio()!==.8)throw Error('Eco resolution did not recover');
    }
    return {gpu:ext&&gl.getParameter(ext.UNMASKED_RENDERER_WEBGL),size,
      fps:72000/(end-start),p95ms:times.sort((a,b)=>a-b)[68],triangles:Math.round(tri.reduce((a,b)=>a+b)/72),calls:Math.round(draw.reduce((a,b)=>a+b)/72),
      maskPixels:[...meshes.values()].reduce((sum,m)=>sum+(m.material.map?.image?.width||0)*(m.material.map?.image?.height||0),0)};
  },process.argv.includes('--moving'));
  assert(stats.triangles>0);
  await session.send('HeapProfiler.collectGarbage');
  const mem=await session.send('Runtime.getHeapUsage');
  // One post-GC private memory snapshot across this Chrome instance, not VRAM.
  if(process.platform==='win32'){
    const cdp=await browser.newBrowserCDPSession();
    const {processInfo}=await cdp.send('SystemInfo.getProcessInfo');
    const ids=processInfo.map(p=>Number(p.id)).filter(Number.isSafeInteger).join(',');
    const bytes=require('node:child_process').execFileSync('powershell.exe',['-NoProfile','-Command',
      '(Get-Process -Id '+ids+' -ErrorAction SilentlyContinue | Measure-Object PrivateMemorySize64 -Sum).Sum'],{windowsHide:true});
    stats.chromePrivateMiB=Number(bytes.toString().trim())/1048576;
  }
  console.log(JSON.stringify({...stats,heapMiB:mem.usedSize/1048576,backingMiB:mem.backingStorageSize/1048576}));
 }finally{await browser.close()}
})();
