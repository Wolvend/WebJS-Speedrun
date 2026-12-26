use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet}, fs, hash::{DefaultHasher, Hash, Hasher}, io::{self, Write},
    path::{Path, PathBuf}, sync::OnceLock, time::Instant,
};
use tiny_http::{Header, Method, Request, Response, Server, StatusCode};

mod library;
mod assets;
mod stock;
mod blocks;
mod skyline;
mod ribbon;
mod loft;
mod circulation;
mod arrange;
mod scheme;
mod traverse;
mod spatial;
mod rank;
mod forge;
mod transit;
mod basin;
mod runoff;
mod terrain_light;
mod kit;
mod stairs;
mod interiors;
mod mcp;
mod vision;
mod district;
mod facade;
mod compiler;
mod detail;
mod props;
mod architecture;
mod people;
mod world;
mod settlement;
mod garden;
mod ecology;
mod variants;
mod civic;
mod mobility;
mod wilds;
mod alpine;
mod biome;
mod builder;
mod motion;
mod harbor;
mod shore;
mod hydrology;
mod parking;
mod junction;
mod service;
mod geology;
mod crag;
mod massif;
mod roads;
mod woodland;
mod understory;
mod streetscape;
mod riparian;
mod mainstreet;
mod neighborhood;
use compiler::compile;

const MAX_OBJECTS: usize = 12_000;
const MAX_PARTS: usize = 120_000;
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
    CATALOG.get_or_init(|| {
        let mut models:Vec<Prefab>=serde_json::from_str(include_str!("catalog.json")).expect("built-in catalog");
        for model in &mut models {detail::refine(model);}
        models.extend(district::models());
        for model in &mut models {props::refine(model);architecture::refine(model);people::refine(model);}
        models.extend(neighborhood::models());
        models.extend(garden::models());
        models.extend(woodland::models());
        models.extend(understory::models());
        models.extend(streetscape::models());
        models.extend(riparian::models());
        models.extend(mainstreet::models());
        models.extend(civic::models());
        models.extend(mobility::models());
        models.extend(wilds::models());
        models.extend(geology::models());
        models.extend(crag::models());
        models.extend(harbor::models());
        models.push(shore::apron());
        models.extend(blocks::models());
        models.extend(stairs::models());
        models.extend(scheme::models());
        models.push(world::terrain());
        models
    })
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
    #[serde(default,skip_serializing_if="BTreeMap::is_empty")] overrides:builder::Overrides,
    #[serde(default,skip_serializing_if="Option::is_none")] level:Option<u8>,
    #[serde(skip)] resolved:Option<std::sync::Arc<Vec<Part>>>,
    #[serde(default)] yaw: f32,
    #[serde(default = "unit")] scale: f32,
    #[serde(default)] color: Option<String>,
    #[serde(default,skip_serializing_if="Option::is_none")] variant:Option<u8>,
    #[serde(default,skip_serializing_if="Vec::is_empty")] roads:Vec<ecology::Street>,
    #[serde(default,skip_serializing_if="Option::is_none")] woodland:Option<f32>,
    #[serde(default,skip_serializing_if="biome::Biome::defaulted")] biome:biome::Biome,
    #[serde(default,skip_serializing_if="Option::is_none")] snow_line:Option<f32>,
    #[serde(default,skip_serializing_if="Option::is_none")] greenery:Option<f32>,
    #[serde(default,skip_serializing_if="Vec::is_empty")] streams:Vec<[f32;3]>,
    #[serde(default,skip_serializing_if="Vec::is_empty")] daylight:Vec<u8>,
    #[serde(default)] seaside:bool,
    #[serde(default)] mountain:bool,
    #[serde(default,skip_serializing_if="Vec::is_empty")] parking:Vec<parking::Lot>,
    #[serde(default,skip_serializing_if="Option::is_none")] circle:Option<[f32;3]>,
    #[serde(default,skip_serializing_if="Vec::is_empty")] routes:Vec<Vec<[f32;2]>>,
    #[serde(default,skip_serializing_if="std::ops::Not::not")] village:bool,
    #[serde(default,skip_serializing_if="Option::is_none")] streets:Option<usize>,
    #[serde(default,skip_serializing_if="Vec::is_empty")] heights:Vec<f32>,
}
impl Object {
    fn new(id: &str, name: &str, position: V) -> Self {
        Self { id:id.into(), prefab:name.into(), overrides:Default::default(),level:None,resolved:None, position, yaw:0., scale:1., color:None, variant:None, roads:vec![], woodland:None, biome:Default::default(), snow_line:None, greenery:None, streams:vec![], daylight:vec![],seaside:false,mountain:false, parking:vec![], circle:None, routes:vec![], village:false, streets:None, heights:vec![] }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Project {
    #[serde(default)] prop_taste:rank::Taste,
    #[serde(default)] room_taste:rank::Taste,
    #[serde(default)] architecture_taste:rank::Taste,
    #[serde(default)] taste:rank::Taste,
    #[serde(default)] timeline:speedrun_timeline::Timeline,
    format: u32, revision: u64, objects: Objects,
    #[serde(default, skip_serializing_if="BTreeMap::is_empty")]
    assemblies: library::Library,
    #[serde(default,skip_serializing_if="BTreeMap::is_empty")] models:builder::Registry,
}
impl Project {
    fn empty() -> Self { Self { prop_taste:Default::default(),room_taste:Default::default(),architecture_taste:Default::default(),taste:Default::default(),timeline:Default::default(), format:1, revision:0, models:Default::default(), objects:BTreeMap::new(), assemblies:BTreeMap::new() } }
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
        // Close the far bank so low cameras see a continuous quay under the towers.
        for col in -3..=3 {
            let id=format!("quay-{}",col+3);
            p.objects.insert(id.clone(),Object::new(&id,"canal-wall",[col as f32*4.,0.,26.]));
        }
        for row in -3..8 {
            for side in [-1_i32,1] {
                let id=format!("bank-{}-{}",side+1,row+3);
                let mut wall=Object::new(&id,"canal-wall",[side as f32*6.6,0.,row as f32*4.]);
                wall.yaw=90.;
                p.objects.insert(id,wall);
            }
        }
        for row in -2..8 {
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
    Kit(kit::Plan),
    Basin(basin::Request),
    Transit(transit::Request),
    Forge(forge::Recipe),
    Arrange(arrange::Request),
    Scheme(scheme::Scheme),
    FacadeKit(scheme::elevation::Kit),
    Lift{id:String,floor:usize},
    ImportModel{id:String,key:String,detail:Option<u8>,scale:Option<f32>,#[serde(default)] paint:BTreeMap<String,String>},
    DeriveModel{id:String,source:String,#[serde(default)] patches:builder::Overrides},
    Timeline{fps:Option<u8>,frames:Option<u32>,tracks:Option<BTreeMap<String,Option<speedrun_timeline::Track>>>},
    Key{id:String,frame:u32,value:V},
    AddParts{model:String,nodes:Vec<builder::Node>,count:Option<u8>,step:Option<V>},
    DefineModel{id:String,definition:builder::Definition},
    EditPart{model:String,part:String,instance:Option<String>,#[serde(default)] patch:builder::Patch,#[serde(default)] reset:bool},
    ModelLevel{id:String,level:u8},
    Build(blocks::Build),
    Skyline(skyline::Recipe),
    Loft(loft::Recipe),
    Furnish{id:String,room:interiors::Room,#[serde(default)]seed:u32},
    Generate(world::Recipe),
    Compose(spatial::Request),
    Prefer(rank::Vote),
    PreferTower(rank::Vote),
    PreferRooms(rank::RoomVote),
    PreferProps(rank::PropVote), ResetPropTaste,
    ResetRoomTaste,
    ResetTowerTaste,
    ResetTaste,
    Transform {
        #[serde(default)] ids: Vec<String>,
        prefix: Option<String>,
        #[serde(default)] offset: V,
        #[serde(default)] yaw: f32,
        #[serde(default="unit")] scale: f32,
        pivot: Option<V>,
    },
    Add { object: Object },
    Set { id: String, variant:Option<u8>, position: Option<V>, yaw: Option<f32>, scale: Option<f32>, color: Option<String> },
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
#[derive(Debug, Clone, Copy, Deserialize)]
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
        if o.circle.is_some_and(|[x,z,r]|o.roads.is_empty()||!range(r,0.001,0.5)||!range(x,r,1.-r)||!range(z,r,1.-r))|| !parking::valid(o){return Err("Invalid parking plan".into());}
        if (o.mountain||!o.roads.is_empty()||o.woodland.is_some()) && (o.heights.is_empty()||!ecology::valid(&o.roads)||o.woodland.is_some_and(|f|!range(f,0.,1.))){return Err("Invalid region features".into());}
        if !o.routes.is_empty() && (!o.village||o.streets.is_none()||o.routes.len()>8||o.routes.iter().any(|l|!(2..=65).contains(&l.len())||l.iter().flatten().any(|v|!range(*v,0.,1.)))){return Err("Invalid street routes".into());}
        if o.streets.is_some_and(|n|o.heights.is_empty()||!(1..=48).contains(&n)){return Err("Invalid street grid".into());}
        if !o.daylight.is_empty()&&(!o.mountain||o.daylight.len()!=o.heights.len()){return Err("Invalid terrain lighting".into());}
        if !o.streams.is_empty() && (!o.mountain||o.streams.len()>o.heights.len()||o.streams.iter().any(|&[i,w,h]|i.fract()!=0.||i<0.||i>=o.heights.len() as f32||!range(w,0.01,20.)||!range(h,0.,65536.))){return Err("Invalid drainage samples".into());}
        if !o.heights.is_empty(){
            if o.prefab!="terrain-patch"||!matches!(o.heights.len(),1089|4225)||o.heights.iter().any(|h|!range(*h,-65536.,65536.)){return Err("Invalid terrain patch".into());}
            parts+=o.heights.len();
        }
        parts+=builder::parts(o)?.len();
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
    for p in builder::parts(o)? {
        let center=world_center(o,p);
        for bits in 0..8 {
            let corner=std::array::from_fn(|i|p.s[i]*o.scale*if bits&(1<<i)!=0 {0.5}else{-0.5});
            let v=rotate_y(rotate_part(corner,p.r),o.yaw);
            for i in 0..3 {
                let q=center[i]+v[i]; lo[i]=lo[i].min(q); hi[i]=hi[i].max(q);
            }
        }
    }
    if !o.heights.is_empty(){
        lo[1]=o.position[1]+o.scale*o.heights.iter().copied().fold(f32::INFINITY,f32::min);
        hi[1]=o.position[1]+o.scale*o.heights.iter().copied().fold(f32::NEG_INFINITY,f32::max);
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
        Op::Transform { mut ids, prefix, offset, yaw, scale, pivot } => {
            if let Some(prefix) = prefix {
                if !ids.is_empty() || !valid_id(&prefix) {
                    return Err("Supply either ids or one valid stamp prefix".into());
                }
                let start = format!("{prefix}-");
                ids = objects.keys().filter(|id| id.strip_prefix(&start).is_some_and(|suffix| {
                    let mut fields = suffix.split('-');
                    (0..3).all(|_| fields.next().is_some_and(|v| v.parse::<usize>().is_ok())) && fields.next().is_none()
                })).cloned().collect();
            }
            if ids.is_empty() || ids.len() > MAX_OBJECTS || ids.iter().collect::<BTreeSet<_>>().len() != ids.len() {
                return Err("Select one or more distinct objects".into());
            }
            if !range(scale,0.0001,10000.) || !range(yaw,-36000.,36000.) {
                return Err("Invalid group transform".into());
            }
            let mut center = [0.0_f64;3];
            for id in &ids {
                let object = objects.get(id).ok_or("Selection contains an unknown object")?;
                for axis in 0..3 { center[axis] += object.position[axis] as f64; }
            }
            let origin = pivot.unwrap_or_else(|| center.map(|v| (v / ids.len() as f64) as f32));
            for id in ids {
                let object = find_mut(objects,&id)?;
                if yaw == 0. && scale == 1. {
                    for i in 0..3 { object.position[i] += offset[i]; }
                } else {
                    let local = std::array::from_fn(|i| (object.position[i]-origin[i])*scale);
                    let rotated = rotate_y(local,yaw);
                    object.position = std::array::from_fn(|i| origin[i]+rotated[i]+offset[i]);
                    object.yaw = (object.yaw+yaw)%360.;
                    object.scale *= scale;
                }
            }
        }
        Op::Add{object}=>insert(objects,object)?,
        Op::Set{id,position,yaw,scale,color,variant}=>{
            let o=find_mut(objects,&id)?;
            if let Some(v)=variant{o.variant=Some(v);}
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
        Op::Furnish{id,room,seed}=>{
            let o=find_mut(objects,&id)?;
            if !blocks::habitable(&o.prefab){return Err("Choose an enclosed modular bay".into())}
            interiors::assign(o,room,seed)?;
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
        Op::Compose(r)=>spatial::build(objects,r)?,
        Op::Generate(recipe)=>world::generate(objects,recipe)?,
        Op::Clear=>objects.clear(),
        Op::Lift{..}|Op::Kit(_)|Op::Basin(_)|Op::Transit(_)|Op::Forge(_)|Op::FacadeKit(_)|Op::Scheme(_)|Op::Arrange(_)|Op::PreferRooms(_)|Op::PreferProps(_)|Op::ResetPropTaste|Op::ResetRoomTaste|Op::PreferTower(_)|Op::ResetTowerTaste|Op::Prefer(_)|Op::ResetTaste|Op::Loft(_)|Op::Skyline(_)|Op::Build(_)|Op::Timeline{..}|Op::Key{..}|Op::AddParts{..}|Op::ImportModel{..}|Op::DeriveModel{..}|Op::DefineModel{..}|Op::EditPart{..}|Op::ModelLevel{..}|Op::Remember{..} | Op::ImportAssembly{..} | Op::Stamp{..} => return Err("Operation needs a project transaction.".into()),
    }
    Ok(())
}

#[derive(Debug, Serialize)]
struct Instance { id:std::sync::Arc<str>, p:V, s:V, r:V, yaw:f32, color:String }
#[derive(Debug, Serialize)]
struct Batch {
    signature: String,
    shape: String,
    instances: Vec<Instance>,
    #[serde(skip_serializing_if="Vec::is_empty")] heights:Vec<f32>,
    #[serde(skip)]
    chunk: Chunk,
}
type Batches=BTreeMap<String,Batch>;
type Chunk = (i32, i32);

fn object_chunk(object: &Object) -> Chunk {
    ((object.position[0] / CHUNK).floor() as i32, (object.position[2] / CHUNK).floor() as i32)
}

fn save_project(path:&Path,project:&Project)->Result<()> {
    let tmp=path.with_extension(format!("{}.tmp",std::process::id()));
    let result=(||->io::Result<()>{
        let mut f=io::BufWriter::new(fs::File::create(&tmp)?);
        serde_json::to_writer_pretty(&mut f,project)?;
        f.write_all(b"\n")?;
        f.flush()?;
        if f.get_ref().metadata()?.len()>8_000_000{return Err(io::Error::other("Project exceeds 8 MB"))}
        f.get_ref().sync_all()?;
        drop(f);
        fs::rename(&tmp,path)
    })();
    if let Err(err)=result{let _=fs::remove_file(&tmp); return Err(format!("Save failed: {err}"));}
    Ok(())
}
fn limited_push<T>(history:&mut Vec<T>,item:T) {
    if history.len()>=HISTORY {history.remove(0);}
    history.push(item);
}

struct State { assets:Option<assets::Store>, project:Project, path:PathBuf, batches:Batches, undo:Vec<Project>, redo:Vec<Project>, last_delta:Option<(u64,Vec<u8>)> }
impl State {
    fn open(path:PathBuf,empty:bool)->Result<Self>{
        let mut project=if path.exists(){
            if fs::metadata(&path).map_err(|e|e.to_string())?.len()>8_000_000 {return Err("Project exceeds 8 MB".into());}
            serde_json::from_slice::<Project>(&fs::read(&path).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?
        }else if empty {Project::empty()} else {Project::example()};
        if project.format!=1 {return Err("Unsupported project format".into());}
        builder::load(&mut project)?;motion::validate(&project)?;
        validate_objects(&project.objects)?;
        library::validate_library(&project.assemblies)?;
        let batches=compile(&project.objects, None)?;
        if !path.exists(){save_project(&path,&project)?;}
        Ok(Self{assets:None,project,path,batches,undo:vec![],redo:vec![],last_delta:None})
    }
    fn stats(&self)->Value {
        json!({"project":self.path.file_stem().and_then(|v|v.to_str()).unwrap_or("Scene"),"objects":self.project.objects.len(),
            "instances":self.batches.values().map(|b|b.instances.len()).sum::<usize>(),
            "batches":self.batches.len(),"chunk_m":CHUNK,"assemblies":self.project.assemblies.len()})
    }
    fn recipes(&self)->Value {
        Value::Array(self.project.assemblies.iter().map(|(id,a)|
            json!({"id":id,"name":a.name,"count":a.members.len()})).collect())
    }
    fn snapshot(&self)->Value{
        json!({"recipes":self.recipes(),"revision":self.project.revision,"objects":self.project.objects,"batches":self.batches,
            "stats":self.stats(),"undo":!self.undo.is_empty(),"redo":!self.redo.is_empty()})
    }
    fn check_revision(&self,base:u64)->Result<()>{
        if base==self.project.revision {Ok(())} else {Err(format!("Stale revision {base}; current is {}",self.project.revision))}
    }
    fn commit(&mut self,mut project:Project,direction:i8)->Result<Value>{
        let start=Instant::now();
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
        project.revision = self.project.revision.checked_add(1).ok_or("Revision limit")?;
        save_project(&self.path, &project)?;
        let changed_batches: BTreeMap<_, _> = rebuilt.iter()
            .filter(|(key, batch)| self.batches.get(*key).is_none_or(|previous| previous.signature != batch.signature))
            .collect();
        let removed_batches: Vec<_> = self.batches.iter()
            .filter(|(key, batch)| dirty.contains(&batch.chunk) && !rebuilt.contains_key(*key))
            .map(|(key, _)| key)
            .collect();
        let diff = json!({"objects": changes, "removed": removed, "batches": changed_batches, "removed_batches": removed_batches});
        let mut previous = std::mem::replace(&mut self.project, project);
        for o in previous.objects.values_mut(){o.resolved=None;}
        if !dirty.is_empty() {
            self.batches.retain(|_, batch| !dirty.contains(&batch.chunk));
            self.batches.extend(rebuilt);
        }
        match direction{
            -1=>{self.undo.pop(); limited_push(&mut self.redo,previous);}
            1=>{self.redo.pop(); limited_push(&mut self.undo,previous);}
            _=>{limited_push(&mut self.undo,previous);self.redo.clear();}
        }
        Ok(json!({"recipes":self.recipes(),"revision":self.project.revision,"diff":diff,"stats":self.stats(),"undo":!self.undo.is_empty(),"redo":!self.redo.is_empty(),"commit_ms":start.elapsed().as_secs_f64()*1000.}))
    }
    fn prepare(&self,e:Edit)->Result<Project>{
        self.check_revision(e.base_revision)?;
        if e.ops.is_empty()||e.ops.len()>256{return Err("Use 1 to 256 ops per batch".into());}
        let mut next=self.project.clone();
        for op in e.ops {
            if matches!(&op,Op::Loft(_)|Op::Skyline(_)|Op::Build(_)|Op::Snap{..}|Op::Transform{..}|Op::Remember{..}|Op::Generate(_)){builder::hydrate(&mut next)?;}
            match op {
                Op::PreferProps(v)=>next.prop_taste.props(v)?,
                Op::ResetPropTaste=>next.prop_taste=Default::default(),
                Op::PreferRooms(v)=>next.room_taste.rooms(v)?,
                Op::ResetRoomTaste=>next.room_taste=Default::default(),
                Op::PreferTower(v)=>next.architecture_taste.train(v)?,
                Op::ResetTowerTaste=>next.architecture_taste=Default::default(),
                Op::Prefer(v)=>next.taste.train(v)?,
                Op::ResetTaste=>next.taste=Default::default(),
                Op::Loft(r)=>loft::build(&mut next,r)?,
                Op::Skyline(r)=>skyline::build(&mut next,r)?,
                Op::Build(b)=>blocks::build(&mut next,b)?,
                Op::ImportModel{id,key,detail,scale,paint}=>{
                    if next.models.contains_key(&id){return Err("Choose a new family ID".into())}
                    let db=self.assets()?;
                    let definition=if let Some(name)=key.strip_prefix("stock:"){
                        stock::load(name,detail.unwrap_or(4),&paint,scale.unwrap_or(1.))?
                    }else{
                        if detail.is_some()||scale.is_some()||!paint.is_empty(){return Err("Use procedural controls on stock keys only".into())}
                        db.load(&key)?
                    };
                    builder::define(&mut next,id,definition)?;
                }
                Op::DeriveModel{id,source,patches}=>builder::derive(&mut next,id,source,patches)?,
                Op::Timeline{fps,frames,tracks}=>{
                    if let Some(v)=fps{next.timeline.fps=v;}
                    if let Some(v)=frames{next.timeline.frames=v;}
                    for (id,t) in tracks.unwrap_or_default(){if let Some(t)=t{next.timeline.tracks.insert(id,t);}else{next.timeline.tracks.remove(&id);}}
                }
                Op::Key{id,frame,value}=>motion::key(&mut next,id,frame,value)?,
                Op::Clear=>{next.objects.clear();next.timeline=Default::default();}
                Op::Kit(r)=>r.build(&mut next)?,
                Op::Basin(r)=>{r.build(&mut next)?;},
                Op::Transit(r)=>r.build(&mut next)?,
                Op::Forge(r)=>r.build(&mut next)?,
                Op::FacadeKit(r)=>r.build(&mut next)?,
                Op::Scheme(r)=>r.build(&mut next)?,
                Op::Lift{id,floor}=>scheme::call(&mut next,&id,floor)?,
                Op::Arrange(r)=>arrange::arrange(&mut next,r)?,
                Op::AddParts{model,nodes,count,step}=>builder::append(&mut next,model,nodes,count.unwrap_or(1),step)?,
                Op::DefineModel{id,definition}=>builder::define(&mut next,id,definition)?,
                Op::EditPart{model,part,instance,patch,reset}=>builder::edit(&mut next,model,part,instance,patch,reset)?,
                Op::ModelLevel{id,level}=>{let o=find_mut(&mut next.objects,&id)?;o.level=Some(level);o.resolved=None;},
                Op::Remember { id, name, ids } => library::remember(&mut next,id,name,ids)?,
                Op::ImportAssembly { id, assembly } => library::put(&mut next.assemblies,id,assembly)?,
                Op::Stamp { id, assembly, position, yaw, scale, count, spacing } =>
                    library::stamp(&mut next,library::Placement { id, assembly, position, yaw, scale, count, spacing })?,
                other => apply(&mut next.objects,other)?,
            }
        }
        builder::hydrate(&mut next)?;
        motion::validate(&next)?;
        Ok(next)
    }
    fn edit(&mut self,e:Edit)->Result<Value>{
        let next=self.prepare(e)?;
        self.commit(next,0)
    }
    fn history(&mut self,e:AtRevision,direction:i8)->Result<Value>{
        self.check_revision(e.base_revision)?;
        let mut next=if direction<0{self.undo.last()}else{self.redo.last()}.ok_or("No more history")?.clone();
        builder::hydrate(&mut next)?;
        self.commit(next,direction)
    }
}

fn header(n:&str,v:&str)->Header{Header::from_bytes(n.as_bytes(),v.as_bytes()).expect("static header")}
fn respond(req:Request,code:u16,mime:&str,body:Vec<u8>){
    let response=Response::from_data(body).with_status_code(StatusCode(code))
        .with_header(header("Content-Type",mime)).with_header(header("Cache-Control","no-store"))
        .with_header(header("X-Content-Type-Options","nosniff"))
        .with_header(header("Content-Security-Policy","default-src 'self'; script-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data: blob:; connect-src 'self'; object-src 'none'; frame-ancestors 'none'"));
    let _=req.respond(response);
}
fn json_response(req:Request,code:u16,v:Value){respond(req,code,"application/json",serde_json::to_vec(&v).unwrap());}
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
fn handle(mut req:Request,state:&mut State,host:&str,ushbar:Option<&str>) {
    let origin=format!("http://{host}");
    if request_header(&req,"host")!=Some(host) || request_header(&req,"origin").is_some_and(|v|v!=origin) {
        json_response(req,403,json!({"error":"Use the bound loopback address."}));return;
    }
    let url=req.url().split('?').next().unwrap_or("").to_string();
    if url=="/mcp" && let Some(auth)=ushbar {
        if req.method()!=&Method::Post || request_header(&req,"origin").is_some() ||
            request_header(&req,"authorization")!=Some(auth) ||
            !request_header(&req,"content-type").is_some_and(|v|v.split(';').next()==Some("application/json")){
            json_response(req,403,json!({"error":"Local MCP authorization required"}));return;
        }
        match body::<Value>(&mut req){
            Ok(v) if v.is_object()=>match mcp::respond(v,state,host){
                Some(reply)=>json_response(req,200,reply),
                None=>respond(req,202,"application/json",vec![])
            },
            _=>json_response(req,400,json!({"error":"Invalid MCP request"}))
        }
        return;
    }
    if req.method()==&Method::Get{
        let asset:Option<(&str,&[u8])>=match url.as_str(){
            "/"=>Some(("text/html; charset=utf-8",include_bytes!("../web/index.html"))),
            "/lab"=>Some(("text/html; charset=utf-8",include_bytes!("../web/lab.html"))),
            "/waterfront.js"=>Some(("text/javascript; charset=utf-8",include_bytes!("../web/waterfront.js"))),
            "/lab.js"=>Some(("text/javascript; charset=utf-8",include_bytes!("../web/lab.js"))),
            "/app.js"=>Some(("text/javascript; charset=utf-8",include_bytes!("../web/app.js"))),
            "/style.css"=>Some(("text/css; charset=utf-8",include_bytes!("../web/style.css"))),
            "/vendor/three.min.js"=>Some(("text/javascript; charset=utf-8",include_bytes!("../web/vendor/three.min.js"))),
            "/vendor/three-LICENSE.txt"=>Some(("text/plain; charset=utf-8",include_bytes!("../web/vendor/three-LICENSE.txt"))),
            _=>None,
        };
        if let Some((mime,data))=asset{respond(req,200,mime,data.to_vec());return;}
        match url.as_str(){
            "/api/lab/city"=>respond(req,200,"application/octet-stream",compiler::city()),
            "/api/health"=>json_response(req,200,json!({"engine":"speedrun-maker","format":1,"revision":state.project.revision})),
            "/api/scene"=>json_response(req,200,state.snapshot()),
            "/api/project"=>json_response(req,200,serde_json::to_value(&state.project).unwrap()),
            "/api/search"=>{
                let query=library::param(req.url(),"q");
                let limit=library::param(req.url(),"limit").parse::<usize>().unwrap_or(5).clamp(1,24);
                json_response(req,200,library::search(&state.project,&query,limit));
            }
            "/api/objects"=>{
                let query=library::param(req.url(),"q");
                let limit=library::param(req.url(),"limit").parse::<usize>().unwrap_or(12).clamp(1,300);
                json_response(req,200,library::object_search(&state.project,&query,limit));
            }
            "/api/timeline"=>{
                let start=library::param(req.url(),"start").parse::<u32>().unwrap_or(0);
                let t=&state.project.timeline;
                let samples=(start..start.saturating_add(48).min(t.frames)).map(|f|t.sample(f)).collect::<Result<Vec<_>>>();
                match samples{Ok(rows)=>json_response(req,200,json!({"revision":state.project.revision,"fps":t.fps,"frames":t.frames,"start":start,"rows":rows})),Err(e)=>json_response(req,400,json!({"error":e}))}
            }
            "/api/assets"|"/api/asset"=>{
                let data=if url=="/api/asset"{
                    state.assets().and_then(|db|db.load(&library::param(req.url(),"key"))).map(|d|json!({"definition":d}))
                }else if let Some(db)=&state.assets && library::param(req.url(),"stock")=="1"{
                    db.stock(&library::param(req.url(),"q"),12,library::param(req.url(),"offset").parse().unwrap_or(0),true).map(|mut v|{v["enabled"]=json!(true);v})
                }else if let Some(db)=&state.assets{db.search(&library::param(req.url(),"q"),24)}
                else{Ok(json!({"enabled":false,"matches":[]}))};
                match data{Ok(v)=>json_response(req,200,v),Err(e)=>json_response(req,422,json!({"error":e}))}
            }
            "/api/models"=>json_response(req,200,json!({"revision":state.project.revision,"models":state.project.models})),
            "/api/assembly"=>{
                let id=library::param(req.url(),"id");
                if let Some(assembly)=state.project.assemblies.get(&id) {
                    json_response(req,200,json!({"id":id,"assembly":assembly}));
                } else {
                    json_response(req,404,json!({"error":"Assembly not found"}));
                }
            }
            "/api/changes"=>{
                let since=req.url().split_once("?since=").and_then(|(_,q)|q.parse::<u64>().ok());
                if since==Some(state.project.revision) {
                    json_response(req,200,json!({"current":true}));
                } else if let Some((base,data))=&state.last_delta && since==Some(*base) {
                    respond(req,200,"application/json",data.clone());
                } else {
                    json_response(req,200,json!({"reload":true}));
                }
            },
            "/api/thumbnail"=>{
                let id=library::param(req.url(),"id");
                match vision::thumbnail(&id){
                    Ok(bytes)=>respond(req,200,"image/jpeg",bytes),
                    Err(_)=>json_response(req,404,json!({"error":"Unknown prefab"})),
                }
            }
            "/api/preview"=>{
                let param=|key|library::param(req.url(),key);
                let id=param("id");
                let result=(||->Result<Value>{
                    state.check_revision(param("revision").parse().map_err(|_|"Expected revision")?)?;
                    let view=serde_json::from_value(json!(param("view"))).map_err(|_|"Invalid view")?;
                    vision::scene(&state.project,(!id.is_empty()).then_some(id.as_str()),view,param("lighting")=="true",json!({"revision":state.project.revision}))
                })();
                match result {
                    Ok(data)=>json_response(req,200,data),
                    Err(error)=>json_response(req,422,json!({"error":error})),
                }
            }
            "/api/modules"=>json_response(req,200,kit::catalog("",24,0,32).unwrap()),
            "/api/kits"=>json_response(req,200,library::search_kits("",128)),
            "/api/catalog"=>{
                let rows:Vec<_>=catalog().iter().map(|p|{
                    let (lo,hi)=bounds(&Object::new("preview",&p.id,[0.;3])).unwrap();
                    json!({"id":p.id,"name":p.name,"category":p.category,"parts":facade::model(&Object::new("preview",&p.id,[0.;3])).unwrap().parts.len(),"bounds":{"min":lo,"max":hi}})
                }).collect();
                json_response(req,200,json!({"catalog":rows,"profiles":loft::profiles()}));
            }
            "/favicon.ico"=>respond(req,204,"image/x-icon",vec![]),
            _=>json_response(req,404,json!({"error":"Not found"}))
        }
        return;
    }
    if req.method()!=&Method::Post || request_header(&req,"x-speedrun-maker")!=Some("1") ||
        !request_header(&req,"content-type").is_some_and(|v|v.starts_with("application/json")){
        json_response(req,403,json!({"error":"Native edits require JSON and the maker header."}));return;
    }
    if url=="/api/assets"{
        let result=body::<assets::Save>(&mut req).and_then(|save|state.assets.as_mut().ok_or("Library disabled")?.save(save));
        match result{Ok(v)=>json_response(req,200,v),Err(e)=>json_response(req,422,json!({"error":e}))}
        return;
    }
    if url=="/api/model-preview" {
        let result=body::<builder::Preview>(&mut req).and_then(builder::preview);
        match result { Ok(data)=>json_response(req,200,data),Err(e)=>json_response(req,422,json!({"error":e})) }
        return;
    }
    if url=="/api/selection" {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Selection { revision:u64, ids:Vec<String>, view:vision::View, lighting:bool }
        let result=body::<Selection>(&mut req).and_then(|query|{
            state.check_revision(query.revision)?;
            vision::selection(&state.project,&query.ids,query.view,query.lighting,json!({"revision":query.revision}))
        });
        match result {
            Ok(data)=>json_response(req,200,data),
            Err(error)=>json_response(req,422,json!({"error":error})),
        }
        return;
    }
    if url=="/api/module-sheet" {
        #[derive(Deserialize)] #[serde(deny_unknown_fields)]
        struct Sheet{style:String,page:usize}
        match body::<Sheet>(&mut req).and_then(|s|kit::sheet(&s.style,s.page)){
            Ok(data)=>json_response(req,200,data),
            Err(error)=>json_response(req,422,json!({"error":error})),
        }
        return;
    }
    if url=="/api/elevations" {
        match body::<scheme::elevation::Samples>(&mut req).and_then(|s|s.render()){
            Ok(data)=>json_response(req,200,data),
            Err(error)=>json_response(req,422,json!({"error":error})),
        }
        return;
    }
    if url=="/api/walk" {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Walk {id:String,revision:u64}
        let result=body::<Walk>(&mut req).and_then(|query|{
            state.check_revision(query.revision)?;
            let mut plan=circulation::inspect(&state.project,&query.id,true)?;
            let base=query.id.rsplit_once('-').ok_or("Select a tower floor")?.0;
            plan["tower"]=circulation::routes(&state.project,base)?;
            Ok(plan)
        });
        match result{
            Ok(data)=>json_response(req,200,data),
            Err(error)=>json_response(req,422,json!({"error":error})),
        }
        return;
    }
    if url=="/api/choices" {
        match body::<rank::Query>(&mut req).and_then(|q|rank::choices(&state.project,q,true)){
            Ok(data)=>json_response(req,200,data),
            Err(error)=>json_response(req,422,json!({"error":error})),
        }
        return;
    }
    if url=="/api/draft" {
        let result=body::<Edit>(&mut req).and_then(|edit|{
            let next=state.prepare(edit)?;
            validate_objects(&next.objects)?;
            let mut plan=next.objects.values().find(|o|o.id.ends_with("-0-0")&&!state.project.objects.contains_key(&o.id)&&next.objects.contains_key(&format!("{}-core",o.id))).and_then(|o|circulation::inspect(&next,&o.id,true).ok());
            if let Some(ref mut v)=plan{
                let base=v["floor"].as_str().unwrap().strip_suffix("-0-0").unwrap().to_owned();
                let mut summary=vec![];
                for i in 0..2{
                    let tower=format!("{base}-{i}");
                    if next.objects.contains_key(&format!("{tower}-0-core")){summary.push(circulation::routes(&next,&tower)?)}
                }
                v["routes"]=json!(summary);
            }
            let changed:Objects=next.objects.into_iter()
                .filter(|(id,o)|state.project.objects.get(id)!=Some(o)).collect();
            let parts=validate_objects(&changed)?;
            if parts>24000 {return Err("Preview exceeds 24,000 primitives".into());}
            Ok(json!({"batches":compile(&changed,None)?,"objects":changed.len(),"parts":parts,"sources":changed,"plan":plan}))
        });
        match result {
            Ok(data)=>json_response(req,200,data),
            Err(error)=>json_response(req,422,json!({"error":error})),
        }
        return;
    }
    let base=state.project.revision;
    let result=match url.as_str(){
        "/api/edit"=>body::<Edit>(&mut req).and_then(|e|state.edit(e)),
        "/api/undo"=>body::<AtRevision>(&mut req).and_then(|e|state.history(e,-1)),
        "/api/redo"=>body::<AtRevision>(&mut req).and_then(|e|state.history(e,1)),
        _=>{json_response(req,404,json!({"error":"Not found"}));return;}
    };
    match result {
        Ok(v)=>{
            let data=serde_json::to_vec(&v).unwrap();
            state.last_delta=Some((base,data.clone()));
            respond(req,200,"application/json",data);
        }
        Err(e)=>json_response(req,if e.starts_with("Stale revision"){409}else{422},json!({"error":e})),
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
    let mut ushbar=None;
    let mut project_set=false;
    let mut asset_path=None;
    let mut path=PathBuf::from("projects/floodgate.json");
    while let Some(arg)=args.next(){
        match arg.as_str(){
            "--asset-db"=>asset_path=Some(PathBuf::from(args.next().ok_or("Missing library path")?)),
            "--port"=>port=args.next().ok_or("Missing port")?.parse().map_err(|_|"Invalid port")?,
            "--project"=>{path=PathBuf::from(args.next().ok_or("Missing project path")?);project_set=true;}
            "--catalog-json"=>{
                let mut entries=Vec::new();
                for item in catalog(){
                    entries.push(facade::model(&Object::new("thumbnail",&item.id,[0.;3]))?);
                }
                return serde_json::to_writer(io::stdout().lock(),&entries).map_err(|e|e.to_string());
            }
            "--benchmark"=>return benchmark(),
            "--empty"=>empty=true,
            "--mcp"=>virtual_mcp=true,
            "--ushbar"=>{
                let key=std::env::var("USHBAR_MCP_SPEEDRUN").map_err(|_|"Missing USHBAR_MCP_SPEEDRUN")?;
                if !(32..=128).contains(&key.len())||!key.bytes().all(|v|v.is_ascii_alphanumeric()||v==b'-'||v==b'_'){return Err("Expected a dedicated random base64url token".into())}
                ushbar=Some(format!("Bearer {key}"));
            },
            _=>return Err(format!("Unknown option {arg}")),
        }
    }
    if (virtual_mcp||ushbar.is_some())&&!project_set{return Err("Virtual MCP requires an explicitly pinned --project path.".into());}
    if let Some(parent)=path.parent().filter(|p|!p.as_os_str().is_empty()){fs::create_dir_all(parent).map_err(|e|e.to_string())?;}
    let filename=path.file_name().and_then(|x|x.to_str()).ok_or("Expected a project file path")?;
    let lock_path=path.with_file_name(format!("{filename}.lock"));
    let lock=fs::OpenOptions::new().read(true).write(true).create(true).truncate(false).open(lock_path).map_err(|e|e.to_string())?;
    lock.try_lock().map_err(|e|format!("Project already open or locked: {e}"))?;
    let mut state=State::open(path,empty)?;
    if let Some(db)=asset_path{state.assets=Some(assets::Store::open(&db)?);}
    else if !virtual_mcp && ushbar.is_none() && let Some(db)=assets::default_path(){
        match assets::Store::open(&db){Ok(store)=>state.assets=Some(store),Err(e)=>eprintln!("Library disabled: {e}")}
    }
    let server=Server::http(("127.0.0.1",port)).map_err(|e|e.to_string())?;
    let host=server.server_addr().to_ip().ok_or("Missing loopback address")?.to_string();
    if virtual_mcp {
        use std::sync::{Arc, Mutex};
        let scene=Arc::new(Mutex::new(state));
        let browser=Arc::clone(&scene);
        let address=host.clone();
        std::thread::spawn(move||{
            for req in server.incoming_requests(){
                if let Ok(mut state)=browser.lock(){handle(req,&mut state,&address,ushbar.as_deref());}
            }
        });
        eprintln!("Phanes Speedrun virtual scene http://{host}");
        mcp::serve(scene,&host)
    } else {
        println!("Phanes Speedrun http://{host}");
        io::stdout().flush().map_err(|e|e.to_string())?;
        for req in server.incoming_requests(){handle(req,&mut state,&host,ushbar.as_deref());}
        Ok(())
    }
}
fn main(){
    if let Err(e)=run(){eprintln!("{e}");std::process::exit(1);}
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test] fn all_prefabs_valid(){
        let mut ids=std::collections::BTreeSet::new();
        assert_eq!(catalog().len(),172);
        for (id,kit) in library::kits(){
            assert!(!kit.members.is_empty());
            let mut project=Project::empty();
            library::stamp(&mut project,library::Placement{
                id:"test".into(),assembly:id.clone(),position:[0.;3],yaw:90.,scale:1.,
                count:[2,2],spacing:[20.,20.]
            }).unwrap();
            assert_eq!(project.objects.len(),kit.members.len()*4);
            validate_objects(&project.objects).unwrap();
        }
        for f in catalog(){
            assert!(ids.insert(&f.id)); assert!(!f.parts.is_empty());
            assert!(f.parts.iter().all(|p|matches!(p.shape.as_str(),"box"|"cylinder"|"sphere"|"cone"|"torus"|"pane")&&valid_color(&p.color)&&p.s.iter().all(|x|*x>0.)));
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
            id: "moving".into(), variant:None, position: Some([0., 1., 33.]), yaw: Some(37.),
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
