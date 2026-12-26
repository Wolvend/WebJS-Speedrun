//! A paired settlement on a glacial lake. All distances in metres.
use super::*;
#[derive(Debug, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Request {
    id: String,
    seed: u32,
    ocean: bool,
    rays: u8,
    far: bool,
    waves: f32,
    catchment: u32,
    rain: f32,
    erodibility: f32,
    peaks: f32,
    spacing: f32,
    density: f32,
    relief: f32,
    lake: f32,
    forest: f32,
    balance: f32,
}
impl Default for Request {
    fn default() -> Self {
        Self {
            id: "lake".into(),
            seed: 42,
            ocean: false,
            rays: 6,
            far: true,
            waves: 1.,
            catchment: 180,
            rain: 1.,
            erodibility: 1.,
            peaks: 910.,
            spacing: 740.,
            density: 0.8,
            relief: 130.,
            lake: 86.,
            forest: 0.65,
            balance: 0.5,
        }
    }
}
fn noise(x: u32) -> f32 {
    let a = (x ^ (x >> 16)).wrapping_mul(0x7feb352d);
    let b = (a ^ (a >> 15)).wrapping_mul(0x846ca68b);
    (b ^ (b >> 16)) as f32 / u32::MAX as f32
}
fn smooth(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}
// Reject a planting site if the terrain under a 6 m crown is steeper
// than the forest limit. Use the same triangulation as the renderer.
fn tree_slope(at: impl Fn(f32, f32) -> f32) -> bool {
    let dx = at(3., 0.) - at(-3., 0.);
    let dz = at(0., 3.) - at(0., -3.);
    dx.hypot(dz) > 4.2
}
fn sample(map: &[f32], x: f32, z: f32) -> f32 {
    world::sample(map, 65, x / 640. + 0.5, z / 640. + 0.5)
}
// Interpolate a seeded lattice in a rotated frame to avoid repeating axis-aligned folds.
fn field2(x: f32, z: f32, seed: u32) -> f32 {
    let (u, v) = (0.8 * x - 0.6 * z, 0.6 * x + 0.8 * z);
    let a = u.floor() as i32;
    let b = v.floor() as i32;
    let h = |i: i32, j: i32| {
        2. * noise(seed ^ (i as u32).wrapping_mul(0x9e3779b9) ^ (j as u32).wrapping_mul(0x85ebca6b))
            - 1.
    };
    let t = smooth(u - a as f32);
    let q = smooth(v - b as f32);
    let row = |j| h(a, j) * (1. - t) + h(a + 1, j) * t;
    row(b) * (1. - q) + row(b + 1) * q
}
// A long uplift belt, dissected by meandering transverse valleys and their side spurs.
fn massif(a: f32, b: f32, seed: u32) -> f32 {
    let n = |k: f32, s| field2(a * k, b * k, seed ^ s);
    let warp = 0.29 * n(1.25, 41) + 0.085 * n(3.5, 61) + 0.026 * n(8., 17);
    let u = a + warp + 0.22 * b;
    let v = b + 0.34 * n(0.94, 27) + 0.09 * n(3., 25);
    let belt = (1. - ((v - 2.05 + 0.22 * a) * 0.89).abs()).clamp(0., 1.);
    let trough = field2(u * 1.05, v * 0.63, seed ^ 149).abs();
    let shoulder = smooth(trough / 0.44);
    let mut weight = 1.;
    let mut amplitude = 0.294;
    let mut crest = 0.;
    let (mut x, mut z) = (u * 1.65, v * 1.35);
    for octave in 0..5 {
        let v = field2(x, z, seed ^ (79 + octave * 37));
        // Broad crests instead of a cusp at every noise zero crossing.
        let ridge = (1. - v * v).max(0.).powi(3);
        crest += weight * amplitude * ridge;
        weight = (ridge * 1.6).min(1.);
        amplitude *= 0.46;
        (x, z) = (1.71 * x + 1.04 * z, 1.71 * z - 1.04 * x);
    }
    (0.09
        + 0.21 * belt
        + 0.13 * n(0.95, 1)
        + (0.23 + crest) * (0.34 + 0.66 * shoulder)
        + 0.023 * n(12., 12))
    .max(0.06)
}
// Split runoff among downhill neighbours, then transport loose material down oversteep faces.
fn erode(grid: &mut [f32], w: usize, cell: f32, passes: usize, locked: impl Fn(usize) -> bool) {
    let len = grid.len();
    let fixed = |i: usize| i < w || i >= len - w || i % w == 0 || i % w == w - 1 || locked(i);
    let mut order: Vec<_> = (0..grid.len()).filter(|&i| !fixed(i)).collect();
    // Lower only convex outliers above opposing slopes. Preserve saddles, channels and shorelines.
    let mut old = grid.to_vec();
    for radius in [4, 3, 2, 1] {
        old.copy_from_slice(grid);
        let r = radius;
        for &i in &order {
            if i % w < r || i % w + r >= w || i < w * r || i + w * r >= len || old[i] < cell * 2. {
                continue;
            }
            let mut relief = [r, r * w, r * (w + 1), r * (w - 1)]
                .map(|step| old[i] - old[i - step].max(old[i + step]));
            relief.sort_unstable_by(f32::total_cmp);
            let cap = cell * (r as f32) * 0.19;
            grid[i] -= (relief[2] - cap).max(0.) * 0.68;
        }
    }
    let mut flow = vec![1f32; grid.len()];
    let mut change = vec![0f32; grid.len()];
    for _ in 0..passes {
        order.sort_unstable_by(|&a, &b| grid[b].total_cmp(&grid[a]));
        flow.fill(1.);
        change.fill(0.);
        for &i in &order {
            if grid[i] <= 5. {
                continue;
            }
            let mut sum = 0.;
            let mut steep = 0f32;
            let mut weights = [(0usize, 0.); 8];
            for (slot, k) in weights.iter_mut().zip([
                i - w - 1,
                i - w,
                i - w + 1,
                i - 1,
                i + 1,
                i + w - 1,
                i + w,
                i + w + 1,
            ]) {
                let d = if i.abs_diff(k) == 1 || i.abs_diff(k) == w {
                    1.
                } else {
                    std::f32::consts::SQRT_2
                };
                let dh = (grid[i] - grid[k]).max(0.);
                let slope = dh / d;
                steep = steep.max(slope);
                let weight = slope * slope * slope;
                sum += weight;
                *slot = (k, weight);
                if !fixed(k) && grid[k] > 5. {
                    let slip = (dh - cell * 1.05 * d).max(0.) * 0.035;
                    change[i] -= slip;
                    change[k] += slip;
                }
            }
            if sum > 0. {
                let concentrated = (flow[i] - 1.).max(0.);
                let incision = (0.012 + concentrated * 0.023).min(0.31) * steep;
                change[i] -= incision;
                for (k, weight) in weights {
                    if weight > 0. {
                        let share = weight / sum;
                        flow[k] += flow[i] * share;
                        if !fixed(k) && grid[k] > 5. {
                            change[k] += incision * share * 0.18;
                        }
                    }
                }
            }
        }
        for &i in &order {
            if grid[i] > 5. {
                grid[i] = (grid[i] + change[i]).max(5.);
            }
        }
    }
}
impl Request {
    fn land(&self) -> Vec<f32> {
        let phase = noise(self.seed) * 6.28;
        let mut grid: Vec<f32> = (0..4225)
            .map(|i| {
                let x = ((i % 65) as f32 - 32.) * 10.;
                let z = ((i / 65) as f32 - 32.) * 10.;
                let wave = |k: f32| {
                    (x * k + phase + 0.6 * (z * k).sin()).sin() * (z * k * 0.72 - phase).cos()
                };
                let shore = (x / 143.).hypot((z - 9. * (x / 58. + phase).sin()) / self.lake)
                    + 0.052 * wave(0.047)
                    + 0.027 * wave(0.1);
                let bank = ((shore - 1.) * 27.).clamp(-12., 4.);
                let rim = ((z.abs() - 108. + 24. * wave(0.023)) / 170.).max((x.abs() - 263.) / 88.);
                let folds = massif(x / 235., z / 285. + 0.9, self.seed ^ 135);
                let rock = self.relief * smooth(rim) * folds;
                if self.ocean {
                    let bay = smooth(1. - x.abs() / 155.);
                    let coast = -88. + bay * (59. + 10. * wave(0.046));
                    if z < coast - 4. {
                        let depth =
                            (coast - z) * 0.24 * (1. + 0.36 * wave(0.034) + 0.23 * wave(0.056));
                        return -depth.min(40.);
                    }
                    let shelf = ((z - coast) * (0.65 - 0.49 * bay)).clamp(-24., 4.);
                    let highlands = smooth((z - 92. + bay * 62.) / 164.);
                    return shelf
                        + highlands * self.relief * folds * 0.78
                        + bay * smooth((z - coast) / 30.) * wave(0.035);
                }
                let bench = smooth(((x.abs() - 220.).abs() - 70.).max(z.abs() - 90.) / 25.);
                4. + bench * (bank - 4. + rock + 1.3 * wave(0.031) + 0.6 * wave(0.1))
            })
            .collect();
        erode(&mut grid, 65, 10., 6, |_| false);
        grid
    }
    // Screen a 120 m quay and its immediate approach, not just a berth centre.
    fn sites(&self, map: &[f32]) -> Result<[(f32, f32, f32); 2]> {
        if !self.ocean {
            return Ok([(-220., 0., 0.), (220., 0., 0.)]);
        }
        let mut sites = [(0., 0., 0.); 2];
        for (i, dir) in [-1., 1.].into_iter().enumerate() {
            let mut best = f32::NEG_INFINITY;
            for col in (200..=250).step_by(5) {
                let x = dir * col as f32;
                let mut depth = 100f32;
                let mut dry = 0;
                for j in -12..=12 {
                    let u = x + j as f32 * 5.;
                    for k in 0..=20 {
                        depth = depth.min(-sample(map, u, -143. - k as f32 * 4.));
                    }
                    for k in 0..=15 {
                        let z = -70. + k as f32 * 10.;
                        if sample(map, u, z) > 1.
                            && (sample(map, u, z + 5.) - sample(map, u, z - 5.)).abs() < 0.6
                        {
                            dry += 1;
                        }
                    }
                }
                let fraction = dry as f32 / 400.;
                if depth < 5. || fraction < 0.85 {
                    continue;
                }
                let score = depth.min(12.) + fraction * 12. - (x.abs() - 200.) * 0.025;
                if score > best {
                    best = score;
                    sites[i] = (x, depth, fraction)
                }
            }
            if !best.is_finite() {
                return Err("No port site meets berth depth and dry frontage limits".into());
            }
        }
        Ok(sites)
    }
    // Compare arcs on both banks. A level approach is reserved at each terminus.
    fn line(&self, map: &[f32]) -> Result<(Vec<V>, Vec<f32>, f32)> {
        let mut best = None;
        let mut cost = f32::INFINITY;
        let [west, east] = self.sites(map)?;
        let step = (east.0 - west.0) / 44.;
        let drop = step * 0.035;
        for side in [1., -1.] {
            if self.ocean && side > 0. {
                continue;
            }
            for offset in [70., 80.] {
                if self.ocean && offset > 70. {
                    continue;
                }
                for bend in (10..=70).step_by(5) {
                    let mut points = vec![];
                    let mut ground = vec![];
                    let mut score = 0.;
                    for i in 0..49 {
                        let x = west.0 + (i as f32 - 2.) * step;
                        let z = side
                            * (offset
                                + (if self.ocean { -1. } else { 1. })
                                    * bend as f32
                                    * smooth(1. - x.abs() / 180.));
                        let y = sample(map, x, z);
                        ground.push(y);
                        points.push([x, y + 0.8, z]);
                    }
                    for i in 0..48 {
                        let a = points[i];
                        let dz = points[i + 1][2] - a[2];
                        score += dz * dz * 0.025;
                        for j in 0..=10 {
                            let x = a[0] + j as f32 * step / 10.;
                            let z = a[2] + dz * j as f32 / 10.;
                            for edge in [-3., 0., 3.] {
                                let h = sample(map, x, z + edge);
                                if h < 0.35 {
                                    score = f32::INFINITY
                                }
                                for v in &mut points[i..=i + 1] {
                                    v[1] = v[1].max(h + 0.8)
                                }
                            }
                        }
                    }
                    for i in 0..48 {
                        points[i + 1][1] = points[i + 1][1]
                            .max(points[i][1] - if (4..44).contains(&i) { drop } else { 0. });
                    }
                    for i in (0..48).rev() {
                        points[i][1] = points[i][1]
                            .max(points[i + 1][1] - if (4..44).contains(&i) { drop } else { 0. });
                    }
                    for (v, h) in points.iter().zip(&ground) {
                        score += (v[1] - h).powi(2) + 0.2 * v[1];
                    }
                    if score < cost {
                        cost = score;
                        best = Some((points, ground, side))
                    }
                }
            }
        }
        best.ok_or("No dry shore alignment. Reduce lake radius.".into())
    }
    pub fn build(&self, p: &mut Project) -> Result<Value> {
        if !valid_id(&self.id)
            || self.id.len() > 40
            || ![self.density, self.balance, self.forest]
                .iter()
                .all(|v| (0.0..=1.).contains(v))
            || !(60.0..=185.).contains(&self.relief)
            || !(60.0..=96.).contains(&self.lake)
        {
            return Err("Expected density/balance/forest 0..1, relief 60..185, lake 60..96".into());
        }
        if !(350.0..=1600.).contains(&self.peaks) || !(280.0..=1800.).contains(&self.spacing) {
            return Err("peaks 350..1600 m, spacing 280..1800 m".into());
        }
        if !(0.0..=3.).contains(&self.rain) || !(0.0..=2.).contains(&self.erodibility) {
            return Err("rain 0..3, erodibility 0..2".into());
        }
        if !(40..=3000).contains(&self.catchment) {
            return Err("Catchment must be 40..3000 cells".into());
        }
        if self.rays > 16 || !(0.0..=2.).contains(&self.waves) {
            return Err("rays 0..16, waves 0..2".into());
        }
        let mut rivers = Value::Null;
        let mut map = self.land();
        if self.ocean {
            for i in (1..64).step_by(2) {
                for edge in [0, 64] {
                    let j = i * 65 + edge;
                    map[j] = (map[j - 65] + map[j + 65]) * 0.5;
                }
                let j = 4160 + i;
                map[j] = (map[j - 1] + map[j + 1]) * 0.5;
            }
            rivers = self.ranges(p, &map)?;
        }
        let (points, ground, side) = self.line(&map)?;
        let id = |suffix: &str| format!("{}-{suffix}", self.id);
        let mut g = Object::new(&id("ground"), "terrain-patch", [0.; 3]);
        g.scale = 6.4;
        g.mountain = true;
        g.seaside = self.ocean;
        g.woodland = Some(1.);
        g.snow_line = Some(if self.ocean { 1. } else { 0.32 });
        g.biome = biome::Biome::Alpine;
        g.color = Some("#60794c".into());
        g.heights = map.iter().map(|y| y / 6.4).collect();
        insert(&mut p.objects, g)?;
        let mut water = Object::new(&id("water"), "water-plane", [0., -4., 0.]);
        water.scale = 80.;
        if self.ocean {
            let mut sea = if self.far {
                Object::new(&id("water"), "offshore-plane", [0., 0., -2980.])
            } else {
                Object::new(&id("water"), "ocean-plane", [0., 0., -920.])
            };
            sea.scale = 100.;
            insert(&mut p.objects, sea)?;
        } else {
            insert(&mut p.objects, water)?;
        }
        let stops = [points[2], points[46]];
        let length = points
            .windows(2)
            .map(|v| (v[1][0] - v[0][0]).hypot(v[1][2] - v[0][2]))
            .sum::<f32>();
        let lift = points
            .iter()
            .zip(&ground)
            .map(|(v, y)| v[1] - y)
            .fold(0., f32::max);
        transit::Request::shoreline(p, self.id.clone(), points.clone(), ground)?;
        let mut counts = [0; 2];
        let mut population = [0; 2];
        for (name, w, d, color) in [
            ("avenue", 8., 150., "#484a4a"),
            ("loop", 5., 129., "#585956"),
            ("street", 57., 5., "#585956"),
            ("walk", 3., 150., "#afa89a"),
        ] {
            let key = id(name);
            if p.models.contains_key(&key) {
                return Err("Duplicate road model".into());
            }
            builder::define(
                p,
                key,
                forge::compile_text(format!("box 0 0 0 {w} 0.24 {d} {color}"))?,
            )?;
        }
        for (town, stop) in stops.iter().enumerate() {
            let x = stop[0];
            let z = stop[2];
            let rate = self.density
                * (if town == 0 {
                    1.5 - self.balance
                } else {
                    0.5 + self.balance
                });
            let mut road = |kind: &str, dx: f32, dz: f32| {
                insert(
                    &mut p.objects,
                    Object::new(
                        &id(&format!(
                            "r{town}-{}",
                            (dx + 100.) as i32 * 1000 + dz as i32
                        )),
                        &id(kind),
                        [
                            x + dx,
                            if kind == "walk" { 4.03 } else { 4. },
                            z - side * dz,
                        ],
                    ),
                )
            };
            road("avenue", 0., 82.)?;
            for dir in [-1., 1.] {
                road("walk", dir * 5.5, 82.)?;
                road("loop", dir * 63.5, 84.)?;
                for row in 0..5 {
                    road("street", dir * 32.5, 22. + row as f32 * 31.)?
                }
            }
            {
                let key = id(&format!("stair{town}"));
                let rise = stop[1] + 0.34 - 4.12;

                let m = id(&format!("step{town}"));
                {
                    if p.models.contains_key(&m) {
                        return Err("Duplicate steps".into());
                    }
                    let mut nodes = vec![];
                    for j in 0..7 {
                        let a = rise * (7 - j) as f32 / 7.;
                        nodes.push(builder::Node::free(
                            format!("s{j}"),
                            "box".into(),
                            [4., a + 0.2, 0.35],
                            [0., a / 2. - 0.1, -side * (j as f32 * 0.35 + 5.56)],
                            [0.; 3],
                            "#aba99e".into(),
                            0,
                        ));
                    }
                    builder::define(p, m.clone(), builder::Definition { version: 1, nodes })?;
                    insert(&mut p.objects, Object::new(&key, &m, [x, 4.12, z]))?;
                }
            }
            for row in 0..5 {
                for dir in [-1., 1.] {
                    insert(
                        &mut p.objects,
                        Object::new(
                            &id(&format!("lamp{town}-{row}-{dir}")),
                            "street-lamp",
                            [x + dir * 4.55, 4.12, z - side * (17. + row as f32 * 31.)],
                        ),
                    )?;
                }
            }
            if !self.ocean {
                // One stepped landing per town, anchored to the cross street nearest the lake centre.
                let pier_z = z - side * 84.;
                let sign = x.signum();
                let mut shore = 154.;
                while shore > 80. && sample(&map, sign * shore, pier_z) > 0. {
                    shore -= 1.;
                }
                let mut nodes = vec![];
                let mut part = |size, pos, c: &str| {
                    nodes.push(builder::Node::free(
                        format!("dock{}", nodes.len()),
                        "box".into(),
                        size,
                        pos,
                        [0.; 3],
                        c.into(),
                        0,
                    ))
                };
                let len = 154. - shore + 17.;
                for j in 0..(len.ceil() as i32) {
                    let t = j as f32 + 0.5;
                    let y = (4.12 - t * 0.25)
                        .max(0.65)
                        .max(sample(&map, sign * (154. - t), pier_z) + 0.14);
                    part([1.01, 0.32, 3.6], [-sign * t, y - 0.16, 0.], "#967255");
                    if j % 4 == 0 {
                        for edge in [-1.55, 1.55] {
                            part([0.23, 15., 0.23], [-sign * t, y - 7.1, edge], "#453c32");
                        }
                    }
                }
                let model = id(&format!("landing{town}"));
                if p.models.contains_key(&model) {
                    return Err("Duplicate landing".into());
                }
                builder::define(p, model.clone(), builder::Definition { version: 1, nodes })?;
                insert(
                    &mut p.objects,
                    Object::new(&model, &model, [154. * sign, 0., pier_z]),
                )?;
            }
            for col in 0..8 {
                for row in 0..10 {
                    let n = town * 80 + col * 10 + row;
                    let rand = |k: u32| noise(self.seed ^ (n as u32 * 1337 + k));
                    let dx = (col as f32 - 3.5) * 14. + if col < 4 { -7. } else { 7. };
                    let dz = 14. + (row / 2) as f32 * 31. + (row % 2) as f32 * 16.;
                    let px = x + dx;
                    let pz = z - side * dz;
                    let access = 1. - dx.hypot(dz) / 200.;
                    let waterfront = (1. - (px.abs() - 150.).abs() / 55.).max(0.);
                    let jobs = (1. - (dx + town as f32 * 30. - 15.).hypot(dz - 40.) / 80.).max(0.);
                    let demand = rate
                        * (0.34
                            + 0.56 * access
                            + 0.18 * waterfront
                            + 0.22 * jobs
                            + 0.18 * (1. - dx.abs() / 65.));
                    let mut low = 1000f32;
                    let mut high = -1000f32;
                    for a in [-6., 0., 6.] {
                        for b in [-5., 0., 5.] {
                            let y = sample(&map, px + a, pz + b);
                            low = low.min(y);
                            high = high.max(y)
                        }
                    }
                    if low < 3.85 || high - low > 0.45 {
                        continue;
                    }
                    let kind = if rand(1) >= demand {
                        "small-tree"
                    } else if jobs > 0.35 && rand(2) < 0.4 {
                        "corner-shop"
                    } else if demand * access + rand(3) * 0.35 > 0.74 {
                        "apartment-stack"
                    } else if waterfront > 0.6 && rand(4) < 0.55 {
                        "courtyard-house"
                    } else if rand(4) < 0.55 {
                        "row-house"
                    } else {
                        "village-cottage"
                    };
                    let mut o = Object::new(&id(&format!("lot{n}")), kind, [0.; 3]);
                    o.yaw = if (row % 2 == 0) == (side < 0.) {
                        0.
                    } else {
                        180.
                    };
                    if kind != "small-tree" {
                        o.variant = Some(((rand(6) * 11.) as u8 + town as u8 * 4) % 12);
                    }
                    let (a, b) = bounds(&o)?;
                    o.scale = (11.8 / (b[0] - a[0]))
                        .min(9.4 / (b[2] - a[2]))
                        .min(1.1 + 0.55 * rand(5));
                    o.position = [
                        px - (a[0] + b[0]) * o.scale / 2.,
                        low - a[1] * o.scale,
                        pz - (a[2] + b[2]) * o.scale / 2.,
                    ];
                    if kind != "small-tree" {
                        counts[town] += 1;
                        population[town] += match kind {
                            "apartment-stack" => 24,
                            "row-house" => 8,
                            "corner-shop" => 2,
                            _ => 4,
                        };
                    }
                    insert(&mut p.objects, o)?;
                }
            }
        }
        if self.ocean {
            self.ports(p, stops)?;
        }
        let grove = id("spruce");
        if p.models.contains_key(&grove) {
            return Err("Duplicate spruce".into());
        }
        builder::define(
            p,
            grove.clone(),
            forge::compile_text("cylinder 0 2.5 0 0.43 8 0.43 #544537;cone 0 4.25 0 5.6 5 5.6 #193e34;cone 0 6.25 0 5.1 5.6 5.1 #244d3e;cone 0 8.4 0 4.1 5.6 4.1 #28543f;cone 0 10.6 0 2.9 6 2.9 #345b42".into())?,
        )?;
        let mut trees = 0;
        for i in 0..2400u32 {
            let r = |k| noise(self.seed ^ (i * 37 + k));
            if r(1) > self.forest {
                continue;
            }
            let x = r(2) * 620. - 310.;
            let z = r(3) * 620. - 310.;
            let y = sample(&map, x, z);
            if (self.ocean && z < -59. && x.abs() > 150.)
                || ((z - stops[0][2] + side * 84.).abs() < 5. && x.abs() > 90.)
                || y < 1.
                || y > self.relief * 0.65
                || (stops.iter().any(|s| (x - s[0]).abs() < 70.)
                    && (z - stops[0][2] + side * 82.).abs() < 83.)
            {
                continue;
            }
            let j = (((x - points[0][0]) / (points[1][0] - points[0][0])).round() as i32)
                .clamp(0, 48) as usize;
            if x > points[0][0] - 8. && x < points[48][0] + 8. && (z - points[j][2]).abs() < 10. {
                continue;
            }
            if tree_slope(|dx, dz| sample(&map, x + dx, z + dz)) {
                continue;
            }
            let mut o = Object::new(
                &id(&format!("fir{i}")),
                if z < 95. || i % 10 == 0 {
                    "forest-fir"
                } else {
                    &grove
                },
                [x, y - 0.3, z],
            );
            o.scale = 0.6 + r(4) * 1.15;
            o.yaw = r(5) * 360.;
            insert(&mut p.objects, o)?;
            trees += 1;
        }
        if self.ocean {
            for i in 0..3800u32 {
                let r = |k| noise(self.seed ^ (i * 113 + k + 87321));
                let x = r(1) * 2700. - 1350.;
                let z = r(2) * 650. - 90.;
                if (x.abs() <= 320. && z <= 320.)
                    || r(3) > self.forest * (0.77 + 0.32 * (x * 0.025 + (z * 0.012).sin()).sin())
                {
                    continue;
                }
                let c = ((x + 320.) / 640.).floor() as i32;
                let row = ((z + 320.) / 640.).floor() as i32;
                let tile = &p.objects[&id(&format!("range{row}-{c}"))];
                let h = world::sample(
                    &tile.heights,
                    33,
                    (x - tile.position[0]) / 640. + 0.5,
                    (z - tile.position[2]) / 640. + 0.5,
                ) * 6.4;
                let tx = (x - tile.position[0]) + 320.;
                let tz = (z - tile.position[2]) + 320.;
                if tile.streams.iter().any(|&[i, w, _]| {
                    (tx - (i % 33.) * 20.).hypot(tz - (i / 33.).floor() * 20.) < w * 0.5 + 15.
                }) {
                    continue;
                }
                if h < 3.
                    || h > self.peaks * 0.35
                    || tree_slope(|dx, dz| {
                        world::sample(&tile.heights, 33, (tx + dx) / 640., (tz + dz) / 640.) * 6.4
                    })
                {
                    continue;
                }
                let mut o = Object::new(&id(&format!("forest{i}")), &grove, [x, h - 0.5, z]);
                o.scale = 0.74 + 0.68 * r(4);
                insert(&mut p.objects, o)?;
                trees += 1;
            }
        }
        Ok(
            json!({"rivers":rivers,"site_checks":if self.ocean{self.sites(&map)?.into_iter().map(|(x,d,f)|json!({"x":x,"min_depth_m":d,"buildable_fraction":f})).collect::<Vec<_>>()}else{vec![]},"ports":if self.ocean{2}else{0},"stations":stops,"buildings":counts,"resident_capacity_estimate":population,"trees":trees,"rail_m":length,"max_lift_m":lift}),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn trim_isolated_spires_without_shaving_a_plateau() {
        let mut hill = vec![100.; 225];
        hill[112] = 180.;
        erode(&mut hill, 15, 10., 0, |_| false);
        assert!(hill[112] < 110.);
        assert_eq!(hill[111], 100.);
        let mut plateau = vec![180.; 225];
        erode(&mut plateau, 15, 10., 0, |_| false);
        assert_eq!(plateau, vec![180.; 225]);
    }
    #[test]
    fn drainage_preserves_locked_cells_and_cuts_convergent_flow() {
        let mut g: Vec<f32> = (0..225)
            .map(|i| 100. - (i / 15) as f32 * 3. + ((i % 15) as f32 - 7.).abs() * 4.)
            .collect();
        let orig = g.clone();
        erode(&mut g, 15, 10., 1, |i| i == 20);
        assert_eq!(g[20], orig[20]);
        assert_eq!(&g[..15], &orig[..15]);
        assert!(g.iter().all(|h| h.is_finite()));
        assert!(orig[157] - g[157] > orig[22] - g[22]);
        let mut flat = vec![23.; 225];
        erode(&mut flat, 15, 10., 6, |_| false);
        assert_eq!(flat, vec![23.; 225]);
    }
    #[test]
    fn ports_are_dry_and_tiles_meet() {
        let mut p = Project::empty();
        let q = Request {
            ocean: true,
            forest: 1.,
            density: 1.,
            ..Default::default()
        };
        let stats = q.build(&mut p).unwrap();
        assert_eq!(stats["ports"], 2);
        builder::hydrate(&mut p).unwrap();
        validate_objects(&p.objects).unwrap();
        let center = &p.objects["lake-ground"].heights;
        let north = &p.objects["lake-range1-0"].heights;
        for i in 0..33 {
            assert!((north[i] - center[4160 + i * 2]).abs() < 0.001);
        }
        for x in [-220., 220.] {
            assert!(sample(center, x, -151.) * 6.4 < -4.);
            assert!(sample(center, x, -70.) * 6.4 > 0.);
        }
        for seed in 0..20 {
            let q = Request {
                ocean: true,
                seed,
                ..Default::default()
            };
            let m = q.land();
            let (points, _, _) = q.line(&m).unwrap();
            assert!(points.iter().all(|v| sample(&m, v[0], v[2]) > 0.));
        }
    }
    #[test]
    fn shoreline_constraints() {
        for seed in 0..20 {
            let q = Request {
                seed,
                lake: if seed % 2 == 0 { 60. } else { 96. },
                ..Default::default()
            };
            let map = q.land();
            let (pts, _, _) = q.line(&map).unwrap();
            assert!(sample(&map, 0., 0.) < 0.);
            for w in pts.windows(2) {
                assert!((w[0][1] - w[1][1]).abs() < 0.351);
                for i in 0..10 {
                    let t = i as f32 / 10.;
                    let y = sample(&map, w[0][0] + 10. * t, w[0][2] * (1. - t) + w[1][2] * t);
                    assert!(y > 0. && y < w[0][1].min(w[1][1]));
                }
            }
        }
    }
    #[test]
    fn density_preserves_corridor() {
        let mut p = Project::empty();
        let mut q = Request {
            forest: 0.,
            density: 0.2,
            ..Default::default()
        };
        let a = q.build(&mut p).unwrap();
        q.density = 1.;
        let mut full = Project::empty();
        let b = q.build(&mut full).unwrap();
        assert_eq!(a["stations"], b["stations"]);
        assert_eq!(
            p.objects["lake-ground"].heights,
            full.objects["lake-ground"].heights
        );
        for i in 0..2 {
            assert!(a["buildings"][i].as_u64() < b["buildings"][i].as_u64());
        }
        assert_eq!(b["trees"], 0);
    }
}

impl Request {
    fn ports(&self, p: &mut Project, stops: [V; 2]) -> Result<()> {
        let name = |suffix: &str| format!("{}-{suffix}", self.id);
        let hull = name("freighter");
        if p.models.contains_key(&hull) {
            return Err("Duplicate ship model".into());
        }
        let mut nodes = vec![];
        let mut slab = |pos: V, size: V, c: &str| {
            nodes.push(builder::Node::free(
                format!("p{}", nodes.len()),
                "box".into(),
                size,
                pos,
                [0.; 3],
                c.into(),
                0,
            ))
        };
        // Coaster: 96 m overall, 16 m beam, 4 m draft. Taper the forebody.
        for i in 0..24 {
            let x = i as f32 * 4. - 46.;
            let w = 16. * (1. - 0.84 * smooth((x - 30.) / 17.) - 0.22 * smooth((-x - 40.) / 9.));
            slab([x, -1.6, 0.], [4.01, 4.8, w * 0.95], "#893526");
            slab([x, 2.4, 0.], [4.01, 3.2, w], "#243844");
            slab([x, 4.1, 0.], [4.01, 0.2, w], "#868581");
        }
        slab([-36., 8., 0.], [12., 7.6, 12.], "#ebe6ce");
        slab([-34., 12.8, 0.], [10., 2., 16.], "#e7e5d7");
        slab([-34., 13., 0.], [10.1, 1., 16.1], "#1d3640");
        slab([-34., 14., 0.], [11., 0.4, 16.6], "#e7e5d7");
        slab([-34., 17., 0.], [0.4, 6., 0.4], "#edebe5");
        slab([-34., 18., 0.], [0.3, 0.4, 5.], "#edebe5");
        slab([-44., 9., 0.], [3., 10., 3.], "#c15a2e");
        slab([-44., 14., 0.], [3.1, 1., 3.1], "#252b2d");
        for side in [-1., 1.] {
            for j in 0..5 {
                slab(
                    [-40. + j as f32 * 2., 10., side * 6.05],
                    [1., 0.9, 0.12],
                    "#243844",
                );
            }
        }
        builder::define(p, hull.clone(), builder::Definition { version: 1, nodes })?;
        let yard = name("yard");
        if p.models.contains_key(&yard) {
            return Err("Duplicate yard".into());
        }
        builder::define(p,yard.clone(),forge::compile_text("box 0 0 0 120 0.24 8.3 #868583;row 14 box -55 0.13 1.7 5 0.02 0.12 8 0 0 #ebc36d;row 12 box -54 0.13 -2 0.12 0.02 3.6 10 0 0 #b8b7ae".into())?)?;
        let stack = name("stack");
        if p.models.contains_key(&stack) {
            return Err("Duplicate stack model".into());
        }
        builder::define(
            p,
            stack.clone(),
            forge::compile_text("box 0 1.295 0 2.438 2.59 6.06 #914b3d".into())?,
        )?;
        let mut serial = 0;
        let mut add = |model: &str, pos: V, yaw: f32, scale: f32, color: Option<String>| {
            serial += 1;
            let mut o = Object::new(&name(&format!("port{serial}")), model, pos);
            o.scale = scale;
            o.yaw = yaw;
            o.color = color;
            insert(&mut p.objects, o)
        };
        for (town, [x, _, _]) in stops.into_iter().enumerate() {
            add(&yard, [x, 4., -75.85], 0., 1., None)?;
            add("quay-apron", [x, -1.88, -110.], -90., 2., None)?;
            for dx in [-28., 24.] {
                add("quay-crane", [x + dx, 4.12, -134.], -90., 1.75, None)?;
            }
            add(&hull, [x, 0., -151.], 0., 1., None)?;
            add("harbor-tug", [x + 48., 0., -172.], 34., 1., None)?;
            for i in 0..16 {
                for j in 0..5 {
                    let f = noise(self.seed ^ ((town * 100 + i * 5 + j) as u32));
                    let paint = ["#a54e39", "#3a656c", "#d5c59b", "#394f70", "#9a7138"];
                    let color = Some(paint[(f * 4.99) as usize].to_owned());
                    if i < 10 {
                        for k in 0..if f < 0.6 { 2 } else { 3 } {
                            add(
                                if j == 0 || j == 4 {
                                    "cargo-container"
                                } else {
                                    &stack
                                },
                                [
                                    x - 26. + i as f32 * 6.3,
                                    4.2 + k as f32 * 2.59,
                                    -156.2 + j as f32 * 2.6,
                                ],
                                90.,
                                1.,
                                color.clone(),
                            )?;
                        }
                    }
                    if f < self.density && !(7..9).contains(&i) {
                        for k in 0..if f < 0.4 { 2 } else { 1 } {
                            add(
                                if j == 0 || j == 4 {
                                    "cargo-container"
                                } else {
                                    &stack
                                },
                                [
                                    x - 52.5 + i as f32 * 7.,
                                    4.12 + k as f32 * 2.59,
                                    -120. + j as f32 * 4.,
                                ],
                                90.,
                                1.,
                                color.clone(),
                            )?;
                        }
                    }
                }
            }
        }
        Ok(())
    }
}

impl Request {
    fn ranges(&self, p: &mut Project, local: &[f32]) -> Result<Value> {
        // Work on a continuous 20 m grid. Duplicate shared edges only after drainage.
        const W: usize = 161;
        let mut grid = vec![0f32; W * 129];
        // Estimate directional exposure from the adjacent 240 m of shore.
        // Move eroded material alongshore toward sheltered coves.
        let mut shoreline = [0f32; W];
        let mut rock = [0f32; W];
        let mut sand = [0f32; W];
        for i in 0..W {
            let x = i as f32 * 20. - 1600.;
            shoreline[i] = -82.
                + 94. * field2(x / 350., 1.7, self.seed ^ 871)
                + 21. * field2(x / 82., 1.1, self.seed ^ 905);
            rock[i] = smooth(0.5 + field2(x / 245., 2.8, self.seed ^ 199));
        }
        for _ in 0..5 {
            let old = shoreline;
            for i in 1..W - 1 {
                let near = old[i.saturating_sub(6)] + old[(i + 6).min(W - 1)];
                let exposure = smooth(0.48 + (near * 0.5 - old[i]) / 95.);
                let retreat = self.waves * (0.24 + exposure) * (1. - 0.75 * rock[i]) * 5.;
                shoreline[i] += retreat;
                sand[i - 1] += retreat * 0.32;
                sand[i + 1] += retreat * 0.68;
            }
            for i in 1..W - 1 {
                let drift = (sand[i - 1] + sand[i + 1] - 2. * sand[i]) * 0.22;
                sand[i] += drift;
            }
        }
        for (idx, v) in grid.iter_mut().enumerate() {
            let x = (idx % W) as f32 * 20. - 1600.;
            let z = (idx / W) as f32 * 20. - 320.;
            let gap = (x.abs() - 320.).max(z - 320.).max(0.);
            let border = sample(local, x, z);
            let a = x / self.spacing;
            let b = z / self.spacing;
            let mass = massif(a, b, self.seed);
            let col = idx % W;
            let coast = shoreline[col] - sand[col] * 0.7;
            let exposure = smooth(0.5 - coast / 115. - 0.82);
            let cliff = smooth(rock[col] * 1.23 + 0.94 * exposure - 0.48);
            let inland = z - coast;
            let beach = (inland * (0.102 / (1. + sand[col] * 0.045))).clamp(-22., 4.);
            let bluff = (inland * 0.92).clamp(-25., 3.)
                + smooth(inland / 26.)
                    * (1. - smooth((inland - 45.) / 180.))
                    * (38. + 45. * rock[col]);
            let ocean = beach + (bluff - beach) * cliff;
            let terrace = smooth((z - coast) / 95.) * (1. - smooth((z - coast) / 680.));
            let floodplain = terrace
                * (11. * field2(x / 180., z / 180., self.seed ^ 45)
                    + 4. * field2(x / 78., z / 78., self.seed ^ 905));
            let y = ocean + self.peaks * mass * smooth((z - coast) / 1820.) + floodplain;
            let h = border + (y - border) * smooth(gap / 340.);

            *v = h;
        }
        erode(&mut grid, W, 20., 10, |i| {
            i / W <= 32 && (64..=96).contains(&(i % W))
        });
        let net = runoff::drain(&mut grid, self.catchment, self.rain, self.erodibility);
        let light = terrain_light::bake(&grid, W, self.rays);
        if self.far {
            self.horizon(p, &grid)?;
        }
        for row in 0..4 {
            for col in -2..=2 {
                if row == 0 && col == 0 {
                    continue;
                }
                let cx = col as f32 * 640.;
                let cz = row as f32 * 640.;
                let mut tile = Object::new(
                    &format!("{}-range{row}-{col}", self.id),
                    "terrain-patch",
                    [cx, 0., cz],
                );
                tile.scale = 6.4;
                tile.mountain = true;
                tile.seaside = row == 0;
                tile.woodland = Some(1.);
                tile.biome = biome::Biome::Alpine;
                let mut lo = f32::INFINITY;
                let mut hi = f32::NEG_INFINITY;
                for j in 0..33 {
                    for i in 0..33 {
                        let x = cx + (i as f32 - 16.) * 20.;
                        let z = cz + (j as f32 - 16.) * 20.;
                        let h =
                            grid[((z + 320.) / 20.) as usize * W + ((x + 1600.) / 20.) as usize];
                        lo = lo.min(h);
                        hi = hi.max(h);
                        let q = net.width
                            [((z + 320.) / 20.) as usize * W + ((x + 1600.) / 20.) as usize];
                        if q > 0. {
                            tile.streams.push([
                                tile.heights.len() as f32,
                                q,
                                (h + runoff::depth(q)).max(0.) / 6.4,
                            ]);
                        }
                        tile.heights.push(h / 6.4);
                        if !light.is_empty() {
                            tile.daylight.push(
                                light[((z + 320.) / 20.) as usize * W
                                    + ((x + 1600.) / 20.) as usize],
                            );
                        }
                    }
                }
                tile.snow_line =
                    Some(((self.peaks * 0.46 - lo) / (hi - lo).max(1.) - 0.12).clamp(0., 1.));
                insert(&mut p.objects, tile)?;
            }
        }
        Ok(
            json!({"sediment_m3":{"cut":net.sediment[0],"deposited":net.sediment[1],"exported":net.sediment[2]},"mouths":net.mouths,"confluences":net.confluences,"metres":net.metres,"catchment_m2":400*self.catchment}),
        )
    }
}

// Continue the regional slope for the first coarse cell, then damp it.
// Widen the sampling footprint with distance so narrow gullies do not
// extrude into parallel grooves. Coordinates are shared across all tiles.
fn range_extension(g: &[f32], x: f32, z: f32) -> f32 {
    let u = x.clamp(-1600., 1600.);
    let v = z.clamp(-320., 2240.);
    let dx = x - u;
    let dz = z - v;
    let d = dx.hypot(dz);
    let at = |a: f32, b: f32| {
        let i = ((a + 1600.) / 20.).clamp(0., 160.);
        let j = ((b + 320.) / 20.).clamp(0., 128.);
        let row = |r: usize| {
            let k = r * 161 + i as usize;
            g[k] + (g[r * 161 + (i.ceil() as usize)] - g[k]) * i.fract()
        };
        let h = row(j as usize);
        h + (row(j.ceil() as usize) - h) * j.fract()
    };
    if d == 0. {
        return at(u, v);
    }
    let (nx, nz) = (dx / d, dz / d);
    let profile = |offset: f32| {
        let (a, b) = (u - nz * offset, v + nx * offset);
        let h = at(a, b);
        let slope = (h - at(a - 100. * nx, b - 100. * nz)).clamp(-60., 60.);
        h + slope * d.min(100.) / 100.
    };
    let radius = 0.36 * d;
    0.5 * profile(0.) + 0.25 * (profile(radius) + profile(-radius))
}

#[test]
fn horizon_continues_grades_and_preserves_boundary() {
    let g: Vec<_> = (0..161 * 129).map(|k| (k % 161) as f32 * 2.).collect();
    assert_eq!(range_extension(&g, 1600., 20.), 320.);
    assert_eq!(range_extension(&g, 1700., 20.), 330.);
    assert_eq!(range_extension(&g, -1700., 20.), -10.);
    assert_eq!(range_extension(&g, 5., 2240.), 160.5);
    assert_eq!(range_extension(&g, 0., 2440.), 160.);
}

impl Request {
    // Five 100 m meshes outside the 20 m regional grid. The first coarse row
    // samples its neighbour, and the outer belt blends into lower distant ranges.
    fn horizon(&self, p: &mut Project, g: &[f32]) -> Result<()> {
        for (j, (cx, cz)) in [
            (-3200., 640.),
            (3200., 640.),
            (-3200., 3840.),
            (0., 3840.),
            (3200., 3840.),
        ]
        .into_iter()
        .enumerate()
        {
            let mut tile = Object::new(
                &format!("{}-far{j}", self.id),
                "terrain-patch",
                [cx, 0., cz],
            );
            tile.scale = 32.;
            tile.mountain = true;
            tile.biome = biome::Biome::Alpine;
            tile.woodland = Some(1.);
            tile.seaside = j < 2;
            let mut hi = 0f32;
            let mut lo = f32::INFINITY;
            for row in 0..33 {
                for col in 0..33 {
                    let x = cx + (col as f32 - 16.) * 100.;
                    let z = cz + (row as f32 - 16.) * 100.;
                    let distance = (x.abs() - 1600.).max(z - 2240.).max(-320. - z).max(0.);
                    let edge = if distance >= 610. {
                        0.
                    } else {
                        range_extension(g, x, z)
                    };
                    let coast = -85. + 180. * field2(x / 700., 0.8, self.seed ^ 293);
                    let far = ((z - coast) * 0.15).clamp(-28., 4.)
                        + self.peaks
                            * 1.16
                            * massif(x / self.spacing, z / self.spacing, self.seed ^ 121)
                            * smooth((z - coast) / 1980.);
                    let h = edge + (far - edge) * smooth(distance / 610.);
                    hi = hi.max(h);
                    lo = lo.min(h);
                    tile.heights.push(h / 32.);
                }
            }
            let original = tile.heights.clone();
            for i in 1..32 {
                for k in 1..32 {
                    let q = i * 33 + k;
                    tile.heights[q] = 0.5 * original[q]
                        + 0.125
                            * (original[q - 33]
                                + original[q + 33]
                                + original[q - 1]
                                + original[q + 1]);
                }
            }
            tile.snow_line =
                Some(((self.peaks * 0.46 - lo) / (hi - lo).max(1.) - 0.12).clamp(0., 1.));
            insert(&mut p.objects, tile)?;
        }
        Ok(())
    }
}
