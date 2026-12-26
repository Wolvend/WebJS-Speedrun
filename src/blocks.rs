//! Meter-based building bays and local-face assembly.
use super::*;
const CODES: [(char, &str); 8] = [
    ('E', "entry"),
    ('S', "store"),
    ('W', "window"),
    ('B', "balcony"),
    ('G', "glass"),
    ('L', "louver"),
    ('T', "terrace"),
    ('R', "roof"),
];
pub fn habitable(id: &str) -> bool {
    matches!(
        id,
        "bay-window" | "bay-balcony" | "bay-entry" | "bay-glass" | "bay-store" | "bay-louver"
    )
}
pub fn models() -> Vec<Prefab> {
    CODES
        .iter()
        .map(|&(code, name)| {
            let mut parts = Vec::new();
            let mut slab = |p, s, c: &str| {
                parts.push(Part {
                    shape: "box".into(),
                    p,
                    s,
                    r: [0.; 3],
                    color: c.into(),
                })
            };
            let (wall, trim, metal, glass) = ("#bc9474", "#e2d7bd", "#363e44", "#426273");
            // Full-footprint floor plate establishes the mating dimensions.
            slab([0., 0.09, 0.], [4., 0.18, 4.], trim);
            if matches!(code, 'R' | 'T') {
                let h = if code == 'R' { 0.27 } else { 0.98 };
                for sign in [-1., 1.] {
                    slab([0., 0.18 + h / 2., sign * 1.92], [4., h, 0.16], metal);
                    slab([sign * 1.92, 0.18 + h / 2., 0.], [0.16, h, 3.68], metal);
                }
                if code == 'T' {
                    slab([-0.84, 0.42, -0.7], [1.7, 0.48, 0.64], wall);
                    slab([-0.84, 0.82, -0.7], [1.59, 0.44, 0.56], "#637453");
                    slab([0.98, 0.4, 0.74], [1.38, 0.44, 0.54], "#886043");
                }
            } else {
                let facade = if code == 'B' { 0.96 } else { 1.78 };
                let skin = if code == 'G' { glass } else { wall };
                slab([0., 1.63, (facade - 2.) / 2.], [4., 2.9, facade + 2.], skin);
                slab([0., 3.14, 0.], [4., 0.12, 4.], trim);
                for side in [-1., 1.] {
                    slab([side * 1.9, 1.63, facade + 0.08], [0.2, 2.9, 0.16], trim);
                }
                match code {
                    'E' => {
                        slab([0., 1.35, 1.81], [2.46, 2.34, 0.08], metal);
                        for x in [-0.56, 0.56] {
                            slab([x, 1.43, 1.86], [1.04, 2., 0.04], glass);
                            slab([x * 0.19, 1.22, 1.91], [0.05, 0.48, 0.06], trim);
                        }
                        slab([0., 2.63, 1.89], [3., 0.14, 0.22], metal);
                    }
                    'L' => {
                        slab([0., 1.65, 1.81], [3.45, 2.32, 0.08], metal);
                        for j in 0..7 {
                            slab(
                                [0., 0.69 + j as f32 * 0.315, 1.9],
                                [3.48, 0.14, 0.18],
                                "#777d79",
                            )
                        }
                    }
                    _ => {
                        let low = if code == 'W' { 0.94 } else { 0.2 };
                        slab(
                            [0., (2.72 + low) / 2., facade + 0.04],
                            [3.56, 2.72 - low, 0.08],
                            glass,
                        );
                        for x in [-0.88, 0., 0.88] {
                            slab(
                                [x, (2.72 + low) / 2., facade + 0.1],
                                [0.055, 2.72 - low, 0.06],
                                metal,
                            )
                        }
                        slab([0., low, facade + 0.088], [3.6, 0.09, 0.17], trim);
                        if code == 'S' {
                            slab([0., 2.81, 1.894], [3.62, 0.36, 0.21], "#a14b35")
                        }
                        if code == 'B' {
                            slab([0., 0.67, 1.9], [3.84, 0.93, 0.08], "#6a878b");
                            slab([0., 1.16, 1.9], [4., 0.08, 0.14], metal);
                            for x in [-1.94, 1.94] {
                                slab([x, 0.66, 1.49], [0.12, 0.96, 1.02], trim)
                            }
                        }
                        if code == 'G' {
                            for side in [-1., 1.] {
                                for z in [-1., 0., 1.] {
                                    slab([side * 1.97, 1.63, z], [0.06, 2.9, 0.07], metal)
                                }
                            }
                        }
                    }
                }
            }
            Prefab {
                id: format!("bay-{name}"),
                name: format!("Modular {name} bay"),
                category: "Modular".into(),
                parts,
            }
        })
        .collect()
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Build {
    id: String,
    target: Option<String>,
    position: Option<V>,
    yaw: Option<f32>,
    face: Option<Face>,
    piece: Option<String>,
    plan: Option<String>,
    #[serde(default)]
    stairs: bool,
    count: Option<usize>,
    turn: Option<u8>,
    room: Option<interiors::Room>,
    #[serde(default)]
    seed: u32,
    #[serde(default)]
    gap: f32,
}
fn local_bounds(o: &Object, yaw: f32) -> Result<(V, V)> {
    let mut local = o.clone();
    local.position = [0.; 3];
    local.yaw -= yaw;
    bounds(&local)
}
fn attach(
    o: &mut Object,
    anchor: &Object,
    axis: usize,
    positive: bool,
    gap: f32,
    yaw: f32,
) -> Result<()> {
    let (lo, hi) = local_bounds(anchor, yaw)?;
    let (a, b) = local_bounds(o, yaw)?;
    let offset = rotate_y(
        std::array::from_fn(|i| {
            if i == axis {
                if positive {
                    hi[i] + gap - a[i]
                } else {
                    lo[i] - gap - b[i]
                }
            } else if i == 1 {
                lo[i] - a[i]
            } else {
                (lo[i] + hi[i] - a[i] - b[i]) * 0.5
            }
        }),
        yaw,
    );
    o.position = std::array::from_fn(|i| anchor.position[i] + offset[i]);
    Ok(())
}
fn cell(pos: V) -> [i64; 3] {
    pos.map(|v| (v as f64 * 1000.).round() as i64)
}
pub fn build(p: &mut Project, b: Build) -> Result<()> {
    if !valid_id(&b.id) || !range(b.gap, 0., 100.) || b.turn.unwrap_or(0) > 3 {
        return Err("Check block ID, gap or quarter turns".into());
    }
    let anchor = b
        .target
        .as_ref()
        .map(|id| p.objects.get(id).cloned().ok_or("Select a starting object"))
        .transpose()?;
    if anchor.as_ref().is_some_and(|o| !o.heights.is_empty()) {
        return Err("Choose a solid piece".into());
    }
    if anchor.is_some() && (b.position.is_some() || b.yaw.is_some()) {
        return Err("Choose a target or an absolute origin".into());
    }
    let yaw = anchor.as_ref().map_or(b.yaw.unwrap_or(0.), |a| a.yaw);
    let turn = 90. * f32::from(b.turn.unwrap_or(0));
    let origin = b.position.unwrap_or_default();
    let (axis, positive) = b.face.unwrap_or(Face::Right).axis();
    if b.stairs && (b.plan.is_none() || matches!(b.room, Some(interiors::Room::Exterior))) {
        return Err("Stairs require a fitted building plan".into());
    }
    let modular = |o: &Object| o.prefab.starts_with("bay-") || o.prefab.starts_with("core-");
    let mut occupied: BTreeSet<_> = p
        .objects
        .values()
        .filter(|o| modular(o))
        .map(|o| cell(o.position))
        .collect();
    let mut add = |mut o: Object| -> Result<()> {
        if !valid_id(&o.id) {
            return Err("Use a shorter block prefix".into());
        }
        if modular(&o) && !occupied.insert(cell(o.position)) {
            return Err("That bay position is occupied".into());
        }
        if habitable(&o.prefab) && (b.room.is_some() || o.variant.is_none()) {
            interiors::assign(&mut o, b.room.unwrap_or_default(), b.seed)?;
        }
        insert(&mut p.objects, o)
    };
    if let Some(plan) = b.plan {
        if b.piece.is_some()
            || b.count.is_some()
            || anchor.is_some()
            || b.face.is_some()
            || turn != 0.
            || b.gap != 0.
            || plan.len() > 1056
        {
            return Err("Use a standalone plan with position and yaw".into());
        }
        let rows = plan.split('/').collect::<Vec<_>>();
        let width = rows[0].len();
        if !(1..=32).contains(&width) || rows.len() > 32 {
            return Err("Use a plan up to 32 by 32".into());
        }
        let stories =
            rows.len() - usize::from(rows.last().is_some_and(|r| r.ends_with(['R', 'T'])));
        if b.stairs && stories < 2 {
            return Err("Use at least two occupied floors for stairs".into());
        }
        for (floor, row) in rows.iter().enumerate() {
            if b.stairs && floor < stories {
                let core = if floor == 0 {
                    "core-base"
                } else if floor + 1 == stories {
                    "core-landing"
                } else {
                    "core-flight"
                };
                let delta = rotate_y([width as f32 * 4., floor as f32 * 3.2, 0.], yaw);
                let mut o = Object::new(
                    &format!("{}-stair-{floor}", b.id),
                    core,
                    std::array::from_fn(|i| origin[i] + delta[i]),
                );
                o.yaw = yaw;
                add(o)?;
            }
            if row.len() != width {
                return Err("Keep each floor the same width".into());
            }
            for (col, code) in row.chars().enumerate() {
                let (_, name) = CODES
                    .iter()
                    .find(|c| c.0 == code)
                    .ok_or("Use E S W B G L T R and / between floors")?;
                if matches!(code, 'R' | 'T') && floor + 1 != rows.len() {
                    return Err("Roof and terrace belong on the last floor".into());
                }
                let delta = rotate_y([col as f32 * 4., floor as f32 * 3.2, 0.], yaw);
                let mut o = Object::new(
                    &format!("{}-{floor}-{col}", b.id),
                    &format!("bay-{name}"),
                    std::array::from_fn(|i| origin[i] + delta[i]),
                );
                o.yaw = yaw;
                add(o)?;
            }
        }
    } else {
        let n = b.count.unwrap_or(1);
        if !(1..=256).contains(&n) {
            return Err("Build 1..256 pieces".into());
        }
        let mut prev = anchor.as_ref();
        let mut last;
        for i in 0..n {
            let id = if n == 1 {
                b.id.clone()
            } else {
                format!("{}-{i}", b.id)
            };
            let mut o = if let Some(piece) = &b.piece {
                if piece == "terrain-patch" {
                    return Err("Choose a solid piece".into());
                }
                let mut obj = Object::new(&id, piece, origin);
                obj.scale = anchor.as_ref().map_or(1., |a| a.scale);
                if let Some(def) = p.models.get(piece) {
                    obj.resolved = Some(std::sync::Arc::new(builder::resolve(
                        def,
                        &Default::default(),
                        4,
                    )?))
                }
                obj
            } else {
                anchor.clone().ok_or("Choose a piece or a target to copy")?
            };
            o.id = id;
            o.yaw = yaw + turn;
            if let Some(a) = prev {
                attach(&mut o, a, axis, positive, b.gap, yaw)?
            }
            add(o.clone())?;
            last = o;
            prev = Some(&last);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rotated_rows_and_stack() {
        let mut p = Project::empty();
        let mut o = Object::new("base", "bay-entry", [5., 1., 6.]);
        o.scale = 1.5;
        o.yaw = 37.;
        insert(&mut p.objects, o).unwrap();
        let command = |v| serde_json::from_value::<Build>(v).unwrap();
        build(&mut p,command(json!({"target":"base","id":"row","count":3,"piece":"bay-window","gap":0.25,"turn":1}))).unwrap();
        let last = &p.objects["row-2"];
        let delta = rotate_y([18.75, 0., 0.], 37.);
        for i in 0..3 {
            assert!((last.position[i] - [5., 1., 6.][i] - delta[i]).abs() < 0.0001);
        }
        assert_eq!(last.yaw, 127.);
        build(
            &mut p,
            command(json!({"target":"base","id":"upper","face":"top","count":2})),
        )
        .unwrap();
        assert!((p.objects["upper-1"].position[1] - 10.6).abs() < 0.0001);
        assert!(
            build(
                &mut p,
                command(json!({"target":"base","id":"occupied","face":"top"}))
            )
            .is_err()
        );
    }
    #[test]
    fn fits_stay_in_bays() {
        for model in models().into_iter().filter(|m| habitable(&m.id)) {
            let mut o = Object::new("unit", &model.id, [0.; 3]);
            let reference = bounds(&o).unwrap();
            for i in 0..24 {
                o.variant = Some(i);
                assert_eq!(bounds(&o).unwrap(), reference, "{} variant {i}", model.id);
                assert!(builder::parts(&o).unwrap().len() <= 56);
            }
        }
    }
    #[test]
    fn plan_edit_is_atomic() {
        let path = std::env::temp_dir().join(format!(
            "blocks-{}-{}.json",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let mut s = State::open(path.clone(), true).unwrap();
        let edit = |r: u64, ops: Value| {
            serde_json::from_value(json!({"base_revision":r,"ops":ops})).unwrap()
        };
        let plan = json!({"op":"build","id":"house","plan":"SES/WBW/RTR","yaw":90,"seed":24});
        assert!(
            s.edit(edit(
                0,
                json!([plan,{"op":"build","id":"bad","target":"house-0-0","face":"right"}])
            ))
            .is_err()
        );
        assert!(s.project.objects.is_empty());
        s.edit(edit(0, json!([plan]))).unwrap();
        let original = s.project.objects.clone();
        assert_eq!(original.len(), 9);
        s.edit(edit(
            1,
            json!([{"op":"furnish","id":"house-0-0","room":"office"}]),
        ))
        .unwrap();
        assert_ne!(original["house-0-0"], s.project.objects["house-0-0"]);
        assert_eq!(original["house-0-1"], s.project.objects["house-0-1"]);
        assert_eq!(
            State::open(path.clone(), true).unwrap().project.objects,
            s.project.objects
        );
        s.history(AtRevision { base_revision: 2 }, -1).unwrap();
        assert_eq!(s.project.objects, original);
        fs::remove_file(path).unwrap();
    }
}
