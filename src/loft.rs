//! Loft a rectangular podium into an elliptical crown. Dimensions in metres.
use super::*;
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Recipe {
    id: String,
    seed: u32,
    density: f32,
    #[serde(default)]
    position: V,
    #[serde(default)]
    yaw: f32,
    #[serde(default)]
    room: interiors::Room,
    profile: Option<[u8; 2]>,
    twist: Option<f32>,
    core: Option<bool>,
    plant_seed: Option<u32>,
    facade_seed: Option<u32>,
    room_seed: Option<u32>,
    max_parts: Option<usize>,
    variety: Option<u8>,
    economy: Option<bool>,
}
pub(super) const H: f32 = 3.14;
const N: usize = 16;
pub(super) fn point(i: usize, k: u8) -> [f32; 2] {
    let (x, z) = (i as f32 * std::f32::consts::TAU / N as f32).sin_cos();
    let f = 1. + (1. - k as f32 / 8.) * (1. / x.abs().max(z.abs()) - 1.);
    [x * f, z * f]
}
pub fn profiles() -> Value {
    json!((0..=8)
        .map(|k| (0..N).map(|i| point(i, k)).collect::<Vec<_>>())
        .collect::<Vec<_>>())
}
pub(super) fn mix(mut x: u32) -> u32 {
    x ^= x >> 16;
    x = x.wrapping_mul(0x7feb352d);
    x ^= x >> 15;
    x.wrapping_mul(0x846ca68b)
}
struct Floor {
    tower: usize,
    y: usize,
    k: u8,
    turn: f32,
    roof: bool,
    panels: u16,
    garden: usize,
    variant: usize,
}
struct Plan {
    floors: Vec<Floor>,
    parts: usize,
    repeats: usize,
    core: bool,
}
impl Recipe {
    fn plan(&self, cheap: bool) -> Result<Plan> {
        let [a, b] = self.profile.unwrap_or([0, 8]);
        let twist = self
            .twist
            .unwrap_or(if self.seed % 2 == 0 { -90. } else { 90. });
        let variety = self.variety.unwrap_or(32);
        if a > 8
            || b > 8
            || !range(twist, -180., 180.)
            || !(1..=32).contains(&variety)
            || !range(self.density, 0., 1.)
            || !valid_id(&self.id)
            || self.id.len() > 48
        {
            return Err("Use profile endpoints 0..8, twist ±180, density 0..1, variety 1..32 and a short ID".into());
        }
        let core = self.core.unwrap_or(true);
        let mut plan = Plan {
            floors: vec![],
            parts: 0,
            repeats: 0,
            core,
        };
        let levels = 2 + (self.density * 14.).round() as usize;
        let mut seen = BTreeSet::new();
        for tower in 0..if self.density >= 0.45 { 2 } else { 1 } {
            let count = if tower == 0 { levels } else { levels * 3 / 5 };
            for y in 0..=count {
                let roof = y == count;
                let t = y as f32 / count as f32;
                let k = (a as f32 + (b as f32 - a as f32) * t).round() as u8;
                let idx = (tower * levels + y) as u32;
                let garden = mix(self.plant_seed.unwrap_or(self.seed) ^ idx) as usize % N;
                let variant = mix(self.room_seed.unwrap_or(self.seed) ^ idx) as usize;
                let mut panels = 0;
                if !roof {
                    // Compare local facade patterns independent of world yaw and supporting columns.
                    for retry in 0..8 {
                        let key = (idx % variety as u32) + retry * 31;
                        panels = mix(self.facade_seed.unwrap_or(self.seed) ^ key) as u16;
                        if seen.insert(panels) {
                            break;
                        }
                        if idx >= variety as u32 || retry == 7 {
                            plan.repeats += 1;
                            break;
                        }
                    }
                }
                plan.parts += 1
                    + N * 2
                    + if roof {
                        0
                    } else {
                        N + if core { 19 } else { 0 }
                    }
                    + if cheap {
                        0
                    } else {
                        if roof {
                            36
                        } else {
                            24 + if matches!(self.room, interiors::Room::Exterior) {
                                0
                            } else {
                                14 + 2 * usize::from(core && y == 0)
                            }
                        }
                    };
                plan.floors.push(Floor {
                    tower,
                    y,
                    k,
                    turn: twist * t * if tower == 0 { 1. } else { -1. },
                    roof,
                    panels,
                    garden,
                    variant,
                });
            }
        }
        Ok(plan)
    }
}
pub fn inspect(r: Recipe) -> Result<Value> {
    let p = r.plan(r.economy.unwrap_or(false))?;
    let cheap = r.plan(true)?.parts;
    Ok(
        json!({"parts":p.parts,"economy_parts":cheap,"fits":p.parts<=r.max_parts.unwrap_or(MAX_PARTS),"matrix_color_bytes":76*p.parts,"plates":p.floors.len(),"repeat_facades":p.repeats,"core":p.core}),
    )
}
fn node(nodes: &mut Vec<builder::Node>, shape: &str, pos: V, size: V, rot: f32, c: &str) {
    nodes.push(builder::Node::free(
        format!("p{}", nodes.len()),
        shape.into(),
        size,
        pos,
        [0., rot, 0.],
        c.into(),
        0,
    ));
}
fn define(p: &mut Project, key: String, nodes: Vec<builder::Node>) -> Result<()> {
    if p.models.contains_key(&key) {
        return Err("Choose a fresh loft ID".into());
    }
    builder::define(p, key, builder::Definition { version: 1, nodes })
}
pub fn build(p: &mut Project, r: Recipe) -> Result<()> {
    let cheap = r.economy.unwrap_or(false);
    let plan = r.plan(cheap)?;
    if plan.parts > r.max_parts.unwrap_or(MAX_PARTS) {
        return Err(format!(
            "{} parts exceed budget. economy:true needs {}",
            plan.parts,
            r.plan(true)?.parts
        ));
    }
    let stair = format!("{}-stair", r.id);
    if plan.core {
        let mut nodes = vec![];
        node(
            &mut nodes,
            "cylinder",
            [0., H / 2., 0.],
            [0.28, H, 0.28],
            0.,
            "#273942",
        );
        for j in 1..=18 {
            let angle = j as f32 * 20.;
            let [x, _, z] = rotate_y([0., 0., 0.8], angle);
            node(
                &mut nodes,
                "box",
                [x, 0.29 + H * j as f32 / 18., z],
                [0.54, 0.1, 1.36],
                angle,
                "#b28258",
            );
        }
        define(p, stair.clone(), nodes)?;
    }
    for f in plan.floors {
        let key = format!("{}-{}-{}", r.id, f.tower, f.y);
        let mut nodes = vec![];
        let mut put =
            |shape: &str, pos, size, rot, c: &str| node(&mut nodes, shape, pos, size, rot, c);
        let deck = format!("deck{}{}", if plan.core { "r" } else { "s" }, f.k);
        put(&deck, [0., 0.17, 0.], [16., 0.34, 11.], 0., "#e2d8c1");
        let entrance =
            plan.core && f.y == 0 && !cheap && !matches!(r.room, interiors::Room::Exterior);
        if entrance {
            put("box", [0., 0.29, 1.07], [0.74, 0.1, 0.78], 0., "#b28258");
            put("box", [0., 0.085, 5.77], [1.9, 0.17, 0.62], 0., "#b7a17d");
        }
        for i in 0..N {
            let [x, z] = point(i, f.k);
            let [u, v] = point((i + 1) % N, f.k);
            let dx = (u - x) * 8.;
            let dz = (v - z) * 5.5;
            let rot = (-dz).atan2(dx).to_degrees();
            let w = dx.hypot(dz);
            let cx = (x + u) * 4.;
            let cz = (z + v) * 2.75;
            let planted = (i + N - f.garden) % if f.roof { 4 } else { 8 } == 0;
            let gate = entrance && matches!(i, 0 | 15);
            let shift = if !gate {
                0.
            } else if i == 0 {
                0.52
            } else {
                -0.52
            };
            let jamb = if entrance && i == 0 { 1.04 } else { 0. };
            put(
                "box",
                [
                    cx * 0.984 + shift * dx / w,
                    1.23,
                    cz * 0.984 + shift * dz / w,
                ],
                [w * 0.99 - 2. * shift.abs(), 0.085, 0.09],
                rot,
                "#353634",
            );
            put(
                "box",
                [x * 7.87 + jamb, 0.78, z * 5.41],
                [0.085, 0.9, 0.085],
                rot,
                "#42413e",
            );
            if !f.roof {
                if !cheap {
                    put(
                        "box",
                        [x * 6.1 + jamb, 1.74, z * 4.2],
                        [0.14, 2.8, 0.31],
                        rot,
                        if i % 4 == 0 { "#332f2b" } else { "#b77f4d" },
                    );
                }
                let shade = f.panels & (1 << i) != 0;
                let open = !cheap
                    && !matches!(r.room, interiors::Room::Exterior)
                    && matches!(i, 0 | 15 | 7 | 8);
                put(
                    "pane",
                    [cx * 0.76, if open { 2.94 } else { 1.74 }, cz * 0.76],
                    [w * 0.764, if open { 0.39 } else { 2.8 }, 0.052],
                    rot,
                    if shade { "#395867" } else { "#233944" },
                );
            }
            if planted && !cheap {
                put(
                    "box",
                    [cx * 0.88, 0.59, cz * 0.88],
                    [w * 0.78, 0.5, 0.68],
                    rot,
                    "#a56842",
                );
                for j in 0..3 {
                    let t = (j as f32 - 1.) * 0.23;
                    let h = if f.roof { 1.6 } else { 0.58 } + (f.garden % 3) as f32 * 0.14;
                    put(
                        "sphere",
                        [cx * 0.88 + dx * t, 0.74 + h * 0.29, cz * 0.88 + dz * t],
                        [w * 0.32, h, 0.88],
                        rot,
                        ["#426440", "#628048", "#344f34"][j],
                    );
                }
            }
        }
        if !cheap && f.roof {
            for side in [-1., 1.] {
                for x in [-3.8, 3.8] {
                    put(
                        "box",
                        [x, 1.64, side * 2.3],
                        [0.19, 2.6, 0.19],
                        0.,
                        "#594639",
                    );
                }
                put(
                    "box",
                    [0., 2.95, side * 2.3],
                    [8.5, 0.22, 0.2],
                    0.,
                    "#594639",
                );
                for j in 0..7 {
                    put(
                        "box",
                        [side * (0.31 + j as f32 * 0.62), 3.13, 0.],
                        [0.4, 0.17, 5.8],
                        0.,
                        "#b88751",
                    );
                }
            }
        }
        if !cheap && !f.roof && !matches!(r.room, interiors::Room::Exterior) {
            // Intersect each partition with the faceted glazing line.
            let mut end = 4.18;
            for i in 0..4 {
                let [a, b] = point(i, f.k);
                let [c, d] = point(i + 1, f.k);
                let x = 2.7 / 6.08;
                if a <= x && x < c {
                    end = 4.18 * (b + (d - b) * (x - a) / (c - a));
                    break;
                }
            }
            circulation::fit(&mut nodes, r.room, f.variant, end);
        }
        define(p, key.clone(), nodes)?;
        let delta = rotate_y(
            [20. * f.tower as f32, H * f.y as f32, 4. * f.tower as f32],
            r.yaw,
        );
        let pos = std::array::from_fn(|i| r.position[i] + delta[i]);
        let mut floor = Object::new(&key, &key, pos);
        floor.yaw = r.yaw + f.turn;
        insert(&mut p.objects, floor)?;
        if plan.core && !f.roof {
            let mut o = Object::new(&format!("{key}-core"), &stair, pos);
            o.yaw = r.yaw;
            insert(&mut p.objects, o)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn recipe() -> Recipe {
        serde_json::from_value(json!({"id":"pair","seed":5,"density":0.8,"yaw":42})).unwrap()
    }
    #[test]
    fn exact_budget_and_fixed_landings() {
        for cheap in [false, true] {
            for core in [false, true] {
                let mut r = recipe();
                r.economy = Some(cheap);
                r.core = Some(core);
                let n = r.plan(cheap).unwrap().parts;
                let mut p = Project::empty();
                r.max_parts = Some(n - 1);
                assert!(build(&mut p, r).is_err());
                assert!(p.models.is_empty());
                let mut r = recipe();
                r.economy = Some(cheap);
                r.core = Some(core);
                r.max_parts = Some(n);
                build(&mut p, r).unwrap();
                builder::hydrate(&mut p).unwrap();
                assert_eq!(validate_objects(&p.objects).unwrap(), n);
                if core {
                    for y in 0..13 {
                        let stair = &p.objects[&format!("pair-0-{y}-core")];
                        assert_eq!(stair.yaw, 42.);
                        assert_eq!(stair.position, [0., y as f32 * H, 0.]);
                    }
                }
            }
        }
    }
    #[test]
    fn plants_leave_envelope_unchanged() {
        let mut r = recipe();
        let a = r.plan(false).unwrap();
        r.plant_seed = Some(227);
        let b = r.plan(false).unwrap();
        assert!(a
            .floors
            .iter()
            .zip(&b.floors)
            .any(|(x, y)| x.garden != y.garden));
        for (x, y) in a.floors.iter().zip(b.floors) {
            assert_eq!(
                (x.k, x.panels, x.turn, x.variant),
                (y.k, y.panels, y.turn, y.variant)
            );
        }
        assert!(point(2, 0).iter().all(|v| (v - 1.).abs() < 1e-6));
        assert!((point(2, 8)[0] - 0.7071).abs() < 0.001);
    }
}
