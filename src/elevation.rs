//! Seeded elevations for modular wings. Local +Z faces the street.
use super::*;
#[derive(Debug, Deserialize, Default, Clone, Copy)]
#[serde(rename_all = "snake_case")]
pub enum Finish {
    #[default]
    Limestone,
    Brick,
    Graphite,
}
#[derive(Clone, Copy)]
pub(super) struct Face {
    pub balcony: bool,
    pub(super) window: Option<&'static str>,
    pub alternate: bool,
    hotel: bool,
    pub seed: u32,
    pub finish: Finish,
    pub end: i8,
}
impl Scheme {
    pub(super) fn face(&self, role: &str, f: usize, c: usize) -> Face {
        let seed = loft::mix(self.seed ^ loft::mix(c as u32 + 19));
        let odds = self
            .balconies
            .unwrap_or(if matches!(role, "living" | "lounge") {
                1.
            } else {
                0.37
            });
        let balcony = f > 0
            && matches!(role, "living" | "lounge" | "bedroom" | "private")
            && ((seed % 10000) as f32) < odds * 10000.;
        let window =
            if !balcony && matches!(role, "office" | "bedroom" | "private" | "living" | "lounge") {
                match self.window.as_deref() {
                    Some("wildcard") => {
                        let choices = match role {
                            "office" => ["factory", "grid", "ribbon", "brise"],
                            "bedroom" | "private" => ["arch", "sash", "shutter", "twin"],
                            _ => ["bay", "oriel", "triptych", "french"],
                        };
                        Some(choices[(seed >> 9) as usize % 4])
                    }
                    Some(name) => WINDOWS.iter().copied().find(|&key| key == name),
                    None => None,
                }
            } else {
                None
            };
        Face {
            window,
            seed,
            alternate: balcony
                && !self.double()
                && (self.paired() || self.kind == "hotel")
                && loft::mix(seed ^ f as u32) % 3 == 1,
            hotel: self.kind == "hotel",
            balcony,
            finish: self.finish,
            end: if c == 0 {
                -1
            } else if c + 1 == self.bays {
                1
            } else {
                0
            },
        }
    }
}
impl Face {
    pub(super) fn palette(self) -> [&'static str; 4] {
        match self.finish {
            Finish::Limestone => ["#eadcc4", "#ad6843", "#303c42", "#b4a58d"],
            Finish::Brick => ["#b86148", "#edce98", "#28363b", "#804738"],
            Finish::Graphite => ["#55636d", "#cb8558", "#182637", "#303a43"],
        }
    }
    pub(super) fn opening(self, role: &str, w: f32) -> [f32; 2] {
        if self.balcony {
            return [(w - 1.28).min(3.36), 0.18];
        }
        match role {
            "lobby" | "shop" => [w - 0.98, 0.18],
            "office" => [w - 1.12, 0.74],
            "utility" => [w * 0.43, 1.42],
            "private" | "bedroom" => [(w * 0.55).min(2.72), 0.94],
            _ => [w * 0.68, 0.64],
        }
    }
    pub(super) fn build(
        self,
        role: &str,
        w: f32,
        depth: f32,
        add: &mut impl FnMut(&str, V, V, &str),
    ) {
        let [stone, timber, metal, base] = self.palette();
        if let Some(style) = self.window {
            self.window_panel(style, w, depth / 2., add);
            return;
        }
        let [span, sill] = self.opening(role, w);
        let z = depth * 0.5;
        let head = 2.71;
        let h = head - sill;
        let mid = (sill + head) * 0.5;
        let side = if (self.seed & 1 == 0) != self.alternate {
            1.
        } else {
            -1.
        };
        let entry = role == "lobby";
        let door = entry || self.balcony;
        let skin = if matches!(role, "shop" | "lobby") {
            metal
        } else {
            stone
        };
        // Recessed glazing, separate structural returns and sill. Never cover the passage.
        for s in [-1., 1.] {
            let pier = (w - span) * 0.5;
            add(
                "box",
                [s * (span + pier) * 0.5, 1.63, z - 0.06],
                [pier, 2.90, 0.12],
                skin,
            );
            add(
                "box",
                [s * (span * 0.5 + 0.065), mid, z + 0.075],
                [0.13, h, 0.26],
                base,
            );
            add(
                "box",
                [s * span * 0.5, mid, z - 0.04],
                [0.064, h, 0.13],
                metal,
            );
        }
        add("box", [0., 2.895, z - 0.06], [span, 0.37, 0.12], skin);
        if sill > 0.18 {
            add(
                "box",
                [0., (0.18 + sill) * 0.5, z - 0.06],
                [span, sill - 0.18, 0.12],
                skin,
            );
            add(
                "box",
                [0., sill, z + 0.04],
                [span + 0.32, 0.085, 0.38],
                base,
            );
        }
        let n = if door {
            3
        } else if role == "office" {
            4
        } else if span > 2.35 {
            3
        } else {
            2
        };
        let step = span / n as f32;
        for i in 0..n {
            let x = (i as f32 + 0.5) * step - span / 2.;
            if !door || i != 1 {
                add(
                    "pane",
                    [x, mid, z - 0.074],
                    [step - 0.035, h, 0.032],
                    "#6999aa",
                );
                add(
                    "box",
                    [x, head - 0.43, z - 0.02],
                    [step, 0.047, 0.085],
                    metal,
                );
                if matches!(role, "bedroom" | "private") && i == 0 {
                    for j in 0..4 {
                        add(
                            "box",
                            [x - step * 0.39 + j as f32 * 0.11, mid, z - 0.15],
                            [0.10, h, 0.075],
                            if j % 2 == 0 { "#e6dfcc" } else { "#bca990" },
                        )
                    }
                }
            }
            if i > 0 {
                add(
                    "box",
                    [x - step * 0.5, mid, z - 0.025],
                    [0.055, h, 0.116],
                    metal,
                )
            }
        }
        add(
            "box",
            [0., head, z + 0.025],
            [span + 0.32, 0.105, 0.32],
            metal,
        );
        add("box", [0., 3.065, z + 0.086], [w, 0.24, 0.19], stone);
        add("box", [0., 2.924, z + 0.10], [w, 0.045, 0.22], metal);
        if role == "shop" {
            add(
                "box",
                [0., 2.52, z + 0.40],
                [span + 0.32, 0.11, 0.91],
                timber,
            );
            for i in 0..9 {
                add(
                    "box",
                    [(i as f32 - 4.) * (span + 0.32) / 9., 2.44, z + 0.85],
                    [(span + 0.32) / 9., 0.19, 0.075],
                    if i % 2 == 0 { stone } else { timber },
                );
            }
        }
        if role == "office" {
            for i in 0..=4 {
                add(
                    "box",
                    [(i as f32 - 2.) * span / 4., 1.68, z + 0.22],
                    [0.085, 2.41, 0.38],
                    metal,
                );
            }
            add(
                "box",
                [0., 2.72, z + 0.26],
                [span + 0.46, 0.095, 0.66],
                base,
            );
        }
        if entry && self.hotel {
            for s in [-1., 1.] {
                add(
                    "cylinder",
                    [s * span * 0.39, 1.4, z + 1.4],
                    [0.21, 2.44, 0.21],
                    timber,
                );
                add(
                    "cylinder",
                    [s * span * 0.39, 0.34, z + 1.4],
                    [0.32, 0.32, 0.32],
                    base,
                );
            }
            add(
                "box",
                [0., 2.86, z + 1.63],
                [span + 0.38, 0.18, 0.16],
                timber,
            );
        }
        if entry {
            add(
                "box",
                [0., 2.735, z + 0.82],
                [span + 0.42, 0.15, 1.77],
                metal,
            );
            add(
                "box",
                [0., 2.64, z + 0.85],
                [span - 0.3, 0.05, 1.54],
                timber,
            );
            add(
                "box",
                [0., 2.60, z + 1.4],
                [span - 0.46, 0.035, 0.067],
                "#ffc478",
            );
            for s in [-1., 1.] {
                add(
                    "box",
                    [s * span * 0.46, 1.39, z + 1.42],
                    [0.115, 2.54, 0.115],
                    metal,
                );
                add(
                    "cylinder",
                    [s * span * 0.35, 0.48, z + 0.66],
                    [0.54, 0.60, 0.54],
                    base,
                );
                add(
                    "fronds",
                    [s * span * 0.35, 1.29, z + 0.66],
                    [0.78, 1.14, 0.78],
                    "#55934c",
                );
            }
            add("box", [0., 0.09, z + 0.8], [span + 0.6, 0.18, 1.6], base);
            add(
                "box",
                [0., 0.045, z + 1.79],
                [span + 0.86, 0.09, 0.38],
                stone,
            );
        } else if self.balcony {
            let bw = (w - 0.48).min(4.38);
            let edge = bw / 2. - 0.085;
            let d = 1.55;
            add("box", [0., 0.09, z + d / 2.], [bw, 0.18, d], stone);
            add(
                "box",
                [0., 0.025, z + d / 2.],
                [bw - 0.08, 0.045, d - 0.04],
                base,
            );
            for s in [-1., 1.] {
                add(
                    "box",
                    [s * edge, 0.72, z + 0.75],
                    [0.048, 1.08, 0.048],
                    metal,
                );
                add(
                    "box",
                    [s * edge, 0.72, z + 0.16],
                    [0.048, 1.08, 0.048],
                    metal,
                );
                add(
                    "box",
                    [s * edge, 1.26, z + 0.81],
                    [0.075, 0.068, 1.37],
                    metal,
                );
                add(
                    "pane",
                    [s * edge, 0.71, z + 0.81],
                    [0.025, 0.95, 1.28],
                    "#76b3b4",
                );
            }
            for i in 0..5 {
                add(
                    "box",
                    [edge * (i as f32 * 0.5 - 1.), 0.72, z + 1.46],
                    [0.05, 1.08, 0.05],
                    metal,
                );
            }
            add(
                "box",
                [0., 1.26, z + 1.46],
                [bw - 0.08, 0.078, 0.082],
                metal,
            );
            add(
                "box",
                [0., 0.29, z + 1.46],
                [bw - 0.12, 0.055, 0.045],
                metal,
            );
            add(
                "pane",
                [0., 0.77, z + 1.46],
                [bw - 0.2, 0.94, 0.032],
                "#6ca0a5",
            );
            for i in 0..6 {
                add(
                    "box",
                    [side * edge, 1.53, z + 0.26 + i as f32 * 0.154],
                    [0.095, 2.70, 0.082],
                    timber,
                );
            }
            add(
                "box",
                [-side * (edge - 0.7), 0.43, z + 1.23],
                [1.13, 0.50, 0.34],
                base,
            );
            for j in 0..3 {
                add(
                    "fronds",
                    [-side * (edge - 0.32 - j as f32 * 0.37), 0.88, z + 1.23],
                    [
                        0.55,
                        0.62 + ((self.seed >> (j * 3)) % 4) as f32 * 0.10,
                        0.52,
                    ],
                    ["#538555", "#8aa552", "#407558"][j],
                );
            }
            if self.alternate {
                add(
                    "box",
                    [side * (edge - 0.55), 0.37, z + 0.68],
                    [0.73, 0.38, 0.71],
                    timber,
                );
                add(
                    "cushion",
                    [side * (edge - 0.55), 0.62, z + 0.68],
                    [0.75, 0.14, 0.72],
                    "#cb8257",
                );
                add(
                    "cushion",
                    [side * (edge - 0.55), 0.87, z + 0.39],
                    [0.73, 0.42, 0.18],
                    "#e4c191",
                );
            } else {
                add(
                    "cylinder",
                    [side * (edge - 0.64), 0.53, z + 0.76],
                    [0.085, 0.70, 0.085],
                    metal,
                );
                add(
                    "cylinder",
                    [side * (edge - 0.64), 0.90, z + 0.76],
                    [0.65, 0.055, 0.65],
                    timber,
                );
            }
        } else {
            let x = side * (w + span) * 0.25;
            for j in -1..=1 {
                add(
                    "box",
                    [x + j as f32 * 0.122, 1.57, z + 0.065],
                    [0.072, 2.68, 0.14],
                    timber,
                )
            }
            if role == "utility" {
                for j in 0..6 {
                    add(
                        "box",
                        [0., 1.53 + j as f32 * 0.19, z + 0.038],
                        [span, 0.082, 0.175],
                        metal,
                    )
                }
            }
        }
        if self.end != 0 {
            let s = self.end as f32;
            for i in 0..4 {
                add(
                    "box",
                    [s * (w / 2. + 0.052), 1.6, z - 0.25 - i as f32 * 0.24],
                    [0.114, 3.2, 0.123],
                    timber,
                );
            }
            add(
                "box",
                [s * (w / 2. + 0.036), 1.6, -depth / 2. + 0.18],
                [0.09, 3.2, 0.12],
                metal,
            );
            add(
                "box",
                [s * (w / 2. + 0.095), 3.065, 0.],
                [0.19, 0.24, depth],
                stone,
            );
        }
    }
}

// Chunk long parapets so the maximum 16-bay wing stays within the 128-node model bound.
impl Scheme {
    pub(super) fn roof(&self, p: &mut Project, dims: &[[f32; 2]]) -> Result<()> {
        let [stone, timber, metal, base] = self.face("", 0, 0).palette();
        let mut start = -2.;
        for (chunk, group) in dims.chunks(4).enumerate() {
            let key = format!("{}-crown-{chunk}", self.id);
            if p.models.contains_key(&key) {
                return Err("Choose a fresh building ID".into());
            }
            let mut nodes = vec![];
            let mut add = |shape: &str, pos, size, color: &str| {
                nodes.push(builder::Node::free(
                    format!("p{}", nodes.len()),
                    shape.into(),
                    size,
                    pos,
                    [0.; 3],
                    color.into(),
                    0,
                ))
            };
            let mut left = 0.;
            for (i, &[w, d]) in group.iter().enumerate() {
                let col = chunk * 4 + i;
                let x = left + w / 2.;
                let z = d - 2.;
                let rim = if self.kind == "hotel" { 0.79 } else { 0.45 };
                add("box", [x, rim / 2., z - 0.085], [w, rim, 0.17], stone);
                add("box", [x, rim, z - 0.065], [w, 0.085, 0.32], metal);
                add(
                    "box",
                    [x, 0.18, -4.3 - if self.double() { d } else { 0. }],
                    [w, 0.36, 0.2],
                    base,
                );
                add(
                    "box",
                    [x, 0.37, -4.3 - if self.double() { d } else { 0. }],
                    [w, 0.07, 0.26],
                    metal,
                );
                for (edge, neighbor) in [(left, col.checked_sub(1)), (left + w, Some(col + 1))] {
                    let from = neighbor
                        .and_then(|j| dims.get(j))
                        .map_or(-4.4 - if self.double() { d } else { 0. }, |v| v[1] - 2.);
                    if z > from + 0.01 {
                        let cx = edge + if edge == left { 0.08 } else { -0.08 };
                        add(
                            "box",
                            [cx, rim / 2., (z + from) / 2.],
                            [0.16, rim, z - from],
                            stone,
                        );
                        add(
                            "box",
                            [cx, rim, (z + from) / 2.],
                            [0.23, 0.085, z - from],
                            metal,
                        );
                    }
                }
                match self.kind.as_str() {
                    "hotel" => {
                        add("box", [x, 0.36, z - 0.27], [w, 0.13, 0.95], timber);
                        add("box", [x, 0.66, z - 0.27], [w, 0.1, 1.18], metal);
                    }
                    "office" | "retail" => {
                        add("box", [x, 0.4, 0.], [w - 0.6, 0.8, 1.82], base);
                        for j in 0..4 {
                            add(
                                "box",
                                [x, 0.17 + j as f32 * 0.18, 0.93],
                                [w - 0.85, 0.075, 0.08],
                                metal,
                            );
                        }
                        add("box", [x, 0.86, 0.], [w - 0.45, 0.12, 2.04], metal);
                    }
                    _ => {
                        if col % 2 == 0 {
                            add("box", [x, 0.29, z - 0.78], [w - 1., 0.58, 0.76], timber);
                            for j in 0..6 {
                                let size = 0.75
                                    + (loft::mix(self.seed ^ ((col * 6 + j) as u32)) % 8) as f32
                                        * 0.11;
                                add(
                                    "fronds",
                                    [
                                        x + (j as f32 - 2.5) * (w - 1.3) / 6.,
                                        0.48 + size / 2.,
                                        z - 0.78,
                                    ],
                                    [1., size, 0.92],
                                    ["#608454", "#6d904d", "#385d42"][j % 3],
                                );
                            }
                        } else {
                            add("box", [x, 0.36, -1.85], [1.84, 0.72, 1.14], base);
                            for s in [-0.45, 0.45] {
                                add("cylinder", [x + s, 0.8, -1.85], [0.74, 0.16, 0.74], metal)
                            }
                        }
                    }
                }
                left += w;
            }
            builder::define(p, key.clone(), builder::Definition { version: 1, nodes })?;
            let delta = rotate_y([start, self.floors as f32 * 3.2, 0.], self.yaw);
            let mut o = Object::new(
                &key,
                &key,
                std::array::from_fn(|i| self.position[i] + delta[i]),
            );
            o.yaw = self.yaw;
            insert(&mut p.objects, o)?;
            start += left;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn scheme(kind: &str, rate: f32) -> Scheme {
        serde_json::from_value(json!({"id":"fac","kind":kind,"seed":42,"floors":6,"bays":16,"balconies":rate,"spiral":true,"yaw":31})).unwrap()
    }
    #[test]
    fn elevation_limits() {
        for kind in ["apartment", "office", "retail", "hotel", "mixed"] {
            let r = scheme(kind, 1.);
            let rooms = r.schedule().unwrap();
            let expected = rooms
                .iter()
                .skip(1)
                .flatten()
                .filter(|role| matches!(**role, "living" | "lounge" | "bedroom" | "private"))
                .count();
            assert_eq!(
                r.inspect().unwrap()["balcony_count"],
                expected * (1 + r.double() as usize)
            );
            assert_eq!(scheme(kind, 0.).inspect().unwrap()["balcony_count"], 0);
            let mut p = Project::empty();
            r.build(&mut p).unwrap_or_else(|e| panic!("{kind}: {e}"));
            builder::hydrate(&mut p).unwrap();
            assert!(p.models.len() <= 128);
            assert!(p.models.values().all(|m| m.nodes.len() <= 128));
        }
        assert!(scheme("apartment", 1.1).inspect().is_err());
    }
    #[test]
    fn balcony_openings() {
        let r = scheme("apartment", 1.);
        let dims = r.dimensions(&r.schedule().unwrap());
        let mut p = Project::empty();
        r.build(&mut p).unwrap();
        builder::hydrate(&mut p).unwrap();
        for (c, [_, depth]) in dims.iter().enumerate() {
            let obj = &p.objects[&format!("fac-1-{c}")];
            let parts = builder::parts(obj).unwrap();
            let z = depth / 2.;
            let slab = parts
                .iter()
                .any(|b| (b.p[2] - z - 0.775).abs() < 0.001 && b.s[2] == 1.55);
            assert!(slab);
            for b in parts {
                if (b.p[2] - z).abs() < 0.18
                    && b.p[1] - b.s[1] / 2. < 2.25
                    && b.p[1] + b.s[1] / 2. > 0.19
                {
                    assert!(
                        b.p[0].abs() - b.s[0] / 2. >= 0.42,
                        "{c} blocked by {:?}",
                        b.p
                    );
                }
            }
        }
    }
}

// A kit shares one definition across the entire strip. Position is the
// first bay's centerline at slab base, local +Z points to the street.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Kit {
    pub depth: Option<f32>,
    pub radius: Option<f32>,
    pub sweep: Option<f32>,
    pub tip: Option<f32>,
    pub id: String,
    pub piece: String,
    pub width: Option<f32>,
    pub count: Option<usize>,
    #[serde(default)]
    pub seed: u32,
    #[serde(default)]
    pub position: V,
    #[serde(default)]
    pub yaw: f32,
    #[serde(default)]
    pub finish: Finish,
}
#[path = "corner.rs"]
mod corner;
#[path = "rounded.rs"]
mod rounded;
const PIECES: [&str; 9] = [
    "picture", "bedroom", "office", "balcony", "entry", "shop", "vent", "stair", "cornice",
];
impl Kit {
    fn pitch(&self) -> f32 {
        if rounded::TYPES.contains(&self.piece.as_str()) {
            2. * self.radius.unwrap_or(3.) * (0.5 * self.sweep.unwrap_or(90.)).to_radians().sin()
        } else {
            self.width.unwrap_or(4.8)
        }
    }
    fn definition(&self) -> Result<builder::Definition> {
        let w = self.width.unwrap_or(4.8);
        if !valid_id(&self.id)
            || self.id.len() > 60
            || (!corner::CORNERS.contains(&self.piece.as_str()) && !range(w, 4., 7.))
            || !(1..=32).contains(&self.count.unwrap_or(1))
            || !range(self.yaw, -36000., 36000.)
        {
            return Err("Use a kit ID, 4..7 m width and 1..32 repeats".into());
        }
        let mut nodes = Vec::new();
        let mut add = |shape: &str, pos: V, size: V, color: &str| {
            nodes.push(builder::Node::free(
                format!("p{}", nodes.len()),
                shape.into(),
                size,
                pos,
                [0.; 3],
                color.into(),
                0,
            ))
        };
        let face = Face {
            window: None,
            balcony: self.piece == "balcony",
            hotel: false,
            alternate: self.seed % 2 == 1,
            seed: loft::mix(self.seed),
            finish: self.finish,
            end: 0,
        };
        let [stone, wood, metal, base] = face.palette();
        if rounded::TYPES.contains(&self.piece.as_str()) {
            return self.rounded(face.palette());
        }
        if self.radius.is_some() || self.sweep.is_some() {
            return Err("Radius and sweep require a round piece".into());
        }
        if corner::CORNERS.contains(&self.piece.as_str()) {
            return self.wedge(face.palette());
        }
        if self.depth.is_some() || self.tip.is_some() {
            return Err("Use depth and tip on corner pieces only".into());
        }
        match self.piece.as_str() {
            piece if WINDOWS.contains(&piece) => {
                face.window_panel(piece, w, 0., &mut add);
                add("box", [0., 0.09, -0.06], [w, 0.18, 0.12], base);
                add("box", [0., 3.14, -0.06], [w, 0.12, 0.12], stone);
            }
            "cornice" => {
                add("box", [0., 0.31, 0.], [w, 0.62, 0.3], stone);
                add("box", [0., 0.66, 0.], [w, 0.09, 0.51], metal);
                add("box", [0., 0.08, 0.16], [w, 0.12, 0.46], wood);
            }
            "stair" => {
                add("pane", [0., 1.6, -0.07], [w, 3.2, 0.06], "#86a7b6");
                for i in 0..=5 {
                    add(
                        "box",
                        [(w - 0.08) * (i as f32 / 5. - 0.5), 1.6, 0.],
                        [0.08, 3.2, 0.16],
                        metal,
                    );
                }
                add("box", [0., 0.14, 0.], [w, 0.28, 0.23], base);
                add("box", [0., 1.15, 0.], [w, 0.07, 0.12], wood);
            }
            piece => {
                let role = match piece {
                    "picture" | "balcony" => "living",
                    "entry" => "lobby",
                    "vent" => "utility",
                    "shop" | "office" | "bedroom" => piece,
                    _ => return Err("Unknown elevation piece".into()),
                };
                face.build(role, w, 0., &mut add);
                add("box", [0., 0.09, -0.06], [w, 0.18, 0.12], base);
                add("box", [0., 3.14, -0.06], [w, 0.12, 0.12], stone);
            }
        }
        Ok(builder::Definition { version: 1, nodes })
    }
    pub fn inspect(&self) -> Result<Value> {
        let def = self.definition()?;
        let n = self.count.unwrap_or(1);
        let anchors = if rounded::TYPES.contains(&self.piece.as_str()) {
            let (r, s, n) = self.arc()?;
            let (x, z) = (s * 0.5).to_radians().sin_cos();
            Some(
                json!({"local_xz":[[-r*x,r*z],[0.,0.],[r*x,r*z]],"segments":n,"area_m2":0.5*n as f32*r*r*(s.to_radians()/n as f32).sin()}),
            )
        } else if corner::CORNERS.contains(&self.piece.as_str()) {
            let (w, d, t) = self.triangle()?;
            Some(json!({"local_xz":[[-w/2.,0.],[w/2.,0.],[w*(t-0.5),d]],"area_m2":w*d/2.}))
        } else {
            None
        };
        Ok(
            json!({"rounded":rounded::TYPES,"corners":corner::CORNERS,"anchors":anchors,"parts":def.nodes.len(),"instances":def.nodes.len()*n,"span_m":self.pitch()*n as f32,"pieces":PIECES,"windows":WINDOWS}),
        )
    }
    pub fn build(self, p: &mut Project) -> Result<()> {
        let def = self.definition()?;
        let model = format!("kit-{}", self.id);
        if p.models.contains_key(&model) {
            return Err("Choose a fresh kit ID".into());
        }
        builder::define(p, model.clone(), def)?;
        for i in 0..self.count.unwrap_or(1) {
            let offset = rotate_y([i as f32 * self.pitch(), 0., 0.], self.yaw);
            let id = if i == 0 {
                self.id.clone()
            } else {
                format!("{}-{i}", self.id)
            };
            let mut o = Object::new(
                &id,
                &model,
                std::array::from_fn(|j| self.position[j] + offset[j]),
            );
            o.yaw = self.yaw;
            insert(&mut p.objects, o)?;
        }
        Ok(())
    }
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Samples {
    finish: Finish,
}
impl Samples {
    pub fn render(self) -> Result<Value> {
        let mut out = vec![];
        for piece in PIECES.into_iter().chain(WINDOWS) {
            let k = Kit {
                id: "preview".into(),
                depth: None,
                radius: None,
                sweep: None,
                tip: None,
                piece: piece.into(),
                width: None,
                count: None,
                seed: 42,
                position: [0.; 3],
                yaw: 0.,
                finish: self.finish,
            };
            let parts = builder::resolve(&k.definition()?, &Default::default(), 4)?;
            out.push(json!({"piece":piece,"parts":parts}));
        }
        Ok(json!(out))
    }
}
#[test]
fn kit_strip_reuses_definition() {
    let mut p = Project::empty();
    for piece in PIECES.into_iter().chain(WINDOWS) {
        let k: Kit =
            serde_json::from_value(json!({"id":piece,"piece":piece,"yaw":90,"width":5,"count":32}))
                .unwrap();
        assert_eq!(k.inspect().unwrap()["span_m"], 160.);
        k.build(&mut p).unwrap();
    }
    builder::hydrate(&mut p).unwrap();
    assert_eq!(p.models.len(), PIECES.len() + WINDOWS.len());
    assert_eq!(p.objects.len(), 32 * (PIECES.len() + WINDOWS.len()));
    assert!((p.objects["picture-31"].position[2] + 155.).abs() < 0.001);
}
pub(super) const WINDOWS: [&str; 18] = [
    "arch",
    "round",
    "bay",
    "grid",
    "shutter",
    "clerestory",
    "ribbon",
    "french",
    "twin",
    "factory",
    "cafe",
    "oriel",
    "privacy",
    "sash",
    "triptych",
    "porthole",
    "brise",
    "lantern",
];
impl Face {
    // The surround fills the entire bay. The glass sits behind the reveal.
    fn window_panel(self, style: &str, w: f32, z: f32, add: &mut impl FnMut(&str, V, V, &str)) {
        let [stone, wood, metal, trim] = self.palette();
        let (span, lo, hi) = match style {
            "porthole" => (1.18, 1.15, 2.33),
            "factory" => (w - 0.65, 0.41, 2.89),
            "cafe" => (w - 1.06, 0.92, 2.51),
            "sash" => (1.52, 0.61, 2.74),
            "triptych" => (w - 0.94, 0.5, 2.65),
            "privacy" => (2.38, 0.72, 2.62),
            "lantern" => (1.58, 0.4, 2.74),
            "oriel" => (2.37, 0.87, 2.79),
            "brise" => (w - 0.97, 0.65, 2.73),
            "round" => (2.16, 0.55, 2.71),
            "arch" => (1.94, 0.53, 2.80),
            "clerestory" => (w - 0.85, 1.91, 2.71),
            "ribbon" => (w - 0.4, 0.96, 2.28),
            "shutter" => (1.87, 0.75, 2.62),
            "french" => (2.10, 0.22, 2.73),
            "twin" => (w - 1.22, 0.57, 2.73),
            _ => ((w - 1.18).min(3.62), 0.67, 2.64),
        };
        let h = hi - lo;
        let y = (hi + lo) / 2.;
        let half = span / 2.;
        let wall_z = z - 0.06;
        for sign in [-1., 1.] {
            add(
                "box",
                [sign * (w + span) / 4., 1.63, wall_z],
                [(w - span) / 2., 2.9, 0.12],
                stone,
            );
        }
        add(
            "box",
            [0., (hi + 3.08) / 2., wall_z],
            [span, 3.08 - hi, 0.12],
            stone,
        );
        add(
            "box",
            [0., (lo + 0.18) / 2., wall_z],
            [span, lo - 0.18, 0.12],
            stone,
        );
        add("box", [0., 3.08, z + 0.04], [w, 0.18, 0.19], trim);
        let glass = "#6f96b0";
        if matches!(style, "round" | "porthole") {
            add("oculus", [0., y, wall_z], [span, h, 0.12], stone);
            add("rim", [0., y, z + 0.04], [span, h, 0.21], metal);
            add(
                "pane",
                [0., y, z - 0.064],
                [span - 0.06, h - 0.06, 0.024],
                glass,
            );
            if style == "porthole" {
                add("box", [0., lo - 0.07, z + 0.08], [1.64, 0.13, 0.36], wood);
                return;
            }
            add("box", [0., y, z + 0.02], [0.054, h - 0.14, 0.06], metal);
            add("box", [0., y, z + 0.02], [span - 0.14, 0.054, 0.06], metal);
            return;
        }
        let projection = match style {
            "bay" => 0.68,
            "oriel" => 0.47,
            "lantern" => 0.32,
            _ => 0.,
        };
        let front = z + projection;
        let frame = if style == "arch" { wood } else { metal };
        let spring = if style == "arch" { hi - half } else { hi };
        add("pane", [0., y, front - 0.064], [span, h, 0.027], glass);
        for sign in [-1., 1.] {
            add(
                "box",
                [sign * half, (spring + lo) / 2., front],
                [0.095, spring - lo, 0.18],
                frame,
            );
            if projection > 0. {
                add(
                    "pane",
                    [sign * half, y, z + projection * 0.47],
                    [0.03, h, projection * 0.94],
                    glass,
                );
                add("box", [sign * half, y, z], [0.105, h, 0.15], metal);
            }
            if style == "shutter" {
                let sx = sign * (half + 0.42);
                add("box", [sx, y, z + 0.04], [0.71, h, 0.08], metal);
                for j in 0..9 {
                    add(
                        "box",
                        [sx, lo + 0.16 + j as f32 * 0.193, z + 0.105],
                        [0.59, 0.124, 0.075],
                        wood,
                    );
                }
            }
        }
        add(
            "box",
            [0., lo, z + projection / 2.],
            [span + 0.31, 0.10, projection + 0.39],
            trim,
        );
        if style == "arch" {
            add(
                "archcap",
                [0., hi - half / 2., wall_z],
                [span, half, 0.12],
                stone,
            );
            add(
                "archrim",
                [0., hi - half / 2., z + 0.02],
                [span, half, 0.19],
                frame,
            );
            add("box", [0., spring, z], [span, 0.063, 0.09], metal);
        } else {
            add(
                "box",
                [0., hi, z + projection / 2.],
                [span + 0.18, 0.085, projection + 0.24],
                frame,
            );
        }
        if style == "oriel" {
            for s in [-1., 1.] {
                add(
                    "box",
                    [s * 0.87, lo - 0.20, z + 0.16],
                    [0.18, 0.37, 0.42],
                    trim,
                );
                add(
                    "box",
                    [s * 0.87, lo - 0.46, z + 0.08],
                    [0.14, 0.16, 0.24],
                    wood,
                );
            }
        }
        if style == "cafe" {
            add("box", [0., lo, z + 0.31], [span + 0.28, 0.12, 0.76], wood);
            for i in 0..11 {
                let x = (i as f32 - 5.) * span / 11.;
                let color = if i % 2 == 0 { "#923931" } else { "#f3dcb6" };
                add(
                    "box",
                    [x, hi + 0.07, z + 0.49],
                    [span / 11., 0.075, 1.01],
                    color,
                );
                add(
                    "box",
                    [x, hi - 0.055, z + 0.98],
                    [span / 11., 0.21, 0.06],
                    color,
                );
            }
        }
        if style == "brise" {
            for j in 0..6 {
                add(
                    "box",
                    [0., hi - 0.18 - j as f32 * 0.26, z + 0.22],
                    [span + 0.08, 0.072, 0.49],
                    wood,
                )
            }
        }
        if style == "privacy" {
            for j in 0..14 {
                add(
                    "box",
                    [span * (j as f32 / 13. - 0.5), y, z + 0.14],
                    [0.088, h, 0.215],
                    wood,
                )
            }
        }
        if style == "sash" {
            add("box", [0., y, z + 0.052], [span, 0.13, 0.115], wood);
            add(
                "box",
                [0., lo - 0.08, z + 0.21],
                [span + 0.1, 0.29, 0.31],
                wood,
            );
            for j in -2..=2 {
                add(
                    "fronds",
                    [j as f32 * 0.31, lo + 0.17, z + 0.22],
                    [0.43, 0.43, 0.43],
                    "#668d52",
                )
            }
        }
        let (cols, rows) = match style {
            "factory" => (8, 5),
            "cafe" => (3, 1),
            "sash" => (3, 4),
            "oriel" => (3, 3),
            "lantern" => (2, 6),
            "triptych" => (3, 1),
            "privacy" => (1, 1),
            "brise" => (3, 1),
            "grid" => (6, 4),
            "french" => (4, 4),
            "ribbon" => (5, 1),
            "clerestory" => (4, 1),
            "twin" => (2, 1),
            "bay" => (3, 1),
            "arch" => (2, 2),
            _ => (2, 3),
        };
        for i in 1..cols {
            let bar = if style == "triptych" {
                0.23
            } else if style == "twin" {
                0.46
            } else if i * 2 == cols {
                0.072
            } else {
                0.035
            };
            add(
                "box",
                [
                    span * (i as f32 / cols as f32 - 0.5),
                    (spring + lo) / 2.,
                    front,
                ],
                [bar, spring - lo, 0.095],
                if style == "twin" { stone } else { metal },
            );
        }
        for j in 1..rows {
            add(
                "box",
                [0., lo + (spring - lo) * j as f32 / rows as f32, front],
                [span, 0.04, 0.08],
                metal,
            );
        }
        if style == "french" {
            for j in 0..=12 {
                add(
                    "box",
                    [(j as f32 - 6.) * 0.19, 0.72, z + 0.29],
                    [0.032, 1.03, 0.03],
                    metal,
                )
            }
            for y in [0.28, 1.24] {
                add("box", [0., y, z + 0.29], [2.36, 0.065, 0.07], metal);
            }
            for s in [-1., 1.] {
                add(
                    "box",
                    [s * 1.14, 1.24, z + 0.145],
                    [0.06, 0.065, 0.29],
                    metal,
                )
            }
        }
    }
}

#[test]
fn window_styles_keep_balcony_doors() {
    for name in WINDOWS.into_iter().chain(["wildcard"]) {
        let r: Scheme = serde_json::from_value(
            json!({"id":"test","kind":"apartment","floors":3,"bays":5,"seed":42,"window":name}),
        )
        .unwrap();
        assert!(r.face("lounge", 1, 0).window.is_none());
        assert!(r.face("lobby", 0, 2).window.is_none());
        assert!(r.face("office", 0, 0).window.is_some());
        let mut p = Project::empty();
        r.build(&mut p).unwrap_or_else(|e| panic!("{name}: {e}"));
        builder::hydrate(&mut p).unwrap();
    }
}
