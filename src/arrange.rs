//! Bounded layout search for fitted lofts. All coordinates are floor-local.
use super::*;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    pub id: String,
    #[serde(default)]
    pub seed: u32,
    pub side: Option<String>,
    pub density: Option<f32>,
    pub lifestyle: Option<String>,
}

fn suite(
    label: &str,
    role: &str,
    sign: f32,
    z: f32,
    seed: u32,
    density: f32,
    lifestyle: &str,
    compact: bool,
) -> Vec<builder::Node> {
    let mut nodes = vec![];
    let bed = role == "bedroom";
    let wood = "#a86c43";
    let dark = "#54382d";
    let linen = "#fff1d7";
    let fabric = ["#52877f", "#cc9068", "#477692", "#9a774e"][seed as usize % 4];
    let mut add = |name: &str, x: f32, y: f32, d: f32, w: f32, h: f32, l: f32, c: &str| {
        let shape = match name {
            "shade" | "lamp" | "mug" | "pot" => "cylinder",
            "leaf" => "fronds",
            "rug" => "woven",
            "books0" | "books1" => "spines",
            "pillow" | "pillow2" | "seat0" | "seat1" | "arm0" | "arm1" | "pad0" | "pad1"
            | "quilt" | "mattress" | "back" | "throw" => "cushion",
            "ottoman" | "coffee" | "cup" | "pouf" => "cylinder",
            _ => "box",
        };
        let (x, d, w, l) = if bed {
            (
                3.94 + if name == "rug" { 0.16 } else { d },
                (x - 4.47) * z.signum(),
                l,
                w,
            )
        } else {
            (x, if role == "living" { d * z.signum() } else { d }, w, l)
        };
        // Compress towards the solid wall on curved plates, leaving the doorway fixed.
        let (x, d, w, l) = if compact {
            let factor = if bed {
                0.83
            } else if role == "office" {
                1.
            } else {
                0.85
            };
            let longitudinal = if bed { 0.78 } else { 0.76 };
            (
                2.77 + (x - 2.77) * factor,
                if bed && name == "leaf" {
                    d * 0.65
                } else if bed && name == "pot" {
                    d * 0.65
                } else if d * z.signum() < -2. {
                    d
                } else {
                    d * longitudinal
                },
                w * factor,
                l * longitudinal,
            )
        } else {
            (x, d, w, l)
        };
        nodes.push(builder::Node::free(
            format!("{label}-{name}"),
            shape.into(),
            [w, h, l],
            [sign * x, y, z + d],
            if name == "pillow" && !bed {
                [9., -12. * sign, -13. * sign]
            } else if name.starts_with("pad") {
                [0., 0., -9. * sign]
            } else {
                [0.; 3]
            },
            c.into(),
            0,
        ))
    };
    // Aisle along the partition, with a separate activity zone by the window.
    add(
        "rug",
        if bed { 4.47 } else { 4.03 },
        0.348,
        0.,
        1.84,
        0.016,
        2.66,
        "#bd8c60",
    );
    match role {
        "living" => {
            // Local +d points away from the door, whichever wall wins.
            add(role, 4.73, 0.555, 0., 0.79, 0.39, 2.05, dark);
            add("back", 5.07, 0.94, 0., 0.18, 0.91, 2.13, fabric);
            for (i, d) in [-0.98, 0.98].into_iter().enumerate() {
                add(&format!("arm{i}"), 4.68, 0.85, d, 0.95, 0.41, 0.19, fabric);
                add(
                    &format!("seat{i}"),
                    4.63,
                    0.8,
                    d * 0.45,
                    0.83,
                    0.2,
                    0.87,
                    fabric,
                );
                add(
                    &format!("pad{i}"),
                    4.89,
                    1.13,
                    d * 0.45,
                    0.26,
                    0.57,
                    0.85,
                    fabric,
                );
            }
            add("pillow", 4.57, 1.11, 0.57, 0.25, 0.48, 0.46, "#fbc473");
            add("ottoman", 3.79, 0.535, 0., 0.33, 0.36, 0.33, dark);
            add("coffee", 3.79, 0.74, 0., 0.62, 0.055, 0.83, wood);
            add("console", 2.96, 0.58, 0., 0.36, 0.48, 1.74, wood);
            if lifestyle == "reader" {
                for j in 0..2 {
                    add(
                        &format!("books{j}"),
                        2.89,
                        1.195 + j as f32 * 0.38,
                        0.12 - j as f32 * 0.25,
                        0.19,
                        0.29,
                        1.24,
                        linen,
                    );
                    add(
                        &format!("shelf{j}"),
                        2.89,
                        1.02 + j as f32 * 0.38,
                        0.,
                        0.23,
                        0.055,
                        1.59,
                        dark,
                    );
                }
            } else {
                add("tv", 2.815, 1.46, 0., 0.08, 0.83, 1.48, "#111417");
                add("display", 2.858, 1.46, 0., 0.006, 0.765, 1.415, "#364e69");
                add("soundbar", 3., 0.87, 0., 0.12, 0.1, 0.94, "#262327");
            }
            if density > 0.15 {
                add("cup", 3.78, 0.84, -0.16, 0.125, 0.15, 0.125, linen);
                add("book", 3.81, 0.793, 0.12, 0.21, 0.05, 0.27, "#c2804c");
                add(
                    "pot",
                    4.2,
                    0.57,
                    -z.abs() - 1.85,
                    0.39,
                    0.46,
                    0.39,
                    "#c67b56",
                );
                add(
                    "leaf",
                    4.2,
                    1.29,
                    -z.abs() - 1.85,
                    0.85,
                    1.08,
                    0.82,
                    "#639964",
                );
            }
            if density > 0.55 {
                add(
                    "pouf",
                    3.48,
                    0.58,
                    -z.abs() - 1.37,
                    0.68,
                    0.48,
                    0.68,
                    fabric,
                );
                add(
                    "lamp",
                    3.14,
                    1.03,
                    -z.abs() - 2.12,
                    0.055,
                    1.38,
                    0.055,
                    wood,
                );
                add(
                    "shade",
                    3.14,
                    1.77,
                    -z.abs() - 2.12,
                    0.47,
                    0.36,
                    0.47,
                    "#ffc478",
                );
            }
            return nodes;
        }
        "bedroom" => {
            add(role, 4.47, 0.52, 0., 1.43, 0.32, 2.04, dark);
            add("mattress", 4.47, 0.79, 0., 1.5, 0.22, 2.05, linen);
            add("headboard", 4.47, 1., -1.1, 1.55, 1.28, 0.13, wood);
            for (i, x) in [4.11, 4.83].into_iter().enumerate() {
                add(&format!("panel{i}"), x, 1.22, -1.02, 0.69, 0.64, 0.08, dark);
                add(
                    if i == 0 { "pillow" } else { "pillow2" },
                    x,
                    1.,
                    -0.72,
                    0.63,
                    0.2,
                    0.43,
                    linen,
                );
            }
            add("quilt", 4.47, 0.98, 0.31, 1.54, 0.16, 1.49, fabric);
            add("hem", 4.47, 1.08, -0.35, 1.54, 0.05, 0.18, linen);
            add("runner", 4.47, 1.075, 0.68, 1.56, 0.03, 0.44, "#d29956");
            add("drape", 3.69, 0.87, 0.68, 0.03, 0.43, 0.44, "#d29956");
        }
        _ => {
            let desk = role == "office";
            let top = if desk { 1.11 } else { 1.38 };
            add(role, 4.69, top - 0.05, 0., 0.83, 0.1, 1.95, wood);
            for (i, d) in [-0.83, 0.83].into_iter().enumerate() {
                add(
                    &format!("leg{i}"),
                    4.69,
                    (top + 0.26) / 2.,
                    d,
                    0.69,
                    top - 0.46,
                    0.12,
                    dark,
                );
            }
            if desk {
                add("stand", 4.91, 1.25, 0., 0.1, 0.28, 0.12, dark);
                add("monitor", 4.89, 1.58, 0., 0.1, 0.54, 0.96, "#202c36");
                add("screen", 4.837, 1.58, 0., 0.009, 0.47, 0.89, "#6796ad");
                add("keys", 4.43, 1.135, 0., 0.19, 0.05, 0.53, "#333335");
                add("seat", 4.03, 0.8, 0., 0.46, 0.12, 0.47, fabric);
                add("post", 4.03, 0.55, 0., 0.12, 0.38, 0.12, dark);
                add("back", 3.83, 1.09, 0., 0.09, 0.5, 0.47, fabric);
            } else {
                add("counter", 4.42, 0.82, 0., 0.08, 0.92, 1.62, fabric);
                add("shelf", 4.93, 1.57, 0., 0.21, 0.38, 1.58, dark);
                add("tray", 4.55, 1.43, 0.31, 0.33, 0.1, 0.53, linen);
            }
            add("mug", 4.56, top + 0.08, -0.55, 0.14, 0.16, 0.14, linen);
        }
    }
    let (x, d) = if role == "bedroom" {
        (5.58, -0.84)
    } else {
        (4.36, -1.44)
    };
    add("table", x, 0.61, d, 0.57, 0.51, 0.55, wood);
    add("top", x, 0.9, d, 0.62, 0.07, 0.6, dark);
    add(
        "book",
        x - 0.13,
        0.965,
        d + 0.11,
        0.24,
        0.06,
        0.29,
        "#d09447",
    );
    add("pages", x - 0.13, 1.01, d + 0.11, 0.22, 0.03, 0.27, linen);
    add(
        "lamp",
        x + 0.11,
        1.18,
        d - 0.1,
        0.057,
        0.5,
        0.057,
        "#c4924b",
    );
    add(
        "shade",
        x + 0.11,
        1.48,
        d - 0.1,
        0.34,
        0.31,
        0.34,
        "#ffc478",
    );
    add(
        "pot",
        if bed { 5.65 } else { 3.42 },
        0.57,
        if bed { 0.25 } else { -1.92 },
        0.39,
        0.46,
        0.39,
        "#ad5837",
    );
    add(
        "leaf",
        if bed { 5.65 } else { 3.42 },
        1.29,
        if bed { 0.25 } else { -1.92 },
        0.81,
        1.08,
        0.78,
        "#417858",
    );
    nodes
}

fn inside(b: &Part, k: u8) -> bool {
    let x = (b.p[0].abs() + b.s[0] / 2. + 0.07) / 6.08;
    let z = (b.p[2].abs() + b.s[2] / 2. + 0.07) / 4.18;
    (0..4).all(|i| {
        let [a, c] = loft::point(i, k);
        let [e, f] = loft::point(i + 1, k);
        (x - a) * (c - f) + (z - c) * (e - a) <= 0.
    })
}
pub fn arrange(p: &mut Project, r: Request) -> Result<()> {
    builder::hydrate(p)?;
    let density = r.density.unwrap_or(0.85);
    let style = r.lifestyle.as_deref().unwrap_or("wildcard");
    if !range(density, 0., 1.) || !matches!(style, "wildcard" | "cinema" | "reader") {
        return Err("Use density 0..1 and wildcard, cinema or reader".into());
    }
    let initial = circulation::inspect(p, &r.id, false)?;
    let floor = &p.objects[&r.id];
    let key = floor.prefab.clone();
    if !matches!(r.side.as_deref(), None | Some("west" | "east"))
        || p.objects.values().filter(|o| o.prefab == key).count() != 1
    {
        return Err("Select west or east on an unshared fitted loft".into());
    }
    let k = builder::parts(floor)?[0].shape.as_bytes()[5] - b'0';
    let mut obstacles = vec![];
    for o in circulation::neighbors(p, floor)? {
        if o.id == r.id || o.id == format!("{}-core", r.id) {
            continue;
        }
        for part in builder::parts(o)? {
            let center = world_center(o, part);
            let pos = rotate_y(
                std::array::from_fn(|i| (center[i] - floor.position[i]) / floor.scale),
                -floor.yaw,
            );
            let mut size = [0.; 3];
            for i in 0..3 {
                let mut axis = [0.; 3];
                axis[i] = part.s[i] * o.scale / floor.scale;
                let v = rotate_y(rotate_part(axis, part.r), o.yaw - floor.yaw);
                for j in 0..3 {
                    size[j] += v[j].abs()
                }
            }
            if pos[1] + size[1] / 2. > 0.34 && pos[1] - size[1] / 2. < 2.1 {
                obstacles.push((pos, size))
            }
        }
    }
    for (i, label) in ["west", "east"].into_iter().enumerate() {
        if r.side.as_deref().is_some_and(|s| s != label) {
            continue;
        }
        let role = initial["rooms"][i]["use"]
            .as_str()
            .filter(|v| !v.is_empty())
            .ok_or("Unknown room")?;
        let mut base = (*p.models[&key]).clone();
        let prefix = format!("{label}-");
        let fixed = ["front", "rear", "lintel", "light"];
        let mut owned = suite(label, role, 1., 1.85, 0, 1., "cinema", false);
        owned.extend(suite(label, role, 1., 1.85, 0, 1., "reader", false));
        if base.nodes.iter().any(|n| {
            n.name().strip_prefix(&prefix).is_some_and(|part| {
                !fixed.contains(&part)
                    && ![
                        "back", "table", "cabinet", "counter", "pillow", "seat", "monitor",
                    ]
                    .contains(&part)
                    && !owned.iter().any(|m| m.name() == n.name())
            })
        }) {
            return Err("Custom room parts require manual placement".into());
        }
        let movable = |n: &str| n.strip_prefix(&prefix).is_some_and(|s| !fixed.contains(&s));
        let obj = &p.objects[&r.id];
        if obj.overrides.keys().any(|n| movable(n)) {
            return Err("Reset furniture overrides before rearranging".into());
        }
        let door = base
            .nodes
            .iter()
            .position(|n| n.name() == format!("{label}-lintel"))
            .ok_or("Missing doorway")?;
        let dz = builder::parts(obj)?[door].p[2];
        base.nodes.retain(|n| !movable(n.name()));
        let seed = loft::mix(r.seed ^ i as u32);
        let sign = if i == 0 { -1. } else { 1. };
        let mut best = None;
        let mut score = f32::INFINITY;
        for (rank, z) in [
            -2.15f32, 2.15, -1.85, 1.85, -1.55, 1.55, -1.32, 1.32, -0.65, 0.65, 0., -0.32, 0.32,
        ]
        .into_iter()
        .enumerate()
        {
            if role == "living" {
                if z.abs() < 1.3 || (z - dz).abs() < if k >= 5 { 1.32 } else { 1.57 } {
                    continue;
                }
            } else if role == "bedroom" {
                if z.abs() < 1.3 || (z - dz).abs() < if k >= 5 { 1.34 } else { 1.55 } {
                    continue;
                }
            } else if z.abs() > 0.7 {
                continue;
            }
            let mut candidate = base.clone();
            let chosen = if style == "wildcard" {
                if seed % 3 == 0 {
                    "reader"
                } else {
                    "cinema"
                }
            } else {
                style
            };
            let available = initial["rooms"][i]["area_m2"].as_f64().unwrap_or(0.) as f32
                / (obj.scale * obj.scale);
            let density = (density * available / 27.0).min(1.);
            let mut set = suite(label, role, sign, z, seed, density, chosen, k >= 5);
            if role != "living" && (density < 0.55 || (k >= 5 && role == "bedroom")) {
                set.retain(|n| {
                    !["-pot", "-leaf", "-pages", "-book"]
                        .iter()
                        .any(|end| n.name().ends_with(end))
                })
            }
            for suffix in [
                "-pages",
                "-book",
                "-cup",
                "-soundbar",
                "-pouf",
                "-pillow2",
                "-pillow",
                "-leaf",
                "-pot",
            ] {
                if base.nodes.len() + set.len() <= 128 {
                    break;
                }
                set.retain(|n| !n.name().ends_with(suffix));
            }
            candidate.nodes.extend(set);
            let proposed = builder::resolve(&candidate, &obj.overrides, 4)?;
            if proposed[base.nodes.len()..].iter().any(|b| {
                !inside(b, k)
                    || obstacles.iter().any(|(pos, size)| {
                        (0..3).all(|j| (pos[j] - b.p[j]).abs() < (size[j] + b.s[j]) / 2.)
                    })
            }) {
                continue;
            }
            let cost = if role == "living" {
                (z.abs() - 2.15).abs() - 0.2 * (z - dz).abs()
            } else if role == "bedroom" {
                (z.abs() - 1.85).abs() - 0.2 * (z - dz).abs()
            } else {
                (z + dz * 0.65).abs()
            } + (loft::mix(seed ^ rank as u32) % 100) as f32 * 0.001;
            if cost < score {
                score = cost;
                best = Some(candidate)
            }
        }
        builder::define(
            p,
            key.clone(),
            best.ok_or_else(|| format!("No collision-free layout for {label}"))?,
        )?;
        builder::hydrate(p)?;
        let plan = circulation::inspect(p, &r.id, false)?;
        if plan["rooms"][i]["reachable"] != true
            || (initial["exit_m"].is_number() && !plan["exit_m"].is_number())
        {
            return Err(format!("{label} route obstructed"));
        }
    }
    Ok(())
}

#[test]
fn arrangement_keeps_access() {
    for role in [
        "auto", "bedroom", "office", "living", "utility", "shop", "lobby",
    ] {
        let mut p = Project::empty();
        loft::build(
            &mut p,
            serde_json::from_value(
                json!({"id":"demo","seed":42,"density":0.32,"twist":80,"room":role}),
            )
            .unwrap(),
        )
        .unwrap();
        let id = "demo-0-0";
        let apply = |p: &mut Project| {
            arrange(
                p,
                Request {
                    id: id.into(),
                    side: None,
                    density: None,
                    lifestyle: None,
                    seed: 42,
                },
            )
            .unwrap_or_else(|e| panic!("{role}: {e}"))
        };
        apply(&mut p);
        let snapshot = serde_json::to_string(&p.models[id]).unwrap();
        apply(&mut p);
        assert_eq!(snapshot, serde_json::to_string(&p.models[id]).unwrap());
        let plan = circulation::inspect(&p, id, false).unwrap();
        assert_eq!(plan["edges_m"].as_array().unwrap().len(), 2);
        assert!(plan["exit_m"].is_number());
        if role == "bedroom" {
            for (n, b) in p.models[id]
                .nodes
                .iter()
                .zip(builder::parts(&p.objects[id]).unwrap())
            {
                if n.name().ends_with("-headboard") {
                    assert!((b.p[0].abs() - b.s[0] / 2. - 2.77).abs() < 0.01)
                }
            }
        }
    }
}

#[test]
fn curved_rooms() {
    for role in ["living", "bedroom", "office"] {
        let mut p = Project::empty();
        loft::build(
            &mut p,
            serde_json::from_value(
                json!({"id":"demo","seed":42,"density":0.32,"profile":[8,8],"room":role}),
            )
            .unwrap(),
        )
        .unwrap();
        arrange(
            &mut p,
            Request {
                id: "demo-0-0".into(),
                side: None,
                seed: 42,
                density: Some(1.),
                lifestyle: Some("reader".into()),
            },
        )
        .unwrap_or_else(|e| panic!("{role}: {e}"));
        let plan = circulation::inspect(&p, "demo-0-0", false).unwrap();
        assert!(plan["rooms"][0]["area_ft2"].as_f64().unwrap() < 240.);
    }
}
