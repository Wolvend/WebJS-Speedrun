'use strict';
// Offline color/depth export from a running Maker project. No model dependency.
const fs=require('node:fs/promises'),path=require('node:path');
const {chromium}=require(process.env.WEBJS_PLAYWRIGHT||'playwright');
async function run(){
  const [, ,url,shotFile,out]=process.argv;
  if(!/^http:\/\/127\.0\.0\.1:\d+$/.test(url)||!shotFile||!out)
    throw Error('Expected http://127.0.0.1:PORT shot.json NEW_DIRECTORY');
  const shot=JSON.parse(await fs.readFile(shotFile,'utf8'));
  const {start,end,frames,fps,width,height,far,quality='high'}=shot;
  if(!Number.isInteger(frames)||frames<2||frames>1800||!Number.isFinite(fps)||fps<1||fps>120||
     !['eco','auto','high'].includes(quality))throw Error('Invalid shot');
  for(const pose of [start,end])for(const a of [pose.eye,pose.target])
    if(!Array.isArray(a)||a.length!==3||!a.every(Number.isFinite))throw Error('Invalid pose');
  await fs.mkdir(out);
  const browser=await chromium.launch({channel:'chrome',args:['--enable-gpu']});
  try{
    const page=await browser.newPage({viewport:{width:960,height:540}});
    const errors=[];
    page.on('pageerror',e=>errors.push(e.message));
    page.on('console',m=>{if(m.type()==='error')errors.push(m.text());});
    await page.goto(url);
    await page.waitForFunction(()=>window.speedrunMaker?.readState().ready);
    await page.selectOption('#quality',quality);
    const poses=[];
    let revision;
    for(let i=0;i<frames;i++){
      const t=i/(frames-1),blend=t*t*(3-2*t);
      const mix=k=>start[k].map((v,j)=>v+(end[k][j]-v)*blend);
      const pose={eye:mix('eye'),target:mix('target'),far};
      const pair=await page.evaluate(([w,h,p])=>window.speedrunMaker.capturePair(w,h,p),[width,height,pose]);
      if(errors.length)throw Error(errors.join('\n'));
      revision??=pair.revision;
      if(revision!==pair.revision)throw Error('Project changed during export');
      const index=String(i).padStart(5,'0');
      for(const name of ['color','depth'])
        await fs.writeFile(path.join(out,name+'-'+index+'.png'),Buffer.from(pair[name],'base64'));
      poses.push(pair.camera);
    }
    await fs.writeFile(path.join(out,'camera.json'),JSON.stringify({shot,revision,poses,depth:'near white, black at far meters'}));
    console.log({frames,revision,out});
  }finally{await browser.close();}
}
run().catch(e=>{console.error(e);process.exitCode=1;});
