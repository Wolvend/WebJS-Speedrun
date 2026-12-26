//! Compact mixed-use sections. One bay schedule drives preview and construction.
use super::*;
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Scheme {
    id: String,
    kind: String,
    floors: usize,
    bays: usize,
    #[serde(default)]
    seed: u32,
    #[serde(default)]
    position: V,
    #[serde(default)]
    yaw: f32,
}
pub fn models() -> Vec<Prefab> {
    ["lift-open", "lift-closed", "lift-car"]
        .into_iter()
        .map(|id| {
            let mut parts = vec![];
            let mut add = |p, s, color: &str| {
                parts.push(Part {
                    shape: "box".into(),
                    p,
                    s,
                    color: color.into(),
                    r: [0.; 3],
                })
            };
            let steel = "#485668";
            let trim = "#bac2c8";
            let wood = "#ad7446";
            if id == "lift-car" {
                add([-0.72, 0.09, 0.], [2.24, 0.18, 2.24], trim);
                add([-0.72, 2.65, 0.], [2.24, 0.15, 2.24], steel);
                add([-1.78, 1.38, 0.], [0.12, 2.4, 2.24], wood);
                add([-0.72, 2.55, 0.], [1.4, 0.05, 1.4], "#ffc478");
                for s in [-1., 1.] {
                    add([-0.72, 1.38, s * 1.06], [2., 2.4, 0.12], trim);
                    add([-0.72, 1.13, s * 0.96], [1.9, 0.055, 0.06], steel);
                }
            } else {
                add([1.2, 0.09, 0.], [1.6, 0.18, 4.], trim);
                add([-1.94, 1.6, 0.], [0.12, 3.2, 4.], steel);
                for s in [-1., 1.] {
                    add([0., 1.6, s * 1.94], [3.88, 3.2, 0.12], steel);
                    add([0.48, 1.6, s * 1.28], [0.16, 3.2, 1.2], wood);
                    add([-0.73, 1.6, s * 1.22], [2.29, 3.2, 0.1], steel);
                    if id == "lift-closed" {
                        add([0.49, 1.34, s * 0.337], [0.08, 2.32, 0.667], trim);
                    }
                }
                add([0.48, 2.85, 0.], [0.16, 0.7, 1.36], wood);
                add(
                    [0.58, 2.74, 0.],
                    [0.06, 0.13, 0.44],
                    if id == "lift-open" { "#ffc478" } else { steel },
                );
                add([0.58, 1.31, 0.9], [0.05, 0.31, 0.1], trim);
            }
            Prefab {
                id: id.into(),
                name: id.replace('-', " "),
                category: "Structure".into(),
                parts,
            }
        })
        .collect()
}
fn module(p: &mut Project, key: &str, role: &str) -> Result<()> {
    if p.models.contains_key(key) {
        return Err("Choose a fresh building name".into());
    }
    let mut nodes = vec![];
    let wall = "#d9cfbb";
    let wood = "#966345";
    let steel = "#374654";
    let accent = "#4e8787";
    let mut add = |shape: &str, pos, size, c: &str| {
        nodes.push(builder::Node::free(
            format!("p{}", nodes.len()),
            shape.into(),
            size,
            pos,
            [0.; 3],
            c.into(),
            0,
        ))
    };
    if role == "hall" {
        add("box", [0., 0.09, 0.], [4., 0.18, 2.4], wall);
        add("box", [0., 3.14, 0.], [4., 0.12, 2.4], wall);
        add("box", [0., 1.63, -1.14], [4., 2.9, 0.12], wall);
        add("box", [0., 1.12, -1.03], [4., 0.07, 0.08], wood);
        add("box", [0., 0.26, -1.06], [4., 0.16, 0.04], steel);
        add("box", [0., 0.19, 0.], [4., 0.02, 1.36], accent);
        add("box", [0., 3.05, 0.], [1.6, 0.06, 0.28], "#ffc478");
    } else {
        add("box", [0., 0.09, 0.], [4., 0.18, 4.], wall);
        add("box", [0., 3.14, 0.], [4., 0.12, 4.], wall);
        for s in [-1., 1.] {
            add("box", [1.94 * s, 1.63, 0.], [0.12, 2.9, 4.], wall);
            add("box", [1.23 * s, 1.63, -1.94], [1.30, 2.9, 0.12], wall);
            add("box", [0.61 * s, 1.34, -1.94], [0.07, 2.32, 0.16], wood);
            add("box", [1.3 * s, 1.63, 1.94], [1.16, 2.9, 0.12], wood);
        }
        add("box", [0., 2.79, -1.94], [1.16, 0.58, 0.12], wood);
        add("box", [0., 2.79, 1.94], [1.44, 0.58, 0.12], wood);
        if role != "lobby" {
            add("pane", [0., 1.34, 1.94], [1.44, 2.32, 0.05], "#558091")
        }
        add("box", [0., 3.04, 0.], [1.15, 0.08, 0.24], "#ffc478");
        match role {
            "bedroom" => {
                add("box", [0.8, 0.39, 0.45], [2.05, 0.42, 1.48], wood);
                add("cushion", [0.8, 0.71, 0.45], [2.08, 0.24, 1.5], wall);
                add("cushion", [0.52, 0.88, 0.45], [1.51, 0.15, 1.5], accent);
                for z in [0.09, 0.81] {
                    add("cushion", [1.54, 0.94, z], [0.45, 0.22, 0.65], wall)
                }
                add("box", [-1.53, 1.31, -0.88], [0.68, 2.26, 1.36], wood);
            }
            "living" => {
                add("woven", [0., 0.195, 0.16], [2.83, 0.03, 2.36], wood);
                add("cushion", [1.32, 0.47, 0.22], [0.95, 0.52, 2.38], accent);
                add("cushion", [1.7, 1., 0.22], [0.29, 0.74, 2.38], accent);
                for z in [-0.71, 1.15] {
                    add("cushion", [1.24, 0.93, z], [0.46, 0.42, 0.38], wall)
                }
                add("box", [-1.83, 1.45, 0.22], [0.08, 0.92, 1.65], "#364e69");
                add("box", [-1.65, 0.44, 0.22], [0.46, 0.52, 1.88], wood);
                add("cylinder", [0., 0.46, 0.3], [0.76, 0.5, 0.76], wood);
            }
            "office" | "lobby" => {
                add("box", [1.35, 0.56, 0.25], [0.86, 0.76, 1.87], wood);
                add("box", [1.52, 1.24, 0.25], [0.1, 0.6, 0.94], steel);
                add("cushion", [0.72, 0.44, 0.25], [0.48, 0.52, 0.48], accent);
                add("cylinder", [-1.39, 0.44, 1.22], [0.47, 0.52, 0.47], wood);
                add("fronds", [-1.39, 1.27, 1.22], [0.84, 1.2, 0.84], accent);
            }
            _ => {
                for side in [-1., 1.] {
                    add("box", [1.78 * side, 1.26, 0.], [0.19, 2.16, 3.25], steel);
                    for h in 0..4 {
                        let y = 0.42 + 0.48 * h as f32;
                        add("box", [1.53 * side, y, 0.], [0.55, 0.08, 3.25], wood);
                        add(
                            if role == "shop" { "spines" } else { "box" },
                            [1.52 * side, y + 0.19, 0.],
                            [0.42, 0.3, 2.96],
                            wall,
                        );
                    }
                }
            }
        }
    }
    builder::define(p, key.into(), builder::Definition { version: 1, nodes })
}

impl Scheme {
    fn schedule(&self) -> Result<Vec<Vec<&'static str>>> {
        if !valid_id(&self.id)
            || !(2..=24).contains(&self.floors)
            || !(3..=16).contains(&self.bays)
            || !range(self.yaw, -36000., 36000.)
        {
            return Err("Use a short ID, 2..24 floors and 3..16 bays".into());
        }
        let program = match self.kind.as_str() {
            "hotel" => ["bedroom", "bedroom", "bedroom", "utility"],
            "apartment" => ["living", "bedroom", "office", "bedroom"],
            "office" => ["office", "office", "utility", "office"],
            "retail" => ["shop", "shop", "office", "utility"],
            "mixed" => ["living", "bedroom", "office", "utility"],
            _ => return Err("Use hotel, apartment, office, retail or mixed".into()),
        };
        Ok((0..self.floors)
            .map(|f| {
                (0..self.bays)
                    .map(|c| {
                        if f == 0 && c == self.bays / 2 {
                            "lobby"
                        } else if f == 0 && matches!(self.kind.as_str(), "mixed" | "retail") {
                            "shop"
                        } else if self.kind == "mixed" && f == 1 {
                            "office"
                        } else {
                            program[(c + loft::mix(self.seed ^ f as u32) as usize) % 4]
                        }
                    })
                    .collect()
            })
            .collect())
    }
    pub fn inspect(&self) -> Result<Value> {
        let rooms = self.schedule()?;
        let gross = self.bays as f32 * 25.6 + 32.;
        Ok(
            json!({"west":"elevator","east":"enclosed stairs","hall_width_m":2.4,"room_clear_m2":14.1376,"bay_m":[4,4],"floor_height_m":3.2,"gross_plate_m2":gross,"gross_plate_ft2":gross as f32*10.76391,"floors_bottom_up":rooms}),
        )
    }
    pub fn build(self, p: &mut Project) -> Result<()> {
        let schedule = self.schedule()?;
        let mut modules = std::collections::BTreeSet::new();
        for (f, row) in schedule.iter().enumerate() {
            let position = |x, z| {
                let offset = rotate_y([x, f as f32 * 3.2, z], self.yaw);
                std::array::from_fn(|i| self.position[i] + offset[i])
            };
            for (c, role) in row.iter().enumerate() {
                for (kind, name, z) in [
                    (*role, format!("{}-{f}-{c}", self.id), 0.),
                    ("hall", format!("{}-hall-{f}-{c}", self.id), -3.2),
                ] {
                    let key = format!("{}-{kind}", self.id);
                    if modules.insert(key.clone()) {
                        module(p, &key, kind)?
                    }
                    let mut o = Object::new(&name, &key, position(c as f32 * 4., z));
                    o.yaw = self.yaw;
                    insert(&mut p.objects, o)?;
                }
            }
            let mut stair = Object::new(
                &format!("{}-stair-{f}", self.id),
                if f == 0 {
                    "core-base"
                } else if f + 1 == self.floors {
                    "core-landing"
                } else {
                    "core-flight"
                },
                position(self.bays as f32 * 4., -3.2),
            );
            stair.yaw = self.yaw;
            insert(&mut p.objects, stair)?;
            let delta = rotate_y([-4., f as f32 * 3.2, -3.2], self.yaw);
            let pos = std::array::from_fn(|i| self.position[i] + delta[i]);
            let mut landing = Object::new(
                &format!("{}-lift-{f}", self.id),
                if f == 0 { "lift-open" } else { "lift-closed" },
                pos,
            );
            landing.yaw = self.yaw;
            insert(&mut p.objects, landing)?;
            if f + 1 == self.floors {
                let key = format!("{}-cap", self.id);
                builder::define(
                    p,
                    key.clone(),
                    builder::Definition {
                        version: 1,
                        nodes: vec![builder::Node::free(
                            "roof".into(),
                            "box".into(),
                            [4., 0.12, 4.],
                            [0., 3.14, 0.],
                            [0.; 3],
                            "#536775".into(),
                            0,
                        )],
                    },
                )?;
                let mut cap = Object::new(&key, &key, pos);
                cap.yaw = self.yaw;
                insert(&mut p.objects, cap)?;
            }
            if f == 0 {
                let mut car = Object::new(&format!("{}-car", self.id), "lift-car", pos);
                car.yaw = self.yaw;
                insert(&mut p.objects, car)?;
            }
        }
        Ok(())
    }
}
pub fn call(p: &mut Project, id: &str, floor: usize) -> Result<()> {
    let dest = format!("{id}-lift-{floor}");
    let car = format!("{id}-car");
    let old = p
        .objects
        .get(&car)
        .filter(|o| o.prefab == "lift-car")
        .ok_or("Unknown elevator")?;
    let landing = p
        .objects
        .get(&dest)
        .filter(|o| matches!(o.prefab.as_str(), "lift-open" | "lift-closed"))
        .ok_or("Unknown landing")?;
    let delta = rotate_y([0., floor as f32 * 3.2, 0.], old.yaw);
    let origin = p
        .objects
        .get(&format!("{id}-lift-0"))
        .ok_or("Missing ground landing")?;
    if landing.yaw != old.yaw
        || (0..3).any(|i| (landing.position[i] - origin.position[i] - delta[i]).abs() > 0.001)
    {
        return Err("Misaligned landing".into());
    }
    let pos = landing.position;
    for level in 0..24 {
        if let Some(o) = p.objects.get_mut(&format!("{id}-lift-{level}")) {
            if o.prefab == "lift-open" {
                o.prefab = "lift-closed".into()
            }
        }
    }
    find_mut(&mut p.objects, &dest)?.prefab = "lift-open".into();
    find_mut(&mut p.objects, &car)?.position = pos;
    Ok(())
}
#[test]
fn floors_match() {
    for kind in ["hotel", "apartment", "office", "retail", "mixed"] {
        let mut p = Project::empty();
        let r: Scheme =
            serde_json::from_value(json!({"kind":kind,"id":"wing","bays":5,"floors":4,"yaw":41}))
                .unwrap();
        assert_eq!(r.inspect().unwrap()["gross_plate_m2"], 160.0);
        r.build(&mut p).unwrap();
        call(&mut p, "wing", 3).unwrap();
        assert_eq!(
            p.objects["wing-car"].position,
            p.objects["wing-lift-3"].position
        );
        assert_eq!(p.objects["wing-lift-0"].prefab, "lift-closed");
        assert!(call(&mut p, "wing", 4).is_err());
    }
}
