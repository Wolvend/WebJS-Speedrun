//! Terrain-guided road growth and frontage placement in local meters.
use super::*;
use crate::world::{Recipe, hash, sample};
type P = [f32; 2];
fn dist(a: P, b: P) -> f32 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}
fn clear(p: P, r: f32, sites: &[(P, f32)], roads: &[Vec<P>], w: f32) -> bool {
    p.iter().all(|x| *x > r && *x < w - r)
        && sites.iter().all(|(q, s)| dist(p, *q) > r + s)
        && roads.iter().enumerate().all(|(i, line)| {
            line.windows(2).all(|pair| {
                let [x, z] = pair[0];
                let u = pair[1][0] - x;
                let v = pair[1][1] - z;
                let t =
                    (((p[0] - x) * u + (p[1] - z) * v) / (u * u + v * v).max(0.001)).clamp(0., 1.);
                dist(p, [x + t * u, z + t * v]) > r + if i == 0 { 2.4 } else { 1.65 }
            })
        })
}

fn common(
    hub: P,
    homes: &[(P, f32)],
    sites: &[(P, f32)],
    roads: &[Vec<P>],
    map: &[f32],
    w: f32,
    seed: u32,
) -> Option<(P, f32, f32)> {
    let phase = hash(seed, 82, 19) * std::f32::consts::TAU;
    let height = |[x, z]: P| sample(map, 33, x / w, z / w);
    for radius in [2.85, 2.20] {
        for k in 0..64 {
            let angle = phase + k as f32 * 2.39996;
            let distance = 5.2 + k as f32 * 0.132;
            let p = [hub[0] + angle.sin() * distance, hub[1] + angle.cos() * distance];
            if clear(p, radius, sites, roads, w)
                && homes.iter().any(|&(home, edge)| dist(p, home) < edge + 10.)
                && [[1.3, 0.], [-1.3, 0.], [0., 1.3], [0., -1.3]]
                    .into_iter()
                    .all(|[x, z]| (height([p[0] + x, p[1] + z]) - height(p)).abs() < 0.52)
            {
                return Some((p, radius, angle.to_degrees()));
            }
        }
    }
    None
}

fn trace(start: P, angle: f32, seed: u32, w: f32, map: &[f32]) -> Vec<P> {
    let mut path = vec![start];
    let step = (w / 30.).clamp(2., 7.);
    let mut heading = angle;
    for k in 0..64 {
        let [x, z] = *path.last().unwrap();
        let h = sample(map, 33, x / w, z / w);
        let mut best = f32::INFINITY;
        let mut pick = [x, z];
        let desired = angle + 0.54 * (k as f32 * 0.32 + hash(seed, 0, 1) * 6.28).sin();
        let mut next = heading;
        for turn in -3..=3 {
            let yaw = heading + turn as f32 * 0.085;
            if (yaw - angle).abs() > 0.83 {
                continue;
            }
            let p = [x + step * yaw.cos(), z + step * yaw.sin()];
            let grade = (sample(map, 33, p[0] / w, p[1] / w) - h).abs() / step;
            let score = grade * 1.6 + (yaw - desired).powi(2) + 0.009 * (turn * turn) as f32;
            if score < best {
                best = score;
                pick = p;
                next = yaw;
            }
        }
        heading = next;
        let end = pick.iter().any(|q| *q <= 0. || *q >= w);
        path.push(pick.map(|v| v.clamp(0., w)));
        if end {
            break;
        }
    }
    path
}
pub fn grow(
    objects: &mut Objects,
    r: &Recipe,
    mut ground: Object,
    mut map: Vec<f32>,
    w: f32,
    palette: &[&str],
) -> Result<()> {
    let seed = r.seed;
    let trunk = trace([0., w * 0.46], 0., seed, w, &map);
    let mut roads = vec![trunk];
    for (i, (f, sign)) in [(0.27, -1.), (0.48, 1.), (0.76, -1.), (0.83, 1.)]
        .into_iter()
        .enumerate()
    {
        if i >= 2 && w < 92. {
            break;
        }
        let trunk = &roads[0];
        let p = trunk[((trunk.len() - 1) as f32 * f) as usize];
        let mut lane = trace(
            p,
            sign * std::f32::consts::FRAC_PI_2,
            seed.wrapping_add(i as u32 + 9),
            w,
            &map,
        );
        // Reject branches which double back toward an existing street.
        if let Some(k) =
            (2..lane.len()).find(|&j| roads.iter().flatten().any(|&q| dist(q, lane[j]) < 4.))
        {
            lane.truncate(k);
        }
        if lane.len() > 2 {
            roads.push(lane);
        }
    }
    let mut sites = vec![];
    let mut count = 0;
    let mut yards = Vec::new();
    let mut plant = |kind: &str,
                     p: P,
                     yaw: f32,
                     scale: f32,
                     id: String,
                     map: &mut [f32],
                     level: bool|
     -> Result<()> {
        let y = sample(map, 33, p[0] / w, p[1] / w);
        let mut o = Object::new(
            &id,
            kind,
            [
                r.origin[0] + p[0] - w / 2.,
                r.origin[1] + y,
                r.origin[2] + p[1] - w / 2.,
            ],
        );
        o.yaw = yaw;
        o.scale = scale;
        if level {
            let (lo, hi) = bounds(&o)?;
            o.position[1] += r.origin[1] + y - lo[1];
            for row in 0..33 {
                for col in 0..33 {
                    let x = r.origin[0] + w * (col as f32 / 32. - 0.5);
                    let z = r.origin[2] + w * (row as f32 / 32. - 0.5);
                    let d = (x - hi[0]).max(lo[0] - x).max(z - hi[2]).max(lo[2] - z);
                    let a = (1. - d.max(0.) / (w / 32.)).clamp(0., 1.);
                    map[row * 33 + col] += a * (y - map[row * 33 + col]);
                }
            }
        }
        insert(objects, o)
    };
    for (street, line) in roads.iter().enumerate() {
        let mut length = 0.;
        let mut next = [5., 9.];
        for edge in line.windows(2) {
            let [x, z] = edge[0];
            let len = dist(edge[0], edge[1]);
            if len < 0.001 {
                continue;
            }
            let u = (edge[1][0] - x) / len;
            let v = (edge[1][1] - z) / len;
            for (side, at) in next.iter_mut().enumerate() {
                if *at > length + len {
                    continue;
                }
                let t = (*at - length).max(0.);
                let sign = if side == 0 { -1. } else { 1. };
                let rand = |i| hash(seed ^ i, street * 2 + side, *at as usize);
                let kind = palette[(rand(14) * palette.len() as f32) as usize];
                let (lo, hi) = bounds(&Object::new("lot", kind, [0.; 3]))?;
                let scale = (0.83 + rand(7) * 0.23).min(11. / (hi[0] - lo[0]).max(hi[2] - lo[2]));
                let radius = lo[0]
                    .abs()
                    .max(hi[0].abs())
                    .hypot(lo[2].abs().max(hi[2].abs()))
                    * scale;
                let setback = radius + 3.1 + rand(5) * 2.5;
                let p = [
                    x + u * t - sign * v * setback,
                    z + v * t + sign * u * setback,
                ];
                let place = rand(9) <= r.density && clear(p, radius, &sites, &roads, w);
                let gap = if place {
                    radius * 2. + 1.8 + rand(33) * 3.
                } else {
                    4.8
                };
                if place {
                    plant(
                        kind,
                        p,
                        (-v * sign).atan2(u * sign).to_degrees(),
                        scale,
                        format!("{}-{count}-{street}", r.id),
                        &mut map,
                        true,
                    )?;
                    let along = if side == 0 { 1. } else { -1. };
                    let offset = radius + 2.1;
                    yards.push((
                        [p[0] + along * u * offset, p[1] + along * v * offset],
                        u.atan2(v).to_degrees(),
                    ));
                    sites.push((p, radius));
                    count += 1;
                }
                *at += gap;
            }
            length += len;
        }
    }
    if count == 0 {
        return Err("No viable frontage. Increase region size or density.".into());
    }
    if r.palette.is_empty() {
        // Find an unoccupied spot close to the central junction before scattering trees.
        let hub = roads.get(2).map_or(roads[0][roads[0].len() / 2], |road| road[0]);
        let mut common_hub = hub;
        for k in 0..48 {
            let angle = k as f32 * 2.4;
            let radius = 6. + k as f32 * 0.16;
            let p = [hub[0] + angle.cos() * radius, hub[1] + angle.sin() * radius];
            if clear(p, 2., &sites, &roads, w) {
                plant(
                    "village-well",
                    p,
                    0.,
                    1.,
                    format!("{}-well", r.id),
                    &mut map,
                    true,
                )?;
                sites.push((p, 2.));
                common_hub = p;
                break;
            }
        }
        let planting = r.greenery.unwrap_or(0.35) * r.density;
        if r.detailed.unwrap_or(true) && planting > 0. {
            if let Some((center, radius, yaw)) =
                common(common_hub, &sites[..count], &sites, &roads, &map, w, seed)
            {
                let width = radius / 2.85;
                let (sin, cos) = yaw.to_radians().sin_cos();
                // The seat faces the well. The walk from the well enters between the planters.
                let fixtures = [
                    ("bench", 0., 1.02, 1.),
                    ("planter-bed", -1.65, -0.13, 0.74),
                    ("planter-bed", 1.65, -0.13, 0.74),
                    ("meadow-grass", -1.43, 1.24, 0.83),
                    ("meadow-grass", 1.43, 1.24, 0.91),
                    ("meadow-grass", -1.40, -1.61, 0.87),
                    ("meadow-grass", 1.40, -1.61, 0.72),
                ];
                let flowers = 1 + (planting * 3.).round() as usize;
                let mut fixtures_sites = Vec::new();
                for (k, (kind, x, z, scale)) in fixtures.into_iter().enumerate().take(3 + flowers) {
                    if k == 2 && planting < 0.22 {
                        continue;
                    }
                    let scale = scale * width;
                    let p = [
                        center[0] + (cos * x + sin * z) * width,
                        center[1] + (cos * z - sin * x) * width,
                    ];
                    let (lo, hi) = bounds(&Object::new("common-fixture", kind, [0.; 3]))?;
                    let extent = lo[0].abs().max(hi[0].abs())
                        .hypot(lo[2].abs().max(hi[2].abs())) * scale + 0.045;
                    if dist(p, center) + extent > radius
                        || !clear(p, extent, &fixtures_sites, &roads, w)
                    {
                        continue;
                    }
                    plant(
                        kind, p, yaw, scale, format!("{}-common{k}", r.id), &mut map, false,
                    )?;
                    fixtures_sites.push((p, extent));
                }
                // Reserve the gathering area before the wall and tree passes.
                sites.push((center, radius));
            }
        }
        for (k, (p, yaw)) in yards.into_iter().enumerate() {
            if clear(p, 1.95, &sites, &roads, w) {
                plant(
                    "dry-stone-wall",
                    p,
                    yaw,
                    1.,
                    format!("{}-f{k}", r.id),
                    &mut map,
                    false,
                )?;
                sites.push((p, 1.95));
            }
        }
        let mut extras = 0;
        for k in 0..(r.cells * r.cells * 10).min(2200) {
            let x = hash(seed, k, 483) * w;
            let z = hash(seed, k, 722) * w;
            let p = [x, z];
            let grove = (x * 0.132 + z * 0.041).sin() + (z * 0.19 - x * 0.08).cos();
            if grove < 0.31 && hash(seed, k, 111) < 0.85 {
                continue;
            }
            let kind = match k % 7 {
                0 | 1 => "shrub",
                2 | 3 => "orchard-tree",
                _ => "small-tree",
            };
            let scale = 0.79 + hash(seed, k, 812) * 0.86;
            let radius = if kind == "shrub" { 0.85 } else { 1.8 * scale };
            if !clear(p, radius, &sites, &roads, w) {
                continue;
            }
            plant(
                kind,
                p,
                hash(seed, k, 512) * 360.,
                scale,
                format!("{}-g{k}", r.id),
                &mut map,
                false,
            )?;
            sites.push((p, radius));
            extras += 1;
            if extras >= r.cells * r.cells * 3 {
                break;
            }
        }
    }
    ground.routes = roads
        .into_iter()
        .map(|line| line.into_iter().map(|p| p.map(|x| x / w)).collect())
        .collect();
    ground.heights = map.iter().map(|v| v / ground.scale).collect();
    ground.streets = Some(r.cells);
    insert(objects, ground)?;
    validate_objects(objects).map(|_| ())
}

#[test]
fn occupied_frontages_are_connected_and_repeatable() {
    for seed in 0..32 {
        let recipe = || {
            serde_json::from_value::<Recipe>(json!({"id":"hamlet","layout":"village","cells":8,"spacing":14,"seed":seed,"origin":[0,0,0],"relief":8})).unwrap()
        };
        let mut a = Objects::new();
        let mut b = Objects::new();
        world::generate(&mut a, recipe()).unwrap();
        world::generate(&mut b, recipe()).unwrap();
        assert_eq!(a, b);
        let land = &a["hamlet-ground"];
        assert!(land.routes.len() >= 3);
        for branch in &land.routes[1..] {
            assert!(land.routes[0].contains(&branch[0]));
        }
        let mut sites = vec![];
        let roads: Vec<Vec<P>> = land
            .routes
            .iter()
            .map(|l| l.iter().map(|p| p.map(|q| q * 112.)).collect())
            .collect();
        for o in a.values().filter(|o| o.id.as_bytes()[7].is_ascii_digit()) {
            let p = [o.position[0] + 56., o.position[2] + 56.];
            let (lo, hi) = bounds(&Object::new("test", &o.prefab, [0.; 3])).unwrap();
            let r = lo[0]
                .abs()
                .max(hi[0].abs())
                .hypot(lo[2].abs().max(hi[2].abs()))
                * o.scale;
            assert!(clear(p, r, &sites, &roads, 112.));
            sites.push((p, r));
        }
        assert!(sites.len() >= 6);
    }
}
