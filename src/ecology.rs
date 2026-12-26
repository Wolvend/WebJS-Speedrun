//! Seeded ecological layers and street hierarchies. Coordinates on the ground are normalized.
use super::*;
use crate::world::{Recipe, hash, sample};
#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Highway,
    MainRoad,
    Boulevard,
    HighStreet,
    Residential,
    Alley,
    Trail,
}
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Street {
    pub(super) width: f32,
    #[serde(default)]
    pub(super) lanes: u8,
    #[serde(default)]
    pub(super) runs: Vec<[f32; 2]>,
    #[serde(default)]
    pub(super) crossings: Vec<[f32; 2]>,
    pub(super) kind: Kind,
    pub(super) points: Vec<[f32; 2]>,
}
pub fn valid(lines: &[Street]) -> bool {
    lines.len() <= 96
        && lines.iter().all(|l| {
            l.lanes <= 4
                && l.runs.len() <= 96
                && l.crossings.len() <= 128
                && l.runs.iter().all(|v| range(v[0], 0., v[1]) && v[1] <= 1.)
                && l.crossings
                    .iter()
                    .all(|v| range(v[0], 0., 1.) && v[1].abs() == 1.)
                && range(l.width, 0.01, 25.)
                && (2..=65).contains(&l.points.len())
                && l.points.iter().flatten().all(|v| range(*v, 0., 1.))
        })
}
#[derive(Debug, Clone, Copy, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Style {
    #[default]
    Auto,
    Boulevard,
    MainRoad,
    HighStreet,
    Highway,
}
pub fn streets(
    n: usize,
    edge: usize,
    seed: u32,
    spacing: f32,
    requested: Option<f32>,
    style: Style,
) -> Vec<Street> {
    use Kind::*;
    let mut lines = vec![];
    let norm = |i: f32| i / n as f32;
    let start = norm(edge as f32);
    let highway = matches!(style, Style::Highway);
    let stop = if highway { norm(n as f32 - 1.) } else { 1. };
    for j in (1..n).step_by(3) {
        let z = norm(j as f32 + 0.5);
        let kind = if j % 9 == 1 { HighStreet } else { Residential };
        lines.push(Street {
            lanes: 0,
            runs: vec![],
            crossings: vec![],
            width: if kind == HighStreet {
                6.5f32.min(spacing * 0.53)
            } else {
                4.8f32.min(spacing * 0.38)
            },
            kind,
            points: vec![[start, z], [stop, z]],
        });
        if edge > 0 {
            let mut points = vec![[start, z]];
            for k in 1..=12 {
                let t = k as f32 / 12.;
                points.push([
                    start * (1. - t),
                    (z + norm(0.39) * (t * 6.2 + hash(seed, j, 8) * 6.).sin() * t).clamp(0., 1.),
                ]);
            }
            lines.push(Street {
                lanes: 0,
                runs: vec![],
                crossings: vec![],
                width: 1.4f32.min(spacing * 0.14),
                kind: Trail,
                points,
            });
        }
        if j + 2 < n {
            let back = norm(j as f32 + 2.);
            lines.push(Street {
                lanes: 0,
                runs: vec![],
                crossings: vec![],
                width: 2.25f32.min(spacing * 0.15),
                kind: Alley,
                points: vec![[start, back], [stop, back]],
            });
        }
    }
    if highway {
        let x = norm(n as f32 - 0.5);
        lines.push(Street {
            lanes: 0,
            runs: vec![],
            crossings: vec![],
            kind: Highway,
            width: requested.unwrap_or(14.).max(12.).min(spacing * 0.85),
            points: vec![[x, 0.], [x, 1.]],
        });
    }
    for i in (edge + 2..n - usize::from(highway)).step_by(5) {
        let x = norm(i as f32 + 0.5);
        let (kind, standard) = match style {
            Style::Highway | Style::Auto => (MainRoad, 7.),
            Style::Boulevard => (Boulevard, 11.),
            Style::MainRoad => (MainRoad, 7.),
            Style::HighStreet => (HighStreet, 5.5),
        };
        let primary = i == edge + 2;
        let width = if primary {
            requested.unwrap_or(standard).min(spacing * 0.80)
        } else {
            4.8f32.min(spacing * 0.38)
        };
        lines.push(Street {
            lanes: 0,
            runs: vec![],
            crossings: vec![],
            kind: if primary { kind } else { Residential },
            width,
            points: vec![[x, 0.], [x, 1.]],
        });
    }
    lines
}
fn off_trail(p: [f32; 2], roads: &[Street], margin: f32) -> bool {
    roads.iter().filter(|s| s.kind == Kind::Trail).all(|s| {
        s.points.windows(2).all(|seg| {
            let [x, z] = seg[0];
            let u = seg[1][0] - x;
            let v = seg[1][1] - z;
            let t = (((p[0] - x) * u + (p[1] - z) * v) / (u * u + v * v).max(1e-8)).clamp(0., 1.);
            (p[0] - x - u * t).hypot(p[1] - z - v * t) > margin
        })
    })
}
fn field(seed: u32, x: f32, z: f32) -> f32 {
    let a = x.floor() as usize;
    let b = z.floor() as usize;
    let smooth = |t: f32| t * t * (3. - 2. * t);
    let (u, v) = (smooth(x.fract()), smooth(z.fract()));
    let row = |j| hash(seed, a, j) * (1. - u) + hash(seed, a + 1, j) * u;
    row(b) * (1. - v) + row(b + 1) * v
}
pub fn relief(seed: u32, x: f32, z: f32) -> f32 {
    (field(seed, 2.7 * x, 2.7 * z) - 0.5) * 1.32
        + (field(seed ^ 172, 6. * x, 6. * z) - 0.5) * 0.51
        + (field(seed ^ 217, 13. * x, 13. * z) - 0.5) * 0.17
}
pub fn forest(
    objects: &mut Objects,
    r: &Recipe,
    map: &[f32],
    w: f32,
    fraction: f32,
    roads: &[Street],
) -> Result<()> {
    let seed = r.seed;
    let area = r.cells * r.cells;
    let habitat = (w * w / 48.).min(area as f32 * 6.);
    let target = ((habitat * 1.7).min(440.) * fraction * r.density)
        .ceil()
        .max(1.) as usize;
    let mut grid = BTreeMap::<(i32, i32), Vec<(f32, f32, f32)>>::new();
    let mut index = 0;
    let height = |x, z| sample(map, 33, x, z);
    // Allow smaller understory to occupy the gaps after the canopy has taken root.
    for layer in 0..if r.detailed == Some(false) { 1 } else { 2 } {
        let limit = if layer == 0 {
            (target * 4 / 10).max(1)
        } else {
            target
        };
        for i in 0..target * 9 {
            if index >= limit {
                break;
            }
            let roll = |channel| hash(seed ^ channel, i, layer);
            let x = roll(382) * fraction;
            let z = roll(507);
            let y = height(x, z);
            let slope = (height(x + 0.015, z) - height(x - 0.015, z))
                .hypot(height(x, z + 0.015) - height(x, z - 0.015))
                / (w * 0.03);
            let moisture = 0.65 * field(seed ^ 642, x * 4., z * 4.)
                + 0.35 * (0.5 - y / (2. + r.relief)).clamp(0., 1.);
            let cover = field(seed ^ 49, x * 5., z * 5.);
            if i < target * 7 && (cover < 0.28 || roll(88) > cover * 1.4) {
                continue;
            }
            let kind = if layer == 0 {
                if slope > 0.82 {
                    continue;
                }
                if roll(92) < 0.054 {
                    "snag"
                } else if moisture > 0.64 {
                    "river-willow"
                } else if moisture < 0.43 || slope > 0.43 {
                    "forest-fir"
                } else if roll(35) < 0.45 {
                    "silver-birch"
                } else {
                    "old-oak"
                }
            } else if slope > 0.57 || roll(23) < 0.13 {
                if roll(369) > 0.5 {
                    "woodland-boulder"
                } else {
                    "moss-rock"
                }
            } else if roll(53) < 0.08 {
                if roll(234) > 0.5 {
                    "fallen-log"
                } else {
                    "exposed-root"
                }
            } else if moisture > 0.67 {
                "rushes"
            } else if moisture > 0.5 {
                "sword-fern"
            } else {
                if roll(450) > 0.65 {
                    "wildflower-patch"
                } else {
                    "meadow-grass"
                }
            };
            let scale =
                (0.53 + roll(84) * 0.68) * (if layer == 0 { 0.78 + 0.46 * cover } else { 1. });
            let radius = scale
                * match kind {
                    "old-oak" | "river-willow" => 2.65,
                    "silver-birch" => 1.65,
                    "forest-fir" => 1.75,
                    "fallen-log" | "exposed-root" => 1.45,
                    "snag" => 0.74,
                    _ => 0.53,
                };
            let (a, b) = (x * w, z * w);
            if a.min(fraction * w - a).min(b).min(w - b) < radius
                || !off_trail([x, z], roads, (radius + 0.66) / w)
            {
                continue;
            }
            let (cx, cz) = ((a / 5.) as i32, (b / 5.) as i32);
            let mut blocked = false;
            'cells: for u in cx - 2..=cx + 2 {
                for v in cz - 2..=cz + 2 {
                    if grid.get(&(u, v)).is_some_and(|items| {
                        items
                            .iter()
                            .any(|&(xx, zz, rr)| (xx - a).hypot(zz - b) < rr + radius)
                    }) {
                        blocked = true;
                        break 'cells;
                    }
                }
            }
            if blocked {
                continue;
            }
            grid.entry((cx, cz)).or_default().push((a, b, radius));
            let mut o = Object::new(
                &format!("{}-wild{index}", r.id),
                kind,
                [
                    r.origin[0] + a - w * 0.5,
                    r.origin[1] + y,
                    r.origin[2] + b - w * 0.5,
                ],
            );
            o.scale = scale;
            o.yaw = roll(111) * 360.;
            insert(objects, o)?;
            index += 1;
        }
    }
    if index == 0 {
        return Err("Insufficient habitat. Increase spacing or region size.".into());
    }
    Ok(())
}

struct Sidewalk<'a> {
    street: &'a Street,
    distance: Vec<f32>,
}

impl<'a> Sidewalk<'a> {
    fn new(street: &'a Street, width: f32) -> Self {
        let mut distance = vec![0.];
        for points in street.points.windows(2) {
            let [a, b] = points else { unreachable!() };
            distance.push(distance.last().unwrap() + width * (a[0] - b[0]).hypot(a[1] - b[1]));
        }
        Self { street, distance }
    }

    fn length(&self) -> f32 {
        self.distance.last().copied().unwrap_or_default()
    }

    fn station(&self, at: f32, width: f32) -> Option<([f32; 2], [f32; 2])> {
        let i = self.distance.partition_point(|d| *d <= at).checked_sub(1)?;
        let segment = self.street.points.get(i..=i + 1)?;
        let a = segment[0];
        let b = segment[1];
        let segment_length = self.distance[i + 1] - self.distance[i];
        let t = (at - self.distance[i]) / segment_length;
        let normal = [
            (b[1] - a[1]) * width / segment_length,
            (a[0] - b[0]) * width / segment_length,
        ];
        Some((
            std::array::from_fn(|k| (a[k] + (b[k] - a[k]) * t) * width),
            normal,
        ))
    }
}

fn planar_distance([x, z]: [f32; 2], [a, b]: [[f32; 2]; 2], width: f32) -> f32 {
    let [u, v] = [(b[0] - a[0]) * width, (b[1] - a[1]) * width];
    let [dx, dz] = [x - a[0] * width, z - a[1] * width];
    let t = ((dx * u + dz * v) / (u * u + v * v).max(1e-8)).clamp(0., 1.);
    (dx - u * t).hypot(dz - v * t)
}

// Only the parts within pedestrian height consume sidewalk space. The light head
// can overhang the carriageway; the whole lamp still participates in collision tests.
fn foot_space(id: &str, guard: bool) -> Result<[f32; 3]> {
    let mut limits = [f32::INFINITY, f32::NEG_INFINITY, 0_f32];
    for p in &prefab(id)?.parts {
        let corners: [V; 8] = std::array::from_fn(|bits| {
            let c = std::array::from_fn(|i| p.s[i] * if bits & (1 << i) == 0 { -0.5 } else { 0.5 });
            let c = rotate_part(c, p.r);
            std::array::from_fn(|i| c[i] + p.p[i])
        });
        if corners.iter().all(|corner| corner[1] > 2.) {
            continue;
        }
        for [x, _, z] in corners {
            let (outward, along) = if guard { (x, z) } else { (z, x) };
            limits[0] = limits[0].min(outward);
            limits[1] = limits[1].max(outward);
            limits[2] = limits[2].max(along.abs());
        }
    }
    Ok(limits)
}

pub fn furnish(
    objects: &mut Objects,
    r: &Recipe,
    map: &[f32],
    roads: &[Street],
    w: f32,
) -> Result<()> {
    let pitch = w / r.cells as f32;
    let sidewalk_width = (pitch * 0.15).min(2.1);
    let detailed = r.detailed != Some(false);
    let mut occupied = objects.values().map(bounds).collect::<Result<Vec<_>>>()?;
    let mut n = 0;
    // First reserve lamps and roadside safety furniture; infill can use the gaps.
    for pass in 0..if detailed { 2 } else { 1 } {
        for (index, street) in roads.iter().enumerate() {
            use Kind::*;
            let highway = street.kind == Highway;
            if matches!(street.kind, Alley | Trail) || highway && pass == 1 {
                continue;
            }
            let walk = Sidewalk::new(street, w);
            let length = walk.length();
            let width = if highway { 1.1 } else { sidewalk_width };
            let interval = match (pass, street.kind) {
                (0, Highway) => 26.,
                (0, Residential) => 31.,
                (0, _) => 24.,
                (_, Residential) => 34.,
                _ => 28.,
            } / (0.53 + 0.47 * r.density)
                * if detailed { 1. } else { 1.32 };
            let slots = ((length / interval).round() as usize).max(1);
            let gap = length / slots as f32;
            // Stagger opposite pavement edges and retain usable stations on short streets.
            for side in [1., -1.] {
                for slot in 0..slots {
                    let phase = if side > 0. { 0.39 } else { 0.64 };
                    let station = (slot as f32 + if pass == 0 { phase } else { 1. - phase }) * gap;
                    let pick = hash(r.seed ^ 3101, index * 2 + usize::from(side < 0.), slot);
                    let kind = match (pass, street.kind) {
                        (0, Highway) if slot % 2 == 0 => "guardrail-section",
                        (0, Highway) => "roadside-bollard",
                        (0, Residential) => "street-lamp",
                        (0, _) => "avenue-light",
                        (_, Residential) => "verge-grass",
                        _ if pick < 0.16 && street.kind != HighStreet => "transit-shelter",
                        _ if pick < 0.39 => "planter-bench",
                        _ if pick < 0.61 => "rain-garden",
                        _ => "column-poplar",
                    };
                    let guard = kind == "guardrail-section";
                    let [inner, outer, along] = foot_space(kind, guard)?;
                    let margin = if pass == 0 { 0.19 } else { 0.56 };
                    let fit = (width - 2. * margin) / (outer - inner).max(0.01);
                    let desired = match kind {
                        "street-lamp" => 0.9,
                        "avenue-light" => 0.97,
                        "column-poplar" => 0.68 + pick * 0.24,
                        "guardrail-section" | "roadside-bollard" => 1.,
                        _ => 0.87,
                    };
                    let scale = fit.min(desired);
                    if scale < 0.63 {
                        continue;
                    }
                    let shoulder = if highway || pass == 0 {
                        margin - inner * scale
                    } else {
                        width - margin - outer * scale
                    };
                    let clearance = along * scale;
                    let move_step = 2.0_f32.min(gap * 0.09);
                    for delta in [0., -move_step, move_step, -move_step * 1.9, move_step * 1.9] {
                        let at = station + delta;
                        let end_clearance = clearance + 1.5;
                        if at <= end_clearance || at >= length - end_clearance {
                            continue;
                        }
                        let Some((center, normal)) = walk.station(at, w) else {
                            continue;
                        };
                        let [nx, nz] = normal.map(|v| v * side);
                        let offset = street.width * 0.5 + shoulder;
                        let p = [center[0] + nx * offset, center[1] + nz * offset];
                        let setback = clearance + 0.46 * (outer - inner) * scale;
                        if p.iter().any(|&v| v < setback || v > w - setback)
                            || roads.iter().enumerate().any(|(i, other)| {
                                i != index
                                    && other.points.windows(2).any(|seg| {
                                        let buffer = match other.kind {
                                            Alley | Trail => 1.05,
                                            Highway => 2.6,
                                            _ => 3.1,
                                        };
                                        planar_distance(p, [seg[0], seg[1]], w)
                                            < other.width * 0.5 + setback + buffer
                                    })
                            })
                        {
                            continue;
                        }
                        let y = sample(map, 33, p[0] / w, p[1] / w);
                        let mut o = Object::new(
                            &format!("{}-st{n}", r.id),
                            kind,
                            [
                                r.origin[0] + p[0] - w * 0.5,
                                r.origin[1] + y,
                                r.origin[2] + p[1] - w * 0.5,
                            ],
                        );
                        o.scale = scale;
                        o.yaw = nx.atan2(nz).to_degrees() - if guard { 90. } else { 0. };
                        let extents = bounds(&o)?;
                        if occupied.iter().any(|&(lo, hi)| {
                            (0..3).all(|axis| {
                                extents.0[axis] < hi[axis] + 0.19
                                    && extents.1[axis] > lo[axis] - 0.19
                            })
                        }) {
                            continue;
                        }
                        insert(objects, o)?;
                        occupied.push(extents);
                        n += 1;
                        break;
                    }
                }
            }
        }
    }
    Ok(())
}
