// Use an empty disposable project.
const {chromium}=require(process.env.WEBJS_PLAYWRIGHT||'playwright');
(async()=>{
 const b=await chromium.launch({channel:'chrome'});
 try{
 const p=await b.newPage({viewport:{width:1560,height:980}});
 p.on('pageerror',e=>console.error(e.message));
 await p.goto(process.argv[2]);
 await p.waitForFunction(()=>window.speedrunMaker?.readState().ready);
 await p.click('[data-tool=blocks]');
 await p.selectOption('#block-mode','wildcard');
 for(const [style,density,seed] of [['gables',35,9],['terraces',72,13],['courtyard',53,24],['spire',95,5],['ribbon',32,5],['ribbon',80,5]]){
 await p.selectOption('#mass',style);
 await p.fill('#block-seed',String(seed));
 await p.locator('#mass-density').evaluate((el,d)=>{el.value=d;el.dispatchEvent(new Event('input',{bubbles:true}))},density);
 await p.waitForFunction(()=>document.querySelector('#draft-status').textContent.includes('changed'),null,{timeout:4000}).catch(async e=>{throw Error(await p.textContent('#draft-status'))});
 console.log(style,await p.textContent('#draft-status'));
 await p.waitForTimeout(300);
 await p.locator('#view canvas').first().screenshot({path:'artifacts/'+style+density+'.png'});
 }
 await p.click('#commit-draft:enabled');
 await p.waitForFunction(()=>speedrunMaker.readState().revision===1,null,{timeout:5000});
 }finally{await b.close()}
})();