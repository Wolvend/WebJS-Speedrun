//! Project-local model definitions. Only typed data crosses the virtual scene boundary.
use super::*;
use std::sync::Arc;
pub type Registry = BTreeMap<String, Arc<Definition>>;
pub type Overrides = BTreeMap<String, Patch>;
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(deny_unknown_fields)]
pub struct Patch {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    size: Option<V>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    rotation: Option<V>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    color: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    offset: Option<V>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Node {
    id: String,
    shape: String,
    size: V,
    color: String,
    #[serde(default)]
    parent: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    to: Option<String>,
    #[serde(default)]
    end: V,
    #[serde(default)]
    keep_level: bool,
    #[serde(default)]
    socket: V,
    #[serde(default)]
    pivot: V,
    #[serde(default)]
    offset: V,
    #[serde(default)]
    rotation: V,
    #[serde(default)]
    limits: Option<[V; 2]>,
    #[serde(default)]
    detail: u8,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Definition {
    pub version: u32,
    pub nodes: Vec<Node>,
}
fn merge(a: &mut Patch, b: Patch) {
    if b.size.is_some() {
        a.size = b.size
    }
    if b.offset.is_some() {
        a.offset = b.offset
    }
    if b.rotation.is_some() {
        a.rotation = b.rotation
    }
    if b.color.is_some() {
        a.color = b.color
    }
}
impl Node {
    pub(super) fn name(&self)->&str{&self.id}
    pub(super) fn free(
        id: String,
        shape: String,
        size: V,
        offset: V,
        rotation: V,
        color: String,
        detail: u8,
    ) -> Self {
        Self {
            id,
            shape,
            size,
            offset,
            rotation,
            color,
            detail,
            parent: None,
            to: None,
            end: [0.; 3],
            keep_level: false,
            socket: [0.; 3],
            pivot: [0.; 3],
            limits: None,
        }
    }
    fn patch(&mut self, p: &Patch) {
        if let Some(v) = p.size {
            self.size = v
        }
        if let Some(v) = p.offset {
            self.offset = v
        }
        if let Some(v) = p.rotation {
            self.rotation = v
        }
        if let Some(v) = &p.color {
            self.color = v.clone()
        }
    }
}
type Basis = [V; 3];
const ID: Basis = [[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]];
fn transform(b: Basis, v: V) -> V {
    std::array::from_fn(|i| b[0][i] * v[0] + b[1][i] * v[1] + b[2][i] * v[2])
}
fn angles(b: Basis) -> V {
    let y = b[2][0].clamp(-1., 1.).asin();
    let (x, z) = if b[2][0].abs() < 0.9999999 {
        ((-b[2][1]).atan2(b[2][2]), (-b[1][0]).atan2(b[0][0]))
    } else {
        ((b[1][2]).atan2(b[1][1]), 0.)
    };
    [x, y, z].map(f32::to_degrees)
}
pub(super) fn resolve(def: &Definition, overrides: &Overrides, level: u8) -> Result<Vec<Part>> {
    if def.version != 1 || !(1..=128).contains(&def.nodes.len()) || level > 4 {
        return Err("Use model version 1, 1..128 nodes and detail 0..4".into());
    }
    let mut frames: BTreeMap<&str, (V, V, Basis)> = BTreeMap::new();
    let mut parts = Vec::new();
    for node in &def.nodes {
        let mut n = node.clone();
        if let Some(p) = overrides.get(&n.id) {
            n.patch(p);
        }
        if !valid_id(&n.id)
            || frames.contains_key(n.id.as_str())
            || !matches!(n.shape.as_bytes(), [b'd',b'e',b'c',b'k',b'r'|b's',b'0'..=b'8']) && !matches!(
                n.shape.as_str(),
                "box" | "sphere" | "cylinder" | "cone" | "torus" | "cushion" | "fronds" | "woven" | "pane" | "spines" | "tread" | "oculus" | "rim" | "archcap" | "archrim" | "miterrp" | "miterrn" | "miterlp" | "miterln"
            )
            || !valid_color(&n.color)
            || n.detail > 4
            || n.size.iter().any(|&v| !range(v, 0.001, 1000.))
            || n.socket.iter().chain(&n.pivot).any(|&v| !range(v, -1., 1.))
            || n.offset.iter().any(|&v| !range(v, -1000., 1000.))
            || n.rotation.iter().any(|&v| !range(v, -360., 360.))
        {
            return Err(format!("Invalid or duplicate model part '{}'", n.id));
        }
        if let Some([lo, hi]) = n.limits
            && (0..3).any(|i| {
                !range(lo[i], -360., 360.)
                    || !range(hi[i], lo[i], 360.)
                    || !range(n.rotation[i], lo[i], hi[i])
            })
        {
            return Err(format!("Joint '{}' outside limits", n.id));
        }
        let (center, size, parent) = match &n.parent {
            None => ([0.; 3], [0.; 3], ID),
            Some(id) => *frames
                .get(id.as_str())
                .ok_or_else(|| format!("Parent '{id}' must precede '{}'", n.id))?,
        };
        let mut basis = ID.map(|e| {
            transform(
                if n.keep_level { ID } else { parent },
                rotate_part(e, n.rotation),
            )
        });
        let offset = transform(
            parent,
            std::array::from_fn(|i| n.offset[i] + n.socket[i] * size[i] * 0.5),
        );
        let pivot = transform(basis, std::array::from_fn(|i| n.pivot[i] * n.size[i] * 0.5));
        let mut pos: V = std::array::from_fn(|i| center[i] + offset[i] - pivot[i]);
        if let Some(id) = &n.to {
            if n.end.iter().any(|&v| !range(v, -1., 1.))
                || n.rotation != [0.; 3]
                || n.pivot != [0.; 3]
                || n.keep_level
                || n.limits.is_some()
            {
                return Err(
                    "Spans require valid endpoints and derive orientation from them".into(),
                );
            }
            let &(target, extent, frame) = frames
                .get(id.as_str())
                .ok_or("Span endpoint must precede span")?;
            let shift = transform(frame, std::array::from_fn(|k| extent[k] * n.end[k] * 0.5));
            let delta: V = std::array::from_fn(|k| target[k] + shift[k] - pos[k]);
            let [x, y, z] = delta;
            let length = x.hypot(y).hypot(z);
            if !range(length, 0.001, 2000.) {
                return Err("Degenerate or excessive span".into());
            }
            let rot = [
                z.atan2(y).to_degrees(),
                0.,
                (-x).atan2(y.hypot(z)).to_degrees(),
            ];
            basis = ID.map(|e| rotate_part(e, rot));
            n.size[1] = length;
            pos = std::array::from_fn(|k| pos[k] + 0.5 * delta[k]);
        }
        if pos.iter().any(|&v| !range(v, -32768., 32768.)) {
            return Err("Part exceeds model bounds".into());
        }
        frames.insert(&node.id, (pos, n.size, basis));
        if n.detail <= level {
            parts.push(Part {
                shape: n.shape,
                p: pos,
                s: n.size,
                r: angles(basis),
                color: n.color,
            });
        }
    }
    if parts.is_empty() || !def.nodes.iter().any(|n| n.detail == 0) {
        return Err("Model needs a visible detail-0 part".into());
    }
    if let Some(id) = overrides
        .keys()
        .find(|id| !frames.contains_key(id.as_str()))
    {
        return Err(format!("Orphan override '{id}'"));
    }
    Ok(parts)
}
/// Fork a verified project definition or convert built-in primitives to editable nodes.
pub fn derive(p: &mut Project, id: String, source: String, patches: Overrides) -> Result<()> {
    if p.models.contains_key(&id) {
        return Err("Choose a new model ID for a fork".into());
    }
    let mut def = if let Some(def) = p.models.get(&source) {
        (**def).clone()
    } else {
        let base = prefab(&source)?;
        if source == "terrain-patch" || base.parts.len() > 128 {
            return Err("Fork a solid prefab of at most 128 parts".into());
        }
        let nodes = base
            .parts
            .iter()
            .enumerate()
            .map(|(i, part)| Node {
                id: format!("p{i}"),
                shape: part.shape.clone(),
                size: part.s,
                color: part.color.clone(),
                offset: part.p,
                rotation: part.r,
                parent: None,
                to: None,
                socket: [0.; 3],
                pivot: [0.; 3],
                end: [0.; 3],
                keep_level: false,
                limits: None,
                detail: 0,
            })
            .collect();
        Definition { version: 1, nodes }
    };
    for (key, patch) in patches {
        def.nodes
            .iter_mut()
            .find(|n| n.id == key)
            .ok_or_else(|| format!("Unknown part '{key}'"))?
            .patch(&patch);
    }
    define(p, id, def)
}
pub fn define(p: &mut Project, id: String, def: Definition) -> Result<()> {
    if !valid_id(&id)
        || prefab(&id).is_ok()
        || (!p.models.contains_key(&id) && p.models.len() >= 128)
    {
        return Err("Invalid, reserved or excess model ID".into());
    }
    resolve(&def, &Overrides::new(), 4)?;
    for o in p.objects.values_mut().filter(|o| o.prefab == id) {
        o.resolved = None;
    }
    p.models.insert(id, Arc::new(def));
    Ok(())
}
pub fn edit(
    p: &mut Project,
    model: String,
    part: String,
    instance: Option<String>,
    patch: Patch,
    reset: bool,
) -> Result<()> {
    let def = p.models.get(&model).ok_or("Unknown project model")?;
    let index = def
        .nodes
        .iter()
        .position(|n| n.id == part)
        .ok_or("Unknown model part")?;
    if let Some(id) = instance {
        let o = find_mut(&mut p.objects, &id)?;
        if o.prefab != model {
            return Err("Instance belongs to another model".into());
        }
        if reset {
            o.overrides.remove(&part);
        } else {
            merge(o.overrides.entry(part).or_default(), patch);
        }
        o.resolved = None;
    } else {
        if reset {
            return Err("Reset requires an instance".into());
        }
        let mut next = (**def).clone();
        next.nodes[index].patch(&patch);
        define(p, model, next)?;
    }
    Ok(())
}
pub fn hydrate(p: &mut Project) -> Result<()> {
    if p.models.len() > 128 {
        return Err("Too many project models".into());
    }
    let mut cache = BTreeMap::new();
    let mut budget = 0;
    for o in p.objects.values_mut() {
        let Some(def) = p.models.get(&o.prefab) else {
            if !o.overrides.is_empty() || o.level.is_some() {
                return Err("Part overrides and levels require a project model".into());
            }
            continue;
        };
        if !o.heights.is_empty() || o.variant.is_some() {
            return Err("Invalid project-model attributes".into());
        }
        budget += def.nodes.len();
        if budget > MAX_PARTS {
            return Err("Model expansion exceeds part budget".into());
        }
        if o.resolved.is_some() {
            continue;
        }
        let key = (
            &o.prefab,
            o.level.unwrap_or(4),
            serde_json::to_vec(&o.overrides).map_err(|e| e.to_string())?,
        );
        if !cache.contains_key(&key) {
            let parts = Arc::new(resolve(def, &o.overrides, key.1)?);
            cache.insert(key.clone(), parts);
        }
        o.resolved = Some(Arc::clone(&cache[&key]));
    }
    Ok(())
}
pub fn load(p: &mut Project) -> Result<()> {
    for (id, def) in &p.models {
        if !valid_id(id) || prefab(id).is_ok() {
            return Err("Invalid model name".into());
        }
        resolve(def, &Overrides::new(), 4)?;
    }
    hydrate(p)
}
pub fn parts(o: &Object) -> Result<&[Part]> {
    match &o.resolved {
        Some(v) => Ok(v.as_slice()),
        None => Ok(&facade::model(o)?.parts),
    }
}

#[cfg(test)]
#[path = "builder_tests.rs"]
mod tests;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Preview {
    definition: Definition,
    level: u8,
    #[serde(default)]
    overrides: Overrides,
}
pub fn preview(q: Preview) -> Result<Value> {
    let parts = resolve(&q.definition, &q.overrides, q.level)?;
    let ids = q
        .definition
        .nodes
        .iter()
        .filter(|n| n.detail <= q.level)
        .map(|n| &n.id)
        .collect::<Vec<_>>();
    Ok(json!({"parts":parts,"ids":ids}))
}

pub fn inspect(def: &Definition, key: &str, revision: u64) -> Result<Value> {
    if key == "*" {
        return Ok(
            json!({"revision":revision,"parts":def.nodes.iter().map(|n|&n.id).collect::<Vec<_>>()}),
        );
    }
    let n = def
        .nodes
        .iter()
        .find(|n| n.id == key)
        .ok_or("Unknown part")?;
    let mut data = json!({"revision":revision,"part":n});
    if let Some(map) = data["part"].as_object_mut() {
        map.retain(|_, v| {
            !v.is_null() && v != &json!([0., 0., 0.]) && v != &json!(false) && v != &json!(0)
        });
    }
    Ok(data)
}

pub fn append(
    p: &mut Project,
    model: String,
    nodes: Vec<Node>,
    count: u8,
    step: Option<V>,
) -> Result<()> {
    let mut def = (**p.models.get(&model).ok_or("Unknown model")?).clone();
    if nodes.is_empty() || count == 0 || nodes.len() > (128 - def.nodes.len()) / usize::from(count)
    {
        return Err("Use at least one part and stay within 128 total".into());
    }
    let delta = step.unwrap_or_default();
    if count > 1 && delta == [0.; 3] {
        return Err("Repeated parts need a nonzero step".into());
    }
    let ids: std::collections::BTreeSet<_> = nodes.iter().map(|n| n.id.as_str()).collect();
    if ids.len() != nodes.len()
        || nodes
            .iter()
            .any(|n| !valid_id(&n.id) || def.nodes.iter().any(|old| old.id == n.id))
    {
        return Err("Use unique new part IDs".into());
    }
    for i in 0..count {
        let name = |id: &str| {
            if i == 0 {
                id.to_owned()
            } else {
                format!("{id}-{i}")
            }
        };
        for mut n in nodes.iter().cloned() {
            n.id = name(&n.id);
            if let Some(parent) = n.parent.as_mut().filter(|id| ids.contains(id.as_str())) {
                *parent = name(parent);
            } else {
                for (v, d) in n.offset.iter_mut().zip(delta) {
                    *v += d * f32::from(i);
                }
            }
            if let Some(target) = n.to.as_mut().filter(|id| ids.contains(id.as_str())) {
                *target = name(target);
            }
            def.nodes.push(n);
        }
    }
    define(p, model, def)
}
