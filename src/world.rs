//! Deterministic, bounded scene composition. No scripts, paths or external data.
use super::*;
#[derive(Debug, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Layout {
    Village,
    City,
    Megacity,
    Forest,
    Scatter,
}
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Recipe {
    pub(super) id: String,
    layout: Layout,
    pub(super) origin: V,
    pub(super) seed: u32,
    pub(super) cells: usize,
    #[serde(default = "unit")]
    pub(super) density: f32,
    #[serde(default)]
    relief: f32,
    #[serde(default)]
    pub(super) palette: Vec<String>,
    #[serde(default)]
    heightmap: Vec<f32>,
    spacing: Option<f32>,
}
pub fn terrain() -> Prefab {
    let mut p = Prefab {
        id: "terrain-patch".into(),
        name: "Terrain patch".into(),
        category: "Landscape".into(),
        parts: vec![],
    };
    district::panel(&mut p, [0.; 3], [100., 1., 100.], "#69794e");
    p
}
pub(super) fn hash(seed: u32, x: usize, z: usize) -> f32 {
    let mut a = seed ^ (x as u32).wrapping_mul(0x9e3779b9) ^ (z as u32).wrapping_mul(0x85ebca6b);
    a = (a ^ (a >> 16)).wrapping_mul(0x7feb352d);
    a = (a ^ (a >> 15)).wrapping_mul(0x846ca68b);
    ((a ^ (a >> 16)) >> 8) as f32 / 16777216.
}
pub(super) fn sample(data: &[f32], n: usize, x: f32, z: f32) -> f32 {
    let x = x.clamp(0., 1.) * (n - 1) as f32;
    let z = z.clamp(0., 1.) * (n - 1) as f32;
    let i = (x as usize).min(n - 2);
    let j = (z as usize).min(n - 2);
    let a = x - i as f32;
    let b = z - j as f32;
    let k = j * n + i;
    if a + b <= 1. {
        data[k] * (1. - a - b) + data[k + 1] * a + data[k + n] * b
    } else {
        data[k + n + 1] * (a + b - 1.) + data[k + 1] * (1. - b) + data[k + n] * (1. - a)
    }
}
pub fn generate(objects: &mut Objects, r: Recipe) -> Result<()> {
    use Layout::*;
    let rural = matches!(r.layout, Forest | Scatter);
    let spacing = r.spacing.unwrap_or(if rural { 6. } else { 16. });
    let width = spacing * r.cells as f32;
    let n = r.heightmap.len().isqrt();
    if !valid_id(&r.id)
        || r.id.len() > 52
        || !(1..=48).contains(&r.cells)
        || !range(r.density, 0.01, 1.)
        || !range(r.relief, 0., 250.)
        || !range(spacing, 1., 100.)
        || r.palette.len() > 32
        || (!r.heightmap.is_empty()
            && (!(2..=65).contains(&n)
                || n * n != r.heightmap.len()
                || r.heightmap.iter().any(|h| !range(*h, -250., 250.))))
    {
        return Err("Invalid generator dimensions, palette, density or heightmap".into());
    }
    let defaults: &[&str] = match r.layout {
        Village => &[
            "village-cottage",
            "courtyard-house",
            "village-cottage",
            "corner-shop",
        ],
        City => &[
            "row-house",
            "apartment-stack",
            "corner-shop",
            "courtyard-house",
        ],
        Megacity => &["arcology", "twin-tower", "arcology", "lantern-flats"],
        Forest => &["small-tree", "citrus-tree", "shrub", "small-tree"],
        Scatter => &["reed-cluster", "shrub", "small-tree"],
    };
    let palette = if r.palette.is_empty() {
        defaults.to_vec()
    } else {
        r.palette.iter().map(String::as_str).collect()
    };
    for id in &palette {
        prefab(id)?;
    }
    let mut terrain = Object::new(&format!("{}-ground", r.id), "terrain-patch", r.origin);
    terrain.scale = width / 100.;
    if !rural {
        terrain.color = Some(
            if matches!(r.layout, Village) {
                "#788055"
            } else {
                "#616467"
            }
            .into(),
        );
    }
    let phase = hash(r.seed, 0, 0) * 6.28;
    let mut map = Vec::with_capacity(1089);
    for j in 0..33 {
        for i in 0..33 {
            let x = i as f32 / 32.;
            let z = j as f32 / 32.;
            let h = if n > 0 {
                sample(&r.heightmap, n, x, z)
            } else {
                0.
            };
            map.push(
                h + r.relief
                    * (0.46 * (x * 6. + phase).sin() * (z * 5. - phase).cos()
                        + 0.24 * (x * 11. + z * 8. + phase).sin()
                        + 0.09 * (z * 25. - x * 12.).cos()),
            );
        }
    }
    let village = matches!(r.layout, Village);
    terrain.village = village;
    if village && (56.0..=256.0).contains(&width) && r.cells<=16 {
        return settlement::grow(objects,&r,terrain,map,width,&palette);
    }
    let mut greenery = Vec::new();
    let mut count = 0;
    for j in 0..r.cells {
        for i in 0..r.cells {
            let rand = |s| hash(r.seed ^ s, i, j);
            let radius = ((i as f32 + 0.5) / r.cells as f32 - 0.5)
                .hypot((j as f32 + 0.5) / r.cells as f32 - 0.5);
            let road = !rural && (i % 6 == 3 || if village { j % 3 == 1 } else { j % 5 == 2 });
            if village && r.palette.is_empty() && spacing >= 10. && r.cells <= 16 {
                // Plant on the verges and leave the intersection sightlines open.
                if j % 3 == 1 && i % 6 != 3 {
                    for side in [-1., 1.] {
                        let key = if side < 0. { 11 } else { 14 };
                        let place = if rand(key) < 0.52 {
                            "small-tree"
                        } else {
                            "shrub"
                        };
                        let x = (i as f32 + 0.15 + rand(key + 1) * 0.08) / r.cells as f32;
                        let z = (j as f32 + 0.5 + side * 0.35) / r.cells as f32;
                        greenery.push((x, z, place, 0.86 + rand(key + 2) * 0.71));
                    }
                }
            }
            let coverage = match r.layout {
                Village => (1.27 - radius * 1.7).clamp(0.14, 1.),
                Forest => 0.46 + 0.54 * hash(r.seed, i / 4, j / 4),
                _ => 1.,
            };
            let park = !rural
                && !road
                && rand(1) > coverage * r.density
                && r.palette.is_empty()
                && rand(7) < 0.72;
            if road || (!park && rand(1) > coverage * r.density) {
                continue;
            }
            let spread = if rural || park { 0.61 } else { 0.09 };
            let x = (i as f32 + 0.5 + spread * (rand(2) - 0.5)) / r.cells as f32;
            let z = (j as f32 + 0.5 + spread * (rand(3) - 0.5)) / r.cells as f32;
            let y = sample(&map, 33, x, z);
            let kind = if park {
                "small-tree"
            } else {
                palette[(rand(4) * palette.len() as f32) as usize]
            };
            let mut o = Object::new(
                &format!("{}-{i}-{j}", r.id),
                kind,
                [
                    r.origin[0] + (x - 0.5) * width,
                    r.origin[1] + y,
                    r.origin[2] + (z - 0.5) * width,
                ],
            );
            o.yaw = if rural {
                360. * rand(5)
            } else if village {
                if j % 3 == 0 { 180. } else { 0. }
            } else if j % 5 == 1 {
                180.
            } else if j % 5 == 3 {
                0.
            } else if i % 6 < 3 {
                -90.
            } else {
                90.
            };
            let site = o.position;
            o.position = [0.; 3];
            let (lo, hi) = bounds(&o)?;
            o.position = site;
            let fit = spacing * (if rural { 0.62 } else { 0.89 })
                / (hi[0] - lo[0]).max(hi[2] - lo[2]).max(0.001);
            o.scale = (if rural {
                0.64 + rand(6) * 0.7
            } else {
                0.89 + rand(6) * 0.17
            })
            .min(fit);
            if o.scale < 0.02 {
                return Err("Increase spacing for this palette".into());
            }
            for k in [0, 2] {
                o.position[k] -= (lo[k] + hi[k]) * 0.5 * o.scale;
            }
            o.position[1] -= lo[1] * o.scale;
            if !rural && !park && r.cells <= 16 {
                let u = (x * 32.).round() as usize;
                let v = (z * 32.).round() as usize;
                let pad = (15 / r.cells).max(1);
                for row in v.saturating_sub(pad)..=(v + pad).min(32) {
                    for col in u.saturating_sub(pad)..=(u + pad).min(32) {
                        map[row * 33 + col] = y;
                    }
                }
            }
            insert(objects, o)?;
            count += 1;
        }
    }
    if count == 0 {
        return Err("No occupied sites. Increase density or cells.".into());
    }
    // Use the final leveled terrain for all verge roots.
    for (k, (x, z, kind, scale)) in greenery.into_iter().enumerate() {
        let mut tree = Object::new(
            &format!("{}-v{k}", r.id),
            kind,
            [
                r.origin[0] + (x - 0.5) * width,
                r.origin[1] + sample(&map, 33, x, z),
                r.origin[2] + (z - 0.5) * width,
            ],
        );
        tree.scale = scale;
        tree.yaw = hash(r.seed, k, 75) * 360.;
        insert(objects, tree)?;
    }
    if !rural {
        terrain.streets = Some(r.cells);
    }
    terrain.heights = map.iter().map(|v| v / terrain.scale).collect();
    insert(objects, terrain)?;
    validate_objects(objects).map(|_| ())
}
#[test]
fn seeded_world() {
    let make = || {
        serde_json::from_value::<Recipe>(json!({"id":"grove","layout":"forest","cells":6,"seed":4,"origin":[0,0,0],"heightmap":[0,2,4,1]})).unwrap()
    };
    let mut a = Objects::new();
    let mut b = Objects::new();
    generate(&mut a, make()).unwrap();
    generate(&mut b, make()).unwrap();
    assert_eq!(a, b);
    assert_eq!(a["grove-ground"].heights.len(), 1089);
    assert!(generate(&mut a, make()).is_err());
}

#[test]
fn translated_sites_do_not_collapse() {
    let mut objects = Objects::new();
    let r = serde_json::from_value(
        json!({"id":"a","layout":"city","seed":44,"cells":8,"origin":[125,10,-95],"spacing":14}),
    )
    .unwrap();
    generate(&mut objects, r).unwrap();
    let mut boxes: Vec<(V, V)> = Vec::new();
    for o in objects.values().filter(|o| o.prefab != "terrain-patch") {
        let (lo, hi) = bounds(o).unwrap();
        assert!((lo[1] - 10.).abs() < 0.001);
        assert!(lo[0] >= 69. && hi[0] <= 181. && lo[2] >= -151. && hi[2] <= -39.);
        for &(a, b) in &boxes {
            assert!(hi[0] <= a[0] || lo[0] >= b[0] || hi[2] <= a[2] || lo[2] >= b[2]);
        }
        boxes.push((lo, hi));
    }
    assert!(boxes.len() > 25);
}
