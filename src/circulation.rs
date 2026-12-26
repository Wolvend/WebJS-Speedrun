//! Local floor graph and conservative 10 cm horizontal clearance check.
use super::*;
use std::{cmp::Reverse, collections::BinaryHeap};

// Shared between the renderer and local preference learner.
pub fn furnishing(seed: usize) -> (usize, f32, [f32; 2]) {
    (
        (seed >> 11) % 3,
        0.84 + ((seed >> 15) % 5) as f32 * 0.06,
        [3, 6].map(|bit| ((seed >> bit) % 5) as f32 * 0.3 - 0.6),
    )
}
pub fn fit(nodes: &mut Vec<builder::Node>, room: interiors::Room, seed: usize, wall_end: f32) {
    use interiors::Room::*;
    let (palette, footprint, doors) = furnishing(seed);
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
        let door = doors[i];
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
        let fabric = ["#a85b44", "#6d836d", "#597483"][(palette + i) % 3];
        let (w, h, d) = match role {
            Bedroom => (1.48, 0.48, 2.04),
            Shop | Utility => (0.86, 1.08, 2.34),
            Office => (0.8, 0.77, 1.8),
            Lobby => (0.72, 1.02, 1.96),
            _ => (0.89, 0.44, 2.),
        };
        let w = w * footprint;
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
                add(
                    "back",
                    4.56 + w / 2. - 0.06,
                    0.89,
                    0.,
                    0.19,
                    1.1,
                    d,
                    "#704a3f",
                );
                add("table", 3.83, 0.57, 1.48, 0.88, 0.46, 0.75, "#bd8962");
            }
        }
        add("light", 4.1, 3.06, 0., 0.32, 0.1, 1.5, "#ffc478");
    }
}
const W: usize = 115;
const CENTER: usize = W / 2;
fn cell(x: f32, z: f32) -> usize {
    (CENTER as i32 + (z * 10.).round() as i32) as usize * W
        + (CENTER as i32 + (x * 10.).round() as i32) as usize
}
fn point(k: usize) -> [f32; 2] {
    [
        (k % W) as f32 * 0.1 - CENTER as f32 * 0.1,
        (k / W) as f32 * 0.1 - CENTER as f32 * 0.1,
    ]
}

// Reuse one spatial shortlist for every floor in a tower.
pub(super) fn neighbors<'a>(p: &'a Project, floor: &Object) -> Result<Vec<&'a Object>> {
    let reach = floor.scale * 6.0 + 0.35;
    let mut result = Vec::new();
    for o in p.objects.values().filter(|o| o.heights.is_empty()) {
        let (lo, hi) = bounds(o)?;
        if [0, 2]
            .iter()
            .all(|&i| lo[i] <= floor.position[i] + reach && hi[i] >= floor.position[i] - reach)
        {
            result.push(o)
        }
    }
    Ok(result)
}

// Only visit cells inside the rotated obstacle's inflated bounding rectangle.
fn mark(grid: &mut [bool], x: f32, z: f32, w: f32, d: f32, yaw: f32, pad: f32) -> bool {
    let (sin, cos) = yaw.to_radians().sin_cos();
    let (a, b) = (w * 0.5 + pad, d * 0.5 + pad);
    let span = |v: f32, r: f32| {
        let index = |n: f32| (n * 10. + CENTER as f32).clamp(0., W as f32);
        index(v - r).floor() as usize..(index(v + r).ceil() as usize + 1).min(W)
    };
    let horizontal = span(x, a * cos.abs() + b * sin.abs());
    let mut changed = false;
    for j in span(z, a * sin.abs() + b * cos.abs()) {
        for i in horizontal.clone() {
            let k = j * W + i;
            if grid[k] {
                continue;
            }
            let [u, v] = point(k);
            let (dx, dz) = (u - x, v - z);
            if (cos * dx - sin * dz).abs() < a && (sin * dx + cos * dz).abs() < b {
                grid[k] = true;
                changed = true;
            }
        }
    }
    changed
}

// Millimetre costs, no diagonal shortcuts through a closed doorway.
fn paths(grid: &[bool], start: usize) -> (Vec<usize>, Vec<u32>) {
    let mut prev = vec![usize::MAX; W * W];
    let mut cost = vec![u32::MAX; W * W];
    let mut queue = BinaryHeap::new();
    if !grid[start] {
        prev[start] = start;
        cost[start] = 0;
        queue.push(Reverse((0u32, start)))
    }
    while let Some(Reverse((distance, k))) = queue.pop() {
        if distance != cost[k] {
            continue;
        }
        for dx in [-1isize, 0, 1] {
            for dz in [-1isize, 0, 1] {
                if dx == 0 && dz == 0 {
                    continue;
                }
                let diagonal = dx != 0 && dz != 0;
                let row = dz * W as isize;
                let next = (k as isize + dx + row) as usize;
                let score = distance + if diagonal { 141 } else { 100 };
                if grid[next]
                    || score >= cost[next]
                    || diagonal
                        && (grid[(k as isize + dx) as usize] || grid[(k as isize + row) as usize])
                {
                    continue;
                }
                cost[next] = score;
                prev[next] = k;
                queue.push(Reverse((score, next)));
            }
        }
    }
    (prev, cost)
}
pub fn inspect(p: &Project, id: &str, draw: bool) -> Result<Value> {
    let floor = p.objects.get(id).ok_or("Unknown floor")?;
    inspect_near(p, id, draw, &neighbors(p, floor)?)
}
fn inspect_near(p: &Project, id: &str, draw: bool, nearby: &[&Object]) -> Result<Value> {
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
    let ground = id.ends_with("-0");
    let mut grid = vec![false; W * W];
    // Stay within the common interior of every loft profile. Reserve the stair opening.
    for (k, blocked) in grid.iter_mut().enumerate() {
        let [x, z] = point(k);
        *blocked = x.hypot(z) < 1.82
            || x.abs() > 3.6
            || (z.abs() > 2.65 && !(ground && z > 0. && z < 5.51 && x.abs() < 0.55));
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
            || b.p[1] + b.s[1] / 2. <= 0.365
            || b.shape.starts_with("deck")
        {
            continue;
        }
        if draw {
            boxes.push(json!([b.p[0], b.p[2], b.s[0], b.s[2], b.r[1], b.color]))
        }
        if b.p[0].hypot(b.p[2]) - b.s[0].hypot(b.s[2]) / 2. > 5.9 {
            continue;
        }
        mark(&mut grid, b.p[0], b.p[2], b.s[0], b.s[2], b.r[1], 0.35);
    }
    let mut props = vec![];
    for o in nearby {
        if o.id == id || o.id == core_id {
            continue;
        }
        let mut affects = false;
        for b in builder::parts(o)? {
            let center = world_center(o, b);
            let rel = rotate_y(
                std::array::from_fn(|i| (center[i] - floor.position[i]) / floor.scale),
                -floor.yaw,
            );
            let mut size = b.s.map(|x| x * o.scale / floor.scale);
            let mut yaw = o.yaw - floor.yaw + b.r[1];
            if b.r[0].abs() > 0.001 || b.r[2].abs() > 0.001 {
                let mut envelope = [0.; 3];
                for axis in 0..3 {
                    let mut v = [0.; 3];
                    v[axis] = size[axis];
                    let projected = rotate_y(rotate_part(v, b.r), o.yaw - floor.yaw);
                    for i in 0..3 {
                        envelope[i] += projected[i].abs()
                    }
                }
                size = envelope;
                yaw = 0.;
            }
            if rel[1] - size[1] / 2. >= 2.24 || rel[1] + size[1] / 2. <= 0.341 {
                continue;
            }
            if mark(&mut grid, rel[0], rel[2], size[0], size[2], yaw, 0.35) {
                affects = true;
                if draw && boxes.len() < 512 {
                    boxes.push(json!([rel[0], rel[2], size[0], size[2], yaw, "#c24d32"]))
                }
            }
        }
        if affects && props.len() < 16 {
            props.push(&o.id)
        }
    }
    let (prev, cost) = paths(&grid, start);
    let mut rooms = vec![];
    for (i, x) in [-3.3, 3.3].into_iter().enumerate() {
        let mut k = cell(x, 0.);
        let ok = prev[k] != usize::MAX;
        let mut path = vec![];
        let distance = cost[k];
        while ok && k != start {
            if draw {
                path.push(point(k))
            }
            k = prev[k];
        }
        if draw && ok {
            path.push(point(start))
        }
        let mut room = json!({"side":(["west","east"][i]),"use":names[i],"reachable":ok,"meters":if ok{Some(distance as f32*0.001*floor.scale)}else{None}});
        if draw {
            room["path"] = json!(path)
        }
        // Integrate the faceted inner envelope from the room face of the partition.
        let k = deck.shape.as_bytes()[5] - b'0';
        let mut area = 0.;
        for j in 0..4 {
            let [a, b] = loft::point(j, k);
            let [c, d] = loft::point(j + 1, k);
            let left = a.max(2.77 / 6.08);
            if c > left {
                let upper = b + (d - b) * (left - a) / (c - a);
                area += (c - left) * (upper + d) * 6.08 * 4.18;
            }
        }
        area *= floor.scale * floor.scale;
        room["area_m2"] = json!(area);
        room["area_ft2"] = json!(area * 10.76391);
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
    out["nearby_obstacles"] = json!(props);
    out["landing_open"] = json!(!grid[start]);
    if ground {
        let mut k = cell(0., 5.5);
        let mut path = vec![];
        if prev[k] != usize::MAX {
            while k != start {
                path.push(point(k));
                k = prev[k]
            }
            out["exit_m"] = json!(cost[cell(0., 5.5)] as f32 * 0.001 * floor.scale);
            if draw {
                path.push(point(start));
                out["exit_path"] = json!(path);
            }
        }
    }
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

// Structural graph check for generated stair modules, not a physics simulation.
fn flight(p: &Project, id: &str, upper: &Object) -> Result<bool> {
    let Some(core) = p.objects.get(&format!("{id}-core")) else {
        return Ok(false);
    };
    let parts = builder::parts(core)?;
    let mut top = core.position;
    top[1] += loft::H * core.scale;
    if parts.len() != 19
        || upper.scale != core.scale
        || top
            .iter()
            .zip(upper.position)
            .any(|(a, b)| (a - b).abs() > 0.002)
    {
        return Ok(false);
    }
    if parts[1..].iter().enumerate().any(|(j, t)| {
        let angle = (j + 1) as f32 * 20.;
        let expected = rotate_y([0., 0.29 + loft::H * (j + 1) as f32 / 18., 0.8], angle);
        let direction = rotate_part([0., 0., 1.], t.r);
        let tangent = rotate_y([0., 0., 1.], angle);
        t.shape != "box"
            || t.s != [0.54, 0.1, 1.36]
            || t.p.iter().zip(expected).any(|(a, b)| (a - b).abs() > 0.002)
            || direction
                .iter()
                .zip(tangent)
                .any(|(a, b)| (a - b).abs() > 0.002)
    }) {
        return Ok(false);
    }
    let Some(upper_core) = p.objects.get(&format!("{}-core", upper.id)) else {
        return Ok(false);
    };
    Ok((upper_core.yaw - core.yaw).to_radians().cos() > 0.99999)
}
pub fn routes(p: &Project, base: &str) -> Result<Value> {
    if !valid_id(base) {
        return Err("Use tower ID such as study-0".into());
    }
    let ground = p.objects.get(&format!("{base}-0")).ok_or("Unknown tower")?;
    let nearby = neighbors(p, ground)?;
    let mut samples = 0;
    let mut obstruction = None;
    let mut floors = vec![];
    let mut connected = true;
    let mut first_break = None;
    let mut reachable = 0;
    for level in 0..16 {
        let id = format!("{base}-{level}");
        let Some(o) = p.objects.get(&id) else {
            if p.objects.contains_key(&format!("{base}-{}", level + 1)) {
                return Err(format!("Missing floor {id}"));
            }
            break;
        };
        let Some(def) = p.models.get(&o.prefab) else {
            return Err("Expected a loft model".into());
        };
        if !def.nodes.iter().any(|n| n.name() == "west-lintel") {
            break;
        }
        let local = inspect_near(p, &id, false, &nearby);
        let landing = local.as_ref().is_ok_and(|v| v["landing_open"] == true);
        let link = if level == 0 {
            local.as_ref().is_ok_and(|v| v["exit_m"].is_number())
        } else {
            let lower = format!("{base}-{}", level - 1);
            if !flight(p, &lower, o)? {
                false
            } else if connected {
                let report = traverse::check(&p.objects[&format!("{lower}-core")], &nearby)?;
                samples += report.samples;
                obstruction = report.reason;
                obstruction.is_none()
            } else {
                false
            }
        };
        if connected && (!landing || !link) {
            first_break = Some(if !landing {
                format!("{id} landing")
            } else if level == 0 {
                format!("{id} entrance")
            } else {
                format!("{base}-{}-core", level - 1)
            });
            connected = false;
        }
        let access = [0, 1].map(|i: usize| {
            connected
                && local
                    .as_ref()
                    .is_ok_and(|v| v["rooms"][i]["reachable"] == true)
        });
        reachable += access.iter().filter(|v| **v).count();
        floors.push(access);
    }
    if floors.is_empty() {
        return Err("Use a fitted loft tower ID with a stair core".into());
    }
    Ok(
        json!({"tower":base,"samples":samples,"obstruction":obstruction,"revision":p.revision,"rooms":floors.len()*2,"reachable":reachable,"first_break":first_break,"west_east_by_floor":floors}),
    )
}

#[test]
fn diagonal_requires_both_neighbors() {
    let mut grid = vec![true; W * W];
    let start = cell(0., 0.);
    let end = start + W + 1;
    grid[start] = false;
    grid[end] = false;
    assert_eq!(paths(&grid, start).1[end], u32::MAX);
    grid[start + 1] = false;
    assert_eq!(paths(&grid, start).1[end], 200);
    grid[start + W] = false;
    assert_eq!(paths(&grid, start).1[end], 141);
    grid[start + 1] = true;
    assert_eq!(paths(&grid, start).1[end], 200);
}
