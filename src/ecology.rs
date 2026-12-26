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

pub fn furnish(
    objects: &mut Objects,
    r: &Recipe,
    map: &[f32],
    roads: &[Street],
    w: f32,
) -> Result<()> {
    let pitch = w / r.cells as f32;
    let mut n = 0;
    for road in roads
        .iter()
        .filter(|l| l.points[0][1] == 0. && l.points.last().unwrap()[1] == 1.)
    {
        let side_width = (pitch - road.width) * 0.5;
        for j in 0..r.cells {
            if j % 3 == 1 && road.kind != Kind::Highway {
                continue;
            }
            for sign in [-1., 1.] {
                let z = (j as f32 + 0.5) * pitch;
                let x = roads::axis(road, z / w) * w;
                let profile = if road.kind == Kind::Highway {
                    if j % 2 == 0 {
                        "guardrail-section"
                    } else {
                        "roadside-bollard"
                    }
                } else if road.kind == Kind::Residential {
                    "verge-grass"
                } else if j % 6 == 5 && sign < 0. {
                    "rain-garden"
                } else {
                    match (j % 6, sign > 0.) {
                        (0, false) => "transit-shelter",
                        (2, true) => "crossing-signal",
                        (3, false) => "planter-bench",
                        (_, true) => "column-poplar",
                        _ => "avenue-light",
                    }
                };
                let tangent =
                    ((roads::axis(road, z / w + 0.001) - roads::axis(road, z / w - 0.001)) / 0.002)
                        .atan()
                        .to_degrees();
                let yaw = if profile == "guardrail-section" || profile == "rain-garden" {
                    if sign > 0. { 0. } else { 180. }
                } else if sign > 0. {
                    90.
                } else {
                    -90.
                };
                let px = x + sign * (road.width * 0.5 + side_width * 0.52);
                let py = sample(map, 33, px / w, z / w);
                let mut o = Object::new(
                    &format!("{}-st{n}", r.id),
                    profile,
                    [
                        r.origin[0] + px - w / 2.,
                        r.origin[1] + py,
                        r.origin[2] + z - w / 2.,
                    ],
                );
                o.yaw = yaw + tangent;
                o.scale = if profile == "column-poplar" {
                    0.63 + hash(r.seed, j, n) * 0.3
                } else {
                    (side_width / 1.36).clamp(0.68, 1.)
                };
                insert(objects, o)?;
                n += 1;
            }
        }
    }
    Ok(())
}
