use super::V;
pub(super) fn tabletop(seed: u32, density: f32, add: &mut impl FnMut(&str, V, V, &str)) {
    if density == 0. {
        return;
    }
    let paper = "#e6d8b8";
    let dark = "#384447";
    match seed % 3 {
        0 => {
            add("cylinder", [-0.07, 0.009, 0.], [0.24, 0.018, 0.24], paper);
            for i in 0..2 {
                add(
                    "box",
                    [-0.07, 0.031 + i as f32 * 0.026, 0.],
                    [0.12, 0.026, 0.115],
                    ["#ad6639", "#d29a53"][i],
                )
            }
        }
        1 => {
            for s in [-1., 1.] {
                let x = -0.06 + s * 0.085;
                add("box", [x, 0.005, 0.], [0.17, 0.01, 0.22], "#794936");
                add("box", [x, 0.021, 0.], [0.16, 0.022, 0.21], paper);
            }
        }
        _ => {
            add("box", [-0.065, 0.008, 0.], [0.32, 0.016, 0.212], dark);
            add(
                "box",
                [-0.065, 0.018, 0.014],
                [0.29, 0.004, 0.11],
                "#838785",
            );
            add("box", [-0.065, 0.118, 0.098], [0.32, 0.204, 0.016], dark);
            add(
                "box",
                [-0.065, 0.118, 0.088],
                [0.30, 0.18, 0.004],
                "#849fac",
            );
        }
    }
    if density >= 0.4 {
        add(
            "cylinder",
            [0.184, 0.054, 0.106],
            [0.09, 0.108, 0.09],
            "#467978",
        );
        add(
            "cylinder",
            [0.184, 0.109, 0.106],
            [0.078, 0.002, 0.078],
            "#452e23",
        );
        add(
            "box",
            [0.238, 0.055, 0.106],
            [0.022, 0.06, 0.018],
            "#467978",
        );
    }
    if density >= 0.75 {
        add("box", [0.173, 0.006, -0.11], [0.082, 0.012, 0.155], dark);
        add(
            "box",
            [0.173, 0.013, -0.11],
            [0.074, 0.002, 0.137],
            "#617886",
        );
    }
}
#[test]
fn stays_on_table() {
    for seed in 0..3 {
        let mut prev = 0;
        for d in [0., 0.2, 0.5, 1.] {
            let mut n = 0;
            tabletop(seed, d, &mut |_, p, s, _| {
                n += 1;
                assert!(
                    p[1] >= s[1] / 2.
                        && (p[0].abs() + s[0] / 2.).hypot(p[2].abs() + s[2] / 2.) < 0.43
                )
            });
            assert!(n <= 9 && if d == 0. { n == 0 } else { n > prev });
            prev = n;
        }
    }
}

// All anchors are measured from the fitted interior, after the bay taper.
pub(super) fn outfit(
    private: bool,
    w: f32,
    d: f32,
    seed: u32,
    level: f32,
    wood: &str,
    add: &mut impl FnMut(&str, V, V, &str),
) {
    if level < 0.25 {
        return;
    }
    let fabric = ["#a95b43", "#688781", "#59738a", "#c08b53"][(seed % 4) as usize];
    let linen = "#eadcc5";
    let steel = "#475057";
    let rear = -d / 2.;
    let left = -w / 2. + 0.13;
    if !private {
        if level >= 0.5 {
            // Console surface is 70 cm above the floor datum, facing +X.
            let x = left + 0.22;
            let z = d / 2. - 1.77;
            add("box", [x, 0.755, z], [0.28, 0.11, 1.04], "#242c34");
            add("box", [x + 0.142, 0.755, z], [0.005, 0.072, 0.99], steel);
            add("box", [x, 0.736, z - 0.73], [0.21, 0.072, 0.29], linen);
            for s in [-1., 1.] {
                add(
                    "cylinder",
                    [x - 0.08, 0.87, z - 0.73 + s * 0.11],
                    [0.013, 0.196, 0.013],
                    steel,
                );
                add(
                    "box",
                    [x + 0.107, 0.74, z - 0.73 + s * 0.027],
                    [0.006, 0.012, 0.016],
                    "#6eb989",
                );
            }
            add(
                "box",
                [0.173, 0.725, d / 2. - 1.57],
                [0.063, 0.03, 0.173],
                steel,
            );
            add(
                "cylinder",
                [0.173, 0.745, d / 2. - 1.52],
                [0.035, 0.01, 0.035],
                linen,
            );
            if level >= 0.8 {
                for i in 0..4 {
                    add(
                        "box",
                        [x, 0.81, z + 0.59 + i as f32 * 0.08],
                        [0.19, 0.22, 0.069],
                        [fabric, linen, wood, steel][i],
                    );
                }
            }
        }
        // An inset oven below the rear burner and a hood under the wall cabinets.
        let z = rear + 1.76;
        add("box", [left + 0.69, 0.61, z], [0.04, 0.73, 0.60], steel);
        add(
            "box",
            [left + 0.716, 0.54, z],
            [0.015, 0.40, 0.49],
            "#192931",
        );
        add("box", [left + 0.738, 0.79, z], [0.06, 0.034, 0.48], linen);
        for s in [-1., 1.] {
            add(
                "box",
                [left + 0.724, 0.90, z + s * 0.20],
                [0.028, 0.05, 0.05],
                "#c6bca8",
            )
        }
        add(
            "box",
            [left + 0.29, 1.73, rear + 2.05],
            [0.58, 0.12, 1.02],
            steel,
        );
        add(
            "box",
            [left + 0.46, 1.662, rear + 2.05],
            [0.13, 0.016, 0.73],
            "#ffe0a2",
        );
        if level >= 0.6 {
            let z = rear + 2.59;
            add("box", [left + 0.30, 1.205, z], [0.32, 0.21, 0.18], linen);
            add("box", [left + 0.30, 1.31, z], [0.245, 0.012, 0.045], steel);
            add("box", [left + 0.465, 1.20, z], [0.02, 0.055, 0.055], steel);
        }
        return;
    }
    // The blank vestibule wall is perpendicular to the bedroom entry.
    let x = left + 0.65;
    if level >= 0.5 {
        add("box", [x, 1.69, rear + 0.148], [0.86, 1.12, 0.056], wood);
        add(
            "box",
            [x, 1.69, rear + 0.183],
            [0.77, 1.03, 0.016],
            "#91a8b1",
        );
        add(
            "box",
            [x + 0.91, 1.56, rear + 0.15],
            [0.68, 0.13, 0.06],
            wood,
        );
        for j in 0..3 {
            add(
                "cylinder",
                [x + 0.71 + j as f32 * 0.20, 1.58, rear + 0.202],
                [0.055, 0.06, 0.055],
                steel,
            );
        }
        add(
            "torus",
            [x + 0.91, 1.534, rear + 0.219],
            [0.083, 0.083, 0.083],
            "#d4ac68",
        );
        add(
            "box",
            [x + 0.91, 1.435, rear + 0.222],
            [0.036, 0.12, 0.015],
            "#d4ac68",
        );
        add(
            "box",
            [x + 0.935, 1.39, rear + 0.222],
            [0.036, 0.035, 0.015],
            "#d4ac68",
        );
    }
    for s in [-1., 1.] {
        add(
            "box",
            [x + s * 0.52, 0.45, rear + 0.33],
            [0.045, 0.54, 0.38],
            wood,
        )
    }
    for y in [0.24, 0.48, 0.73] {
        add("box", [x, y, rear + 0.33], [1., 0.04, 0.38], wood)
    }
    for j in 0..if level >= 0.7 { 3 } else { 1 } {
        for s in [-1., 1.] {
            add(
                "cushion",
                [
                    x + [-0.25, 0.22, 0.][j] + s * 0.077,
                    if j == 2 { 0.56 } else { 0.32 },
                    rear + 0.35,
                ],
                [0.135, 0.12, 0.29],
                [steel, fabric, linen][j],
            )
        }
    }
    // Shower rail, towel and pump bottle on the vanity.
    let right = w / 2. - 0.12;
    add(
        "box",
        [right - 0.07, 1.69, rear + 0.53],
        [0.14, 1.23, 0.045],
        steel,
    );
    add(
        "box",
        [right - 0.22, 2.30, rear + 0.53],
        [0.44, 0.04, 0.075],
        steel,
    );
    add(
        "cylinder",
        [right - 0.40, 2.26, rear + 0.53],
        [0.22, 0.055, 0.22],
        steel,
    );
    if level < 0.55 {
        return;
    }
    add(
        "box",
        [right - 1.55, 1.62, rear + 0.18],
        [0.72, 0.045, 0.12],
        steel,
    );
    add(
        "woven",
        [right - 1.55, 1.31, rear + 0.25],
        [0.5, 0.65, 0.045],
        fabric,
    );
    add(
        "box",
        [right - 1.55, 1.06, rear + 0.276],
        [0.5, 0.035, 0.01],
        linen,
    );
    add(
        "cylinder",
        [right - 1.91, 1.09, rear + 2.01],
        [0.085, 0.18, 0.085],
        fabric,
    );
    add(
        "box",
        [right - 1.89, 1.2, rear + 2.01],
        [0.08, 0.04, 0.025],
        steel,
    );
    if level < 0.75 {
        return;
    }
    let bx = left + 1.57;
    add(
        "woven",
        [bx, 0.48, rear + 0.39],
        [0.52, 0.60, 0.48],
        "#af8766",
    );
    for i in 0..2 {
        add(
            "cushion",
            [bx - 0.09 + i as f32 * 0.16, 0.79, rear + 0.39],
            [0.28, 0.13, 0.35],
            [fabric, linen][i],
        )
    }
}
pub(super) fn closet(x: f32, z: f32, wood: &str, add: &mut impl FnMut(&str, V, V, &str)) {
    add("box", [x - 0.32, 1.31, z], [0.04, 2.26, 1.36], wood);
    for s in [-1., 1.] {
        add("box", [x, 1.31, z + s * 0.66], [0.68, 2.26, 0.04], wood)
    }
    for y in [0.21, 0.77, 2.41] {
        add("box", [x, y, z], [0.60, 0.06, 1.28], wood)
    }
    add("box", [x, 2.18, z], [0.04, 0.04, 1.28], "#424751");
    for (j, c) in ["#ece0ca", "#376766", "#a3583d", "#4d647a", "#c8af86"]
        .iter()
        .enumerate()
    {
        let dz = z - 0.48 + j as f32 * 0.24;
        add("box", [x, 2.13, dz], [0.03, 0.08, 0.03], "#424751");
        add("cushion", [x, 1.57, dz], [0.5, 1.04, 0.15], c);
    }
    for s in [-1., 1.] {
        add(
            "woven",
            [x, 0.44, z + s * 0.31],
            [0.55, 0.4, 0.56],
            "#b28860",
        )
    }
}

#[test]
fn furnished_bays_fit() {
    use super::*;
    for style in elevation::WINDOWS.into_iter().chain(["wildcard"]) {
        let s:Scheme=serde_json::from_value(json!({"id":"test","kind":"apartment","bays":4,"floors":3,"window":style,"prop_density":1,"sides":2,"balconies":0})).unwrap();
        let mut p = Project::empty();
        s.build(&mut p).unwrap_or_else(|e| panic!("{style}: {e}"));
        builder::hydrate(&mut p).unwrap();
    }
}

#[test]
fn crowded_balcony_modules_keep_structure() {
    use super::*;
    for bend in [0, 12, -12] {
        let s:Scheme=serde_json::from_value(json!({"id":"home","kind":"apartment","seed":42,"bays":5,"floors":3,"prop_density":1,"sides":2,"balconies":1,"bend":bend})).unwrap();
        let mut p = Project::empty();
        s.build(&mut p).unwrap();
        builder::hydrate(&mut p).unwrap();
    }
}
