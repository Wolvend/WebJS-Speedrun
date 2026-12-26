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
    const loft={id:'pair',seed:5,density:.8,room:'auto'};
    const estimate=data(await rpc('maker_inspect',{loft}));
    assert.equal(estimate.repeat_facades,0);
    assert.equal(data(await rpc('maker_inspect',{loft:{...loft,variety:1}})).repeat_facades,19);
    assert.ok(data(await rpc('maker_edit',{base_revision:0,dry_run:true,ops:[
      {op:'generate',id:'valley',layout:'mountain',origin:[0,0,0],seed:42,cells:32,spacing:16,relief:32,rockiness:0.05,density:0.1,profile:'glacial',greenery:0.1},
      {op:'transit',id:'line',terrain:'valley-ground',density:0.85}
    ]})).instances>500);
    const basin={id:'line',seed:42,density:0.85};
    const basinPlan=data(await rpc('maker_inspect',{basin}));
    assert.equal(basinPlan.stations.length,2);
    const coastPlan=data(await rpc('maker_inspect',{basin:{...basin,ocean:true}}));
    assert.ok(coastPlan.site_checks.every(s=>s.min_depth_m>=5));
    const {cut,deposited,exported}=coastPlan.rivers.sediment_m3;
    assert.ok(cut>0&&Math.abs(cut-deposited-exported)<cut*1e-8);
    assert.ok(coastPlan.rivers.mouths>0&&coastPlan.rivers.confluences>0);
    console.log(coastPlan);
    const arid=data(await rpc('maker_inspect',{basin:{...basin,ocean:true,rain:0,rays:0,far:false}}));
    assert.equal(arid.rivers.metres,0);
    const coastTimes=[[],[]];
    for(let i=0;i<6;i++)for(const rays of i%2?[0,6]:[6,0]){
      const start=performance.now();
      const check=data(await rpc('maker_inspect',{basin:{...basin,ocean:true,rays}}));
      if(i)coastTimes[+!!rays].push(performance.now()-start);
      assert.deepEqual(check.rivers,coastPlan.rivers);
    }
    console.log('Coast median inspect ms, rays 0 and 6',coastTimes.map(t=>t.sort((a,b)=>a-b)[2]));
    const startOcean=performance.now();
    const ocean=data(await rpc('maker_edit',{base_revision:0,dry_run:true,ops:[{op:'basin',...basin,ocean:true}]}));
    console.log("Coast",ocean.instances,"instances, dry run ms",performance.now()-startOcean);
    const startBasin=performance.now();
    const sceneBasin=data(await rpc('maker_edit',{base_revision:0,dry_run:true,ops:[{op:'basin',...basin}]}));
    console.log('Basin',basinPlan,sceneBasin.instances,'instances, dry run ms',performance.now()-startBasin);
    assert.ok(sceneBasin.instances>1000);
    const dry=op=>rpc('maker_edit',{base_revision:0,dry_run:true,ops:[op]});
    assert.equal((await dry({op:'loft',...loft,max_parts:estimate.parts-1})).isError,true);
    assert.equal(data(await dry({op:'loft',...loft,economy:true})).instances,estimate.economy_parts);
    const scene=data(await rpc('maker_inspect',{compose:{id:'valley',seed:42,text:'a lake between 2 cities'}}));
    assert.deepEqual(scene.between,['city','lake','city']);
    assert.ok(data(await dry(scene)).instances>0);
    const samples=[[],[]];
    for(let i=0;i<23;i++){
      for(const j of [i%2,1-i%2]){
        const start=performance.now();
        const reply=await dry(j?{op:'loft',...loft,max_parts:estimate.parts}:{op:'skyline',style:'ribbon',...loft});
        if(i>=2)samples[j].push(performance.now()-start);
        assert.equal(data(reply).instances,j?estimate.parts:2214);
      }
    }
    console.log('Loft',estimate,'median MCP dry runs in ms (ribbon,loft)',samples.map(a=>a.sort((a,b)=>a-b)[10]));
    for(const kind of ['hotel','office','apartment','mixed','retail']){
      for(const [bays,floors] of [[3,2],[16,24]]){
        const check=await dry({op:'scheme',id:'sizecheck',kind,bays,floors,prop_density:1,seed:42});
        assert.equal(check.isError,false,kind+' '+bays+'x'+floors+JSON.stringify(check).slice(0,160));
      }
    }
    const book=data(await rpc('maker_catalog',{architecture:true,query:''}));
    assert.equal(book.combinations,432);
    const cheap=data(await rpc('maker_catalog',{architecture:true,query:'modern',max_parts:6}));
    assert.ok(cheap.items.length && cheap.items.every(x=>x[2]<=6));
    const propsKit={id:'market',text:'medieval stall 2 barrels well modern desk chair scifi terminal generator'};
    const propsCost=data(await rpc('maker_inspect',{kit:propsKit}));
    assert.equal(propsCost.modules,8);
    assert.equal(propsCost.definitions,7);
    assert.equal((await dry({op:'kit',...propsKit})).isError,false);
    const kitPlan={id:'street',text:'medieval window door window / 3 windows / 3 roofs'};
    const cost=data(await rpc('maker_inspect',{kit:kitPlan}));
    assert.equal(cost.modules,9);assert.equal(cost.definitions,3);
    assert.equal((await dry({op:'kit',...kitPlan,max_parts:cost.parts})).isError,false);
    assert.equal((await dry({op:'kit',...kitPlan,max_parts:cost.parts-1})).isError,true);
    const forge={id:'study',text:'ring 8 columns at 0 1 0 size .2 2 .2 radius 2 stone'};
    assert.equal(data(await rpc('maker_inspect',{forge})).parts,8);
    const times=[];
    for(let i=0;i<31;i++){
      const start=performance.now();
      const preview=data(await rpc('maker_inspect',{forge:{...forge,text:'creepy sci-fi pod'}}));
      times.push(performance.now()-start);
      assert.ok(preview.parts>30);
    }
    console.log('Median pod MCP preview ms',times.sort((a,b)=>a-b)[15]);
    const forged=await rpc('maker_edit',{base_revision:0,dry_run:true,ops:[{op:'forge',...forge},{op:'forge',id:'study',replace:true,text:'ancient shrine'}]});
    assert.equal(forged.isError,false,JSON.stringify(forged).slice(0,200));
    assert.equal((await dry({op:'forge',id:'bad',text:'run shell'})).isError,true);
    const scheme={id:'hotel',kind:'hotel',floors:4,bays:5,seed:42,spiral:true};
    const apartment={...scheme,kind:'apartment',floors:3};
    assert.equal(data(await rpc('maker_inspect',{scheme:{...apartment,balconies:1,finish:'brick'}})).balcony_count,8);
    assert.equal(data(await rpc('maker_inspect',{scheme:{...apartment,balconies:0}})).balcony_count,0);
    const apartmentSchedule=data(await rpc('maker_inspect',{scheme:apartment}));
    assert.equal(apartmentSchedule.suites.length,4);
    const dual=data(await rpc('maker_inspect',{scheme:{...apartment,sides:2,hall_density:1}}));
    assert.equal(dual.suites.length,8);
    assert.equal(dual.rear_floors_bottom_up[1][0],'private');
    assert.equal(dual.suites[4].entry,1);
    assert.equal(dual.suites[4].bedroom,0);
    assert.equal(data(await rpc('maker_inspect',{scheme})).sides,2);
    assert.deepEqual(apartmentSchedule.floors_bottom_up[1],['lounge','private','lounge','private','utility']);
    for(const opts of [{bend:12},{bend:-30,corner:2}]){
      const bent=await dry({op:'scheme',...apartment,sides:2,...opts});
      assert.equal(bent.isError,false,JSON.stringify(bent).slice(0,200));
    }
    assert.equal((await dry({op:'scheme',...apartment,bend:40})).isError,true);
    const suiteBuild=await rpc('maker_edit',{base_revision:0,dry_run:true,ops:[{op:'scheme',...apartment}]});
    assert.equal(suiteBuild.isError,false,JSON.stringify(suiteBuild).slice(0,180));
    const strip={id:'balcony',piece:'balcony',finish:'brick',count:12,width:5};
    const wild=data(await rpc('maker_inspect',{scheme:{...apartment,window:'wildcard',balconies:0}}));
    assert.ok(Object.keys(wild.window_counts).length>=2);
    assert.equal((await dry({op:'facade_kit',id:'arches',piece:'arch',count:4})).isError,false);
    const rounded={id:'curve',piece:'round_glass',radius:3,sweep:90};
    assert.equal(data(await rpc('maker_inspect',{facade_kit:rounded})).anchors.segments,8);
    assert.equal((await dry({op:'facade_kit',...rounded})).isError,false);
    assert.equal((await dry({op:'scheme',...apartment,prop_density:1})).isError,false);
    assert.equal((await dry({op:'scheme',...apartment,prop_density:-1})).isError,true);
    const wedge={piece:'corner_glass',id:'wedge',width:9,depth:4,tip:0.25};
    const planTip=data(await rpc('maker_inspect',{facade_kit:wedge}));
    assert.equal(planTip.anchors.area_m2,18);
    assert.deepEqual(planTip.anchors.local_xz[2],[-2.25,4]);
    assert.equal((await dry({op:'facade_kit',...wedge})).isError,false);
    assert.equal((await dry({op:'facade_kit',...wedge,tip:1.1})).isError,true);
    const estimateStrip=data(await rpc('maker_inspect',{facade_kit:strip}));
    assert.equal(estimateStrip.span_m,60);
    assert.equal(estimateStrip.instances,estimateStrip.parts*12);
    assert.equal((await dry({op:'facade_kit',...strip})).isError,false);
    assert.equal((await dry({op:'facade_kit',...strip,count:33})).isError,true);
    const wingSchedule=data(await rpc('maker_inspect',{scheme}));
    assert.ok(wingSchedule.gross_plate_m2>160);
    assert.equal(wingSchedule.east,'spiral');
    assert.ok(new Set(wingSchedule.room_clear_m2).size>1);
    assert.equal(wingSchedule.floors_bottom_up.length,4);
    const lift=await rpc('maker_edit',{base_revision:0,dry_run:true,ops:[{op:'scheme',...scheme},{op:'lift',id:'hotel',floor:2}]});
    assert.equal(lift.isError,false,JSON.stringify(lift).slice(0,250));
    const plan={op:'build',id:'shop',plan:'SES/WBW/RTR',yaw:37,seed:1};
    const blocks=await rpc('maker_edit',{base_revision:0,dry_run:true,view:'iso',ops:[plan,
      {op:'build',target:'shop-0-2',face:'right',piece:'bay-entry',count:2,id:'wing'},
      {op:'furnish',id:'shop-1-1',room:'office',seed:7}]});
    assert.equal(data(blocks).changed_count,11);
    assert.equal(blocks.content[1].type,'image');
    assert.equal((await rpc('maker_edit',{base_revision:0,ops:[plan,{op:'build',target:'shop-0-0',face:'top',id:'occupied'}]})).isError,true);
    assert.equal(data(await rpc('maker_inspect',{})).revision,0);
    for(const layout of ['village','forest','fringe','wildcard','mountain','city','megacity','scatter']){
      const reply=await rpc('maker_edit',{base_revision:0,dry_run:true,view:'iso',ops:[{op:'generate',layout,id:'region',origin:[0,0,0],seed:93,cells:5,relief:7}]});
      assert.equal(reply.isError,false,JSON.stringify(reply.content[0]).slice(0,250));
      assert.equal(reply.content[1].type,'image');
    }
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
    assert.equal(JSON.parse(await fs.readFile(project,'utf8')).objects['bench-a'].prefab,'bench');
    const layout=[
      {op:'duplicate',id:'bench-a',new_id:'bench-b',offset:[4,0,0]},
      {op:'transform',ids:['bench-a','bench-b'],yaw:90,scale:2,offset:[0,1,0]},
      {op:'remember',id:'pair',name:'Bench pair',ids:['bench-a','bench-b']},
      {op:'stamp',assembly:'pair',id:'park',position:[10,0,0],count:[3,2],spacing:[5,12]}
    ];
    const draft=await rpc('maker_edit',{base_revision:1,dry_run:true,view:'top',ops:layout});
    checkImage(draft);
    assert.equal(data(draft).changed_count,14);
    assert.equal(data(await rpc('maker_inspect',{})).revision,1);
    const saved=data(await rpc('maker_edit',{base_revision:1,ops:layout}));
    assert.equal(saved.changed_count,14);
    const pairView=await rpc('maker_preview',{view:'iso',revision:2,ids:['bench-a','bench-b']});
    checkImage(pairView);
    assert.equal(data(pairView).selected_count,2);
    const benches=data(await rpc('maker_inspect',{query:'bench-'})).objects;
    assert.equal(benches[0].position[2],4);
    assert.equal(benches[1].position[2],-4);
    assert.equal(benches[0].scale,2);
    const group=data(await rpc('maker_edit',{base_revision:2,ops:[{op:'transform',prefix:'park',offset:[0,2,0]}]}));
    assert.equal(group.changed_count,12);
    for(const ids of [['bench-a','missing'],['bench-a','bench-a'],[]]){
      assert.equal((await rpc('maker_edit',{base_revision:3,ops:[{op:'transform',ids,offset:[0,1,0]}]})).isError,true);
    }
    assert.equal(data(await rpc('maker_inspect',{})).revision,3);
    assert.equal(data(await rpc('maker_history',{base_revision:3,action:'undo'})).changed_count,12);
    const kits=await rpc('maker_catalog',{kits:true,query:'market',sheet:true});
    checkImage(kits);
    assert.equal(data(kits).matches[0].id,'kit:tide-market');
    if(process.argv.includes('--benchmark')){
      const ops=[{op:'clear'},{op:'stamp',id:'court',assembly:'kit:lantern-court',
        position:[0,0,0],count:[5,4],spacing:[11,10]}];
      let revision=4;
      for(const dry_run of [true,false]){
        const times=[];
        let preview;
        for(let i=0;i<21;i++){
          const start=performance.now();
          const reply=await rpc('maker_edit',{base_revision:revision,dry_run,view:'iso',ops});
          times.push(performance.now()-start);
          checkImage(reply);
          preview=data(reply);
          assert.equal(preview.changed_count,100);
          if(!dry_run){
            revision=data(await rpc('maker_history',{base_revision:preview.revision,action:'undo'})).revision;
          }
        }
        times.sort((a,b)=>a-b);
        console.log({dry_run,runs:times.length,medianMs:times[10],p95Ms:times[19],jpegBytes:preview.jpeg_bytes});
      }
    }
    if(process.argv.includes('--models')){
      const commit=async input=>{
        const res=await rpc('maker_edit',input);
        assert(!res.isError,res.content[0].text);return data(res);
      };
      const definition={version:1,nodes:[
        {id:'base',shape:'box',size:[2,2,2],color:'#665544'},
        {id:'arm',parent:'base',shape:'box',socket:[0,1,0],pivot:[-1,0,0],size:[2,.3,.3],color:'#ffaa22'},
        {id:'tip',parent:'arm',shape:'sphere',socket:[1,0,0],size:[.4,.4,.4],color:'#445566',detail:2}
      ]};
      const root={id:'m',prefab:'rig',position:[0,0,0]};
      let base_revision=data(await rpc('maker_inspect',{})).revision;
      for(const help of ['model','edit','world'])assert(data(await rpc('maker_inspect',{help})).syntax);
      const init=[{op:'define_model',id:'rig',definition}];
      const pattern={op:'pattern',object:root,count:[10,10],spacing:[5,5]};
      const adds=Array.from({length:100},(_,i)=>({op:'add',object:{...root,id:'m-'+i%10+'-'+Math.floor(i/10),position:[(i%10)*5,0,Math.floor(i/10)*5]}}));
      const batch={base_revision,ops:[...init,pattern]},explicit={base_revision,ops:[...init,...adds]};
      const compact=await rpc('maker_edit',{...batch,dry_run:true,view:'iso'});
      const full=await rpc('maker_edit',{...explicit,dry_run:true,view:'iso'});
      assert.equal(data(compact).changed_count,100);assert(checkImage(compact).equals(checkImage(full)));
      const response=await commit(batch);
      base_revision=response.revision;
      assert.equal(data(await rpc('maker_inspect',{model:'rig'})).definition.nodes.length,3);
      assert.equal(data(await rpc('maker_inspect',{model:'rig',part:'arm'})).part.parent,'base');
      assert.deepEqual(data(await rpc('maker_inspect',{model:'rig',part:'*'})).parts,['base','arm','tip']);
      await commit({base_revision,dry_run:true,ops:[{op:'derive_model',id:'long',source:'rig',patches:{arm:{size:[4,.3,.3]}}},{op:'derive_model',id:'seat',source:'bench'}]});
      const patch={op:'edit_part',model:'rig',part:'arm',patch:{rotation:[0,0,30]}};
      const cases={pattern:batch,adds:explicit,family:{base_revision,ops:[patch]},perInstance:{base_revision,ops:adds.map(a=>({...patch,instance:a.object.id}))}};
      if(process.env.MAKER_TOKEN_SAMPLE)await fs.writeFile(process.env.MAKER_TOKEN_SAMPLE,JSON.stringify(cases));
      const times=[];
      for(let i=0;i<32;i++){
        patch.patch.rotation[2]=i+1;
        const t=performance.now();
        const reply=await commit({base_revision,ops:[patch]});
        if(i>=2)times.push(performance.now()-t);
        assert.equal(reply.changed_count,100);base_revision=reply.revision;
      }
      times.sort((a,b)=>a-b);
      console.log('100-linked-model family edit, warm MCP round trip incl save, 30 samples, ms', {p50:times[14],p95:times[28]});
      const single=await commit({base_revision,ops:[{...patch,instance:'m-0-0',patch:{color:'#123456'}}]});
      assert.equal(single.changed_count,1);
      assert.equal((await rpc('maker_edit',{base_revision,ops:[patch]})).isError,true);
      assert.equal((await rpc('maker_edit',{base_revision:single.revision,ops:[{...patch,patch:{script:'invalid'}}]})).isError,true);
    }
    if(process.argv.includes('--timeline')){
      const base_revision=data(await rpc('maker_inspect',{})).revision;
      const ops=[{op:'add',object:{id:'actor',prefab:'bench',position:[0,0,0]}},
        {op:'timeline',frames:120,tracks:{actor:{keys:[[0,[0,0,0]],[119,[119,0,0]]]}}}];
      const {revision}=data(await rpc('maker_edit',{base_revision,ops}));
      assert.equal(revision,base_revision+1);
      assert.deepEqual(data(await rpc('maker_inspect',{track:'actor',revision,frame:60})).pose,[60,0,0]);
      assert.equal((await rpc('maker_inspect',{track:'actor',revision:base_revision})).isError,true);
      const {evidence}=data(await rpc('maker_inspect',{track:'actor',revision,cut:true}));
      assert.equal(evidence.length,3);
      assert.deepEqual(evidence[0].dependencies,evidence.slice(1).map(e=>e.key));
      await fs.mkdir('artifacts',{recursive:true});
      await fs.writeFile('artifacts/timeline-evidence.json',JSON.stringify(evidence));
    }
    const choices=async()=>data(await rpc('maker_inspect',{choices:{id:'demo',seed:42}}));
    const baseline=await choices();
    const vote=await rpc('maker_edit',{base_revision:baseline.revision,ops:[{op:'prefer',seed:42,winner:1,loser:0}]});
    assert.equal(vote.isError,false);
    const learned=await choices();
    console.log('Same seed ranks',baseline.choices.map(x=>x.index),learned.choices.map(x=>x.index));
    assert.equal(learned.votes,1);
    assert.notEqual(learned.choices[0].index,0);
    await rpc('maker_history',{base_revision:learned.revision,action:'undo'});
    assert.equal((await choices()).votes,0);
    const towers=async()=>data(await rpc('maker_inspect',{choices:{id:'study',origin:[200,0,0],architecture:true,seed:42}}));
    const initial=await towers();
    assert.equal(initial.choices.length,3);
    const towerPick=initial.choices[0];
    const preview=await rpc('maker_edit',{base_revision:initial.revision,dry_run:true,ops:[towerPick.op]});
    const standalone=await rpc('maker_edit',{base_revision:initial.revision,dry_run:true,ops:[{op:'clear'},towerPick.op]});
    assert.equal(data(standalone).instances,towerPick.parts);
    assert.ok(data(preview).instances>=towerPick.parts);
    await rpc('maker_edit',{base_revision:initial.revision,ops:[{op:'prefer_tower',seed:42,winner:1,loser:0}]});
    const ranked=await towers();
    assert.equal(ranked.votes,1);
    assert.equal((await choices()).votes,0);
    assert.notEqual(ranked.choices[0].index,0);
    const built=data(await rpc('maker_edit',{base_revision:ranked.revision,ops:[towerPick.op]}));
    const routes=async()=>data(await rpc('maker_inspect',{circulation:'study-0-0'}));
    assert.equal((await routes()).edges_m.length,2);
    const patch={op:'edit_part',model:'study-0-0',part:'west-front',patch:{offset:[-2.7,1.74,0],size:[.14,2.8,6]}};
    const moved=await rpc('maker_edit',{base_revision:built.revision,ops:[patch]});
    assert.equal(moved.isError,false);
    assert.deepEqual((await routes()).rooms.map(r=>r.reachable),[false,true]);
    const restored=data(await rpc('maker_history',{base_revision:data(moved).revision,action:'undo'}));
    const west=(await routes()).rooms[0];
    assert.equal(west.reachable,true);
    const obstruction={...patch,part:'west-'+west.use,patch:{offset:[-2.7,.75,0],size:[.6,.8,2.6]}};
    const occupied=await rpc('maker_edit',{base_revision:restored.revision,ops:[obstruction]});
    assert.equal(occupied.isError,false);
    assert.deepEqual((await routes()).rooms.map(r=>r.reachable),[false,true]);
    const access=async()=>data(await rpc('maker_inspect',{routes:'study-0'}));
    const obstructed=await access();
    assert.equal(obstructed.reachable,obstructed.rooms-1);
    await rpc('maker_history',{base_revision:obstructed.revision,action:'undo'});
    const open=await access();
    assert.equal(open.rooms,open.reachable);
    const tread={op:'edit_part',model:'study-stair',instance:'study-0-0-core',part:'p7',patch:{offset:[7,2,0]}};
    const shift=await rpc('maker_edit',{base_revision:open.revision,ops:[tread]});
    assert.equal(shift.isError,false);
    const broken=await access();
    assert.equal(broken.reachable,2);
    assert.equal(broken.first_break,'study-0-0-core');
    await rpc('maker_history',{base_revision:broken.revision,action:'undo'});
    const fixed=await access();
    assert.equal(fixed.reachable,open.rooms);
    assert.equal(fixed.samples,6*145);
    const overhead={op:'add',object:{id:'beam',prefab:'wall-panel',position:[201.03,3.2,0]}};
    const missing={...patch,part:'p1',patch:{offset:[5,.29,1.07]}};
    let revisionAfterProbe=fixed.revision;
    for(const [op,reason] of [[overhead,'clearance'],[missing,'unsupported']]){
      const changed=await rpc('maker_edit',{base_revision:revisionAfterProbe,ops:[op]});
      assert.equal(changed.isError,false);
      const problem=await access();
      console.log('Walker',problem.obstruction);
      assert.ok(problem.obstruction.startsWith(reason));
      assert.equal(problem.reachable,2);
      await rpc('maker_history',{base_revision:problem.revision,action:'undo'});
      const recovered=await access();
      assert.equal(recovered.reachable,open.rooms);
      revisionAfterProbe=recovered.revision;
    }
    const arranged=await rpc('maker_edit',{base_revision:revisionAfterProbe,ops:[{op:'arrange',id:'study-0-0',seed:42}]});
    assert.equal(arranged.isError,false,JSON.stringify(arranged).slice(0,300));
    const refit=await access();
    assert.equal(refit.reachable,open.rooms);
    await rpc('maker_history',{base_revision:refit.revision,action:'undo'});
    revisionAfterProbe=(await access()).revision;
    const roomsVote=await rpc('maker_edit',{base_revision:revisionAfterProbe,ops:[{op:'prefer_rooms',winner:43,loser:42}]});
    assert.equal(roomsVote.isError,false);
    const trained=await towers();
    assert.equal(trained.room_votes,1);
    assert.equal(trained.votes,1);
    assert.equal(trained.choices[2].op.room_seed,42);
    const guess=async spec=>data(await rpc('maker_inspect',{scheme:spec}));
    assert.ok((await guess(apartment)).front_props.every(x=>Math.abs(x-.55)<.001));
    const propsVote=await rpc('maker_edit',{base_revision:(await access()).revision,ops:[{op:'prefer_props',winner:1,loser:0,area:24}]});
    assert.equal(propsVote.isError,false);
    assert.ok((await guess(scheme)).front_props.every(x=>x>.55));
    assert.ok((await guess({...scheme,prop_density:0})).rear_props.every(x=>x===0));
    const resetProps=await rpc('maker_edit',{base_revision:(await access()).revision,ops:[{op:'reset_prop_taste'}]});
    assert.equal(resetProps.isError,false);
    assert.ok((await guess(scheme)).rear_props.every(x=>Math.abs(x-.55)<.001));
    console.log('Stair test',open.rooms,broken.reachable,fixed.reachable);
    console.log('Native virtual MCP passed: five tools; blocked shell, URL and path; shared browser revision; foreign origin rejected.');
  }finally{
    clearTimeout(timeout);
    child.stdin.end();
    if(child.exitCode===null&&child.signalCode===null)await once(child,'exit');
  }
}
run().catch(e=>{console.error(e);process.exitCode=1;});
