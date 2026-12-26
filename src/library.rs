use super::*;

pub(super) const MAX_RECIPES: usize = 128;
pub(super) const MAX_MEMBERS: usize = 64;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Assembly {
    pub(super) name: String,
    pub(super) members: Vec<Object>,
}
pub(super) type Library = BTreeMap<String, Assembly>;

pub(super) fn validate_library(library: &Library) -> Result<()> {
    if library.len() > MAX_RECIPES { return Err(format!("Keep at most {MAX_RECIPES} assemblies.")); }
    for (id, assembly) in library {
        if !valid_id(id) || !(1..=80).contains(&assembly.name.chars().count())
            || assembly.name.chars().any(char::is_control)
            || !(1..=MAX_MEMBERS).contains(&assembly.members.len()) {
            return Err(format!("Invalid assembly '{id}'"));
        }
        let mut members = Objects::new();
        for member in &assembly.members { if member.resolved.is_some(){return Err("Use pattern to repeat project models".into());} insert(&mut members, member.clone())?; }
        validate_objects(&members)?;
    }
    Ok(())
}

pub(super) fn put(library: &mut Library, id: String, assembly: Assembly) -> Result<()> {
    if library.contains_key(&id) { return Err(format!("Assembly '{id}' already exists")); }
    library.insert(id, assembly);
    validate_library(library)
}

pub(super) fn remember(project: &mut Project, id: String, name: String, ids: Vec<String>) -> Result<()> {
    if !(1..=MAX_MEMBERS).contains(&ids.len()) { return Err(format!("Choose 1 to {MAX_MEMBERS} objects.")); }
    let anchor = project.objects.get(&ids[0]).ok_or("Assembly anchor was not found.")?.position;
    let members = ids.iter().map(|id| {
        let mut object = project.objects.get(id).ok_or_else(|| format!("Object '{id}' was not found."))?.clone();
        for (axis, offset) in object.position.iter_mut().enumerate() { *offset -= anchor[axis]; }
        Ok(object)
    }).collect::<Result<_>>()?;
    put(&mut project.assemblies, id, Assembly { name, members })
}

pub(super) fn kits()->&'static Library {
    static KITS:OnceLock<Library>=OnceLock::new();
    KITS.get_or_init(||{
        type Row=(String,f32,f32,f32,f32);
        let source:BTreeMap<String,Vec<Row>>=serde_json::from_str(include_str!("kits.json")).expect("built-in kits");
        source.into_iter().map(|(name,rows)|{
            let members=rows.into_iter().enumerate().map(|(i,(model,x,y,z,yaw))|{
                let mut object=Object::new(&format!("part-{i}"),&model,[x,y,z]);
                object.yaw=yaw;
                object
            }).collect();
            (format!("kit:{name}"),Assembly{name:name.replace('-', " "),members})
        }).collect()
    })
}

pub(super) fn search_kits(query:&str,limit:usize)->Value {
    let words=terms(query);
    let matches:Vec<_>=kits().iter().filter(|(id,kit)|words.iter().all(|word|{
        id.contains(word)||kit.members.iter().any(|m|m.prefab.contains(word)||related(&m.prefab,word))
    })).take(limit).map(|(id,kit)|{
        let mut lo=[f32::INFINITY;3];
        let mut hi=[f32::NEG_INFINITY;3];
        for member in &kit.members{
            let (min,max)=bounds(member).expect("validated kit member");
            for i in 0..3{lo[i]=lo[i].min(min[i]);hi[i]=hi[i].max(max[i]);}
        }
        let size:V=std::array::from_fn(|i|((hi[i]-lo[i])*100.).ceil()/100.);
        json!({"id":id,"name":kit.name,"count":kit.members.len(),"kind":"kit","size_m":size})
    }).collect();
    json!({"matches":matches,"total":kits().len()})
}

pub(super) fn once() -> [usize; 2] { [1, 1] }

pub(super) struct Placement {
    pub(super) id: String,
    pub(super) assembly: String,
    pub(super) position: V,
    pub(super) yaw: f32,
    pub(super) scale: f32,
    pub(super) count: [usize; 2],
    pub(super) spacing: [f32; 2],
}
pub(super) fn stamp(project: &mut Project, p: Placement) -> Result<()> {
    let [nx,nz] = p.count;
    if !valid_id(&p.id) || nx == 0 || nz == 0 || nx > 128 || nz > 128 || nx * nz > 4096 {
        return Err("Use a valid prefix and a grid of up to 4,096 assemblies.".into());
    }
    if !p.spacing.iter().all(|s| range(*s,-1000.,1000.)) { return Err("Invalid assembly spacing.".into()); }
    let assembly = project.assemblies.get(&p.assembly).or_else(||kits().get(&p.assembly)).ok_or_else(|| format!("Unknown assembly '{}'", p.assembly))?;
    if assembly.members.len() * nx * nz + project.objects.len() > MAX_OBJECTS { return Err("Assembly stamp exceeds the scene object limit.".into()); }
    for z in 0..nz { for x in 0..nx {
        for (i, member) in assembly.members.iter().enumerate() {
            let mut new = member.clone();
            new.id = format!("{}-{}-{}-{}",p.id,x,z,i);
            let offset = rotate_y(member.position.map(|u| u*p.scale),p.yaw);
            new.position = [p.position[0]+offset[0]+x as f32*p.spacing[0],p.position[1]+offset[1],p.position[2]+offset[2]+z as f32*p.spacing[1]];
            new.yaw += p.yaw;
            new.scale *= p.scale;
            insert(&mut project.objects,new)?;
        }
    }}
    Ok(())
}

// Related terms are weak matches. Exact IDs and names always score higher.
fn related(id: &str, word: &str) -> bool {
    static INDEX: OnceLock<BTreeMap<&str, Vec<&str>>> = OnceLock::new();
    let index = INDEX.get_or_init(|| {
        let mut index: BTreeMap<_, Vec<_>> = BTreeMap::new();
        for (words, assets) in [
            ("ac hvac air conditioner cooling aircon", "condenser twin-condenser fan-grille compressor"),
            ("apartment residential housing flats home", "apartment-stack twin-tower balcony curtain-window"),
            ("skyscraper skyline highrise", "twin-tower apartment-stack"),
            ("facade exterior", "wall-panel window-bay door-bay corner-bay balcony"),
            ("hallway passage tunnel", "corridor catwalk"),
            ("stairs staircase steps", "stair-flight pool-stairs"),
            ("dock harbor harbour marina port quay", "pier ferry-stop ferry mooring-ring rope"),
            ("boat ship watercraft", "ferry"),
            ("rail train transit tracks", "rail-track railway-pier elevated-platform"),
            ("street lighting light lamp", "street-lamp floodlight service-lantern"),
            ("seat seating sit", "chair bench stool"),
            ("office workspace", "desk chair shelf cabinet"),
            ("storage container", "cabinet shelf tool-crate barrel"),
            ("garden greenery vegetation plants", "rooftop-garden potted-palm palm hedge shrub planter-bed small-tree citrus-tree reed-cluster"),
            ("tropical jungle", "palm potted-palm citrus-tree"),
            ("power electric electricity", "transformer substation meter-box cable-tray"),
            ("plumbing pipes hydraulic", "elbow-pipe drain-pipe valve pump pressure-vessel"),
            ("ventilation vents", "vent-stack duct fan-grille"),
            ("construction road safety", "traffic-cone safety-barrier road-sign bollard"),
            ("person people npc figure character", "human-scale mannequin maintenance-worker ferry-pilot diver cyborg-operator security-guard technician dock-worker silhouette"),
            ("robot android cyberpunk", "cyborg-operator"),
            ("underwater abyss submarine", "diver circular-hatch observation-window pool-bulkhead"),
            ("pool liminal aquatic", "waterpark-hall pool-stairs tiled-column flooded-basin water-plane"),
            ("flood drainage canal", "floodgate canal-wall floodwall-overlook storm-inlet pump-room flooded-basin"),
            ("medical hospital", "clinic-intake bed trolley"),
        ] {
            for word in words.split_whitespace() {
                index.entry(word).or_default().extend(assets.split_whitespace());
            }
        }
        index
    });
    index.get(word).is_some_and(|ids| ids.contains(&id))
}

fn terms(query: &str) -> Vec<String> {
    query.split(|c: char| !c.is_alphanumeric()).filter(|s| !s.is_empty()).take(8)
        .map(str::to_ascii_lowercase).collect()
}
fn score(id: &str, name: &str, category: &str, words: &[String]) -> Option<usize> {
    let id = id.to_ascii_lowercase();
    let name = name.to_lowercase();
    let category = category.to_lowercase();
    words.iter().try_fold(0, |sum, word| {
        let w = word.as_str();
        let weight = if id == w { 18 }
        else if matches!((w, id.as_str()), ("ac" | "hvac" | "conditioner", "condenser") | ("dock", "pier") | ("stairs", "stair-flight")) { 14 }
        else if w.len() <= 2 && related(&id,w) { 6 }
        else if w == "ac" { return None; }
        else if id.starts_with(w) { 9 } else if id.contains(w) { 5 }
        else if name.contains(w) { 4 } else if category.contains(w) { 2 }
        else if related(&id,w) { 1 } else { return None; };
        Some(sum + weight)
    })
}
pub(super) fn search(project: &Project, query: &str, limit: usize) -> Value {
    let words = terms(query);
    let mut hits = Vec::new();
    for entry in catalog() {
        if let Some(rank) = score(&entry.id, &entry.name, &entry.category, &words) {
            hits.push((rank, &entry.id, entry.name.as_str(), "prefab", entry.parts.len()));
        }
    }
    for (id, recipe) in &project.assemblies {
        if let Some(rank) = score(id, &recipe.name, "assembly", &words) {
            hits.push((rank, id, recipe.name.as_str(), "assembly", recipe.members.len()));
        }
    }
    hits.sort_unstable_by(|a,b| b.0.cmp(&a.0).then_with(|| a.1.cmp(b.1)).then_with(||a.3.cmp(b.3)));
    let count = hits.len();
    let matches: Vec<_> = hits.into_iter().take(limit).map(|(_,id,name,kind,count)| {
        let extents = if kind == "assembly" {
            let mut lo = [f32::INFINITY;3];
            let mut hi = [f32::NEG_INFINITY;3];
            for member in &project.assemblies[id].members {
                if let Ok((min,max))=bounds(member) {
                    for i in 0..3 { lo[i]=lo[i].min(min[i]); hi[i]=hi[i].max(max[i]); }
                }
            }
            Some((lo,hi))
        } else {
            bounds(&Object::new("asset-preview",id,[0.;3])).ok()
        };
        let size_m = extents.map(|(lo,hi)|std::array::from_fn::<_,3,_>(|i|((hi[i]-lo[i])*100.).round()/100.));
        json!({"id":id,"name":name,"kind":kind,"count":count,"size_m":size_m})
    }).collect();
    json!({"revision":project.revision,"total":catalog().len() + project.assemblies.len(),"matchCount":count,"matches":matches})
}

pub(super) fn object_search(project: &Project, query: &str, limit: usize) -> Value {
    let q = query.to_lowercase();
    let matches = project.objects.values().filter(|o|o.id.to_ascii_lowercase().contains(&q)||o.prefab.contains(&q));
    let count = matches.clone().count();
    json!({"revision":project.revision,"total":project.objects.len(),"matchCount":count,"objects":matches.take(limit).collect::<Vec<_>>()})
}

pub(super) fn param(url: &str, key: &str) -> String {
    let Some(raw) = url.split_once('?').and_then(|(_,q)|q.split('&').filter_map(|p|p.split_once('=')).find_map(|(k,v)|(k==key).then_some(v))) else {return String::new();};
    let mut decoded=Vec::with_capacity(raw.len().min(240));
    let mut bytes=raw.bytes();
    while let Some(b)=bytes.next() {
        if decoded.len()>=240 {break;}
        match b {
            b'+'=>decoded.push(b' '),
            b'%'=>{
                let n=bytes.next().and_then(|v|(v as char).to_digit(16));
                let m=bytes.next().and_then(|v|(v as char).to_digit(16));
                if let (Some(a),Some(c))=(n,m){decoded.push((a*16+c) as u8);}
            }
            _=>decoded.push(b),
        }
    }
    String::from_utf8_lossy(&decoded).into_owned()
}
