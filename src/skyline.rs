//! Seeded massing. Coordinates are in the building's local frame, in metres.
use super::*;
#[derive(Default, Debug, Deserialize, Clone, Copy, PartialEq)]
#[serde(rename_all = "snake_case")]
enum Style {
    #[default]
    Wildcard,
    Terraces,
    Gables,
    Courtyard,
    Spire,
    Ribbon,
}
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Recipe {
    id: String,
    seed: u32,
    density: f32,
    #[serde(default)]
    style: Style,
    #[serde(default)]
    room: interiors::Room,
    #[serde(default)]
    position: V,
    #[serde(default)]
    yaw: f32,
}
fn mix(mut x: u32) -> u32 {
    x = (x ^ (x >> 16)).wrapping_mul(0x7feb352d);
    x = (x ^ (x >> 15)).wrapping_mul(0x846ca68b);
    x ^ (x >> 16)
}
pub fn build(p: &mut Project, r: Recipe) -> Result<()> {
    use Style::*;
    if !(0.0..=1.0).contains(&r.density) {
        return Err("Density must be 0 to 1".into());
    }
    let seed = mix(r.seed);
    let style = if r.style == Wildcard {
        [Gables, Terraces, Courtyard, Spire, Ribbon][seed as usize % 5]
    } else {
        r.style
    };
    if style == Ribbon {
        return ribbon::build(p, &r.id, r.position, r.yaw, r.density, seed, r.room);
    }
    let (accent, cap) = [
        ("#be5734", "#323c42"),
        ("#327075", "#cfaa69"),
        ("#935339", "#344b53"),
        ("#456356", "#c88753"),
    ][(seed >> 6) as usize % 4];
    let n = 3 + (seed >> 4) % 2 + (r.density * 3.) as u32;
    let peak = 1
        + (r.density
            * match style {
                Spire => 12.,
                Gables => 3.,
                _ => 6.,
            })
        .round() as u32;
    let at = |v| {
        let d = rotate_y(v, r.yaw);
        std::array::from_fn(|k| r.position[k] + d[k])
    };
    let mut nodes = vec![];
    let mut detail = |shape: &str, pos: V, size: V, angle: f32, c: &str| {
        nodes.push(builder::Node::free(
            format!("p{}", nodes.len()),
            shape.into(),
            size,
            pos,
            [0., 0., angle],
            c.into(),
            0,
        ));
    };
    let mut place = |id: String, name: &str, pos: V, yaw: f32| {
        let mut o = Object::new(&format!("{}-{id}", r.id), name, at(pos));
        o.yaw = r.yaw + yaw;
        if blocks::habitable(name) {
            interiors::assign(&mut o, r.room, r.seed)?
        }
        insert(&mut p.objects, o)
    };
    let half = (n - 1) as f32 * 2.;
    let center = n / 2;
    for i in 0..n {
        let a = mix(seed ^ i.wrapping_add(37));
        let x = i as f32 * 4. - half;
        let h = match style {
            Terraces => 1 + (peak - 1) * i / (n - 1),
            Spire => peak
                .saturating_sub(i.abs_diff(center) * ((peak + 2) / 3))
                .max(1),
            Gables => peak.saturating_sub(a % 2).max(1),
            _ => peak.saturating_sub(i.abs_diff(center) / 2).max(1),
        };
        let z = match style {
            Spire => -(i.abs_diff(center) as f32) * 0.8,
            Gables => (a % 3) as f32 * 0.45,
            _ => 0.,
        };
        let depth = if style == Courtyard && (i == 0 || i == n - 1) {
            2 + (r.density * 2.) as u32
        } else {
            0
        };
        for j in 0..=depth {
            let zz = z + 4. * j as f32;
            let levels = h.saturating_sub(j).max(1);
            let yaw = if j == 0 || j == depth {
                0.
            } else if i == 0 {
                90.
            } else {
                -90.
            };
            for y in 0..levels {
                let name = if y == 0 {
                    if i == center || j == depth && j > 0 {
                        "entry"
                    } else {
                        "store"
                    }
                } else {
                    ["glass", "balcony", "window", "balcony", "glass"][(mix(a ^ y) % 5) as usize]
                };
                place(
                    format!("{i}-{j}-{y}"),
                    &format!("bay-{name}"),
                    [x, y as f32 * 3.2, zz],
                    yaw,
                )?;
            }
            let top = levels as f32 * 3.2;
            if style != Gables {
                place(
                    format!("roof-{i}-{j}"),
                    if levels < peak || style == Terraces {
                        "bay-terrace"
                    } else {
                        "bay-roof"
                    },
                    [x, top, zz],
                    yaw,
                )?;
            }
            detail("box", [x, top - 0.12, zz], [4., 0.24, 4.58], 0., cap);
            if j < depth {
                continue;
            }
            for side in [-1., 1.] {
                detail(
                    "box",
                    [x + side * 1.83, top / 2., zz + 2.14],
                    [0.19, top, 0.46],
                    0.,
                    accent,
                );
            }
            detail("box", [x, 2.91, zz + 2.39], [4., 0.14, 1.32], 0., cap);
            if style == Gables {
                let pitch = 25. + (seed % 16) as f32;
                let slope = pitch.to_radians();
                for s in [-1., 1.] {
                    detail(
                        "box",
                        [x + s, top + 0.14 + slope.tan(), zz],
                        [2.06 / slope.cos(), 0.22, 4.96],
                        -s * pitch,
                        cap,
                    );
                }
                for k in -4i32..=4 {
                    let height = 0.03 + (1.8 - k.abs() as f32 * 0.43) * slope.tan();
                    detail(
                        "box",
                        [x + k as f32 * 0.43, top + height / 2., zz],
                        [0.416, height, 4.],
                        0.,
                        accent,
                    );
                }
            } else if style == Terraces {
                for s in [-1., 1.] {
                    detail(
                        "box",
                        [x + s * 1.62, top + 1.28, zz],
                        [0.13, 2.56, 0.15],
                        0.,
                        accent,
                    );
                }
                for k in -2..=2 {
                    detail(
                        "box",
                        [x, top + 2.56, zz + k as f32 * 0.54],
                        [3.72, 0.15, 0.27],
                        0.,
                        cap,
                    );
                }
            } else if style == Courtyard {
                for s in [-1., 1.] {
                    detail(
                        "cylinder",
                        [x + s * 1.56, 1.42, zz + 2.84],
                        [0.22, 2.84, 0.22],
                        0.,
                        "#e1cbab",
                    );
                }
            }
        }
    }
    if style == Courtyard {
        let length = 4. * (2. + (r.density * 2.).floor());
        detail(
            "box",
            [0., 0.055, 2. + length / 2.],
            [half * 2. - 4., 0.11, length],
            0.,
            "#b4a08a",
        );
        for side in [-1., 1.] {
            let x = side * (half - 3.25);
            detail(
                "box",
                [x, 0.31, 2. + length / 2.],
                [1.14, 0.4, length - 4.],
                0.,
                cap,
            );
            for k in 0..4 {
                detail(
                    "sphere",
                    [x, 0.64, 4.6 + k as f32 * (length - 5.2) / 3.],
                    [1.12, 0.78, 1.25],
                    0.,
                    "#577044",
                );
            }
        }
    }
    if style == Spire {
        let x = center as f32 * 4. - half;
        let top = peak as f32 * 3.2;
        detail(
            "cylinder",
            [x, top + 1.44, 0.],
            [3.74, 2.88, 3.74],
            0.,
            "#375363",
        );
        for k in 0..5 {
            let d = 3.9 - k as f32 * 0.68;
            detail(
                "cylinder",
                [x, top + 3.1 + k as f32 * 0.52, 0.],
                [d, 0.54, d],
                0.,
                if k % 2 == 0 { cap } else { accent },
            );
        }
        detail("cylinder", [x, top + 6., 0.], [0.11, 3., 0.11], 0., cap);
        for k in 0..12 {
            let angle = k as f32 * std::f32::consts::TAU / 12.;
            detail(
                "box",
                [x + 1.86 * angle.cos(), top + 1.57, 1.86 * angle.sin()],
                [0.16, 2.96, 0.16],
                0.,
                accent,
            );
        }
        for y in 1..=peak {
            detail(
                "cylinder",
                [x, y as f32 * 3.2 - 0.16, 0.],
                [5.64, 0.24, 5.64],
                0.,
                accent,
            );
        }
        for s in [-1., 1.] {
            detail(
                "box",
                [x + s * 1.52, top * 0.50, 2.34],
                [0.18, top, 0.22],
                0.,
                cap,
            );
        }
    }
    let key = format!("{}-trim", r.id);
    if p.models.contains_key(&key) {
        return Err("Choose a new building ID".into());
    }
    builder::define(p, key.clone(), builder::Definition { version: 1, nodes })?;
    let mut o = Object::new(&key, &key, r.position);
    o.yaw = r.yaw;
    insert(&mut p.objects, o)
}

#[test]
fn density_and_seed() {
    for style in [
        Style::Wildcard,
        Style::Courtyard,
        Style::Terraces,
        Style::Spire,
        Style::Ribbon,
        Style::Gables,
    ] {
        let render = |density, seed| {
            let mut p = Project::empty();
            build(
                &mut p,
                Recipe {
                    id: "demo".into(),
                    seed,
                    density,
                    style,
                    room: interiors::Room::Auto,
                    position: [0.; 3],
                    yaw: 90.,
                },
            )
            .unwrap();
            builder::hydrate(&mut p).unwrap();
            (p.objects.len(), serde_json::to_string(&p).unwrap())
        };
        for seed in [0, 7, u32::MAX] {
            let high = render(1., seed);
            assert!(high.0 > render(0., seed).0);
            assert_eq!(high, render(1., seed));
        }
    }
}
