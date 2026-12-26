'use strict';
const assert=require('node:assert/strict');
const {spawn}=require('node:child_process');
const fs=require('node:fs/promises');
const os=require('node:os');
const path=require('node:path');
const readline=require('node:readline');
const maker=require('./maker-client.cjs');

const home=path.resolve(__dirname,'..');
const bin=process.env.SPEEDRUN_MAKER_BIN||path.join(home,'target','release',process.platform==='win32'?'speedrun-maker.exe':'speedrun-maker');
const screenshot=process.argv[2]&&path.resolve(process.argv[2]);
function browserModule(){
  if(process.env.WEBJS_PLAYWRIGHT)return require(process.env.WEBJS_PLAYWRIGHT);
  try{return require('playwright');}catch(e){if(e.code!=='MODULE_NOT_FOUND')throw e;}
  return require(path.join(os.homedir(),'Documents','Codex','2026-12-04','geshuron-4090-continuation','work','geshuron','node_modules','playwright'));
}
async function start(project){
  const child=spawn(bin,['--project',project],{stdio:['ignore','pipe','inherit'],windowsHide:true});
  const lines=readline.createInterface({input:child.stdout});
  const url=await new Promise((resolve,reject)=>{
    const timer=setTimeout(()=>{child.kill();reject(Error('Maker startup timed out.'));},8000);
    child.once('error',err=>{clearTimeout(timer);reject(err);});
    child.once('exit',code=>{clearTimeout(timer);reject(Error('Maker exited '+code));});
    lines.on('line',line=>{
      const m=line.match(/http:\/\/127\.0\.0\.1:\d+/);
      if(m){clearTimeout(timer);resolve(m[0]);}
    });
  });
  return {child,url};
}
async function stop(child){
  if(child.exitCode!==null)return;
  await new Promise(resolve=>{child.once('exit',resolve);child.kill();});
}
(async()=>{
  const scratch=await fs.mkdtemp(path.join(os.tmpdir(),'speedrun-maker-'));
  const project=path.join(scratch,'test-scene.json');
  let server,browser;
  try{
    server=await start(project);
    const startState=await maker.inspect({entry:server.url});
    const cat=await maker.catalog({entry:server.url});
    assert.equal(cat.total,172);
    assert(startState.total>12);
    const {chromium}=browserModule();
    browser=await chromium.launch({
      headless:true,executablePath:process.env.WEBJS_CHROME||
        (process.platform==='win32'?'C:/Program Files/Google/Chrome/Application/chrome.exe':undefined),
      args:process.env.SPEEDRUN_HARDWARE==='1'?['--enable-gpu']:['--use-angle=swiftshader','--enable-unsafe-swiftshader']
    });
    const page=await browser.newPage({viewport:{width:1440,height:900}});
    page.setDefaultTimeout(9000);
    const issues=[];
    page.on('pageerror',e=>issues.push(e.message));
    page.on('console',m=>{if(m.type()==='error')issues.push(m.text());});
    await page.goto(server.url);
    await page.waitForFunction(()=>window.speedrunMaker?.readState().ready);
    assert.equal(await page.title(),'Phanes Speedrun');
    assert(await page.evaluate(()=>window.phanesSpeedrun===window.speedrunMaker));
    if(process.env.SPEEDRUN_HARDWARE==='1'){
      const gpu=await page.evaluate(()=>{
        const canvas=document.querySelector('#view canvas');
        const gl=canvas.getContext('webgl2')||canvas.getContext('webgl');
        const info=gl.getExtension('WEBGL_debug_renderer_info');
        return info?gl.getParameter(info.UNMASKED_RENDERER_WEBGL):'unverified';
      });
      console.log('Renderer',gpu);
    }
    await page.keyboard.press('Control+k');
    await page.selectOption('#domain','Objects');
    await page.fill('#lookup','homes-west');
    await page.keyboard.press('Enter');
    await page.waitForFunction(()=>window.speedrunMaker.readState().selected==='homes-west');
    await page.click('#menus summary:text-is("View")');
    await page.click('#menus button:text-is("Focus mode")');
    assert(await page.locator('.library').isHidden());
    await page.keyboard.press('Escape');
    await page.click('[data-view=overlook]');
    await page.selectOption('#categories','Furniture');
    assert.equal(await page.locator('.asset').count(),10);
    await page.selectOption('#categories','All');
    await page.locator('#library-search').fill('hvac');
    await page.waitForFunction(()=>document.querySelector('.asset b')?.textContent.toLowerCase().includes('condenser'));
    await page.waitForFunction(()=>document.querySelector('.asset img')?.naturalWidth===112);
    await page.selectOption('#quality','eco');
    const detailCheck=()=>page.evaluate(()=> {
      function count(z){
        camera.position.set(0,8,z);camera.lookAt(target);adaptDetail();
        let total=0;
        for(const mesh of meshes.values()){
          total+=mesh.count;
          if(new Set(mesh.userData.ids.slice(0,mesh.count)).size!==new Set(mesh.userData.ids).size)throw Error('LOD removed whole object');
        }
        return total;
      }
      const original=camera.position.clone();
      const counts=[count(-20),count(-700)];
      camera.position.copy(original);render();
      return counts;
    });
    const ecoCounts=await detailCheck();
    assert(ecoCounts[0]>ecoCounts[1]);
    const ecoWidth=await page.locator('#view canvas').evaluate(canvas=>canvas.width);
    await page.selectOption('#quality','high');
    assert(await page.locator('#view canvas').evaluate(canvas=>canvas.width)>ecoWidth);
    const highCounts=await detailCheck();
    assert.equal(highCounts[0],highCounts[1]);
    console.log('Near / far instance counts',{ecoCounts,highCounts});
    await page.selectOption('#quality','auto');
    await page.locator('#library-search').fill('condenser');
    assert.equal(await page.locator('#asset-list button').count(),2);
    await page.getByRole('button',{name:'Add here'}).click();
    await page.waitForFunction(()=>window.speedrunMaker.readState().revision===1);
    await page.click('#ai-open');
    await page.waitForFunction(()=>document.querySelector('#ai-image').naturalWidth===320);
    assert.equal(await page.inputValue('#scope'),'object');
    await page.check('#lighting');
    await page.selectOption('#angle','front');
    await page.fill('#brief','Check the placement');
    await page.context().grantPermissions(['clipboard-read','clipboard-write'],{origin:server.url});
    await page.click('#ai-copy');
    await page.waitForFunction(()=>document.querySelector('#ai-info').textContent.startsWith('Copied'));
    const brief=JSON.parse(await page.evaluate(()=>navigator.clipboard.readText()));
    assert.deepEqual(brief.arguments,{id:'condenser-1',view:'front',revision:1,lighting:true});
    assert.equal(brief.object.id,'condenser-1');
    assert.equal(brief.request,'Check the placement');
    await page.selectOption('#scope','scene');
    await page.waitForSelector('#ai-targets button');
    if(screenshot)await page.screenshot({path:screenshot+'.ai.png'});
    await page.click('#ai-targets button');
    assert.equal(await page.inputValue('#scope'),'object');
    await page.click('#ai-close');
    await page.evaluate(()=>window.speedrunMaker.select('condenser-1'));
    await page.locator('#px').fill('3.75');
    await page.locator('#properties').getByRole('button',{name:'Apply'}).click();
    await page.waitForFunction(()=>window.speedrunMaker.readState().revision===2);
    await page.locator('#undo').click();
    await page.waitForFunction(()=>window.speedrunMaker.readState().revision===3);
    await page.locator('#redo').click();
    await page.waitForFunction(()=>window.speedrunMaker.readState().revision===4);
    const edit=await maker.apply({entry:server.url,base_revision:4,ops:[
      {op:'pattern',object:{id:'qa-post',prefab:'bollard',position:[4,0,7]},count:[3,2],spacing:[1.3,1.7]},
      {op:'snap',id:'condenser-1',target:'homes-east',face:'left',gap:.1}
    ]});
    assert.equal(edit.revision,5);assert.equal(edit.changedObjects.length,7);
    await page.waitForFunction(()=>window.speedrunMaker.readState().revision===5);
    await assert.rejects(maker.apply({entry:server.url,base_revision:4,ops:[{op:'clear'}]}),/Stale revision/);
    await assert.rejects(maker.apply({entry:server.url,base_revision:5,ops:[{op:'remove',id:'ferry'},{op:'add',object:{id:'bad',prefab:'nonsense',position:[0,0,0]}}]}),/Unknown prefab/);
    assert.equal((await maker.inspect({entry:server.url,query:'ferry'})).matchCount,1);
    await page.getByRole('button',{name:'Top',exact:true}).click();
    assert.equal(await page.evaluate(()=>window.speedrunMaker.readState().camera),'top');
    await page.getByRole('button',{name:'Overlook',exact:true}).click();
    const pair=await page.evaluate(()=>window.speedrunMaker.capturePair(640,360));
    function png(s){const b=Buffer.from(s,'base64');assert.equal(b.readUInt32BE(0),0x89504e47);assert.equal(b.readUInt32BE(16),640);assert.equal(b.readUInt32BE(20),360);return b;}
    assert(!png(pair.color).equals(png(pair.depth)));
    assert.equal(pair.revision,5);
    assert.deepEqual(issues,[]);
    if(screenshot){await fs.mkdir(path.dirname(screenshot),{recursive:true});await page.screenshot({path:screenshot});}
    await page.evaluate(()=>window.speedrunMaker.select('condenser-1'));
    await page.click('[data-tool=array]');
    await page.fill('#rows','2');
    await page.waitForFunction(()=>document.querySelector('#draft-status').textContent.startsWith('7 changed'));
    assert.equal((await maker.inspect({entry:server.url})).revision,5);
    await page.click('#commit-draft');
    await page.waitForFunction(()=>window.speedrunMaker.readState().revision===6);
    await page.click('#undo');
    await page.waitForFunction(()=>window.speedrunMaker.readState().revision===7);
    await page.click('[data-tool=snap]');
    await page.fill('#destination','bridge');
    await page.waitForFunction(()=>document.querySelector('#draft-status').textContent.startsWith('1 changed'));
    await page.click('#discard');
    assert.equal((await maker.inspect({entry:server.url})).revision,7);
    await page.fill('#library-search','');
    await page.mouse.click(710,653,{button:'right'});
    if(screenshot)await page.screenshot({path:screenshot+'.menu.png'});
    assert.equal(await page.textContent('#selection-menu strong'),'ferry');
    await page.click('#selection-menu button:text-is("Move")');
    await page.mouse.move(710,653);
    await page.mouse.down();
    await page.mouse.move(755,665,{steps:5});
    await page.mouse.up();
    await page.waitForFunction(()=>window.speedrunMaker.readState().revision===8);
    assert.equal(await page.evaluate(()=>window.speedrunMaker.readState().selected),'ferry');
    await page.click('#undo');
    await page.waitForFunction(()=>window.speedrunMaker.readState().revision===9);
    assert.deepEqual(issues,[]);
    await page.click('[data-tool=orbit]');
    const row=id=>page.getByRole('button',{name:id,exact:true});
    await row('ferry').click();
    await row('bridge').click({modifiers:['Shift']});
    assert.deepEqual(await page.evaluate(()=>window.speedrunMaker.readState().selection),['ferry','bridge']);
    await page.click('#group-save');
    await page.fill('#kit-name','crossing');
    await page.click('#save-kit button');
    await page.waitForFunction(()=>window.speedrunMaker.readState().revision===10);
    await page.click('#group-move');
    await page.click('#frame');
    for(const [axis,rev] of [['x',11],['yaw',12],['scale',13]]){
      const handle=page.locator('[data-axis='+axis+']');
      await handle.waitFor({state:'visible'});
      await handle.hover();
      if(screenshot&&rev===11)await page.screenshot({path:screenshot+'.handles.png'});
      const box=await handle.boundingBox();
      const x=box.x+box.width/2,y=box.y+box.height/2;
      await page.mouse.move(x,y);
      await page.mouse.down();
      await page.mouse.move(x+28,y+3,{steps:4});
      await page.mouse.up();
      await page.waitForFunction(r=>window.speedrunMaker.readState().revision===r,rev);
      assert.deepEqual(await page.evaluate(()=>window.speedrunMaker.readState().selection),['ferry','bridge']);
      assert.equal(await page.getAttribute('[data-tool=move]','aria-pressed'),'true');
    }
    await page.click('#recipe-list button');
    await page.mouse.click(708,645);
    assert.equal(await page.inputValue('#sy'),'0');
    await page.fill('#cols','2');
    await page.fill('#dx','20');
    await page.waitForFunction(()=>document.querySelector('#draft-status').textContent.startsWith('4 changed'));
    await page.click('#commit-draft');
    await page.waitForFunction(()=>window.speedrunMaker.readState().revision===14);
    await page.click('#undo');
    await page.waitForFunction(()=>window.speedrunMaker.readState().revision===15);
    assert.deepEqual(issues,[]);
    await page.click('#kit-list button:text-matches("tide market")');
    await page.waitForFunction(()=>document.querySelector('#draft-status').textContent.startsWith('6 changed'));
    await page.click('#discard');
    await page.fill('#object-search','qa-post');
    await page.click('#select-matches');
    assert.equal(await page.textContent('#chosen'),'6 selected');
    await page.setViewportSize({width:430,height:900});
    assert(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth));
    const paths=await page.evaluate(async()=>{
      const api=window.speedrunMaker;
      await api.apply([{op:'generate',id:'garden',layout:'village',cells:5,seed:18,origin:[100,0,100],relief:4}]);
      const mask=()=>[...meshes.values()].find(m=>m.userData.ids[0]==='garden-ground').material.map.image.toDataURL();
      const before=mask();
      const land=objects['garden-ground'];
      const surface=[...meshes.values()].find(m=>m.userData.ids[0]===land.id).material.map.image;
      const ctx=surface.getContext('2d');
      for(const branch of land.routes.slice(1)){
        const [x,z]=branch[0];
        const [red,green]=ctx.getImageData(Math.floor(x*surface.width),Math.floor(z*surface.height),1,1).data;
        if(red!==255||green!==223)throw Error('Junction stripe regression');
      }
      const doors=Object.values(objects).filter(o=>o.id.startsWith('garden-')&&o.prefab==='village-cottage');
      if(!doors.length)throw Error('Expected a cottage');
      await api.apply(doors.map(o=>({op:'remove',id:o.id})));
      const after=mask();
      await api.undo();
      const restored=mask();
      await api.undo();
      return before!==after&&before===restored;
    });
    assert(paths,'Footpaths should follow building deletion and undo');
    assert.deepEqual(issues,[]);
    await browser.close();browser=null;
    await stop(server.child);
    server=await start(project);
    const persisted=await maker.inspect({entry:server.url,query:'qa-post'});
    assert.equal(persisted.revision,19);
    assert.equal(persisted.matchCount,6);
    console.log(JSON.stringify({status:'passed',catalog:cat.total,revision:persisted.revision,liveEdit:edit.changedObjects.length,
      checks:['village paths and undo','multi-select','move/rotate/scale handles','assembly preview and undo','palette','focus','array preview and undo','snap discard','move drag','place','inspector','undo/redo','agent pattern and snap','live diff sync','stale rejection','atomic rollback','camera switch','aligned PNG pair','responsive viewport','restart persistence'],
      screenshot:screenshot||null},null,2));
  }finally{
    if(browser)await browser.close();
    if(server)await stop(server.child);
    // The OS-created temporary directory contains the replay project for diagnosis.
  }
})().catch(e=>{console.error(e);process.exitCode=1;});
