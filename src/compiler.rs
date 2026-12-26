use super::*;
use std::{sync::Arc, thread};

fn build(groups: &[(Chunk, Vec<&Object>)]) -> Result<Batches> {
    let mut out = Batches::new();
    for (chunk, objects) in groups {
        let mut shapes: BTreeMap<(&str,bool), Vec<Instance>> = BTreeMap::new();
        for &o in objects {
            let id: Arc<str> = Arc::from(o.id.as_str());
            if !o.heights.is_empty() {
                let mut h = DefaultHasher::new();
                serde_json::to_vec(o)
                    .map_err(|e| e.to_string())?
                    .hash(&mut h);
                out.insert(
                    format!("{}/{}/land/{}", chunk.0, chunk.1, o.id),
                    Batch {
                        signature: format!("{:016x}", h.finish()),
                        shape: "box".into(),
                        chunk: *chunk,
                        heights: o.heights.clone(),
                        instances: vec![Instance {
                            id,
                            p: o.position,
                            s: [100. * o.scale, o.scale, 100. * o.scale],
                            r: [0.; 3],
                            yaw: o.yaw,
                            color: o.color.clone().unwrap_or_else(|| "#69794e".into()),
                        }],
                    },
                );
                continue;
            }
            let (sin, cos) = o.yaw.to_radians().sin_cos();
            let split=if o.variant.is_some(){interiors::shell_len(&o.prefab).unwrap_or(usize::MAX)}else{usize::MAX};
            let mut last = ("",false);
            let mut instances = &mut Vec::new();
            for (index,p) in builder::parts(o)?.iter().enumerate() {
                let bucket=(p.shape.as_str(),index>=split);
                if last != bucket {
                    last = bucket;
                    instances = shapes.entry(last).or_default();
                }
                let [x, y, z] = p.p.map(|q| q * o.scale);
                let [a, b, c] = o.position;
                instances.push(Instance {
                    id: id.clone(),
                    p: [cos * x + sin * z + a, y + b, cos * z - sin * x + c],
                    s: p.s.map(|q| q * o.scale),
                    r: p.r,
                    yaw: o.yaw,
                    color: biome::color(o,p),
                });
            }
        }
        for ((shape, decor), instances) in shapes {
            let mut h = DefaultHasher::new();
            for i in &instances {
                i.id.hash(&mut h);
                i.color.hash(&mut h);
                for x in i.p.into_iter().chain(i.s).chain(i.r).chain([i.yaw]) {
                    x.to_bits().hash(&mut h);
                }
            }
            out.insert(
                format!("{}/{}/{}{}", chunk.0, chunk.1, shape,if decor{"/decor"}else{""}),
                Batch {
                    signature: format!("{:016x}", h.finish()),
                    shape: shape.into(),
                    instances,
                    heights: vec![],
                    chunk: *chunk,
                },
            );
        }
    }
    Ok(out)
}
pub(super) fn compile(objects: &Objects, dirty: Option<&BTreeSet<Chunk>>) -> Result<Batches> {
    let mut groups = BTreeMap::new();
    let mut parts = 0;
    for o in objects.values() {
        let chunk = object_chunk(o);
        if dirty.is_some_and(|d| !d.contains(&chunk)) {
            continue;
        }
        parts += builder::parts(o)?.len();
        groups.entry(chunk).or_insert_with(Vec::new).push(o);
    }
    let groups: Vec<_> = groups.into_iter().collect();
    if groups.len() < 2 || parts < 16000 {
        return build(&groups);
    }
    let workers = thread::available_parallelism()
        .map_or(1, usize::from)
        .min(8)
        .min(parts / 8000);
    if workers < 2 {
        return build(&groups);
    }
    thread::scope(|scope| {
        let jobs: Vec<_> = groups
            .chunks(groups.len().div_ceil(workers))
            .map(|slice| scope.spawn(move || build(slice)))
            .collect();
        let mut out = Batches::new();
        for job in jobs {
            out.append(&mut job.join().map_err(|_| "Compiler worker failed")??);
        }
        Ok(out)
    })
}

// A lot's coordinates are implicit in its index. Keep only height and style.
pub(super) fn city() -> Vec<u8> {
    let mut bytes = Vec::with_capacity(2_000_000);
    let mut seed = 1977u32;
    for z in 0..1000 {
        for x in 0..1000 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            // Nodes along a transit corridor plus block-level zoning.
            let dx = (x as f32 - 506.).abs() % 56.;
            let dz = (z as f32 - 493.).abs() % 39.;
            let hub =
                (1. - ((dx.min(56. - dx) / 12.).powi(2) + (dz.min(39. - dz) / 9.).powi(2))).max(0.);
            let zone = ((x / 8 * 17 + z / 8 * 31) % 7) as u32;
            let floors = 2 + zone + ((seed >> 17) % 3);
            let highrise = hub * hub * (13. + ((seed >> 9) % 80) as f32);
            let height = (floors * 3) as u8 + highrise as u8;
            bytes.extend_from_slice(&[height, (seed >> 24) as u8]);
        }
    }
    bytes
}
#[test]
fn complete_city() {
    let data = city();
    assert_eq!(data.len(), 2_000_000);
    assert!(data.chunks_exact(2).all(|lot| lot[0] >= 6));
}

#[test]
fn parallel_matches_independent_chunks() {
    let mut objects = Objects::new();
    for i in 0..112 {
        let id = format!("building-{i}");
        let mut o = Object::new(&id, "apartment-stack", [(i - 56) as f32 * 9., 1., 0.]);
        o.yaw = (i * 17) as f32;
        o.scale = 1.3;
        objects.insert(id, o);
    }
    let full = compile(&objects, None).unwrap();
    let mut split = Batches::new();
    for chunk in objects.values().map(object_chunk).collect::<BTreeSet<_>>() {
        split.append(&mut compile(&objects, Some(&BTreeSet::from([chunk]))).unwrap());
    }
    assert_eq!(
        serde_json::to_vec(&full).unwrap(),
        serde_json::to_vec(&split).unwrap()
    );
    for b in full.values() {
        let first = &b.instances[0];
        let o = &objects[first.id.as_ref()];
        let part = facade::model(o)
            .unwrap()
            .parts
            .iter()
            .find(|p| p.shape == b.shape)
            .unwrap();
        assert_eq!(first.p, world_center(o, part));
    }
}
