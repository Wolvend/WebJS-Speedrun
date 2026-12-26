//! A paired settlement on a glacial lake. All distances in metres.
use super::*;
#[derive(Debug, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Request {
    id: String,
    seed: u32,
    ocean: bool,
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
fn sample(map: &[f32], x: f32, z: f32) -> f32 {
    world::sample(map, 65, x / 640. + 0.5, z / 640. + 0.5)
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
                let folds = 0.66
                    + 0.3 * wave(0.025)
                    + 0.19 * wave(0.052)
                    + 0.12 * wave(0.099)
                    + 0.06 * wave(0.21);
                // Warp ridge crests at several scales before routing runoff.
                let warped = x + 17. * wave(0.034) + 8. * wave(0.069);
                let ridge = 1. - (warped * 0.041 + z * 0.018 + phase).sin().abs();
                let rock = self.relief * smooth(rim) * (folds * 0.84 + 0.29 * ridge);
                if self.ocean {
                    let bay = smooth(1. - x.abs() / 155.);
                    let coast = -88. + bay * (59. + 10. * wave(0.046));
                    if z < coast - 4. {
                        let depth =
                            (coast - z) * 0.24 * (1. + 0.36 * wave(0.034) + 0.23 * wave(0.056));
                        return -depth.min(40.);
                    }
                    let shelf = ((z - coast) * 0.65).clamp(-24., 4.);
                    let highlands = smooth((z - 92. + bay * 62.) / 164.);
                    return shelf
                        + highlands * self.relief * (0.86 * folds + 0.32 * ridge)
                        + bay * smooth((z - coast) / 30.) * wave(0.035);
                }
                let bench = smooth(((x.abs() - 220.).abs() - 70.).max(z.abs() - 90.) / 25.);
                4. + bench * (bank - 4. + rock + 1.3 * wave(0.031) + 0.6 * wave(0.1))
            })
            .collect();
        // Drain high cells first. Only incise slopes, keeping the lake level and terraces intact.
        let mut order: Vec<usize> = (0..grid.len()).collect();
        order.sort_unstable_by(|&a, &b| grid[b].total_cmp(&grid[a]));
        let mut runoff = vec![1f32; grid.len()];
        let mut cut = vec![0.; grid.len()];
        for i in order {
            if grid[i] <= 5. || i % 65 == 0 || i % 65 == 64 || i < 65 || i >= 4160 {
                continue;
            }
            let mut steep = 0.;
            let mut next = i;
            for k in [i - 66, i - 65, i - 64, i - 1, i + 1, i + 64, i + 65, i + 66] {
                let slope = (grid[i] - grid[k])
                    / if matches!(i.abs_diff(k), 1 | 65) {
                        10.
                    } else {
                        14.142
                    };
                if slope > steep {
                    steep = slope;
                    next = k;
                }
            }
            if next != i {
                runoff[next] += runoff[i];
                cut[i] = (runoff[i].sqrt() * steep * 1.5)
                    .min((grid[i] - grid[next]) * 0.42)
                    .min(grid[i] - 5.);
            }
        }
        for (h, c) in grid.iter_mut().zip(cut) {
            *h -= c;
        }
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
            self.ranges(p, &map)?;
        }
        let (points, ground, side) = self.line(&map)?;
        let id = |suffix: &str| format!("{}-{suffix}", self.id);
        let mut g = Object::new(&id("ground"), "terrain-patch", [0.; 3]);
        g.scale = 6.4;
        g.mountain = true;
        g.woodland = Some(1.);
        g.snow_line = Some(if self.ocean { 1. } else { 0.32 });
        g.biome = biome::Biome::Alpine;
        g.color = Some("#60794c".into());
        g.heights = map.iter().map(|y| y / 6.4).collect();
        insert(&mut p.objects, g)?;
        let mut water = Object::new(&id("water"), "water-plane", [0., -4., 0.]);
        water.scale = 80.;
        if self.ocean {
            let mut sea = Object::new(&id("water"), "ocean-plane", [0., 0., -920.]);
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
            let mut o = Object::new(
                &id(&format!("fir{i}")),
                if z < 95. || i % 4 == 0 {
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
                if h < 3. || h > self.peaks * 0.35 {
                    continue;
                }
                let mut o = Object::new(&id(&format!("forest{i}")), &grove, [x, h - 0.5, z]);
                o.scale = 0.74 + 0.68 * r(4);
                insert(&mut p.objects, o)?;
                trees += 1;
            }
        }
        Ok(
            json!({"site_checks":if self.ocean{self.sites(&map)?.into_iter().map(|(x,d,f)|json!({"x":x,"min_depth_m":d,"buildable_fraction":f})).collect::<Vec<_>>()}else{vec![]},"ports":if self.ocean{2}else{0},"stations":stops,"buildings":counts,"resident_capacity_estimate":population,"trees":trees,"rail_m":length,"max_lift_m":lift}),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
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
                                "cargo-container",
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
                                "cargo-container",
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
    fn ranges(&self, p: &mut Project, local: &[f32]) -> Result<()> {
        let phase = noise(self.seed) * 6.28;
        // Work on a continuous 20 m grid. Duplicate shared edges only after drainage.
        const W: usize = 161;
        let mut grid = vec![0f32; W * 129];
        for (idx, v) in grid.iter_mut().enumerate() {
            let x = (idx % W) as f32 * 20. - 1600.;
            let z = (idx / W) as f32 * 20. - 320.;
            let gap = (x.abs() - 320.).max(z - 320.).max(0.);
            let border = sample(local, x, z);
            let a = x / self.spacing;
            let b = z / self.spacing;
            let field = |f: f32| {
                (a * f + phase + 0.64 * (b * f).sin()).sin() * (b * f * 0.72 + phase).cos()
            };
            let bend = field(4.) * 0.19 + field(8.) * 0.047 + field(18.) * 0.015;
            let ridge = 1. - ((a + b * 0.45 + bend) * std::f32::consts::PI).sin().abs();
            let spurs = 1. - ((b - a * 0.27 + 0.11 * field(6.)) * 7.).sin().abs();
            let mass = 0.32
                + 0.32 * ridge
                + 0.19 * spurs
                + 0.22 * field(2.4)
                + 0.034 * field(21.)
                + 0.009 * field(54.);
            let coast = -90. + field(6.) * 60.;
            let ocean = ((z - coast) * 0.5).clamp(-24., 4.);
            let y = ocean + self.peaks * mass * smooth((z - coast) / 1820.);
            let h = border + (y - border) * smooth(gap / 340.);

            *v = h;
        }
        let fixed = |i: usize| {
            i % W == 0
                || i % W == W - 1
                || i < W
                || i >= W * 128
                || (i / W <= 32 && (64..=96).contains(&(i % W)))
        };
        let mut order: Vec<_> = (0..grid.len()).filter(|&i| !fixed(i)).collect();
        for _ in 0..5 {
            order.sort_unstable_by(|&a, &b| grid[b].total_cmp(&grid[a]));
            let mut flow = vec![1f32; grid.len()];
            let mut change = vec![0f32; grid.len()];
            for &i in &order {
                if grid[i] < 6. {
                    continue;
                }
                let mut drop = 0.;
                let mut outlet = i;
                for k in [
                    i - W - 1,
                    i - W,
                    i - W + 1,
                    i - 1,
                    i + 1,
                    i + W - 1,
                    i + W,
                    i + W + 1,
                ] {
                    let dh = grid[i] - grid[k];
                    let step = if matches!(i.abs_diff(k), 1 | W) {
                        1.
                    } else {
                        1.414
                    };
                    if dh / step > drop {
                        drop = dh / step;
                        outlet = k;
                    }
                    let slip = (dh - 17. * step).max(0.) * 0.07;
                    change[i] -= slip;
                    if !fixed(k) {
                        change[k] += slip;
                    }
                }
                if outlet != i {
                    flow[outlet] += flow[i];
                    change[i] -= (flow[i].sqrt() * drop * 0.022).min(drop * 0.28);
                }
            }
            for &i in &order {
                grid[i] += change[i];
            }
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
                        tile.heights.push(h / 6.4);
                    }
                }
                tile.snow_line =
                    Some(((self.peaks * 0.46 - lo) / (hi - lo).max(1.) - 0.12).clamp(0., 1.));
                insert(&mut p.objects, tile)?;
            }
        }
        Ok(())
    }
}
