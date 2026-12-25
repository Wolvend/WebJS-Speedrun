use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet}, fs, hash::{DefaultHasher, Hash, Hasher}, io::{self, Write},
    path::{Path, PathBuf}, sync::{Mutex, OnceLock}, time::Instant,
};
use tiny_http::{Header, Method, Request, Response, Server, StatusCode};

mod library;
mod mcp;
mod vision;

const MAX_OBJECTS: usize = 12_000;
const MAX_PARTS: usize = 120_000;
const MAX_PROJECT_BYTES: u64 = 8_000_000;
// Revisions travel as JSON numbers to both the browser and MCP clients.
const MAX_REVISION: u64 = (1 << 53) - 1;
const CHUNK: f32 = 32.;
const HISTORY: usize = 24;
type V = [f32; 3];
type Result<T> = std::result::Result<T, String>;
type Objects = BTreeMap<String, Object>;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
struct Part { shape: String, p: V, s: V, r: V, color: String }
#[derive(Clone, Debug, Serialize, Deserialize)]
struct Prefab { id: String, name: String, category: String, parts: Vec<Part> }

fn catalog() -> &'static [Prefab] {
    static CATALOG: OnceLock<Vec<Prefab>> = OnceLock::new();
    CATALOG.get_or_init(|| serde_json::from_str(include_str!("catalog.json")).expect("built-in catalog"))
}

fn prefab(id: &str) -> Result<&'static Prefab> {
    static LOOKUP: OnceLock<BTreeMap<&'static str, usize>> = OnceLock::new();
    let lookup = LOOKUP.get_or_init(|| catalog().iter().enumerate().map(|(i,p)|(p.id.as_str(),i)).collect());
    lookup.get(id).map(|&i| &catalog()[i]).ok_or_else(|| format!("Unknown prefab '{id}'"))
}

fn unit() -> f32 { 1.0 }
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
struct Object {
    id: String, prefab: String, position: V,
    #[serde(default)] yaw: f32,
    #[serde(default = "unit")] scale: f32,
    #[serde(default)] color: Option<String>,
}
impl Object {
    fn new(id: &str, name: &str, position: V) -> Self {
        Self { id:id.into(), prefab:name.into(), position, yaw:0., scale:1., color:None }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Project {
    format: u32, revision: u64, objects: Objects,
    #[serde(default, skip_serializing_if="BTreeMap::is_empty")]
    assemblies: library::Library,
}
impl Project {
    fn empty() -> Self { Self { format:1, revision:0, objects:BTreeMap::new(), assemblies:BTreeMap::new() } }
    fn example() -> Self {
        let mut p=Self::empty();
        for (id,model,pos,yaw) in [
            ("homes-west","apartment-stack",[-8.0,1.96,2.0],-90.),
            ("homes-east","apartment-stack",[8.0,1.96,10.5],90.),
            ("towers","twin-tower",[1.5,1.96,27.],0.),
            ("homes-west-back","apartment-stack",[-8.0,1.96,12.0],-90.),
            ("homes-east-front","apartment-stack",[8.0,1.96,0.5],90.),
            ("bridge-pier-west","railway-pier",[-5.8,0.0,9.5],0.),
            ("bridge-pier-east","railway-pier",[5.8,0.0,9.5],0.),
            ("bridge","bridge-span",[0.,4.2,9.5],0.),
            ("west-walk","canal-wall",[-7.5,0.,-1.8],90.),
            ("east-walk","canal-wall",[7.5,0.,2.4],90.),
            ("lamp-west","street-lamp",[-7.7,1.4,-2.5],180.),
            ("ferry","ferry",[-1.8,0.11,3.0],-8.),
            ("palm-west","palm",[-8.2,1.4,0.9],20.),
            ("palm-east","potted-palm",[8.1,1.4,4.9],0.),
            ("pump","pump-room",[13.,0.,-5.],0.),
        ] {
            let mut o=Object::new(id,model,pos); o.yaw=yaw; if id=="bridge" {o.scale=2.5;}
            p.objects.insert(o.id.clone(),o);
        }
        for row in -3..8 {
            for side in [-1_i32,1] {
                let id=format!("bank-{}-{}",side+1,row+3);
                let mut wall=Object::new(&id,"canal-wall",[side as f32*6.6,0.,row as f32*4.]);
                wall.yaw=90.;
                p.objects.insert(id,wall);
            }
        }
        for row in -2..7 {
            for col in -1..=1 {
                let id=format!("canal-{}-{}",row+2,col+1);
                p.objects.insert(id.clone(),Object::new(&id,"water-plane",[col as f32*4.,-0.03,row as f32*4.]));
            }
        }
        p
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Edit { base_revision: u64, ops: Vec<Op> }
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct AtRevision { base_revision: u64 }
#[derive(Debug, Deserialize)]
#[serde(tag="op", rename_all="snake_case", deny_unknown_fields)]
enum Op {
    Add { object: Object },
    Set { id: String, position: Option<V>, yaw: Option<f32>, scale: Option<f32>, color: Option<String> },
    Remove { id: String },
    Duplicate { id: String, new_id: String, offset: V },
    Pattern { object: Object, count: [usize;2], spacing: [f32;2] },
    Snap { id: String, target: String, face: Face, #[serde(default)] gap: f32 },
    Remember { id: String, name: String, ids: Vec<String> },
    ImportAssembly { id: String, assembly: library::Assembly },
    Stamp { id: String, assembly: String, position: V, #[serde(default)] yaw: f32,
        #[serde(default = "unit")] scale: f32, #[serde(default = "library::once")] count: [usize; 2],
        #[serde(default)] spacing: [f32; 2] },
    Clear,
}
#[derive(Debug, Deserialize)]
#[serde(rename_all="snake_case")]
enum Face { Left, Right, Top, Bottom, Front, Back }
impl Face {
    fn axis(&self)->(usize,bool) {
        match self {Self::Left=>(0,false),Self::Right=>(0,true),Self::Bottom=>(1,false),Self::Top=>(1,true),Self::Front=>(2,true),Self::Back=>(2,false)}
    }
}

fn valid_id(id:&str)->bool {
    !id.is_empty() && id.len()<=64 && id.bytes().all(|b| b.is_ascii_alphanumeric()||b==b'-'||b==b'_')
}
fn range(x:f32,min:f32,max:f32)->bool { x.is_finite() && (min..=max).contains(&x) }
fn valid_color(s:&str)->bool { s.len()==7 && s.starts_with('#') && s.as_bytes()[1..].iter().all(u8::is_ascii_hexdigit) }
fn validate_objects(objects:&Objects)->Result<usize> {
    if objects.len()>MAX_OBJECTS {return Err(format!("Object limit {MAX_OBJECTS}"));}
    let mut parts=0;
    for (key,o) in objects {
        if !valid_id(key)||key!=&o.id {return Err("IDs must be unique, short, and alphanumeric with - or _".into());}
        if !o.position.iter().all(|x|range(*x,-32768.,32768.)) || !range(o.yaw,-36000.,36000.) || !range(o.scale,0.02,100.) {return Err(format!("Invalid transform for {key}"));}
        if o.color.as_deref().is_some_and(|s|!valid_color(s)){return Err(format!("Invalid hex color for {key}"));}
        parts+=prefab(&o.prefab)?.parts.len();
        if parts>MAX_PARTS {return Err(format!("Primitive limit {MAX_PARTS}"));}
    }
    Ok(parts)
}

fn rotate_y([x,y,z]:V,yaw:f32)->V {
    let (s,c)=yaw.to_radians().sin_cos(); [c*x+s*z,y,c*z-s*x]
}
fn rotate_part([x,y,z]:V,[rx,ry,rz]:V)->V {
    let (sz,cz)=rz.to_radians().sin_cos();
    let v=rotate_y([cz*x-sz*y,sz*x+cz*y,z],ry);
    let (sx,cx)=rx.to_radians().sin_cos(); [v[0],cx*v[1]-sx*v[2],sx*v[1]+cx*v[2]]
}
fn world_center(o:&Object,p:&Part)->V {
    let v=rotate_y(p.p.map(|x|x*o.scale),o.yaw);
    std::array::from_fn(|i|v[i]+o.position[i])
}
fn bounds(o:&Object)->Result<(V,V)> {
    let mut lo=[f32::INFINITY;3]; let mut hi=[f32::NEG_INFINITY;3];
    for p in &prefab(&o.prefab)?.parts {
        let center=world_center(o,p);
        for bits in 0..8 {
            let corner=std::array::from_fn(|i|p.s[i]*o.scale*if bits&(1<<i)!=0 {0.5}else{-0.5});
            let v=rotate_y(rotate_part(corner,p.r),o.yaw);
            for i in 0..3 {
                let q=center[i]+v[i]; lo[i]=lo[i].min(q); hi[i]=hi[i].max(q);
            }
        }
    }
    Ok((lo,hi))
}

fn insert(objects:&mut Objects,o:Object)->Result<()> {
    if objects.contains_key(&o.id) {return Err(format!("Duplicate id '{}'",o.id));}
    if objects.len()>=MAX_OBJECTS{return Err(format!("Object limit {MAX_OBJECTS}"));}
    objects.insert(o.id.clone(),o);
    Ok(())
}
fn find_mut<'a>(objects:&'a mut Objects,id:&str)->Result<&'a mut Object>{
    objects.get_mut(id).ok_or_else(||format!("Unknown object '{id}'"))
}
fn apply(objects:&mut Objects, op:Op)->Result<()> {
    match op {
        Op::Add{object}=>insert(objects,object)?,
        Op::Set{id,position,yaw,scale,color}=>{
            let o=find_mut(objects,&id)?;
            if let Some(v)=position {o.position=v;}
            if let Some(v)=yaw {o.yaw=v;}
            if let Some(v)=scale {o.scale=v;}
            if let Some(v)=color {o.color=if v=="prefab" {None}else{Some(v)};}
        }
        Op::Remove{id}=>{objects.remove(&id).ok_or_else(||format!("Unknown object '{id}'"))?;}
        Op::Duplicate{id,new_id,offset}=>{
            let mut o=find_mut(objects,&id)?.clone();
            o.id=new_id; for (i,v) in o.position.iter_mut().enumerate(){*v+=offset[i];}
            insert(objects,o)?;
        }
        Op::Pattern{object,count,spacing}=>{
            let [nx,nz]=count;
            if nx==0||nz==0||nx>128||nz>128||nx*nz>4096 {return Err("Pattern dimensions exceed 4,096 placements".into());}
            if !spacing.iter().all(|x|range(*x,-1000.,1000.)){return Err("Invalid pattern spacing".into());}
            for z in 0..nz {for x in 0..nx {
                let mut o=object.clone();
                o.id=format!("{}-{}-{}",o.id,x,z);
                o.position[0]+=x as f32*spacing[0]; o.position[2]+=z as f32*spacing[1];
                insert(objects,o)?;
            }}
        }
        Op::Snap{id,target,face,gap}=>{
            if id==target || !range(gap,0.,100.) {return Err("Snap requires a different target and a nonnegative gap".into());}
            let target=objects.get(&target).ok_or("Snap target not found")?;
            let (tmin,tmax)=bounds(target)?;
            let o=find_mut(objects,&id)?;
            let (omin,omax)=bounds(o)?;
            let (axis,positive)=face.axis();
            for i in 0..3{
                o.position[i]+=if i==axis {
                    if positive {tmax[i]+gap-omin[i]}else{tmin[i]-gap-omax[i]}
                } else {(tmin[i]+tmax[i]-omin[i]-omax[i])*0.5};
            }
        }
        Op::Clear=>objects.clear(),
        Op::Remember{..} | Op::ImportAssembly{..} | Op::Stamp{..} => return Err("Operation needs a project transaction.".into()),
    }
    Ok(())
}

#[derive(Debug, Serialize)]
struct Instance { id:String, p:V, s:V, r:V, yaw:f32, color:String }
#[derive(Debug, Serialize)]
struct Batch {
    signature: String,
    shape: String,
    instances: Vec<Instance>,
    #[serde(skip)]
    chunk: Chunk,
}
type Batches=BTreeMap<String,Batch>;
type Chunk = (i32, i32);

fn object_chunk(object: &Object) -> Chunk {
    ((object.position[0] / CHUNK).floor() as i32, (object.position[2] / CHUNK).floor() as i32)
}

fn compile(objects: &Objects, dirty: Option<&BTreeSet<Chunk>>) -> Result<Batches> {
    let mut batches = Batches::new();
    for o in objects.values() {
        let chunk = object_chunk(o);
        if dirty.is_some_and(|chunks| !chunks.contains(&chunk)) {
            continue;
        }
        let (x, z) = chunk;
        for p in &prefab(&o.prefab)?.parts {
            let key = format!("{x}/{z}/{}", p.shape);
            let b = batches.entry(key).or_insert_with(|| Batch {
                signature: String::new(),
                shape: p.shape.clone(),
                instances: Vec::new(),
                chunk,
            });
            b.instances.push(Instance {
                id: o.id.clone(), p: world_center(o, p), s: p.s.map(|q| q * o.scale), r: p.r,
                yaw: o.yaw, color: o.color.clone().unwrap_or_else(|| p.color.clone()),
            });
        }
    }
    for b in batches.values_mut(){
        let mut h=DefaultHasher::new();
        for i in &b.instances{
            i.id.hash(&mut h); i.color.hash(&mut h);
            for x in i.p.into_iter().chain(i.s).chain(i.r).chain([i.yaw]){x.to_bits().hash(&mut h);}
        }
        b.signature=format!("{:016x}",h.finish());
    }
    Ok(batches)
}
fn save_project(path:&Path,project:&Project)->Result<()> {
    let mut name = path.file_name().ok_or("Expected a project file path")?.to_os_string();
    name.push(format!(".{}.tmp", std::process::id()));
    let tmp = path.with_file_name(name);
    let mut file = fs::OpenOptions::new().write(true).create_new(true).open(&tmp)
        .map_err(|error| format!("Save failed: {error}"))?;
    let result=(||->io::Result<()>{
        serde_json::to_writer_pretty(&mut file,project)?;
        file.write_all(b"\n")?;
        if file.metadata()?.len() > MAX_PROJECT_BYTES {
            return Err(io::Error::other("Project exceeds 8 MB"));
        }
        file.sync_all()
    })();
    drop(file);
    let result = result.and_then(|()| fs::rename(&tmp, path));
    if let Err(err)=result{let _=fs::remove_file(&tmp); return Err(format!("Save failed: {err}"));}
    Ok(())
}
fn limited_push<T>(history:&mut Vec<T>,item:T) {
    if history.len()>=HISTORY {history.remove(0);}
    history.push(item);
}

struct State { project:Project, path:PathBuf, batches:Batches, undo:Vec<Project>, redo:Vec<Project>, last_delta:Option<(u64,Vec<u8>)> }
impl State {
    fn open(path:PathBuf,empty:bool)->Result<Self>{
        let (project, existed) = match fs::metadata(&path) {
            Ok(metadata) => {
                if !metadata.is_file() { return Err("Expected a regular project file".into()); }
                if metadata.len() > MAX_PROJECT_BYTES { return Err("Project exceeds 8 MB".into()); }
                let mut bytes = Vec::new();
                fs::File::open(&path).and_then(|file| file.take(MAX_PROJECT_BYTES + 1).read_to_end(&mut bytes))
                    .map_err(|error| error.to_string())?;
                if bytes.len() as u64 > MAX_PROJECT_BYTES { return Err("Project exceeds 8 MB".into()); }
                (serde_json::from_slice::<Project>(&bytes).map_err(|error| error.to_string())?, true)
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                (if empty { Project::empty() } else { Project::example() }, false)
            }
            Err(error) => return Err(error.to_string()),
        };
        if project.format!=1 {return Err("Unsupported project format".into());}
        if project.revision > MAX_REVISION { return Err("Project revision exceeds the supported range".into()); }
        validate_objects(&project.objects)?;
        library::validate_library(&project.assemblies)?;
        let batches=compile(&project.objects, None)?;
        if !existed { save_project(&path, &project)?; }
        Ok(Self{project,path,batches,undo:vec![],redo:vec![],last_delta:None})
    }
    fn stats(&self)->Value {
        json!({"project":self.path.file_stem().and_then(|v|v.to_str()).unwrap_or("Scene"),"objects":self.project.objects.len(),
            "instances":self.batches.values().map(|b|b.instances.len()).sum::<usize>(),
            "batches":self.batches.len(),"chunk_m":CHUNK,"assemblies":self.project.assemblies.len()})
    }
    fn snapshot(&self)->Value{
        json!({"revision":self.project.revision,"objects":self.project.objects,"batches":self.batches,
            "stats":self.stats(),"undo":!self.undo.is_empty(),"redo":!self.redo.is_empty()})
    }
    fn check_revision(&self,base:u64)->Result<()>{
        if base==self.project.revision {Ok(())} else {Err(format!("Stale revision {base}; current is {}",self.project.revision))}
    }
    fn commit(&mut self,mut project:Project,direction:i8)->Result<Value>{
        let start=Instant::now();
        project.revision = self.project.revision.checked_add(1)
            .filter(|next| *next <= MAX_REVISION).ok_or("Revision limit")?;
        validate_objects(&project.objects)?;
        let changes: BTreeMap<_, _> = project.objects.iter()
            .filter(|(id, object)| self.project.objects.get(*id) != Some(*object))
            .collect();
        let removed: Vec<_> = self.project.objects.keys()
            .filter(|id| !project.objects.contains_key(*id))
            .collect();
        let mut dirty = BTreeSet::new();
        for (id, object) in &changes {
            dirty.insert(object_chunk(object));
            if let Some(previous) = self.project.objects.get(*id) {
                dirty.insert(object_chunk(previous));
            }
        }
        for id in &removed {
            dirty.insert(object_chunk(&self.project.objects[*id]));
        }
        let rebuilt = if dirty.is_empty() { Batches::new() } else { compile(&project.objects, Some(&dirty))? };
        save_project(&self.path, &project)?;
        let changed_batches: BTreeMap<_, _> = rebuilt.iter()
            .filter(|(key, batch)| self.batches.get(*key).is_none_or(|previous| previous.signature != batch.signature))
            .collect();
        let removed_batches: Vec<_> = self.batches.iter()
            .filter(|(key, batch)| dirty.contains(&batch.chunk) && !rebuilt.contains_key(*key))
            .map(|(key, _)| key)
            .collect();
        let diff = json!({"objects": changes, "removed": removed, "batches": changed_batches, "removed_batches": removed_batches});
        let previous = std::mem::replace(&mut self.project, project);
        if !dirty.is_empty() {
            self.batches.retain(|_, batch| !dirty.contains(&batch.chunk));
            self.batches.extend(rebuilt);
        }
        match direction{
            -1=>{self.undo.pop(); limited_push(&mut self.redo,previous);}
            1=>{self.redo.pop(); limited_push(&mut self.undo,previous);}
            _=>{limited_push(&mut self.undo,previous);self.redo.clear();}
        }
        Ok(json!({"revision":self.project.revision,"diff":diff,"stats":self.stats(),"undo":!self.undo.is_empty(),"redo":!self.redo.is_empty(),"commit_ms":start.elapsed().as_secs_f64()*1000.}))
    }
    fn prepare(&self,e:Edit)->Result<Project>{
        self.check_revision(e.base_revision)?;
        if e.ops.is_empty()||e.ops.len()>256{return Err("Use 1 to 256 ops per batch".into());}
        let mut next=self.project.clone();
        for op in e.ops {
            match op {
                Op::Remember { id, name, ids } => library::remember(&mut next,id,name,ids)?,
                Op::ImportAssembly { id, assembly } => library::put(&mut next.assemblies,id,assembly)?,
                Op::Stamp { id, assembly, position, yaw, scale, count, spacing } =>
                    library::stamp(&mut next,library::Placement { id, assembly, position, yaw, scale, count, spacing })?,
                other => apply(&mut next.objects,other)?,
            }
        }
        Ok(next)
    }
    fn edit(&mut self,e:Edit)->Result<Value>{
        let next=self.prepare(e)?;
        self.commit(next,0)
    }
    fn history(&mut self,e:AtRevision,direction:i8)->Result<Value>{
        self.check_revision(e.base_revision)?;
        let next=if direction<0{self.undo.last()}else{self.redo.last()}.ok_or("No more history")?.clone();
        self.commit(next,direction)
    }
}

fn header(n:&str,v:&str)->Header{Header::from_bytes(n.as_bytes(),v.as_bytes()).expect("static header")}
type HttpResponse = Response<io::Cursor<Vec<u8>>>;
fn response(code:u16,mime:&str,body:Vec<u8>)->HttpResponse{
    Response::from_data(body).with_status_code(StatusCode(code))
        .with_header(header("Content-Type",mime)).with_header(header("Cache-Control","no-store"))
        .with_header(header("X-Content-Type-Options","nosniff"))
        .with_header(header("Cross-Origin-Resource-Policy","same-origin"))
        .with_header(header("Content-Security-Policy","default-src 'self'; script-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data: blob:; connect-src 'self'; object-src 'none'; frame-ancestors 'none'; base-uri 'none'; form-action 'none'"))
}
fn json_response(code:u16,v:Value)->HttpResponse{response(code,"application/json",serde_json::to_vec(&v).unwrap())}
fn request_header<'a>(req:&'a Request,name:&str)->Option<&'a str>{
    req.headers().iter().find(|h| h.field.to_string().eq_ignore_ascii_case(name)).map(|h|h.value.as_str())
}
fn body<T:for<'a>Deserialize<'a>>(req:&mut Request)->Result<T>{
    const LIMIT:u64=1_000_000;
    if req.body_length().is_some_and(|n| n as u64>LIMIT){return Err("Request exceeds 1 MB".into());}
    let mut buf=Vec::new();
    std::io::Read::read_to_end(&mut req.as_reader().take(LIMIT+1),&mut buf).map_err(|e|e.to_string())?;
    if buf.len() as u64>LIMIT{return Err("Request exceeds 1 MB".into());}
    serde_json::from_slice(&buf).map_err(|e|e.to_string())
}
use std::io::Read;
fn preview(url: &str, state: &Mutex<State>) -> Result<Value> {
    let param = |key| library::param(url, key);
    let id = param("id");
    let revision = param("revision").parse().map_err(|_| "Expected revision")?;
    let project = {
        let state = state.lock().map_err(|_| "Scene lock unavailable.")?;
        state.check_revision(revision)?;
        state.project.clone()
    };
    let view = serde_json::from_value(json!(param("view"))).map_err(|_| "Invalid view")?;
    vision::scene(&project, (!id.is_empty()).then_some(id.as_str()), view,
        param("lighting") == "true", json!({"revision": revision}))
}

enum Mutation { Edit(Edit), History(AtRevision, i8) }
fn handle(mut req:Request,state:&Mutex<State>,host:&str) {
    let result = handle_request(&mut req, state, host);
    let _ = req.respond(result);
}

fn handle_request(req:&mut Request,state:&Mutex<State>,host:&str)->HttpResponse {
    let origin=format!("http://{host}");
    if request_header(req,"host")!=Some(host) || request_header(req,"origin").is_some_and(|v|v!=origin) {
        return json_response(403,json!({"error":"Use the bound loopback address."}));
    }
    let url=req.url().split('?').next().unwrap_or("").to_string();
    if url.starts_with("/api/") && request_header(req,"sec-fetch-site")
        .is_some_and(|site| matches!(site, "cross-site" | "same-site")) {
        return json_response(403,json!({"error":"Use the API from the Maker page or a local client."}));
    }
    if req.method()==&Method::Get{
        let asset:Option<(&str,&[u8])>=match url.as_str(){
            "/"=>Some(("text/html; charset=utf-8",include_bytes!("../web/index.html"))),
            "/app.js"=>Some(("text/javascript; charset=utf-8",include_bytes!("../web/app.js"))),
            "/style.css"=>Some(("text/css; charset=utf-8",include_bytes!("../web/style.css"))),
            "/vendor/three.min.js"=>Some(("text/javascript; charset=utf-8",include_bytes!("../web/vendor/three.min.js"))),
            "/vendor/three-LICENSE.txt"=>Some(("text/plain; charset=utf-8",include_bytes!("../web/vendor/three-LICENSE.txt"))),
            _=>None,
        };
        if let Some((mime,data))=asset{return response(200,mime,data.to_vec());}
        match url.as_str() {
            "/api/thumbnail" => {
                return match vision::thumbnail(&library::param(req.url(), "id")) {
                    Ok(bytes) => response(200, "image/jpeg", bytes),
                    Err(_) => json_response(404, json!({"error":"Unknown prefab"})),
                };
            }
            "/api/preview" => {
                return match preview(req.url(), state) {
                    Ok(data) => json_response(200, data),
                    Err(error) => json_response(422, json!({"error":error})),
                };
            }
            _ => {}
        }
        let Ok(state) = state.lock() else {
            return json_response(503, json!({"error":"Scene lock unavailable."}));
        };
        return match url.as_str(){
            "/api/health"=>json_response(200,json!({"engine":"speedrun-maker","format":1,"revision":state.project.revision})),
            "/api/scene"=>json_response(200,state.snapshot()),
            "/api/project"=>json_response(200,serde_json::to_value(&state.project).unwrap()),
            "/api/search"=>{
                let query=library::param(req.url(),"q");
                let limit=library::param(req.url(),"limit").parse::<usize>().unwrap_or(5).clamp(1,24);
                json_response(200,library::search(&state.project,&query,limit))
            }
            "/api/objects"=>{
                let query=library::param(req.url(),"q");
                let limit=library::param(req.url(),"limit").parse::<usize>().unwrap_or(12).clamp(1,300);
                json_response(200,library::object_search(&state.project,&query,limit))
            }
            "/api/assembly"=>{
                let id=library::param(req.url(),"id");
                if let Some(assembly)=state.project.assemblies.get(&id) {
                    json_response(200,json!({"id":id,"assembly":assembly}))
                } else {
                    json_response(404,json!({"error":"Assembly not found"}))
                }
            }
            "/api/changes"=>{
                let since=req.url().split_once("?since=").and_then(|(_,q)|q.parse::<u64>().ok());
                if since==Some(state.project.revision) {
                    json_response(200,json!({"current":true}))
                } else if let Some((base,data))=&state.last_delta && since==Some(*base) {
                    response(200,"application/json",data.clone())
                } else {
                    json_response(200,json!({"reload":true}))
                }
            },
            "/api/catalog"=>{
                let rows:Vec<_>=catalog().iter().map(|p|{
                    let (lo,hi)=bounds(&Object::new("preview",&p.id,[0.;3])).unwrap();
                    json!({"id":p.id,"name":p.name,"category":p.category,"parts":p.parts.len(),"bounds":{"min":lo,"max":hi}})
                }).collect();
                json_response(200,json!({"catalog":rows}))
            }
            "/favicon.ico"=>response(204,"image/x-icon",vec![]),
            _=>json_response(404,json!({"error":"Not found"}))
        };
    }
    if req.method()!=&Method::Post || request_header(req,"x-speedrun-maker")!=Some("1") ||
        !request_header(req,"content-type").is_some_and(|value| {
            value.split(';').next().is_some_and(|mime| mime.trim().eq_ignore_ascii_case("application/json"))
        }){
        return json_response(403,json!({"error":"Native edits require JSON and the maker header."}));
    }
    if url == "/api/draft" {
        let result = body::<Edit>(req).and_then(|edit| {
            let changed: Objects = {
                let state = state.lock().map_err(|_| "Scene lock unavailable.")?;
                let next = state.prepare(edit)?;
                validate_objects(&next.objects)?;
                next.objects.into_iter()
                    .filter(|(id, object)| state.project.objects.get(id) != Some(object))
                    .collect()
            };
            let parts = validate_objects(&changed)?;
            if parts > 24_000 { return Err("Preview exceeds 24,000 primitives".into()); }
            Ok(json!({"batches":compile(&changed,None)?,"objects":changed.len(),"parts":parts}))
        });
        return match result {
            Ok(data) => json_response(200, data),
            Err(error) => json_response(422, json!({"error":error})),
        };
    }
    let mutation = match url.as_str() {
        "/api/edit" => body::<Edit>(req).map(Mutation::Edit),
        "/api/undo" => body::<AtRevision>(req).map(|edit| Mutation::History(edit, -1)),
        "/api/redo" => body::<AtRevision>(req).map(|edit| Mutation::History(edit, 1)),
        _ => return json_response(404,json!({"error":"Not found"})),
    };
    let mutation = match mutation {
        Ok(mutation) => mutation,
        Err(error) => return json_response(422, json!({"error":error})),
    };
    let Ok(mut state) = state.lock() else {
        return json_response(503, json!({"error":"Scene lock unavailable."}));
    };
    let base=state.project.revision;
    let result=match mutation{
        Mutation::Edit(edit) => state.edit(edit),
        Mutation::History(edit, direction) => state.history(edit, direction),
    };
    match result {
        Ok(v)=>{
            let data=serde_json::to_vec(&v).unwrap();
            state.last_delta=Some((base,data.clone()));
            response(200,"application/json",data)
        }
        Err(e)=>json_response(if e.starts_with("Stale revision"){409}else{422},json!({"error":e})),
    }
}

fn benchmark()->Result<()>{
    let part_count=prefab("apartment-stack")?.parts.len();
    let n=100_000usize.div_ceil(part_count);
    let mut project=Project::empty();
    for i in 0..n{
        let id=format!("benchmark-{i}");
        project.objects.insert(id.clone(),Object::new(&id,"apartment-stack",[(i%48) as f32*9.,0.,(i/48) as f32*8.]));
    }
    let expected=validate_objects(&project.objects)?;
    let full = compile(&project.objects, None)?;
    let dirty = BTreeSet::from([object_chunk(&project.objects["benchmark-0"])]);
    let mut full_ms = Vec::new();
    let mut chunk_ms = Vec::new();
    for _ in 0..21 {
        let start = Instant::now();
        let compiled = compile(&project.objects, None)?;
        full_ms.push(start.elapsed().as_secs_f64() * 1000.);
        std::hint::black_box(compiled);
        let start = Instant::now();
        let compiled = compile(&project.objects, Some(&dirty))?;
        chunk_ms.push(start.elapsed().as_secs_f64() * 1000.);
        std::hint::black_box(compiled);
    }
    full_ms.sort_by(f64::total_cmp);
    chunk_ms.sort_by(f64::total_cmp);
    println!("{}", json!({
        "fixture":"apartment-stack grid", "objects":n, "instances":expected, "batches":full.len(),
        "runs":full_ms.len(), "compile_median_ms":full_ms[10], "compile_p95_ms":full_ms[19],
        "compile_max_ms":full_ms[20], "one_chunk_median_ms":chunk_ms[10], "one_chunk_p95_ms":chunk_ms[19]
    }));
    Ok(())
}
fn run()->Result<()> {
    let mut args=std::env::args().skip(1);
    let mut port=0u16;
    let mut empty=false;
    let mut virtual_mcp=false;
    let mut project_set=false;
    let mut path=PathBuf::from("projects/floodgate.json");
    while let Some(arg)=args.next(){
        match arg.as_str(){
            "--port"=>port=args.next().ok_or("Missing port")?.parse().map_err(|_|"Invalid port")?,
            "--project"=>{path=PathBuf::from(args.next().ok_or("Missing project path")?);project_set=true;}
            "--benchmark"=>return benchmark(),
            "--empty"=>empty=true,
            "--mcp"=>virtual_mcp=true,
            _=>return Err(format!("Unknown option {arg}")),
        }
    }
    if virtual_mcp&&!project_set{return Err("Virtual MCP requires an explicitly pinned --project path.".into());}
    if let Some(parent)=path.parent().filter(|p|!p.as_os_str().is_empty()){fs::create_dir_all(parent).map_err(|e|e.to_string())?;}
    let filename=path.file_name().and_then(|x|x.to_str()).ok_or("Expected a project file path")?;
    let lock_path=path.with_file_name(format!("{filename}.lock"));
    let lock=fs::OpenOptions::new().read(true).write(true).create(true).truncate(false).open(lock_path).map_err(|e|e.to_string())?;
    lock.try_lock().map_err(|e|format!("Project already open or locked: {e}"))?;
    let state=Mutex::new(State::open(path,empty)?);
    let server=Server::http(("127.0.0.1",port)).map_err(|e|e.to_string())?;
    let host=server.server_addr().to_ip().ok_or("Missing loopback address")?.to_string();
    if virtual_mcp {
        use std::sync::Arc;
        let scene=Arc::new(state);
        let browser=Arc::clone(&scene);
        let address=host.clone();
        std::thread::spawn(move||{
            for req in server.incoming_requests(){
                handle(req,&browser,&address);
            }
        });
        eprintln!("Speedrun Maker virtual scene http://{host}");
        mcp::serve(scene,&host)
    } else {
        println!("Speedrun Maker http://{host}");
        io::stdout().flush().map_err(|e|e.to_string())?;
        for req in server.incoming_requests(){handle(req,&state,&host);}
        Ok(())
    }
}
fn main(){
    if let Err(e)=run(){eprintln!("{e}");std::process::exit(1);}
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn save_preserves_existing_temporary_file() {
        let dir = std::env::temp_dir().join(format!("speedrun-save-test-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let file = dir.join("project.json");
        let temp = file.with_extension(format!("json.{}.tmp", std::process::id()));
        fs::write(&file, b"original project").unwrap();
        fs::write(&temp, b"existing temporary file").unwrap();
        assert!(save_project(&file, &Project::empty()).is_err());
        assert_eq!(fs::read(&file).unwrap(), b"original project");
        assert_eq!(fs::read(&temp).unwrap(), b"existing temporary file");
        fs::remove_file(temp).unwrap();
        fs::remove_file(file).unwrap();
        fs::remove_dir(dir).unwrap();
    }
    #[test]
    fn project_revision_stays_exact_for_json_clients() {
        let dir = std::env::temp_dir().join(format!("speedrun-revision-test-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let path = dir.join("project.json");
        let mut project = Project::empty();
        project.revision = MAX_REVISION - 1;
        save_project(&path, &project).unwrap();
        let mut state = State::open(path.clone(), true).unwrap();
        let edit = |base_revision| Edit { base_revision, ops: vec![Op::Clear] };
        assert_eq!(state.edit(edit(MAX_REVISION - 1)).unwrap()["revision"], MAX_REVISION);
        assert_eq!(state.edit(edit(MAX_REVISION)).unwrap_err(), "Revision limit");
        assert_eq!(State::open(path.clone(), true).unwrap().project.revision, MAX_REVISION);
        project.revision = MAX_REVISION + 1;
        save_project(&path, &project).unwrap();
        assert!(State::open(path.clone(), true).is_err());
        fs::remove_file(path).unwrap();
        fs::remove_dir(dir).unwrap();
    }
    #[test] fn all_prefabs_valid(){
        let mut ids=std::collections::BTreeSet::new();
        assert_eq!(catalog().len(),100);
        for f in catalog(){
            assert!(ids.insert(&f.id)); assert!(!f.parts.is_empty());
            assert!(f.parts.iter().all(|p|matches!(p.shape.as_str(),"box"|"cylinder"|"sphere"|"cone"|"torus")&&valid_color(&p.color)&&p.s.iter().all(|x|*x>0.)));
        }
    }
    #[test] fn snap_rotated_and_negative(){
        let mut map=Objects::new();
        let mut a=Object::new("a","wall-panel",[-10.,0.,-20.]); a.yaw=90.;
        insert(&mut map,a).unwrap();
        insert(&mut map,Object::new("b","condenser",[0.;3])).unwrap();
        apply(&mut map,Op::Snap{id:"b".into(),target:"a".into(),face:Face::Top,gap:0.12}).unwrap();
        let (_,hi)=bounds(&map["a"]).unwrap();
        let (lo,_)=bounds(&map["b"]).unwrap();
        assert!((lo[1]-hi[1]-0.12).abs()<0.00001);
    }
    #[test]
    fn incremental_batches_match_full_compile() {
        let file = std::env::temp_dir().join(format!("speedrun-incremental-{}.json", std::process::id()));
        let _ = fs::remove_file(&file);
        let mut state = State::open(file.clone(), true).unwrap();
        let check = |s: &State| {
            let full = compile(&s.project.objects, None).unwrap();
            assert_eq!(serde_json::to_value(&s.batches).unwrap(), serde_json::to_value(full).unwrap());
        };
        state.edit(Edit { base_revision: 0, ops: vec![
            Op::Add { object: Object::new("moving", "condenser", [-32.1, 0., -0.1]) },
            Op::Add { object: Object::new("neighbor", "bench", [-33., 0., -0.2]) },
            Op::Add { object: Object::new("distant", "bench", [320., 0., 320.]) },
        ] }).unwrap();
        check(&state);
        let old_pointer = state.batches.values().find(|b| b.chunk == (10, 10)).unwrap().instances.as_ptr();
        let moved = state.edit(Edit { base_revision: 1, ops: vec![Op::Set {
            id: "moving".into(), position: Some([0., 1., 33.]), yaw: Some(37.),
            scale: Some(2.), color: Some("#224466".into()),
        }] }).unwrap();
        check(&state);
        assert!(!moved["diff"]["removed_batches"].as_array().unwrap().is_empty());
        assert_eq!(old_pointer, state.batches.values().find(|b| b.chunk == (10, 10)).unwrap().instances.as_ptr());
        let recipe = state.edit(Edit { base_revision: 2, ops: vec![Op::Remember {
            id: "sample".into(), name: "Sample".into(), ids: vec!["moving".into()],
        }] }).unwrap();
        assert!(recipe["diff"]["batches"].as_object().unwrap().is_empty());
        state.edit(Edit { base_revision: 3, ops: vec![Op::Clear] }).unwrap();
        check(&state);
        state.history(AtRevision { base_revision: 4 }, -1).unwrap();
        check(&state);
        state.history(AtRevision { base_revision: 5 }, 1).unwrap();
        check(&state);
        fs::remove_file(file).unwrap();
    }

    #[test] fn batch_atomic_and_reload(){
        let file=std::env::temp_dir().join(format!("speedrun-maker-test-{}.json",std::process::id()));
        let _=fs::remove_file(&file);
        let mut s=State::open(file.clone(),false).unwrap();
        let before=s.project.objects.clone();
        let failed=Edit{base_revision:0,ops:vec![Op::Clear,Op::Add{object:Object::new("bad","missing",[0.;3])}]};
        assert!(s.edit(failed).is_err());
        assert_eq!(s.project.objects,before);assert_eq!(s.project.revision,0);
        let result=s.edit(Edit{base_revision:0,ops:vec![Op::Add{object:Object::new("ac","condenser",[39.,0.,0.])}]}).unwrap();
        assert_eq!(result["revision"],1);
        assert_eq!(result["diff"]["batches"].as_object().unwrap().len(),2);
        assert!(s.edit(Edit{base_revision:0,ops:vec![Op::Clear]}).is_err());
        s.history(AtRevision{base_revision:1},-1).unwrap();
        assert_eq!(s.project.objects,before);
        s.history(AtRevision{base_revision:2},1).unwrap();
        let loaded=State::open(file.clone(),false).unwrap();
        assert_eq!(loaded.project.objects,s.project.objects);
        assert_eq!(loaded.project.revision,3);
        fs::remove_file(file).unwrap();
    }
}
