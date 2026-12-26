//! Project-local pairwise logistic ranker. No network or training log.
use super::*;
#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct Taste {
    weights: [f32; 5],
    votes: u32,
}
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Vote {
    pub seed: u32,
    pub winner: usize,
    pub loser: usize,
}
fn features(seed: u32, i: usize) -> [f32; 5] {
    let u = |j| world::hash(seed, i + 37, j) * 2. - 1.;
    [u(1), u(2), u(3), u(4), if u(5) > 0. { 1. } else { -1. }]
}
#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct RoomVote {
    winner: u32,
    loser: u32,
}
fn furniture(seed: u32) -> [f32; 5] {
    let n = loft::mix(seed) as usize;
    let (palette, width, doors) = circulation::furnishing(n);
    [
        if n % 3 == 0 { 1. } else { 0. },
        if n % 3 == 1 { 1. } else { 0. },
        palette as f32 - 1.,
        (width - 0.96) / 0.12,
        (doors[0] - doors[1]).abs() / 0.6 - 1.,
    ]
}
impl Taste {
    pub fn rooms(&mut self, v: RoomVote) -> Result<()> {
        let a = furniture(v.winner);
        let b = furniture(v.loser);
        if a == b {
            return Err("Choose two distinct furnished layouts".into());
        }
        self.adjust(a, b)
    }
    fn room_seed(&self, seed: u32) -> u32 {
        if self.votes == 0 {
            return seed;
        }
        (0..24)
            .map(|i| seed.wrapping_add(i))
            .max_by(|a, b| {
                self.score(furniture(*a))
                    .total_cmp(&self.score(furniture(*b)))
            })
            .unwrap()
    }

    fn top(&self, seed: u32) -> [usize; 3] {
        let mut ids: Vec<_> = (0..23).collect();
        ids.sort_by_cached_key(|&i| {
            std::cmp::Reverse((self.score(features(seed, i)) * 1_000_000.).round() as i32)
        });
        [ids[0], ids[1], 23]
    }
    fn score(&self, x: [f32; 5]) -> f32 {
        self.weights.iter().zip(x).map(|(a, b)| a * b).sum()
    }
    pub fn train(&mut self, v: Vote) -> Result<()> {
        if v.winner >= 24 || v.loser >= 24 || v.winner == v.loser {
            return Err("Choose different candidates 0..23".into());
        }
        let a = features(v.seed, v.winner);
        let b = features(v.seed, v.loser);
        self.adjust(a, b)
    }
    fn adjust(&mut self, a: [f32; 5], b: [f32; 5]) -> Result<()> {
        let step = 0.45 / (1. + (self.score(a) - self.score(b)).exp());
        for i in 0..5 {
            self.weights[i] = (self.weights[i] * 0.995 + step * (a[i] - b[i])).clamp(-4., 4.)
        }
        self.votes = self.votes.saturating_add(1);
        Ok(())
    }
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Query {
    seed: u32,
    id: String,
    #[serde(default)]
    origin: V,
    text: Option<String>,
    #[serde(default)]
    architecture: bool,
}
pub fn choices(p: &Project, q: Query, preview: bool) -> Result<Value> {
    if q.architecture {
        if q.text.is_some() {
            return Err("Omit lake text for architecture studies".into());
        }
        let mut picks = vec![];
        for index in p.architecture_taste.top(q.seed) {
            let [height, base, crown, turn, hand] = features(q.seed, index);
            let op = json!({"op":"loft","id":q.id,"position":q.origin,"seed":q.seed,"room_seed":if index==23{q.seed}else{p.room_taste.room_seed(q.seed)},
                "density":0.55+height*0.43,"profile":[((base+1.)*4.).round() as u8,((crown+1.)*4.).round() as u8],
                "twist":((turn+1.)*65.).round()*hand});
            let Op::Loft(recipe) = serde_json::from_value(op.clone()).map_err(|e| e.to_string())?
            else {
                unreachable!()
            };
            let estimate = loft::inspect(recipe)?;
            picks.push(json!({"index":index,"op":op,"parts":estimate["parts"],"plates":estimate["plates"]}));
        }
        return Ok(
            json!({"revision":p.revision,"room_votes":p.room_taste.votes,"votes":p.architecture_taste.votes,"seed":q.seed,"choices":picks}),
        );
    }
    let text = q.text.as_deref().unwrap_or("a lake between two cities");
    let base = spatial::inspect(
        serde_json::from_value(json!({"id":q.id,"origin":q.origin,"seed":q.seed,"text":text}))
            .map_err(|e| e.to_string())?,
    )?;
    if base["between"][1] != "lake" {
        return Err("Choose a lake between two places".into());
    }
    let mut picks = vec![];
    for i in p.taste.top(q.seed) {
        let [radius, density, relief, rough, axis] = features(q.seed, i);
        let mut op = base.clone();
        op["seed"] = json!(q.seed.wrapping_add(i as u32 * 7919));
        op["radius"] = json!(0.32 + radius * 0.10);
        op["density"] = json!(0.64 + density * 0.34);
        op["uplift"] = json!(0.21 + relief * 0.16);
        op["shoreline"] = json!(0.32 + rough * 0.28);
        op["axis"] = json!(if axis > 0. { "z" } else { "x" });
        let mut item = json!({"index":i,"op":op});
        if preview {
            let mut objects = Objects::new();
            let Op::Compose(r) = serde_json::from_value(op).map_err(|e| e.to_string())? else {
                unreachable!()
            };
            spatial::build(&mut objects, r)?;
            item["parts"] = json!(validate_objects(&objects)?);
            item["map"] = thumbnail(&objects, q.origin);
        }
        picks.push(item)
    }
    Ok(json!({"revision":p.revision,"votes":p.taste.votes,"seed":q.seed,"choices":picks}))
}
// 3x3 tiles, each sampled at 48x48. Only the browser asks for these.
fn thumbnail(objects: &Objects, origin: V) -> Value {
    let mut pixels = vec![0u8; 144 * 144];
    let index = |pos: V, k: usize| {
        ((pos[k] - origin[k]) * 48. / 128. + 72.)
            .round()
            .clamp(0., 144.) as usize
    };
    for o in objects.values().filter(|o| !o.heights.is_empty()) {
        let x = index(o.position, 0) - 24;
        let z = index(o.position, 2) - 24;
        for j in 0..48 {
            for i in 0..48 {
                let y = o.position[1] - origin[1]
                    + o.scale
                        * world::sample(
                            &o.heights,
                            o.heights.len().isqrt(),
                            (i as f32 + 0.5) / 48.,
                            (j as f32 + 0.5) / 48.,
                        );
                pixels[(z + j) * 144 + x + i] = if y < 0. {
                    0
                } else if o.woodland.is_none() {
                    1
                } else {
                    3 + (y * 1.4).min(230.) as u8
                };
            }
        }
    }
    for o in objects
        .values()
        .filter(|o| o.heights.is_empty() && o.prefab != "water-plane")
    {
        let x = index(o.position, 0);
        let z = index(o.position, 2);
        if x < 144 && z < 144 {
            let a = &mut pixels[z * 144 + x];
            if *a == 1 {
                *a = 2
            } else if *a >= 3 && *a < 240 {
                *a = 240
            }
        }
    }
    json!(pixels)
}
#[test]
fn vote_improves_margin() {
    let mut t = Taste::default();
    let a = features(42, 1);
    let b = features(42, 0);
    t.train(Vote {
        seed: 42,
        winner: 1,
        loser: 0,
    })
    .unwrap();
    assert!(t.score(a) > t.score(b));
    assert!(t
        .train(Vote {
            seed: 42,
            winner: 0,
            loser: 0
        })
        .is_err());
}

#[test]
fn learns_synthetic_lake_preference_on_unseen_seeds() {
    let mut t = Taste::default();
    let target = |x: [f32; 5]| x[0] - 0.5 * x[1] + 0.25 * x[2];
    for seed in 0..64 {
        let winner = usize::from(target(features(seed, 1)) > target(features(seed, 0)));
        t.train(Vote {
            seed,
            winner,
            loser: 1 - winner,
        })
        .unwrap();
    }
    let hits = (1000..1100)
        .filter(|&seed| {
            let a = features(seed, 0);
            let b = features(seed, 1);
            (t.score(a) > t.score(b)) == (target(a) > target(b))
        })
        .count();
    println!("Held-out synthetic pairs: {hits}/100");
    assert!(hits >= 80);
}

#[test]
fn short_tower_votes_transfer_to_new_batches() {
    let mut project = Project::empty();
    let lake = project.taste.top(42);
    for seed in 0..48 {
        let winner = usize::from(features(seed, 1)[0] < features(seed, 0)[0]);
        project
            .architecture_taste
            .train(Vote {
                seed,
                winner,
                loser: 1 - winner,
            })
            .unwrap();
    }
    let mut total = 0.;
    let mut baseline = 0.;
    for seed in 200..300 {
        let [pick, _, wildcard] = project.architecture_taste.top(seed);
        assert_eq!(wildcard, 23);
        total += 0.55 + features(seed, pick)[0] * 0.43;
        baseline += 0.55 + features(seed, 0)[0] * 0.43;
    }
    println!(
        "Synthetic short tower votes, held-out mean density {:.3} to {:.3}",
        baseline / 100.,
        total / 100.
    );
    assert!(total < baseline * 0.6);
    assert_eq!(project.taste.top(42), lake);
}

#[test]
fn learns_compact_furniture() {
    let mut t = Taste::default();
    for winner in 0..64 {
        let loser = winner + 101;
        let delta = furniture(winner)[3] - furniture(loser)[3];
        if delta != 0. {
            t.rooms(if delta < 0. {
                RoomVote { winner, loser }
            } else {
                RoomVote {
                    winner: loser,
                    loser: winner,
                }
            })
            .unwrap();
        }
    }
    let compact = (1000..1100)
        .filter(|&s| furniture(t.room_seed(s))[3] < -0.4)
        .count();
    println!("Compact furniture on unseen seeds: {compact}/100");
    assert!(compact >= 80);
}

// Learn from explicit comparisons only. Area is clear floor space, in square metres.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PropVote {
    winner: f32,
    loser: f32,
    area: f32,
}
fn prop_features(d: f32, area: f32) -> [f32; 5] {
    let x = d * 2. - 1.;
    let a = ((area - 24.) / 16.).clamp(-1., 1.);
    [x, x * x, x * a, x * x * a, x * a.abs()]
}
impl Taste {
    pub fn props(&mut self, v: PropVote) -> Result<()> {
        if !range(v.area, 0.1, 1000000.)
            || !range(v.winner, 0., 1.)
            || !range(v.loser, 0., 1.)
            || v.winner == v.loser
        {
            return Err(
                "Compare distinct densities in 0..1 and specify floor area in square metres".into(),
            );
        }
        self.adjust(
            prop_features(v.winner, v.area),
            prop_features(v.loser, v.area),
        )
    }
    pub fn density(&self, area: f32) -> f32 {
        if self.votes == 0 {
            return 0.55;
        }
        let score = |d: f32| self.score(prop_features(d, area)) - 0.35 * (d - 0.55).powi(2);
        [0., 0.3, 0.55, 0.7, 1.]
            .into_iter()
            .max_by(|a, b| score(*a).total_cmp(&score(*b)))
            .unwrap()
    }
}
#[test]
fn prop_transfer() {
    let mut a = Taste::default();
    assert_eq!(a.density(24.), 0.55);
    for _ in 0..3 {
        a.props(PropVote {
            winner: 1.,
            loser: 0.,
            area: 39.,
        })
        .unwrap();
        a.props(PropVote {
            winner: 0.,
            loser: 1.,
            area: 9.,
        })
        .unwrap();
    }
    let b: Taste = serde_json::from_value(serde_json::to_value(a).unwrap()).unwrap();
    assert!(b.density(12.) < b.density(36.));
}
