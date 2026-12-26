//! Compact mixed-use sections. One bay schedule drives preview and construction.
use super::*;
#[path = "bend.rs"]
mod bend;
#[path = "domestic.rs"]
mod domestic;
#[path = "elevation.rs"]
pub mod elevation;
#[path = "hall.rs"]
mod hall;
fn reverse_room(role: &str) -> &str {
    match role {
        "private" => "lounge",
        "lounge" => "private",
        _ => role,
    }
}
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Scheme {
    id: String,
    kind: String,
    floors: usize,
    #[serde(default)]
    spiral: bool,
    suites: Option<bool>,
    #[serde(default)]
    bend: f32,
    corner: Option<usize>,
    sides: Option<u8>,
    prop_density: Option<f32>,
    hall_density: Option<f32>,
    balconies: Option<f32>,
    window: Option<String>,
    #[serde(default)]
    finish: elevation::Finish,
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
fn spiral(p: &mut Project, key: &str, base: bool, top: bool) -> Result<()> {
    if p.models.contains_key(key) {
        return Err("Choose a fresh spiral name".into());
    }
    let mut nodes = vec![];
    let steel = "#354856";
    let brass = "#e4a555";
    let stone = "#ded2ba";
    let mut add = |shape: &str, pos, size, r, c: &str| {
        nodes.push(builder::Node::free(
            format!("p{}", nodes.len()),
            shape.into(),
            size,
            pos,
            r,
            c.into(),
            0,
        ))
    };
    // The landing runs along the west edge of the enclosure.
    if base {
        add("box", [0., 0.09, 0.], [4., 0.18, 4.], [0.; 3], stone)
    } else {
        add("box", [-1.55, 0.09, 0.], [0.90, 0.18, 4.], [0.; 3], stone)
    }
    for s in [-1., 1.] {
        add(
            "pane",
            [0., 1.6, s * 1.94],
            [3.62, 3.2, 0.075],
            [0.; 3],
            "#598093",
        );
        for x in [-1.9, 1.9] {
            add("box", [x, 1.6, s * 1.94], [0.2, 3.2, 0.16], [0.; 3], steel);
        }
        for x in [-0.9, 0., 0.9] {
            add(
                "box",
                [x, 1.6, s * 1.99],
                [0.075, 3.2, 0.13],
                [0.; 3],
                steel,
            );
        }
        add(
            "box",
            [0., 0.13, s * 1.99],
            [4., 0.26, 0.18],
            [0.; 3],
            stone,
        );
        add(
            "box",
            [-1.94, 1.6, s * 1.28],
            [0.12, 3.2, 1.2],
            [0.; 3],
            steel,
        );
        if !base {
            add(
                "box",
                [-1.13, 1.18, s * 1.25],
                [0.065, 0.065, 1.22],
                [0.; 3],
                brass,
            );
            for d in [0.67, 1.76] {
                add(
                    "box",
                    [-1.13, 0.68, s * d],
                    [0.05, 1., 0.05],
                    [0.; 3],
                    steel,
                )
            }
        }
    }
    add(
        "pane",
        [1.94, 1.6, 0.],
        [0.12, 3.2, 3.76],
        [0.; 3],
        "#88aacc",
    );
    add(
        "cylinder",
        [0.34, 1.6, 0.],
        [0.31, 3.2, 0.31],
        [0.; 3],
        steel,
    );
    if top {
        add("box", [0., 3.14, 0.], [4., 0.12, 4.], [0.; 3], stone)
    } else {
        if base {
            add(
                "tread",
                [-0.47, 0.125, 0.],
                [0.514, 0.11, 1.32],
                [0., -90., 0.],
                stone,
            )
        }
        for i in 1..=18 {
            let a = -90. + i as f32 * 20.;
            let y = 0.18 + i as f32 * 3.2 / 18.;
            let radial = |angle: f32, r: f32, h: f32| {
                let [x, _, z] = rotate_y([0., 0., r], angle);
                [0.34 + x, h, z]
            };
            add(
                "tread",
                radial(a, 0.81, y - 0.055),
                [0.514, 0.11, 1.32],
                [0., a, 0.],
                if i % 2 == 0 { "#a5653d" } else { "#b8794d" },
            );
            if i < 18 {
                add(
                    "cylinder",
                    radial(a, 1.42, y + 0.47),
                    [0.04, 0.96, 0.04],
                    [0.; 3],
                    steel,
                );
                if i < 17 {
                    let run = 2. * 1.42 * (10f32.to_radians()).sin();
                    let rise = 3.2 / 18.;
                    add(
                        "box",
                        radial(
                            a + 10.,
                            1.42 * (10f32.to_radians()).cos(),
                            y + 0.95 + rise / 2.,
                        ),
                        [run.hypot(rise) + 0.018, 0.065, 0.065],
                        [0., a + 10., (rise / run).atan().to_degrees()],
                        brass,
                    );
                }
            }
        }
    }
    builder::define(p, key.into(), builder::Definition { version: 1, nodes })
}

fn module(
    p: &mut Project,
    key: &str,
    role: &str,
    width: f32,
    depth: f32,
    face: elevation::Face,
    cut: bend::Cut,
    (double, density, lobby, props): (bool, f32, bool, f32),
) -> Result<()> {
    if p.models.contains_key(key) {
        return Err("Choose a fresh building name".into());
    }
    let mut nodes = vec![];
    let wall = "#d9cfbb";
    let wood = if width > 5. {
        "#855d49"
    } else if width > 4.4 {
        "#b58e67"
    } else {
        "#665749"
    };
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
    let is_hall = role == "hall";
    let d = if is_hall { 2.4 } else { depth };
    let mid = if is_hall { 0. } else { 1.2 + d / 2. };
    cut.slab(width, mid, d, 0.09, 0.18, wall, &mut add);
    cut.slab(width, mid, d, 3.14, 0.12, wall, &mut add);
    let mut turns = vec![];
    if is_hall {
        if !double {
            let mut add = |shape: &str, mut pos: V, size: V, color: &str| {
                pos[0] += cut.offset(-1.14);
                add(shape, pos, size, color)
            };
            let width = cut.span(width, -1.14);
            add("box", [0., 0.89, -1.14], [width, 1.42, 0.12], wall);
            add("box", [0., 2.87, -1.14], [width, 0.42, 0.12], wall);
            add(
                "pane",
                [0., 2.13, -1.14],
                [width - 0.34, 1.06, 0.05],
                "#789dab",
            );
            for sign in [-1., 1.] {
                add(
                    "box",
                    [sign * (width / 2. - 0.085), 2.13, -1.14],
                    [0.17, 1.06, 0.12],
                    wood,
                );
                add(
                    "box",
                    [sign * width / 6., 2.13, -1.14],
                    [0.06, 1.06, 0.12],
                    steel,
                );
            }
            add("box", [0., 1.61, -1.2], [width, 0.09, 0.34], steel);
            add("box", [0., 1.12, -1.03], [width, 0.07, 0.08], wood);
            add("box", [0., 0.26, -1.06], [width, 0.16, 0.04], steel);
        }
        hall::props(
            face.seed,
            density,
            width,
            face.end,
            lobby,
            &mut |shape, mut pos, size, color| {
                pos[0] += cut.offset(1.2);
                add(shape, pos, size, color)
            },
        );
        cut.slab(width, 0., 1.36, 0.19, 0.02, accent, &mut add);
        add("box", [0., 3.05, 0.], [1.6, 0.06, 0.28], "#ffc478");
    } else {
        let private = role == "private";
        let lounge = role == "lounge";
        let rear = -depth / 2.;
        for s in [-1., 1.] {
            let x = (width / 2. - 0.06) * s;
            let slope = s * if s < 0. { cut.left } else { cut.right };
            let mut side = |_: &str, mut pos: V, mut size: V, color: &str| {
                pos[0] += slope * (mid + pos[2]);
                size[2] *= slope.hypot(1.);
                turns.push((pos, size, slope.atan().to_degrees(), color.to_string()));
            };
            if (lounge && s > 0.) || (private && s < 0.) {
                // Both bays measure the shared opening from the hallway, even when depths differ.
                side("box", [x, 1.63, rear + 0.54], [0.12, 2.9, 1.08], wall);
                side("box", [x, 1.63, 1.08], [0.12, 2.9, depth - 2.16], wall);
                side("box", [x, 2.79, rear + 1.62], [0.12, 0.58, 1.08], wood);
            } else {
                side("box", [x, 1.63, 0.], [0.12, 2.9, depth], wall);
            }
            let width = cut.span(width, 1.2);
            let mut add = |shape: &str, mut pos: V, size: V, color: &str| {
                pos[0] += cut.offset(1.2);
                add(shape, pos, size, color)
            };
            if !private {
                add(
                    "box",
                    [(width / 4. + 0.23) * s, 1.63, -(depth / 2. - 0.06)],
                    [width / 2. - 0.70, 2.9, 0.12],
                    wall,
                );
                add(
                    "box",
                    [0.61 * s, 1.34, -(depth / 2. - 0.06)],
                    [0.07, 2.32, 0.16],
                    wood,
                );
            }
        }
        {
            let width = cut.span(width, 1.2);
            let mut add = |shape: &str, mut pos: V, size: V, color: &str| {
                pos[0] += cut.offset(1.2);
                add(shape, pos, size, color)
            };
            if private {
                add(
                    "box",
                    [0., 1.63, rear + 0.06],
                    [width - 0.24, 2.9, 0.12],
                    wall,
                )
            } else {
                add(
                    "box",
                    [0., 2.79, -(depth / 2. - 0.06)],
                    [1.16, 0.58, 0.12],
                    wood,
                );
            }
        }
        face.build(
            role,
            cut.span(width, 1.2 + depth),
            depth,
            &mut |shape, mut pos, size, color| {
                pos[0] += cut.offset(1.2 + depth);
                add(shape, pos, size, color)
            },
        );
        let width = cut.span(width, 1.2).min(cut.span(width, 1.2 + depth));
        let mut add = |shape: &str, mut pos: V, size: V, color: &str| {
            pos[0] += cut.offset(if cut.left + cut.right < 0. {
                1.2 + depth
            } else {
                1.2
            });
            add(shape, pos, size, color)
        };
        add("box", [0., 3.04, 0.], [1.15, 0.08, 0.24], "#ffc478");
        let dx = (width - 4.) / 2.;
        if private || lounge {
            domestic::outfit(private, width, depth, face.seed, props, wood, &mut add);
        }
        if (private || lounge) && props >= 0.65 && cut.left == 0. && cut.right == 0. {
            let z = depth / 2. - 0.29;
            add("box", [0., 2.91, z], [width - 0.28, 0.05, 0.055], steel);
            for side in [-1., 1.] {
                for j in 0..3 {
                    add(
                        "woven",
                        [
                            side * (width / 2. - 0.19 - 0.092 * j as f32),
                            1.64,
                            z - 0.036 * (j % 2) as f32,
                        ],
                        [0.098, 2.50, 0.068],
                        if j == 1 { "#bca78d" } else { "#ddcfb6" },
                    );
                }
            }
        }
        if lounge {
            // A short galley, away from the route between entrance and bedroom.
            let left = -width / 2. + 0.13;
            add(
                "box",
                [left + 0.32, 0.60, rear + 1.44],
                [0.64, 0.84, 2.56],
                wood,
            );
            add(
                "box",
                [left + 0.34, 1.06, rear + 1.44],
                [0.68, 0.08, 2.58],
                wall,
            );
            for j in 0..4 {
                add(
                    "box",
                    [left + 0.655, 0.61, rear + 0.48 + j as f32 * 0.64],
                    [0.03, 0.76, 0.61],
                    accent,
                );
                add(
                    "box",
                    [left + 0.18, 2.16, rear + 0.48 + j as f32 * 0.64],
                    [0.36, 0.74, 0.62],
                    wood,
                );
            }
            add(
                "box",
                [left + 0.33, 1.115, rear + 0.66],
                [0.43, 0.03, 0.62],
                steel,
            );
            add(
                "cylinder",
                [left + 0.13, 1.24, rear + 0.66],
                [0.04, 0.28, 0.04],
                steel,
            );
            add(
                "box",
                [left + 0.24, 1.37, rear + 0.66],
                [0.24, 0.04, 0.04],
                steel,
            );
            for z in [1.82, 2.28] {
                add(
                    "cylinder",
                    [left + 0.32, 1.12, rear + z],
                    [0.34, 0.04, 0.34],
                    steel,
                );
            }
            let tx = width / 2. - 1.04;
            add(
                "cylinder",
                [tx, 0.57, rear + 0.61],
                [0.18, 0.78, 0.18],
                steel,
            );
            add(
                "cylinder",
                [tx, 0.99, rear + 0.61],
                [0.86, 0.06, 0.86],
                wood,
            );
            domestic::tabletop(face.seed, props, &mut |shape, p, s, c| {
                add(shape, [tx + p[0], 1.02 + p[1], rear + 0.61 + p[2]], s, c)
            });
            if props >= 0.45 {
                for i in 0..if props >= 0.8 { 3 } else { 1 } {
                    let z = rear + 1.08 + i as f32 * 0.155;
                    let h = 0.14 + 0.035 * i as f32;
                    add(
                        "cylinder",
                        [left + 0.21, 1.1 + h / 2., z],
                        [0.12, h, 0.12],
                        ["#b56a41", "#d7bf83", "#517572"][i],
                    );
                    add(
                        "cylinder",
                        [left + 0.21, 1.11 + h, z],
                        [0.13, 0.02, 0.13],
                        wood,
                    );
                }
            }
            for s in [-1., 1.] {
                add(
                    "cushion",
                    [tx + s * 0.66, 0.42, rear + 0.61],
                    [0.36, 0.48, 0.4],
                    accent,
                )
            }
        }
        if private {
            // Enclosed bath with a recessed opening onto the private vestibule.
            let right = width / 2. - 0.12;
            let x = right - 2.10;
            add(
                "box",
                [x + 1.05, 0.2, rear + 1.25],
                [2.1, 0.04, 2.25],
                "#739395",
            );
            add("box", [x + 1.05, 1.63, rear + 2.38], [2.1, 2.9, 0.12], wall);
            for (offset, len) in [(0.44, 0.64), (2.06, 0.54)] {
                add("box", [x, 1.63, rear + offset], [0.11, 2.9, len], wall);
            }
            add("box", [x, 2.79, rear + 1.275], [0.11, 0.58, 1.03], wood);
            add(
                "box",
                [right - 0.49, 0.26, rear + 0.61],
                [0.96, 0.08, 0.96],
                wall,
            );
            add(
                "pane",
                [right - 0.49, 1.35, rear + 1.1],
                [0.96, 2.14, 0.04],
                "#86c6d9",
            );
            add(
                "box",
                [right - 0.18, 0.66, rear + 1.78],
                [0.34, 0.88, 0.54],
                wall,
            );
            add(
                "cylinder",
                [right - 0.51, 0.44, rear + 1.78],
                [0.62, 0.44, 0.43],
                "#fff8ee",
            );
            add(
                "box",
                [x + 0.51, 0.61, rear + 2.07],
                [0.77, 0.78, 0.47],
                wood,
            );
            add(
                "cylinder",
                [x + 0.51, 1.06, rear + 2.07],
                [0.55, 0.12, 0.38],
                wall,
            );
            add(
                "pane",
                [x + 0.51, 1.63, rear + 2.3],
                [0.7, 0.86, 0.02],
                "#aacccc",
            );
        }
        if private {
            let x = width / 2. - 0.45;
            let z = depth / 2. - 0.38;
            add("box", [x, 0.49, z], [0.56, 0.62, 0.5], wood);
            if props >= 0.35 {
                for j in 0..if props >= 0.75 { 3 } else { 1 } {
                    add(
                        "box",
                        [x - 0.15, 0.82 + j as f32 * 0.04, z + 0.04],
                        [0.17, 0.04, 0.24],
                        ["#754836", "#48717a", "#c2975d"][j],
                    );
                }
            }
            add("cylinder", [x, 1.01, z], [0.05, 0.42, 0.05], steel);
            add("cylinder", [x, 1.28, z], [0.33, 0.29, 0.33], "#ffc478");
            add(
                "woven",
                [0., 0.193, depth / 2. - 1.56],
                [2.97, 0.026, 2.36],
                accent,
            );
        }
        if lounge {
            let x = -width / 2. + 0.65;
            add(
                "cylinder",
                [x, 0.42, depth / 2. - 0.55],
                [0.44, 0.48, 0.44],
                wood,
            );
            add(
                "fronds",
                [x, 1.15, depth / 2. - 0.55],
                [0.92, 1.09, 0.82],
                "#478151",
            );
            add(
                "box",
                [-0.07, 0.737, depth / 2. - 1.64],
                [0.24, 0.05, 0.29],
                wood,
            );
            add(
                "cylinder",
                [0.14, 0.79, depth / 2. - 1.88],
                [0.13, 0.16, 0.13],
                wall,
            );
        }
        let shift = if private || lounge {
            depth / 2. - 1.99
        } else {
            0.
        };
        let mut add = |shape: &str, mut pos: V, size, c: &str| {
            pos[2] += shift;
            add(shape, pos, size, c)
        };
        match role {
            "bedroom" | "private" => {
                if !private && props > 0. {
                    let x = 1.52 + dx;
                    add("box", [x, 0.43, -0.68], [0.58, 0.5, 0.56], wood);
                    domestic::tabletop(1, props, &mut |shape, p, s, c| {
                        add(shape, [x + p[0], 0.68 + p[1], p[2] - 0.68], s, c)
                    });
                }
                add("box", [0.8 + dx, 0.39, 0.45], [2.05, 0.42, 1.48], wood);
                add("cushion", [0.8 + dx, 0.71, 0.45], [2.08, 0.24, 1.5], wall);
                add(
                    "cushion",
                    [0.52 + dx, 0.88, 0.45],
                    [1.51, 0.15, 1.5],
                    accent,
                );
                for z in [0.09, 0.81] {
                    add("cushion", [1.54 + dx, 0.94, z], [0.45, 0.22, 0.65], wall)
                }
                if private && props >= 0.65 {
                    domestic::closet(-1.53 - dx, 0.25, wood, &mut add)
                } else {
                    add(
                        "box",
                        [-1.53 - dx, 1.31, if private { 0.25 } else { -0.88 }],
                        [0.68, 2.26, 1.36],
                        wood,
                    );
                }
            }
            "living" | "lounge" => {
                if !lounge {
                    domestic::tabletop(face.seed, props, &mut |shape, p, s, c| {
                        add(shape, [p[0], 0.71 + p[1], 0.3 + p[2]], s, c)
                    });
                }
                add("woven", [0., 0.195, 0.16], [2.83, 0.03, 2.36], wood);
                add(
                    "cushion",
                    [1.32 + dx, 0.47, 0.22],
                    [0.95, 0.52, 2.38],
                    accent,
                );
                add("cushion", [1.7 + dx, 1., 0.22], [0.29, 0.74, 2.38], accent);
                for z in [-0.71, 1.15] {
                    add("cushion", [1.24 + dx, 0.93, z], [0.46, 0.42, 0.38], wall)
                }
                add(
                    "box",
                    [-1.83 - dx, 1.45, 0.22],
                    [0.08, 0.92, 1.65],
                    "#364e69",
                );
                add("box", [-1.65 - dx, 0.44, 0.22], [0.46, 0.52, 1.88], wood);
                add("cylinder", [0., 0.46, 0.3], [0.76, 0.5, 0.76], wood);
            }
            "office" | "lobby" => {
                domestic::tabletop(
                    if role == "office" { 2 } else { 1 },
                    props,
                    &mut |shape, p, s, c| {
                        add(shape, [1.34 + dx + p[0], 0.94 + p[1], -0.39 + p[2]], s, c)
                    },
                );
                add("box", [1.35 + dx, 0.56, 0.25], [0.86, 0.76, 1.87], wood);
                add("box", [1.52 + dx, 1.24, 0.25], [0.1, 0.6, 0.94], steel);
                add(
                    "cushion",
                    [0.72 + dx, 0.44, 0.25],
                    [0.48, 0.52, 0.48],
                    accent,
                );
                add(
                    "cylinder",
                    [-1.39 - dx, 0.44, 1.22],
                    [0.47, 0.52, 0.47],
                    wood,
                );
                add(
                    "fronds",
                    [-1.39 - dx, 1.27, 1.22],
                    [0.84, 1.2, 0.84],
                    accent,
                );
            }
            _ => {
                for side in [-1., 1.] {
                    add(
                        "box",
                        [(1.78 + dx) * side, 1.26, 0.],
                        [0.19, 2.16, 3.25],
                        steel,
                    );
                    if props > 0. {
                        let groups = 1 + (props * 3.) as usize;
                        for j in 0..groups {
                            let z = (j as f32 - (groups - 1) as f32 / 2.) * 0.66;
                            let height = 0.12 + 0.04 * ((face.seed as usize + j) % 4) as f32;
                            add(
                                "box",
                                [(1.53 + dx) * side, 1.88 + height / 2., z],
                                [0.35, height, 0.48],
                                if j % 2 == 0 { wood } else { accent },
                            );
                        }
                    }
                    for h in 0..4 {
                        let y = 0.42 + 0.48 * h as f32;
                        add("box", [(1.53 + dx) * side, y, 0.], [0.55, 0.08, 3.25], wood);
                        if h == 3 && props > 0. {
                            continue;
                        }
                        add(
                            if role == "shop" { "spines" } else { "box" },
                            [(1.52 + dx) * side, y + 0.19, 0.],
                            [0.42, 0.3, 2.96],
                            wall,
                        );
                    }
                }
            }
        }
    }
    for (pos, size, angle, color) in turns {
        nodes.push(builder::Node::free(
            format!("p{}", nodes.len()),
            "box".into(),
            size,
            pos,
            [0., angle, 0.],
            color,
            0,
        ))
    }
    // Step down whole accessory sets before sacrificing any structural part.
    if nodes.len() > 128 && props > 0. && matches!(role, "private" | "lounge") {
        let level = if props >= 0.75 {
            0.74
        } else if props >= 0.65 {
            0.64
        } else if props >= 0.4 {
            0.39
        } else {
            0.
        };
        return module(
            p,
            key,
            role,
            width,
            depth,
            face,
            cut,
            (double, density, lobby, level),
        );
    }
    builder::define(p, key.into(), builder::Definition { version: 1, nodes })
}

impl Scheme {
    fn paired(&self) -> bool {
        self.suites.unwrap_or(self.kind == "apartment")
    }
    fn residential(&self, f: usize) -> bool {
        self.paired() && ((self.kind == "apartment" && f >= 1) || (self.kind == "mixed" && f >= 2))
    }
    fn double(&self) -> bool {
        self.sides.map_or(
            self.kind == "hotel" || (self.kind == "apartment" && self.bays >= 6),
            |n| n == 2,
        )
    }
    fn schedule(&self) -> Result<Vec<Vec<&'static str>>> {
        if self
            .window
            .as_deref()
            .is_some_and(|v| v != "wildcard" && !elevation::WINDOWS.contains(&v))
        {
            return Err("Unknown window style".into());
        }
        if !matches!(self.sides, None | Some(1 | 2))
            || !range(self.prop_density.unwrap_or(0.55), 0., 1.)
            || !range(self.hall_density.unwrap_or(0.55), 0., 1.)
        {
            return Err("Use sides 1 or 2 and prop_density and hall_density in 0..1".into());
        }
        if !range(self.balconies.unwrap_or(0.), 0., 1.) {
            return Err("Use balconies in 0..1".into());
        }
        if !valid_id(&self.id)
            || !(2..=24).contains(&self.floors)
            || !(3..=16).contains(&self.bays)
            || !range(self.yaw, -36000., 36000.)
        {
            return Err("Use a short ID, 2..24 floors and 3..16 bays".into());
        }
        if self.paired()
            && (!matches!(self.kind.as_str(), "apartment" | "mixed")
                || (self.kind == "mixed" && self.floors < 3))
        {
            return Err("Suites need apartments or three or more mixed levels".into());
        }
        if !self.bend.is_finite()
            || self.corner.is_some_and(|c| c == 0 || c >= self.bays)
            || self.bend.abs()
                > if self.corner.is_some() {
                    35.
                } else {
                    15f32.min(150. / (self.bays - 1) as f32)
                }
        {
            return Err("Use bend up to 15 degrees per joint, 150 total, or corner=1..bays-1 and up to 35 degrees".into());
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
                        if self.residential(f) {
                            if c % 2 == 1 {
                                "private"
                            } else if c + 1 < self.bays {
                                "lounge"
                            } else {
                                "utility"
                            }
                        } else if self.paired()
                            && f == 0
                            && self.kind == "apartment"
                            && c != self.bays / 2
                        {
                            if c % 2 == 0 {
                                "office"
                            } else {
                                "utility"
                            }
                        } else if f == 0 && c == self.bays / 2 {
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
    // Stack the structure by column. The most demanding use sets its minimum span.
    fn dimensions(&self, rows: &[Vec<&str>]) -> Vec<[f32; 2]> {
        (0..self.bays)
            .map(|c| {
                let span = rows
                    .iter()
                    .map(|r| match r[c] {
                        "lobby" => 5.8f32,
                        "living" | "lounge" => 5.2,
                        "private" if self.double() => 5.2,
                        "private" => 4.4,
                        "shop" => 4.6,
                        "office" => 4.4,
                        _ => 4.,
                    })
                    .fold(4.0, f32::max);
                let v = loft::mix(self.seed ^ c as u32);
                [
                    span + 0.2 * (v % 3) as f32
                        + (self.cut(c).left + self.cut(c).right).abs() * 8.4,
                    if self.paired() {
                        5.8 + 0.4 * ((v >> 8) % 4) as f32
                    } else {
                        4. + 0.4 * ((v >> 8) % 5) as f32
                    },
                ]
            })
            .collect()
    }
    fn props_for(&self, taste: &rank::Taste, cut: bend::Cut, w: f32, d: f32) -> f32 {
        self.prop_density
            .unwrap_or_else(|| taste.density((cut.span(w, 1.2 + d / 2.) - 0.24) * (d - 0.24)))
    }
    pub fn preview(&self, taste: &rank::Taste) -> Result<Value> {
        let mut report = self.inspect()?;
        let dims = self.dimensions(&self.schedule()?);
        let levels = |rear: bool| {
            dims.iter()
                .enumerate()
                .map(|(i, &[w, d])| {
                    let cut = self.cut(i);
                    self.props_for(taste, if rear { cut.rear() } else { cut }, w, d)
                })
                .collect::<Vec<_>>()
        };
        report["front_props"] = json!(levels(false));
        report["rear_props"] = json!(self.double().then(|| levels(true)));
        report["prop_density"] = json!(self.prop_density);
        Ok(report)
    }
    pub fn inspect(&self) -> Result<Value> {
        let rooms = self.schedule()?;
        let dims = self.dimensions(&rooms);
        let rear = self.double().then(|| {
            rooms
                .iter()
                .map(|row| row.iter().map(|r| reverse_room(r)).collect::<Vec<_>>())
                .collect::<Vec<_>>()
        });
        let sides = 1 + self.double() as usize;
        let gross = 32.
            + dims
                .iter()
                .enumerate()
                .map(|(c, &[w, d])| {
                    if self.double() {
                        w * (2. * d + 2.4)
                    } else {
                        w * 2.4 + self.cut(c).span(w, 1.2 + d / 2.) * d
                    }
                })
                .sum::<f32>();
        let area = |sign: f32| {
            dims.iter()
                .enumerate()
                .map(|(c, &[w, d])| {
                    (self.cut(c).span(w, sign * (1.2 + d / 2.)) - 0.24) * (d - 0.24)
                })
                .collect::<Vec<_>>()
        };
        let clear = area(1.);
        let back = self.double().then(|| area(-1.));
        let mut units = vec![];
        let mut balcony_count = 0;
        let mut windows = BTreeMap::new();
        for (i, bank) in std::iter::once(&rooms).chain(rear.iter()).enumerate() {
            for (f, row) in bank.iter().enumerate() {
                for (c, role) in row.iter().enumerate() {
                    if *role == "lounge" {
                        let clear = if i == 0 {
                            &clear
                        } else {
                            back.as_ref().unwrap()
                        };
                        let b = if i == 0 { c + 1 } else { c - 1 };
                        units.push(json!({"floor":f,"side":if i==0{"front"}else{"rear"},"entry":c,"bedroom":b,"combined_clear_m2_before_bath_partitions":clear[c]+clear[b]}));
                    }
                    let face = self.face(role, f, c);
                    if let Some(style) = face.window {
                        *windows.entry(style).or_insert(0usize) += 1;
                    }
                    if face.balcony {
                        balcony_count += 1
                    }
                }
            }
        }
        Ok(
            json!({"prop_density":self.prop_density.unwrap_or(0.55),"bend":self.bend,"corner":self.corner,"sides":sides,"hall_density":self.hall_density.unwrap_or(0.55),"rear_floors_bottom_up":rear,"window_counts":windows,"window":self.window,"balcony_count":balcony_count,"balcony_depth_m":1.55,"suites":units,"west":"elevator","east":if self.spiral{"spiral"}else{"return stairs"},"hall_width_m":2.4,"rear_room_clear_m2":back,"room_clear_m2":clear,"bays_m":dims,"floor_height_m":3.2,"gross_plate_m2":gross,"gross_plate_ft2":gross*10.76391,"floors_bottom_up":rooms}),
        )
    }
    pub fn build(self, p: &mut Project) -> Result<()> {
        let schedule = self.schedule()?;
        let dims = self.dimensions(&schedule);
        if self.bend == 0. {
            self.roof(p, &dims)?;
        }
        let mut modules = std::collections::BTreeSet::new();
        for (f, row) in schedule.iter().enumerate() {
            let position = |x, z| {
                let offset = rotate_y([x, f as f32 * 3.2, z], self.yaw);
                std::array::from_fn(|i| self.position[i] + offset[i])
            };
            let mut cursor = [-2., 0., -3.2];
            let mut heading = 0.;
            for (c, role) in row.iter().enumerate() {
                let [width, depth] = dims[c];
                let cut = self.cut(c);
                let along = |x, z| {
                    let v = rotate_y([x, 0., z], heading);
                    position(cursor[0] + v[0], cursor[2] + v[2])
                };
                for (kind, name, z) in [
                    (*role, format!("{}-{f}-{c}", self.id), depth / 2. - 2.),
                    ("hall", format!("{}-hall-{f}-{c}", self.id), -3.2),
                    (
                        reverse_room(role),
                        format!("{}-rear-{f}-{c}", self.id),
                        -4.4 - depth / 2.,
                    ),
                ]
                .into_iter()
                .take(2 + self.double() as usize)
                {
                    let rear = z < -4.;
                    let lobby = kind == "hall" && *role == "lobby";
                    let mut face = self.face(kind, f, c);
                    if rear {
                        face.end = -face.end;
                    }
                    let key = format!(
                        "{}-{kind}-{c}{}",
                        self.id,
                        if lobby {
                            "-mail"
                        } else if face.alternate {
                            "-seat"
                        } else if face.balcony {
                            "-deck"
                        } else {
                            ""
                        }
                    );
                    let key = if rear && (face.end != 0 || cut.left != 0. || cut.right != 0.) {
                        format!("{key}-r")
                    } else {
                        key
                    };
                    if modules.insert(key.clone()) {
                        module(
                            p,
                            &key,
                            kind,
                            width,
                            depth,
                            face,
                            if rear { cut.rear() } else { cut },
                            (
                                self.double(),
                                self.hall_density.unwrap_or(0.55),
                                lobby,
                                self.props_for(
                                    &p.prop_taste,
                                    if rear { cut.rear() } else { cut },
                                    width,
                                    depth,
                                ),
                            ),
                        )?
                    }
                    let mut o = Object::new(&name, &key, along(width / 2., z + 3.2));
                    o.yaw = self.yaw + heading + if rear { 180. } else { 0. };
                    insert(&mut p.objects, o)?;
                }
                let delta = rotate_y([width, 0., 0.], heading);
                cursor[0] += delta[0];
                cursor[2] += delta[2];
                if cut.right != 0. {
                    heading += self.bend;
                }
            }
            let spiral_key = format!(
                "{}-helix-{}",
                self.id,
                if f == 0 {
                    0
                } else if f + 1 == self.floors {
                    2
                } else {
                    1
                }
            );
            if self.spiral && modules.insert(spiral_key.clone()) {
                spiral(p, &spiral_key, f == 0, f + 1 == self.floors)?
            }
            let mut stair = Object::new(
                &format!("{}-stair-{f}", self.id),
                if self.spiral {
                    &spiral_key
                } else if f == 0 {
                    "core-base"
                } else if f + 1 == self.floors {
                    "core-landing"
                } else {
                    "core-flight"
                },
                {
                    let v = rotate_y([2., 0., 0.], heading);
                    position(cursor[0] + v[0], cursor[2] + v[2])
                },
            );
            stair.yaw = self.yaw + heading;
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
        let r: Scheme = serde_json::from_value(
            json!({"kind":kind,"id":"wing","bays":5,"floors":4,"yaw":41,"spiral":kind=="hotel"}),
        )
        .unwrap();
        assert!(r.inspect().unwrap()["gross_plate_m2"].as_f64().unwrap() > 160.);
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

#[test]
fn paired_units_open_into_each_other_across_unequal_depths() {
    let r: Scheme = serde_json::from_value(
        json!({"id":"home","kind":"apartment","seed":42,"floors":3,"bays":5,"yaw":37}),
    )
    .unwrap();
    let report = r.inspect().unwrap();
    assert_eq!(report["suites"].as_array().unwrap().len(), 4);
    assert_eq!(report["floors_bottom_up"][1][4], "utility");
    let mut p = Project::empty();
    r.build(&mut p).unwrap();
    builder::hydrate(&mut p).unwrap();
    for col in 0..4 {
        let o = &p.objects[&format!("home-1-{col}")];
        let [w, d] = [0, 1].map(|j| report["bays_m"][col][j].as_f64().unwrap() as f32);
        let occupied = |x: f32, z: f32| {
            builder::parts(o).unwrap().iter().any(|b| {
                (b.p[0] - x).abs() < b.s[0] / 2.
                    && (b.p[2] - z).abs() < b.s[2] / 2.
                    && (b.p[1] - 1.2).abs() < b.s[1] / 2.
            })
        };
        let sign = if col % 2 == 0 { 1. } else { -1. };
        for delta in [-0.45, 0., 0.45] {
            assert!(!occupied(sign * (w / 2. - 0.06), 1.62 + delta - d / 2.));
            assert!(occupied(-sign * (w / 2. - 0.06), 1.62 + delta - d / 2.));
            assert_eq!(occupied(delta, 0.06 - d / 2.), col % 2 == 1);
        }
    }
}
