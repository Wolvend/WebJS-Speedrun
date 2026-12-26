use super::*;
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    id: String,
    terrain: String,
    #[serde(default)]
    density: Option<f32>,
}
struct Route {
    yaw: f32,
    points: Vec<V>,
    ground: Vec<f32>,
    stops: Vec<usize>,
    score: f32,
    demand: f32,
}
fn distance(a: V, b: V) -> f32 {
    (a[0] - b[0]).hypot(a[2] - b[2])
}
fn delta(a: V, b: V) -> V {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
const N: usize = 48;
impl Request {
    fn plan(&self, p: &Project) -> Result<Route> {
        let g = p
            .objects
            .get(&self.terrain)
            .ok_or("Select generated terrain")?;
        let width = g.scale * 100.;
        let d = self.density.unwrap_or(0.5);
        if !valid_id(&self.id)
            || self.id.len() > 48
            || g.prefab != "terrain-patch"
            || g.yaw != 0.
            || !(160.0..=1000.).contains(&width)
            || !(0.0..=1.).contains(&d)
        {
            return Err("Expected unrotated 160–1000m terrain and density 0..1".into());
        }
        let [ox, oy, oz] = g.position;
        let wet = p.objects.contains_key(&format!(
            "{}-water",
            self.terrain.trim_end_matches("-ground")
        ));
        let mut best: Option<Route> = None;
        for angle in [0., 90., 45., -45.] {
            let turn = |v: V, a: f32| {
                let [x, y, z] = rotate_y([v[0] - ox, v[1], v[2] - oz], a);
                [x + ox, y, z + oz]
            };
            let height = |x: f32, z: f32| {
                let [x, _, z] = turn([x, 0., z], angle);
                if g.heights.is_empty() {
                    oy
                } else {
                    oy + g.scale
                        * world::sample(
                            &g.heights,
                            g.heights.len().isqrt(),
                            (x - ox) / width + 0.5,
                            (z - oz) / width + 0.5,
                        )
                }
            };
            let mut buildings = vec![];
            for o in p.objects.values() {
                if o.prefab == "terrain-patch" || o.id.ends_with("-water") {
                    continue;
                }
                let (a, b) = bounds(o)?;
                if b[0] < ox - width / 2.
                    || a[0] > ox + width / 2.
                    || b[2] < oz - width / 2.
                    || a[2] > oz + width / 2.
                {
                    continue;
                }
                let destination = b[1] - a[1] > 2.5
                    && (b[0] - a[0]).min(b[2] - a[2]) > 3.
                    && ![
                        "tree", "pine", "rock", "cliff", "boulder", "fir", "palm", "spruce",
                    ]
                    .iter()
                    .any(|s| o.prefab.contains(s));
                if b[1] - a[1] > 1. && (destination || !o.prefab.contains("rock")) {
                    let c = turn([(a[0] + b[0]) * 0.5, 0., (a[2] + b[2]) * 0.5], -angle);
                    buildings.push((a, b, c, destination))
                }
            }
            let step = width * 0.84 / N as f32;
            let end = (14. / step).ceil() as usize;
            let mut stops = vec![end, N - end];
            if width >= 450. && d >= 0.65 {
                stops.insert(1, N / 2)
            }
            let level = |i: usize| stops.iter().any(|s| i.abs_diff(*s) as f32 * step < 12.);
            // Smooth lateral changes with straight station approaches.
            for lane in -7i32..=7 {
                for bend in -3..=3 {
                    for drift in -2..=2 {
                        let mut points = vec![];
                        let mut ground = vec![];
                        let mut score = 0.;
                        for i in 0..=N {
                            let x = ox + (i as f32 - 24.) * step;
                            let t = ((i.min(N - i) as f32 * step - 28.) / (24. * step - 44.))
                                .clamp(0., 1.);
                            let u = t * t * (3. - 2. * t);
                            let side = if i < 24 { -1. } else { 1. };
                            let z = oz
                                + width * 0.045 * lane as f32
                                + (bend as f32 * u + side * drift as f32 * (1. - u))
                                    * (24. * step - 44.).powi(2).min(width * 10.)
                                    / 600.;
                            let h = height(x, z);
                            ground.push(h);
                            points.push([x, h + 0.8, z]);
                        }
                        let mut blocked = points.iter().any(|&v| {
                            let [x, _, z] = turn(v, angle);
                            (x - ox).abs().max((z - oz).abs()) > width * 0.5 - 6.
                        });
                        if blocked {
                            continue;
                        }
                        let mut demand = 0.;
                        for &(a, b, center, destination) in &buildings {
                            let i = ((center[0] - ox) / step + 24.).round().clamp(0., 48.) as usize;
                            let r = 0.5 * (b[0] - a[0]).hypot(b[2] - a[2]);

                            if distance(points[i], center) < r + step + 6.
                                && points.iter().enumerate().any(|(j, &v)| {
                                    distance(v, center)
                                        < r + step * 0.5 + if level(j) { 6. } else { 2. }
                                })
                            {
                                blocked = true;
                                break;
                            }
                            if !destination {
                                continue;
                            }
                            for &s in &stops {
                                demand += (1. - distance(points[s], center) / 120.).max(0.)
                                    * (b[1] - a[1]).min(30.)
                                    / 10.;
                            }
                        }
                        if blocked || stops.iter().any(|&s| wet && ground[s] <= oy) {
                            continue;
                        }
                        for i in 0..N {
                            let a = points[i];
                            let b = points[i + 1];
                            let count = distance(a, b).ceil() as usize;
                            let mut top = f32::NEG_INFINITY;
                            for j in 0..=count {
                                let u = j as f32 / count as f32;
                                for dz in
                                    [-2., 0., 2., if level(i) || level(i + 1) { -5. } else { 0. }]
                                {
                                    top = top
                                        .max(height(a[0] + step * u, a[2] + (b[2] - a[2]) * u + dz))
                                }
                            }
                            if wet {
                                top = top.max(oy)
                            }
                            for v in &mut points[i..=i + 1] {
                                v[1] = v[1].max(top + 0.8)
                            }
                            score += (distance(a, b) - step) * 2.;
                        }
                        for reverse in [false, true] {
                            for j in 0..N {
                                let i = if reverse { N - 1 - j } else { j };
                                let (a, b) = if reverse { (i + 1, i) } else { (i, i + 1) };
                                let drop = if level(i) || level(i + 1) {
                                    0.
                                } else {
                                    step * 0.035
                                };
                                points[b][1] = points[b][1].max(points[a][1] - drop);
                            }
                        }
                        for (i, v) in points.iter().enumerate() {
                            let lift = v[1] - ground[i];
                            score +=
                                lift * (if level(i) { 3. } else { 1. }) + 0.35 * (ground[i] - oy);
                            if lift > 32. {
                                blocked = true
                            }
                        }
                        score += lane.abs() as f32 * 0.25 - d * 25. * demand;
                        if !blocked && best.as_ref().is_none_or(|r| score < r.score) {
                            for v in &mut points {
                                *v = turn(*v, angle)
                            }
                            best = Some(Route {
                                yaw: 90. + angle,
                                points,
                                ground,
                                stops: stops.clone(),
                                score,
                                demand,
                            })
                        }
                    }
                }
            }
        }
        best.ok_or("No clear alignment within support limits".into())
    }
    pub fn preview(&self, p: &Project) -> Result<Value> {
        let r = self.plan(p)?;
        Ok(
            json!({"stations":r.stops.iter().map(|&i|r.points[i]).collect::<Vec<_>>(),"length_m":r.points.windows(2).map(|v|distance(v[0],v[1])).sum::<f32>(),"max_lift_m":r.points.iter().zip(&r.ground).map(|(v,h)|v[1]-h).fold(0.,f32::max),"demand":r.demand}),
        )
    }
    pub fn build(&self, p: &mut Project) -> Result<()> {
        let r = self.plan(p)?;
        self.install(p, r)
    }
    pub(super) fn shoreline(
        p: &mut Project,
        id: String,
        points: Vec<V>,
        ground: Vec<f32>,
    ) -> Result<()> {
        let yaw = if points[2][2] > 0. { 90. } else { -90. };
        Self {
            id,
            terrain: String::new(),
            density: None,
        }
        .install(
            p,
            Route {
                points,
                ground,
                stops: vec![2, N - 2],
                yaw,
                score: 0.,
                demand: 0.,
            },
        )
    }
    fn install(&self, p: &mut Project, r: Route) -> Result<()> {
        let mut place =
            |suffix: String, def: builder::Definition, pos: V, yaw: f32| -> Result<()> {
                let id = format!("{}-{suffix}", self.id);
                if p.models.contains_key(&id) {
                    return Err("Transit model already exists".into());
                }
                builder::define(p, id.clone(), def)?;
                let mut o = Object::new(&id, &id, pos);
                o.yaw = yaw;
                insert(&mut p.objects, o)
            };
        for (i, v) in r.points.windows(2).enumerate() {
            let [dx, dy, dz] = delta(v[1], v[0]);
            let len = dx.hypot(dz).hypot(dy);
            let mut nodes = vec![];
            let pitch = -(dy / len).asin().to_degrees();
            let mut part = |size, offset, angle, color: &str| {
                nodes.push(builder::Node::free(
                    format!("b{}", nodes.len()),
                    "box".into(),
                    size,
                    offset,
                    [angle, 0., 0.],
                    color.into(),
                    0,
                ))
            };
            part(
                [3.6, 0.45, len + 0.12],
                [0., dy / 2. - 0.5, len / 2.],
                pitch,
                "#736f67",
            );
            for x in [-0.75, 0.75] {
                part(
                    [0.07, 0.16, len + 0.04],
                    [x, dy / 2. - 0.08, len / 2.],
                    pitch,
                    "#adb4b9",
                )
            }
            let n = (len / 0.65).ceil() as usize;
            for j in 0..n {
                let u = (j as f32 + 0.5) / n as f32;
                part(
                    [2.6, 0.14, 0.22],
                    [0., dy * u - 0.215, len * u],
                    pitch,
                    "#493e36",
                )
            }
            let h = v[0][1] - r.ground[i] + 0.5;
            part([1.8, h, 1.6], [0., -h / 2. - 0.56, 0.], 0., "#898781");
            place(
                format!("span{i}"),
                builder::Definition { version: 1, nodes },
                v[0],
                dx.atan2(dz).to_degrees(),
            )?;
        }
        for (j, &i) in r.stops.iter().enumerate() {
            let mut platform=forge::compile_text("box 3.4 0 0 4 0.68 20 #99968b;box 1.66 0.35 0 0.32 0.03 20 #ffca42;row 4 box 4.7 1.85 -6 0.14 3 0.14 0 0 4 #374554;box 3.7 3.4 0 3.6 0.2 13 #256468;box 4.2 0.82 0 0.6 0.16 4 #976746".into())?;
            let h = r.points[i][1] - r.ground[i] + 4.;
            for z in [-8., 0., 8.] {
                platform.nodes.push(builder::Node::free(
                    format!("leg{}", platform.nodes.len()),
                    "box".into(),
                    [2.5, h, 1.],
                    [3.4, -h / 2., z],
                    [0.; 3],
                    "#868481".into(),
                    0,
                ));
            }
            place(format!("stop{j}"), platform, r.points[i], r.yaw)?;
        }
        place("tram".into(),forge::compile_text("box 0 1.55 0 2.64 2.4 15 #e9e1ce;box 0 2.86 0 2.54 0.23 14.9 #147878;box 0 3.1 0 2 0.3 8 #495762;box 0 0.67 0 2.69 0.52 15.04 #0a7479;pair box 1.325 1.86 0 0.03 1.35 14.98 #152633;row 2 box 0 1.85 -7.51 2.45 1.39 0.05 0 0 15.02 #172938;row 2 box 0 0.39 -5 2.36 0.72 2.7 0 0 10 #242629;row 2 box 0 0.78 -7.54 1.95 0.11 0.05 0 0 15.08 #fff4bc;row 12 box 0 1.86 -6.6 2.69 1.4 0.07 0 0 1.2 #35434b;row 2 box 0 1.49 -4.8 2.71 2.25 1.46 0 0 9.6 #e59236;row 2 box 0 1.87 -4.8 2.73 1.23 1.2 0 0 9.6 #1c3343;row 2 box 0 1.49 -4.8 2.75 2.26 0.05 0 0 9.6 #172533".into())?,r.points[r.stops[0]],r.yaw)?;
        let fps = p.timeline.fps as f32;
        let mut keys = vec![(0, [0.; 3])];
        let mut frame = 0;
        for pair in r.stops.windows(2) {
            let path = &r.points[pair[0]..=pair[1]];
            let length = path.windows(2).map(|v| distance(v[0], v[1])).sum::<f32>();
            let speed = length.sqrt().min(14.);
            let total = length / speed + speed;
            let mut s = 0.;
            for v in path.windows(2) {
                s += distance(v[0], v[1]);
                let t = if s < speed * speed / 2. {
                    (2. * s).sqrt()
                } else if length - s < speed * speed / 2. {
                    total - (2. * (length - s).max(0.)).sqrt()
                } else {
                    s / speed + speed / 2.
                };
                keys.push((
                    frame + (fps * t).round() as u32,
                    delta(v[1], r.points[r.stops[0]]),
                ));
            }
            frame = keys.last().unwrap().0 + 8 * p.timeline.fps as u32;
            keys.push((frame, keys.last().unwrap().1));
        }
        let reverse = keys
            .iter()
            .rev()
            .skip(2)
            .map(|&(t, v)| (frame + keys[keys.len() - 2].0 - t, v))
            .collect::<Vec<_>>();
        keys.extend(reverse);
        p.timeline.frames = p.timeline.frames.max(keys.last().unwrap().0 + 1);
        p.timeline.tracks.insert(
            format!("{}-tram", self.id),
            speedrun_timeline::Track {
                keys,
                ease: Default::default(),
            },
        );
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn follows_valley_and_runs_round_trip() {
        let mut p = Project::empty();
        let mut g = Object::new("land", "terrain-patch", [5., 3., -11.]);
        g.scale = 5.;
        g.heights = (0..1089)
            .map(|i| ((i % 33) as f32 - 16.).abs() * 0.8)
            .collect();
        p.objects.insert("land".into(), g);
        let mut q = Request {
            id: "rail".into(),
            terrain: "land".into(),
            density: Some(0.2),
        };
        assert_eq!(q.plan(&p).unwrap().stops.len(), 2);
        q.density = Some(0.9);
        let r = q.plan(&p).unwrap();
        assert_eq!(r.stops.len(), 3);
        assert!(r.points.iter().all(|v| (v[0] - 5.).abs() < 5.));
        for &i in &r.stops {
            assert_eq!(r.points[i - 1][1], r.points[i + 1][1]);
        }
        for v in r.points.windows(2) {
            assert!((v[1][1] - v[0][1]).abs() <= 0.0351 * distance(v[0], v[1]));
        }
        q.build(&mut p).unwrap();
        p.timeline.validate(|k| p.objects.contains_key(k)).unwrap();
        let keys = &p.timeline.tracks["rail-tram"].keys;
        assert_eq!(keys.last().unwrap().1, [0.; 3]);
        assert_eq!(keys.windows(2).filter(|v| v[0].1 == v[1].1).count(), 3);
    }
}
