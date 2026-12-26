//! Stdio tools over the one scene owned by this Maker process.
use super::*;
use std::io::{BufRead, BufReader};
use std::sync::{Arc, Mutex};

const MAX_LINE: u64 = 1_000_000;
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Find {
    #[serde(default)] query: String,
    limit: Option<usize>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct HistoryRequest { base_revision:u64, action:HistoryAction }
#[derive(Deserialize)]
#[serde(rename_all="snake_case")]
enum HistoryAction { Undo, Redo }
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Preview { ids:Option<Vec<String>>, id:Option<String>, revision:Option<u64>, view:Option<vision::View>, since:Option<u64>, #[serde(default)] lighting:bool }
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ToolCall { name:String, #[serde(default="empty")] arguments:Value }
fn empty()->Value {json!({})}
fn schema(properties:Value,required:&[&str])->Value {
    json!({"type":"object","additionalProperties":false,"properties":properties,"required":required})
}

fn tools()->Value{
    let query=json!({"architecture":{"type":"boolean","description":"List style and module names. With query return [style,piece,parts] at seed zero."},"max_parts":{"type":"integer","minimum":1},"info":{"type":"boolean"},"stock":{"type":"boolean","description":"[key,min parts,max parts]. info=true for groups. import_model {key,id,detail?:0..4,paint?:{group:#rrggbb},scale?}. cost lists parts per detail."},"offset":{"type":"integer","minimum":0},"saved":{"type":"boolean","description":"Local library. Use import_model {key,id} before add."},"kits":{"type":"boolean","description":"Search built-in district kits. Pass returned kit: ID as stamp assembly."},"sheet":{"type":"boolean","description":"Show up to five models left to right in match order."},"query":{"type":"string","maxLength":240},"limit":{"type":"integer","minimum":1,"maximum":24}});
    let inspect=json!({"basin":{"type":"object","description":"Preview mountain lake rail cities {id,seed?,density?,relief?,lake?,forest?,balance?,ocean?:bool,peaks?,spacing?,catchment?:40..3000 cells,rain?:0..3,erodibility?:0..2,rays?:0..16,far?:bool,waves?:0..2}. Edit with op basin."},"transit":{"type":"object","description":"Preview rail {id,terrain,density:0..1} then edit with op transit."},"kit":{"type":"object","description":"Preview modular plan cost."},"forge":{"type":"object","description":"Check forge {id,text,scale?,position?,yaw?} geometry and cost."},"routes":{"type":"string","description":"Check both rooms on each level against a tower entrance. Use tower ID like study-0."},"circulation":{"type":"string","description":"Fitted loft floor ID. Room functions and horizontal paths to stair approach."},"choices":{"type":"object","description":"Rank lake maps or towers. Supply id, seed, origin? and either architecture:true or lake text."},"compose":{"type":"object","description":"Normalize a spatial request into an editable compose operation."},"facade_kit":{"type":"object","description":"Preview facade_kit cost and dimensions."},"scheme":{"type":"object","description":"Preview scheme {id,kind,bays,floors,seed?,position?,yaw?} with lift and stairs."},"loft":{"type":"object","description":"Read-only cost and repetition plan. Supply loft fields without op."},"track":{"type":"string","maxLength":64},"frame":{"type":"integer","minimum":0},"cut":{"type":"boolean"},"revision":{"type":"integer","minimum":0},"part":{"type":"string","maxLength":64},"help":{"enum":["edit","model","world","timeline","build"]},"model":{"type":"string","maxLength":64},"query":{"type":"string","maxLength":240},"limit":{"type":"integer","minimum":1,"maximum":48}});
    json!({"tools":[
        {"name":"maker_catalog","description":"Find a compact shortlist of prefabs and assemblies in this virtual scene.","inputSchema":schema(query,&[])},
        {"name":"maker_inspect","description":"Read a bounded object list, or use model to fetch its definition (* lists project model IDs). Add part for a single node or part=* for IDs only.","inputSchema":schema(inspect,&[])},
        {"name":"maker_edit","description":"Atomic scene ops. Set dry_run to preview, view for image. add, set, pattern, transform, stamp, kit, forge, define_model, derive_model, edit_part, model_level, generate and more. Request maker_inspect help=edit, build, model, timeline or world for syntax.","inputSchema":schema(json!({"lighting":{"type":"boolean","description":"Optional depth-based contact shading. Defaults off."},"view":{"enum":["iso","top","front"]},"dry_run":{"type":"boolean"},"base_revision":{"type":"integer","minimum":0},"ops":{"type":"array","minItems":1,"maxItems":256,"items":{"type":"object"}}}),&["base_revision","ops"])},
        {"name":"maker_history","description":"Undo or redo a revision in this virtual scene.","inputSchema":schema(json!({"base_revision":{"type":"integer","minimum":0},"action":{"enum":["undo","redo"],"type":"string"}}),&["base_revision","action"])},
        {"name":"maker_preview","description":"Set view to iso, front or top for a 320x208 construction image. Use id for one object or ids for a group. Set since only for identical framing to skip unchanged revisions.","inputSchema":schema(json!({"lighting":{"type":"boolean","description":"Optional depth-based contact shading. Defaults off."},"view":{"enum":["iso","front","top"]},"since":{"type":"integer","minimum":0},"ids":{"type":"array","items":{"type":"string"},"minItems":1,"maxItems":256,"description":"Distinct object IDs"},"id":{"type":"string","maxLength":64},"revision":{"type":"integer","minimum":0}}),&[])}
    ]})
}
fn compact(r:&Value)->Value{
    let changed=r["diff"]["objects"].as_object();
    let removed=r["diff"]["removed"].as_array();
    json!({"revision":r["revision"],"stats":r["stats"],"undo":r["undo"],"redo":r["redo"],
        "changed_count":changed.map_or(0,|m|m.len()),"removed_count":removed.map_or(0,|a|a.len()),
        "changed_ids":changed.into_iter().flat_map(|m|m.keys()).take(8).collect::<Vec<_>>(),
        "dirty_batches":r["diff"]["batches"].as_object().map_or(0,|m|m.len()),"commit_ms":r["commit_ms"]})
}
fn parse<T:for<'a>Deserialize<'a>>(v:Value)->Result<T>{
    serde_json::from_value(v).map_err(|e|e.to_string())
}
fn take_option<T:for<'a>Deserialize<'a>>(args:&mut Value,key:&str)->Result<Option<T>> {
    args.as_object_mut().and_then(|map|map.remove(key)).map(parse).transpose()
}
fn find_args(args:Value)->Result<Find>{
    let a:Find=parse(args)?;
    if a.query.chars().count()>240{return Err("Use a short query.".into());}
    Ok(a)
}
fn expire_delta(state:&mut State, previous:u64, result:&Value)->Result<()>{
    state.last_delta=Some((previous,serde_json::to_vec(result).map_err(|e|e.to_string())?));
    Ok(())
}
fn dispatch(call:ToolCall,s:&mut State,host:&str)->Result<Value> {
    match call.name.as_str(){
        "maker_catalog"=>{
            let mut args=call.arguments;
            if take_option::<bool>(&mut args,"architecture")?.unwrap_or(false){
                let offset=take_option::<usize>(&mut args,"offset")?.unwrap_or(0);
                let max=take_option::<usize>(&mut args,"max_parts")?.unwrap_or(32);
                let a=find_args(args)?;
                return kit::catalog(&a.query,a.limit.unwrap_or(8).clamp(1,24),offset,max)
            }
            let info=take_option::<bool>(&mut args,"info")?.unwrap_or(false);
            let stock=take_option::<bool>(&mut args,"stock")?.unwrap_or(false);
            let offset=take_option::<usize>(&mut args,"offset")?.unwrap_or(0);
            let saved=take_option::<bool>(&mut args,"saved")?.unwrap_or(false);
            let kits=take_option::<bool>(&mut args,"kits")?.unwrap_or(false);
            let sheet=take_option::<bool>(&mut args,"sheet")?.unwrap_or(false);
            let a=find_args(args)?;
            let limit=a.limit.unwrap_or(5).clamp(1,if sheet {5}else{24});
            if stock{
                if saved||kits||sheet{return Err("Use stock alone with query, offset and limit".into())}
                let mut result=s.assets()?.stock(&a.query,limit,offset,info)?;
                result["revision"]=json!(s.project.revision);
                return Ok(result)
            }
            if info||offset!=0{return Err("Offset requires stock".into())}
            if saved{
                if kits||sheet{return Err("Use saved alone with query and limit".into())}
                let mut result=s.assets()?.search(&a.query,limit)?;
                result["revision"]=json!(s.project.revision);
                return Ok(result)
            }
            let data=if kits {library::search_kits(&a.query,limit)}else{library::search(&s.project,&a.query,limit)};
            if sheet {vision::sheet(&s.project,data)}else{Ok(data)}
        }
        "maker_inspect"=>{
            let mut args=call.arguments;
            if let Some(q)=take_option::<basin::Request>(&mut args,"basin")?{
                if args!=json!({}){return Err("Use basin alone".into())}
                return q.build(&mut s.project.clone())
            }
            if let Some(q)=take_option::<transit::Request>(&mut args,"transit")?{
                if args!=json!({}){return Err("Use transit alone".into())}
                return q.preview(&s.project)
            }
            if let Some(q)=take_option::<kit::Plan>(&mut args,"kit")?{
                if args!=json!({}){return Err("Use kit alone".into())}
                return q.preview()
            }
            if let Some(mut q)=take_option::<forge::Recipe>(&mut args,"forge")?{
                if args!=json!({}){return Err("Use forge alone".into())}
                return q.preview(&s.project)
            }
            if let Some(q)=take_option::<scheme::elevation::Kit>(&mut args,"facade_kit")?{
                if args!=json!({}){return Err("Use facade_kit alone".into())}
                return q.inspect()
            }
            if let Some(q)=take_option::<scheme::Scheme>(&mut args,"scheme")?{
                if args!=json!({}){return Err("Use scheme alone".into())}
                return q.preview(&s.project.prop_taste)
            }
            if let Some(id)=take_option::<String>(&mut args,"routes")?{
                if args!=json!({}){return Err("Use routes alone".into())}
                return circulation::routes(&s.project,&id);
            }
            if let Some(id)=take_option::<String>(&mut args,"circulation")?{
                if args!=json!({}){return Err("Use circulation alone".into())}
                return circulation::inspect(&s.project,&id,false);
            }
            if let Some(q)=take_option::<rank::Query>(&mut args,"choices")?{
                if args!=json!({}){return Err("Use choices alone".into())}
                return rank::choices(&s.project,q,false);
            }
            if let Some(r)=take_option::<spatial::Request>(&mut args,"compose")?{
                if args!=json!({}){return Err("Use compose alone".into())}
                return spatial::inspect(r);
            }
            if let Some(r)=take_option::<loft::Recipe>(&mut args,"loft")?{
                if args!=json!({}){return Err("Use loft alone".into())}
                return loft::inspect(r);
            }
            let track=take_option::<String>(&mut args,"track")?;
            let frame=take_option::<u32>(&mut args,"frame")?;
            let cut=take_option::<bool>(&mut args,"cut")?.unwrap_or(false);
            if let Some(r)=take_option::<u64>(&mut args,"revision")?{s.check_revision(r)?;}
            if track.is_some()||frame.is_some()||cut{
                if !args.as_object().is_some_and(|a|a.is_empty()){return Err("Use timeline fields alone".into());}
                return motion::inspect(&s.project,track.as_deref(),frame,cut);
            }
            let help=take_option::<String>(&mut args,"help")?;
            let part=take_option::<String>(&mut args,"part")?;
            let model=take_option::<String>(&mut args,"model")?;
            let a=find_args(args)?;
            if let Some(topic)=help{
                let text=match topic.as_str(){
                    "edit"=>"Set view to iso, top or front for an inline construction image. Apply a typed revision-pinned batch to this virtual scene. Use transform {ids OR prefix,offset:[x,y,z],yaw degrees,scale factor,pivot optional; defaults to mean position}, remember {id,name,ids} up to 64, stamp {id,assembly,position,count:[nx,nz],spacing:[dx,dz],yaw,scale}, add, set (variant 0..23), remove, duplicate, pattern, snap, import_assembly or clear.",
                    "build"=>"facade_kit {id,piece:round_glass|round_slab|round_wall|round_roof|round_balcony (radius 0.75..10,sweep 15..180)|picture|bedroom|office|balcony|entry|shop|vent|stair|cornice|triangle|corner_glass|corner_wall|corner_balcony|corner_roof (corners width 1..16,depth 0.5..12,tip 0..1 along base) or a window style (inspect facade_kit for list),width?:4..7,count?:1..32,finish?:limestone|brick|graphite,seed?,position?,yaw?}. scheme {id,kind:apartment|hotel|office|retail|mixed,bays:3..16,floors:2..24,finish?:limestone|brick|graphite,window?:wildcard or window style,balconies?:0..1,bend?:signed degrees per seam (max 15, total 150),corner?:only turn after this many bays (max 35 degrees),sides?:1|2,prop_density?:0..1,hall_density?:0..1,spiral?:bool,suites?:bool (paired residential bays, default on for apartment, optional for mixed with 3+ floors),position?,yaw?,seed?} or inspect scheme first. lift {id,floor} zero-based. arrange {id:loftID-0-0,side?:west|east,seed?,density?:0..1,lifestyle?:wildcard|cinema|reader} refits furniture on a fitted floor, both sides by default. maker_inspect routes:loftID-0 for entrance access. Only after explicit user feedback, prefer_props {winner:density,loser:density,area:room_m2} or reset_prop_taste. Scheme front_props/rear_props give predictions when prop_density omitted. Explicit auto furnishing feedback only: prefer_rooms {winner:room_seed,loser:room_seed}, reset_room_taste. maker_inspect circulation:loftID-0-0 checks rooms to stair approach on one fitted floor. maker_inspect choices:{id,seed,architecture:true,origin?} for ranked towers. With user feedback only, prefer_tower {seed:batch seed,winner:index,loser:index} or reset_tower_taste. loft {id,seed,density:0..1,profile?:[0,8] rectangle 0 to ellipse 8,twist?:degrees ±180,core?:bool,plant_seed?,facade_seed?,room_seed?,variety?:1..32,max_parts?,economy?:bool,position?,yaw?,room?}. maker_inspect {loft:{same fields}} predicts cost and repeated facades. skyline {id,seed,density:0..1,style?:wildcard|terraces|gables|courtyard|spire|ribbon,room?,position?,yaw?}. build {id,target,piece?,face?:left|right|front|back|top|bottom,count?:1..256,gap?:meters,turn?:0..3}. Omit piece to copy target, or name prefab/family. Inherits yaw and scale, sides align bases. IDs id or id-0,... . To start use position and yaw instead of target. Or build {id,plan:SES/WBW/RTR,position?,yaw?} bottom first, / separates floors, IDs id-floor-column from zero. E entry S store W window B balcony G glass L louver T terrace R roof. Piece IDs bay-entry etc. Build accepts room and seed. stairs:true adds a right stair core to multi-story fitted plans. furnish {id,room,seed?} changes one bay. room=auto|living|bedroom|office|shop|lobby|utility|exterior.",
                    "timeline"=>motion::HELP,
                    "model"=>"kit {id,text,seed?,scale?,position?,yaw?,max_parts?} e.g. medieval window door window / 3 windows / 3 roofs. 4x3.2 grid, floors bottom up. maker_catalog architecture:true lists styles and pieces. forge {id,text,scale?,position?,yaw?,replace?} creates model forge-ID and object ID. Shortcuts: ancient shrine, medieval gate, modern bus stop, creepy sci-fi pod. Semicolon-separated phrases: box XYZ SIZE color [yaw]; pair box XYZ SIZE color; ring N posts XYZ SIZE radius color; row N box XYZ SIZE STEP color; beam or pipe XYZ XYZ ... thickness color. XYZ SIZE STEP are three numbers. replace edits linked geometry in place. Preview via maker_inspect forge. define_model {id,definition:{version:1,nodes:[{id,shape:box|sphere|cylinder|cone|torus,size:[x,y,z],color:#rrggbb,parent?,socket?:V,pivot?:V,offset?:V,rotation?:V,limits?:[V,V],to?:earlier node ID for auto-length Y strut,end?:V,keep_level?:bool,detail?:0..4}]}}. add_parts {model,nodes,count?,step?:V} appends a group, repeats along parent-local step (IDs a,a-1,...; internal links follow). Max 128 parts total. derive_model {id,source,patches?:{partID:patch}} forks a project model or built-in (p0,p1,...). Parents first. Socket and pivot use half extents. Use model ID as prefab with add or pattern. edit_part {model,part,instance?,patch:{size?,color?,rotation?,offset?},reset?:bool}, model_level {id,level:0..4}.",
                    "world"=>"maker_inspect choices:{id,seed,text?,origin?} returns ranked lake compose ops plus wildcard. With user feedback only, prefer {seed:batch seed,winner:index,loser:index} or reset_taste. compose {id,seed,text?:a lake between 2 cities,between?:[city,lake,village],axis?:x|z,origin?,cells?:5..12,density?:0.15..1,radius?:0.18..0.43,biome?}. Use text OR between. Ends city/megacity/village/forest. Middle lake/forest/mountain. maker_inspect compose returns normalized op. Generate with {op:generate,id,layout:village|city|megacity|forest|scatter|fringe|wildcard|mountain|river|coast|port,origin:[x,y,z],seed:uint32,color_seed?:uint32,cells:1..48,density?:0.01..1,spacing?:1..100,biome?:auto|temperate|desert|alpine|snow|volcanic,snow_line?:0..1,greenery?:0..1,river_width?:meters,roundabout_chance?:0..1,roundabouts?:off|rare|one,parking?:auto|none|retail,profile?:alpine|ridge|canyon|mesa|glacial|gorge|caldera|spires,steepness?:0..1,azimuth?:0..360,rockiness?:0..1,roughness?:0..1,main_width?:3..24,curvature?:0..1,road_style?:auto|boulevard|main_road|high_street|highway,detailed?:bool,relief?:0..250,palette?:prefab IDs,heightmap?:flat square 2..65 heights in meters}. Wildcard cycles forest, fringe, village, city, megacity with seed modulo 5. Fringe blends woodland into streets and requires at least 5 cells and no palette. Set dry_run to preview without saving.",
                    _=>return Err("Use edit, model or world".into())
                };
                return Ok(json!({"revision":s.project.revision,"syntax":text}))
            }
            if let Some(id)=model{
                if id=="*"{return Ok(json!({"revision":s.project.revision,"models":s.project.models.keys().collect::<Vec<_>>()}))}
                let def=s.project.models.get(&id).ok_or("Unknown project model")?;
                if let Some(key)=part{
                    return builder::inspect(def,&key,s.project.revision);
                }
                return Ok(json!({"revision":s.project.revision,"id":id,"definition":def}))
            }
            Ok(library::object_search(&s.project,&a.query,a.limit.unwrap_or(12).clamp(1,48)))
        }
        "maker_edit"=>{
            let mut args=call.arguments;
            let view=take_option(&mut args,"view")?;
            let lighting=take_option::<bool>(&mut args,"lighting")?.unwrap_or(false);
            let preview=take_option::<bool>(&mut args,"dry_run")?.unwrap_or(false);
            let e:Edit=parse(args)?;
            if preview {
                let next=s.prepare(e)?;
                let parts=validate_objects(&next.objects)?;
                let changed=next.objects.iter().filter(|(id,o)|s.project.objects.get(*id)!=Some(*o)).count();
                let removed=s.project.objects.keys().filter(|id|!next.objects.contains_key(*id)).count();
                let data=json!({"dry_run":true,"revision":s.project.revision,"changed_count":changed,
                    "removed_count":removed,"instances":parts,"assemblies":next.assemblies.len()});
                return match view {
                    Some(camera)=>vision::scene(&next,None,camera,lighting,data),
                    None=>Ok(data)
                };
            }
            let prior=s.project.revision;
            let r=s.edit(e)?;
            expire_delta(s,prior,&r)?;
            let mut result=compact(&r);
            if let Some(view)=view {
                match vision::scene(&s.project,None,view,lighting,result.clone()){
                    Ok(image)=>return Ok(image),
                    Err(error)=>result["preview_error"]=json!(error),
                }
            }
            Ok(result)
        }
        "maker_history"=>{
            let h:HistoryRequest=parse(call.arguments)?;
            let prior=s.project.revision;
            let direction=match h.action{HistoryAction::Undo=>-1,HistoryAction::Redo=>1};
            let r=s.history(AtRevision{base_revision:h.base_revision},direction)?;
            expire_delta(s,prior,&r)?;
            Ok(compact(&r))
        }
        "maker_preview"=>{
            let a:Preview=parse(call.arguments)?;
            if let Some(revision)=a.revision{s.check_revision(revision)?;}
            if let Some(ids)=a.ids {
                if a.id.is_some(){return Err("Choose id or ids".into());}
                let camera=a.view.ok_or("Choose a view for the selection")?;
                if a.since==Some(s.project.revision){return Ok(json!({"revision":s.project.revision,"unchanged":true}));}
                return vision::selection(&s.project,&ids,camera,a.lighting,json!({"revision":s.project.revision}));
            }
            if let Some(camera)=a.view {
                if a.id.as_ref().is_some_and(|id|!s.project.objects.contains_key(id)){return Err("Unknown object in this scene.".into());}
                if a.since==Some(s.project.revision){return Ok(json!({"revision":s.project.revision,"unchanged":true}));}
                return vision::scene(&s.project,a.id.as_deref(),camera,a.lighting,json!({"revision":s.project.revision,"id":a.id}));
            }
            let view=format!("http://{host}");
            if let Some(id)=a.id {
                let o=s.project.objects.get(&id).ok_or("Unknown object in this scene.")?;
                let (min,max)=bounds(o)?;
                return Ok(json!({"viewport":view,"revision":s.project.revision,"object":o,"bounds":{"min":min,"max":max}}));
            }
            Ok(json!({"viewport":view,"revision":s.project.revision,"stats":s.stats()}))
        }
        _=>Err("Unknown virtual scene tool.".into()),
    }
}

fn text_result(r:Result<Value>)->Value{
    match r {
        Ok(mut data)=>{
            let image=data.as_object_mut().and_then(|map|map.remove("_jpeg"));
            let mut content=vec![json!({"type":"text","text":data.to_string()})];
            if let Some(jpeg)=image{content.push(json!({"type":"image","mimeType":"image/jpeg","data":jpeg}));}
            json!({"content":content,"isError":false})
        },
        Err(error)=>json!({"content":[{"type":"text","text":error}],"isError":true}),
    }
}
fn rpc_error(id:&Value,code:i32,message:&str)->Value {
    json!({"jsonrpc":"2.0","id":id,"error":{"code":code,"message":message}})
}
pub(super) fn respond(request:Value,state:&mut State,host:&str)->Option<Value>{
    let id=request.get("id")?.clone();
    if request["jsonrpc"]!="2.0" {return Some(rpc_error(&id,-32600,"Invalid JSON-RPC request."));}
    let result=match request["method"].as_str(){
        Some("initialize")=>{
            let v=request["params"]["protocolVersion"].as_str().unwrap_or("2025-06-18");
            let version=if ["2024-11-05","2025-03-26","2025-06-18"].contains(&v){v}else{"2025-06-18"};
            json!({"protocolVersion":version,"capabilities":{"tools":{}},"serverInfo":{"name":"speedrun-maker-virtual","version":"0.2.0"}})
        }
        Some("ping")=>json!({}),
        Some("tools/list")=>tools(),
        Some("tools/call")=>{
            let args=request["params"].clone();
            text_result(parse(args).and_then(|call|dispatch(call,state,host)))
        }
        _=>return Some(rpc_error(&id,-32601,"Unsupported MCP method.")),
    };
    Some(json!({"jsonrpc":"2.0","id":id,"result":result}))
}

pub(super) fn serve(state:Arc<Mutex<State>>,host:&str)->Result<()> {
    let mut input=BufReader::new(io::stdin().lock());
    let mut out=io::stdout().lock();
    loop{
        let mut line=Vec::with_capacity(512);
        let n=input.by_ref().take(MAX_LINE+1).read_until(b'\n',&mut line).map_err(|e|e.to_string())?;
        if n==0 {return Ok(());}
        if n as u64>MAX_LINE{return Err("Virtual MCP message exceeds 1 MB.".into());}
        if line.iter().all(u8::is_ascii_whitespace) {continue;}
        let response=match serde_json::from_slice::<Value>(&line){
            Ok(v)=>respond(v,&mut *state.lock().map_err(|_|"Scene lock unavailable.")?,host),
            Err(_)=>Some(rpc_error(&Value::Null,-32700,"Invalid JSON.")),
        };
        if let Some(v)=response {
            serde_json::to_writer(&mut out,&v).map_err(|e|e.to_string())?;
            out.write_all(b"\n").and_then(|_|out.flush()).map_err(|e|e.to_string())?;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn virtual_tools_have_no_ambient_execution() {
        let file=std::env::temp_dir().join(format!("speedrun-mcp-test-{}.json",std::process::id()));
        let _=fs::remove_file(&file);
        let mut scene=State::open(file.clone(),true).unwrap();
        for (name,arguments) in [
            ("shell",json!({"command":"echo nope"})),
            ("maker_inspect",json!({"entry":"http://127.0.0.1:9"})),
            ("maker_edit",json!({"base_revision":0,"ops":[{"op":"exec","command":"echo nope"}]})),
            ("maker_preview",json!({"path":"elsewhere"})),
            ("maker_edit",json!({"base_revision":0,"ops":[{"op":"clear"}],"project":"elsewhere"}))
        ]{assert!(dispatch(ToolCall{name:name.into(),arguments}, &mut scene,"127.0.0.1:1").is_err());}
        assert_eq!(scene.project.revision,0);
        assert!(scene.project.objects.is_empty());
        let r=dispatch(ToolCall {name:"maker_edit".into(),arguments:json!({"base_revision":0,"ops":[
            {"op":"add","object":{"id":"bench-1","prefab":"bench","position":[0.,0.,0.]}}
        ]})}, &mut scene,"127.0.0.1:1").unwrap();
        assert_eq!(r["revision"],1);
        fs::remove_file(file).unwrap();
    }
}
