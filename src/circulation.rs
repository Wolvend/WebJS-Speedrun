//! Local floor graph and conservative 10 cm horizontal clearance check.
use super::*;
use std::collections::VecDeque;

pub fn fit(nodes: &mut Vec<builder::Node>, room: interiors::Room, seed: usize, wall_end: f32) {
    use interiors::Room::*;
    for (i, side) in [-1., 1.].into_iter().enumerate() {
        let role = match room {
            Auto => [Living, Bedroom, Office][(seed % 3 + i) % 3],
            other => other,
        };
        let label = if i == 0 { "west" } else { "east" };
        let style = format!("{role:?}").to_lowercase();
        let mut add = |name: &str, x: f32, y: f32, z: f32, w: f32, h: f32, d: f32, color: &str| {
            nodes.push(builder::Node::free(
                format!("{label}-{name}"),
                "box".into(),
                [w, h, d],
                [side * x, y, z],
                [0.; 3],
                color.into(),
                0,
            ))
        };
        let door = ((seed >> (3 + i * 3)) % 5) as f32 * 0.3 - 0.6;
        for (name, sign) in [("front", 1.), ("rear", -1.)] {
            add(
                name,
                2.7,
                1.74,
                (sign * (wall_end + 0.65) + door) / 2.,
                0.14,
                2.8,
                wall_end - 0.65 - sign * door,
                "#b79770",
            );
        }
        add("lintel", 2.7, 2.88, door, 0.14, 0.52, 1.3, "#655043");
        let fabric = ["#a85b44", "#6d836d", "#597483"][(seed % 3 + i) % 3];
        let (w, h, d) = match role {
            Bedroom => (1.48, 0.48, 2.04),
            Shop | Utility => (0.86, 1.08, 2.34),
            Office => (0.8, 0.77, 1.8),
            Lobby => (0.72, 1.02, 1.96),
            _ => (0.89, 0.44, 2.),
        };
        add(&style, 4.56, 0.34 + h / 2., 0., w, h, d, fabric);
        match role {
            Bedroom => {
                add("headboard", 4.56, 0.85, -1., w, 1.02, 0.12, "#705141");
                add("pillow", 4.56, 0.91, -0.64, 1.22, 0.18, 0.43, "#f0e4cd");
            }
            Office => {
                add("monitor", 4.75, 1.39, 0., 0.1, 0.55, 0.94, "#223846");
                add("seat", 3.93, 0.58, 0., 0.42, 0.48, 0.46, "#766557");
            }
            Shop | Lobby | Utility => {
                add(
                    "counter",
                    4.56,
                    0.39 + h,
                    0.,
                    w + 0.1,
                    0.1,
                    d + 0.1,
                    "#e7d6b0",
                );
                add("cabinet", 3.76, 1.12, -1.96, 1.36, 1.56, 0.5, "#927354");
            }
            _ => {
                add("back", 4.95, 0.89, 0., 0.19, 1.1, d, "#704a3f");
                add("table", 3.83, 0.57, 1.48, 0.88, 0.46, 0.75, "#bd8962");
            }
        }
        add("light", 4.1, 3.06, 0., 0.32, 0.1, 1.5, "#ffc478");
    }
}
const W: usize = 81;
const CENTER: usize = W / 2;
fn cell(x: f32, z: f32) -> usize {
    (CENTER as i32 + (z * 10.).round() as i32) as usize * W
        + (CENTER as i32 + (x * 10.).round() as i32) as usize
}
fn point(k: usize) -> [f32; 2] {
    [(k % W) as f32 * 0.1 - 4., (k / W) as f32 * 0.1 - 4.]
}

pub fn inspect(p: &Project, id: &str, draw: bool) -> Result<Value> {
    let floor = p.objects.get(id).ok_or("Unknown floor")?;
    let def = p
        .models
        .get(&floor.prefab)
        .ok_or("Select a fitted loft floor")?;
    let parts = builder::parts(floor)?;
    let deck = parts.first().ok_or("Empty floor")?;
    if !deck.shape.starts_with("deckr") || !def.nodes.iter().any(|n| n.name() == "west-lintel") {
        return Err("Choose a fitted loft floor with stairs".into());
    }
    let core_id = format!("{id}-core");
    let core = p.objects.get(&core_id).ok_or("Missing stair core")?;
    if floor.position != core.position || floor.scale != core.scale {
        return Err("Core no longer aligned".into());
    }
    let entry = rotate_y([0., 0., 2.05], core.yaw - floor.yaw);
    let start = cell(entry[0], entry[2]);
    let mut grid = vec![false; W * W];
    // Stay within the common interior of every loft profile. Reserve the stair opening.
    for (k, blocked) in grid.iter_mut().enumerate() {
        let [x, z] = point(k);
        *blocked = x.hypot(z) < 1.82 || x.abs() > 3.6 || z.abs() > 2.65;
    }
    let mut boxes = vec![];
    let mut names = [String::new(), String::new()];
    for (n, b) in def.nodes.iter().zip(parts) {
        if n.name().starts_with("west-") || n.name().starts_with("east-") {
            let (side, role) = n.name().split_once('-').unwrap();
            if matches!(
                role,
                "bedroom" | "office" | "living" | "shop" | "utility" | "lobby"
            ) {
                names[usize::from(side == "east")] = role.into()
            }
        }
        if b.p[1] - b.s[1] / 2. >= 2.24
            || b.p[1] + b.s[1] / 2. <= 0.341
            || b.shape.starts_with("deck")
        {
            continue;
        }
        if draw {
            boxes.push(json!([b.p[0], b.p[2], b.s[0], b.s[2], b.r[1], b.color]))
        }
        if b.p[0].hypot(b.p[2]) - b.s[0].hypot(b.s[2]) / 2. > 4.9 {
            continue;
        }
        let (sin, cos) = b.r[1].to_radians().sin_cos();
        for (k, blocked) in grid.iter_mut().enumerate() {
            if *blocked {
                continue;
            }
            let [x, z] = point(k);
            let (dx, dz) = (x - b.p[0], z - b.p[2]);
            *blocked = (cos * dx - sin * dz).abs() < b.s[0] / 2. + 0.35
                && (sin * dx + cos * dz).abs() < b.s[2] / 2. + 0.35;
        }
    }
    let mut prev = vec![usize::MAX; W * W];
    let mut q = VecDeque::new();
    if !grid[start] {
        q.push_back(start);
        prev[start] = start;
    }
    while let Some(k) = q.pop_front() {
        for j in [k - 1, k + 1, k - W, k + W] {
            if !grid[j] && prev[j] == usize::MAX {
                prev[j] = k;
                q.push_back(j)
            }
        }
    }
    let mut rooms = vec![];
    for (i, x) in [-3.3, 3.3].into_iter().enumerate() {
        let mut k = cell(x, 0.);
        let ok = prev[k] != usize::MAX;
        let mut path = vec![];
        let mut steps = 0;
        while ok && k != start {
            if draw {
                path.push(point(k))
            }
            k = prev[k];
            steps += 1
        }
        if draw && ok {
            path.push(point(start))
        }
        let mut room = json!({"side":(["west","east"][i]),"use":names[i],"reachable":ok,"meters":if ok{Some(steps as f32*0.1*floor.scale)}else{None}});
        if draw {
            room["path"] = json!(path)
        }
        rooms.push(room);
    }
    let mut edges = vec![];
    for room in &rooms {
        if room["reachable"] == true {
            edges.push(json!([room["side"], "landing", room["meters"]]));
        }
    }
    let mut out =
        json!({"floor":id,"stair":core_id,"rooms":rooms,"edges_m":edges,"revision":p.revision});
    if draw {
        out["boxes"] = json!(boxes)
    }
    Ok(out)
}

#[test]
fn fitted_floors_reach_stair_approach() {
    for (seed, role) in [
        "auto", "shop", "lobby", "bedroom", "living", "utility", "office",
    ]
    .iter()
    .enumerate()
    {
        let mut p = Project::empty();
        let recipe = serde_json::from_value(
            json!({"seed":seed,"id":"fit","density":0.75,"room":role,"yaw":31,"twist":175}),
        )
        .unwrap();
        loft::build(&mut p, recipe).unwrap();
        builder::hydrate(&mut p).unwrap();
        for id in p.objects.keys().filter_map(|k| k.strip_suffix("-core")) {
            let report = inspect(&p, id, false).unwrap();
            assert_eq!(
                report["edges_m"].as_array().unwrap().len(),
                2,
                "{role} {report}"
            );
        }
    }
}
