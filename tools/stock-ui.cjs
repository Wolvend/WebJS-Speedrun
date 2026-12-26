'use strict';
const assert=require('node:assert/strict'),fs=require('node:fs');
const {chromium}=require(process.env.WEBJS_PLAYWRIGHT||'playwright');
(async()=>{
 const browser=await chromium.launch({channel:'chrome'});
 try{
 const p=await browser.newPage({viewport:{width:1440,height:990}});
 const errors=[];
 p.on('pageerror',e=>errors.push(e.message));
 p.setDefaultTimeout(8000);
 await p.goto(process.argv[2]);
 await p.waitForFunction(()=>window.speedrunMaker?.readState().ready);
 await p.click('#menus summary:text-is("Build")');
 await p.click('#menus button:text-is("Model builder")');
 await p.click('#mb-library summary');
 await p.selectOption('#mb-source','1');
 const image=await p.evaluate(async()=>{
 const sheet=document.createElement('canvas');
 sheet.width=1200;sheet.height=840;
 const ctx=sheet.getContext('2d');
 ctx.fillStyle='#151b24';ctx.fillRect(0,0,1200,840);
 ctx.font='13px Arial';ctx.fillStyle='#e1e6eb';
 for(let k=0;k<24;k++){
 if(k===12)mb('next').click();
 const wait=async check=>{for(let j=0;j<300;j++){if(check())return;await new Promise(r=>setTimeout(r,16))}throw Error(mb('library-status').textContent+mb('note').textContent)};
 await wait(()=>!studio.library.searching&&studio.library.matches.length===12);
 const el=mb('library-results');el.selectedIndex=k%12+1;el.dispatchEvent(new Event('change'));
 mb('library-load').click();
 await wait(()=>!studio.library.loading&&!mb('save').disabled);
 const x=(k%6)*200,y=Math.floor(k/6)*210;
 if(mb('name').value!==studio.library.matches[k%12].name)throw Error('Wrong model');
 ctx.drawImage(mb('view'),x,y,198,154);
 ctx.fillText(mb('name').value,x+10,y+175);
 ctx.fillText(studio.def.nodes.length+' parts',x+10,y+193);
 }
 return sheet.toDataURL();
 });
 fs.mkdirSync('artifacts',{recursive:true});fs.writeFileSync('artifacts/stock.png',Buffer.from(image.split(',')[1],'base64'));
 assert.deepEqual(errors,[]);
 console.log('24 stock previews rendered through model builder');
 }finally{await browser.close()}
})().catch(e=>{console.error(e);process.exitCode=1});