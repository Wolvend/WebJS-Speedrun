use super::*;

const STEEL: &str = "#4b5a5d";
const DARK: &str = "#283439";
const BOLT: &str = "#a1a6a0";
const OCHRE: &str = "#b9904d";

fn prefab(id: &str, name: &str) -> Prefab {
    Prefab {
        id: id.into(),
        name: name.into(),
        category: "Harbor".into(),
        parts: Vec::new(),
    }
}

fn part(m: &mut Prefab, shape: &str, p: V, s: V, r: V, color: &str) {
    m.parts.push(Part {
        shape: shape.into(),
        p,
        s,
        r,
        color: color.into(),
    });
}

fn slab(m: &mut Prefab, p: V, s: V, color: &str) {
    part(m, "box", p, s, [0.; 3], color);
}

fn drum(m: &mut Prefab, p: V, s: V, color: &str) {
    part(m, "cylinder", p, s, [0.; 3], color);
}

fn brace(m: &mut Prefab, a: V, b: V, width: f32, color: &str) {
    let d: V = std::array::from_fn(|i| b[i] - a[i]);
    let l = (d.iter().map(|n| n * n).sum::<f32>()).sqrt();
    part(
        m,
        "box",
        std::array::from_fn(|i| (a[i] + b[i]) * 0.5),
        [width, l, width],
        [
            d[2].atan2(d[1]).to_degrees(),
            0.,
            (-d[0] / l).clamp(-1., 1.).asin().to_degrees(),
        ],
        color,
    );
}

fn crane() -> Prefab {
    let mut m = prefab("quay-crane", "Quay crane");
    for x in [-2.36, 2.36] {
        for z in [-2.25, 2.25] {
            slab(&mut m, [x, 0.20, z], [0.91, 0.4, 1.20], DARK);
            brace(&mut m, [x, 0.40, z], [x * 0.60, 5.5, z * 0.63], 0.44, OCHRE);
            part(
                &mut m,
                "cylinder",
                [x, 0.40, z + 0.43],
                [0.58, 0.18, 0.58],
                [90., 0., 0.],
                STEEL,
            );
        }
    }
    for z in [-2.25, 2.25] {
        brace(
            &mut m,
            [-2.34, 1.29, z * 0.93],
            [2.29, 4.8, z * 0.69],
            0.23,
            OCHRE,
        );
        brace(
            &mut m,
            [2.34, 1.29, z * 0.93],
            [-2.29, 4.8, z * 0.69],
            0.23,
            OCHRE,
        );
        slab(&mut m, [0., 5.46, z * 0.63], [3.76, 0.38, 0.4], OCHRE);
    }
    for x in [-1.41, 1.41] {
        slab(&mut m, [x, 5.47, 0.], [0.43, 0.39, 3.01], OCHRE);
        brace(
            &mut m,
            [x * 1.51, 1.01, -2.08],
            [x, 4.91, 1.47],
            0.18,
            OCHRE,
        );
    }
    slab(&mut m, [0., 5.69, 0.], [3.68, 0.29, 3.27], STEEL);
    drum(&mut m, [0., 5.98, 0.], [2.72, 0.42, 2.72], DARK);
    drum(&mut m, [0., 6.30, 0.], [2.46, 0.24, 2.46], STEEL);
    slab(&mut m, [1.03, 6.98, 0.], [2.48, 1.21, 1.79], OCHRE);
    slab(&mut m, [2.25, 7.03, 0.], [0.48, 1.46, 2.07], STEEL);
    slab(&mut m, [-0.86, 7.13, -0.91], [1.78, 1.48, 1.47], OCHRE);
    slab(&mut m, [-1.77, 7.35, -0.91], [0.06, 0.72, 1.22], "#637d83");
    slab(&mut m, [-0.99, 7.35, -1.66], [1.27, 0.72, 0.07], "#6f8991");
    slab(&mut m, [-0.97, 7.38, -1.709], [0.062, 0.78, 0.057], OCHRE);
    slab(&mut m, [-0.89, 7.944, -0.91], [1.98, 0.122, 1.68], STEEL);
    for side in [-1., 1.] {
        let z = side * 0.45;
        brace(
            &mut m,
            [0.51, 7.36, z],
            [-11.4, 13.44, z * 0.58],
            0.25,
            OCHRE,
        );
        brace(
            &mut m,
            [0.15, 8.48, z],
            [-11.4, 13.99, z * 0.58],
            0.20,
            OCHRE,
        );
        for j in 0..6 {
            let t = j as f32 / 6.;
            let u = (j as f32 + 1.) / 6.;
            brace(
                &mut m,
                [0.51 - 11.91 * t, 7.36 + 6.08 * t, z * (1. - 0.42 * t)],
                [0.15 - 11.55 * u, 8.48 + 5.51 * u, z * (1. - 0.42 * u)],
                0.13,
                OCHRE,
            );
        }
        brace(
            &mut m,
            [1.64, 7.42, z],
            [1.11, 16.42, z * 0.60],
            0.28,
            OCHRE,
        );
        brace(
            &mut m,
            [-1.04, 8.01, z],
            [1.11, 16.42, z * 0.60],
            0.23,
            OCHRE,
        );
        brace(
            &mut m,
            [1.11, 16.4, z * 0.60],
            [-9.18, 12.94, z * 0.54],
            0.045,
            DARK,
        );
    }
    slab(&mut m, [1.11, 16.42, 0.], [0.53, 0.29, 0.77], STEEL);
    for y in [9.68, 11.65, 13.56, 15.24] {
        slab(&mut m, [1.26, y, 0.], [0.33, 0.158, 0.92], OCHRE);
    }
    brace(&mut m, [-11.19, 13.76, 0.], [-11.19, 4.83, 0.], 0.037, DARK);
    slab(&mut m, [-11.19, 4.79, 0.], [0.44, 0.36, 0.38], OCHRE);
    part(
        &mut m,
        "torus",
        [-11.19, 4.51, 0.],
        [0.32, 0.36, 0.23],
        [0., 25., 0.],
        STEEL,
    );
    for z in [1.70, 2.07] {
        brace(&mut m, [1.98, 0.39, z], [1.37, 5.65, z], 0.054, STEEL);
    }
    for j in 0..10 {
        let t = j as f32 / 10.;
        slab(
            &mut m,
            [1.98 - 0.61 * t, 0.52 + 5.09 * t, 1.885],
            [0.063, 0.058, 0.39],
            BOLT,
        );
    }
    m
}

fn container() -> Prefab {
    let mut m = prefab("cargo-container", "Cargo container");
    let paint = "#914b3d";
    let frame = "#7d4136";
    slab(&mut m, [0., 1.295, 0.], [2.34, 2.44, 5.94], paint);
    for sign in [-1., 1.] {
        for y in [0.066, 2.524] {
            slab(&mut m, [sign * 1.173, y, 0.], [0.094, 0.132, 6.06], frame);
            slab(&mut m, [0., y, sign * 2.984], [2.42, 0.132, 0.092], frame);
        }
        for z in [-2.964, 2.964] {
            slab(
                &mut m,
                [sign * 1.161, 1.295, z],
                [0.118, 2.59, 0.132],
                frame,
            );
            for y in [0.087, 2.503] {
                slab(
                    &mut m,
                    [sign * 1.154, y, z],
                    [0.125, 0.174, 0.132],
                    "#79504a",
                );
            }
        }
        for i in 0..14 {
            let z = (i as f32 - 6.5) * 0.408;
            slab(
                &mut m,
                [sign * 1.181, 1.282, z],
                [0.078, 2.30, 0.158],
                "#a35745",
            );
        }
        slab(
            &mut m,
            [sign * 0.565, 1.287, -2.993],
            [1.096, 2.319, 0.052],
            "#a15745",
        );
        for dx in [-0.29, 0.29] {
            let x = sign * 0.565 + dx;
            slab(&mut m, [x, 1.276, -3.018], [0.037, 2.224, 0.022], BOLT);
            slab(
                &mut m,
                [x + 0.086, 0.908, -3.019],
                [0.201, 0.040, 0.021],
                STEEL,
            );
        }
        for y in [0.46, 2.12] {
            slab(
                &mut m,
                [sign * 1.041, y, -3.009],
                [0.197, 0.087, 0.041],
                "#6e6d61",
            );
        }
    }
    for i in 0..10 {
        slab(
            &mut m,
            [0., 2.544, (i as f32 - 4.5) * 0.542],
            [2.178, 0.072, 0.084],
            "#a15040",
        );
    }
    slab(
        &mut m,
        [-0.58, 1.981, -3.024],
        [0.40, 0.208, 0.012],
        "#b88d65",
    );
    m
}

fn tug() -> Prefab {
    let mut m = prefab("harbor-tug", "Harbor tug");
    let hull = "#2f464d";
    let deck = "#666a58";
    let cream = "#d8cfb1";
    let glass = "#496871";
    slab(&mut m, [0., 0.16, 0.0], [4.71, 1.35, 8.90], hull);
    drum(&mut m, [0., 0.158, -4.36], [4.71, 1.346, 5.16], hull);
    drum(&mut m, [0., 0.162, 4.35], [4.71, 1.334, 4.91], hull);
    slab(&mut m, [0., 0.809, 0.], [4.88, 0.25, 8.84], DARK);
    drum(&mut m, [0., 0.81, -4.37], [4.88, 0.25, 5.22], DARK);
    drum(&mut m, [0., 0.812, 4.35], [4.88, 0.25, 4.96], DARK);
    slab(&mut m, [0., 0.943, 0.], [4.56, 0.141, 8.77], deck);
    drum(&mut m, [0., 0.943, -4.33], [4.55, 0.145, 5.07], deck);
    drum(&mut m, [0., 0.945, 4.28], [4.55, 0.149, 4.77], deck);
    slab(&mut m, [0., 1.655, -0.29], [3.38, 1.31, 4.99], "#b8ad90");
    slab(&mut m, [0., 2.306, -0.31], [3.55, 0.163, 5.18], cream);
    slab(&mut m, [0., 2.633, -1.31], [2.84, 0.65, 2.90], "#bfba9e");
    slab(&mut m, [0., 3.332, -1.42], [2.70, 0.92, 2.81], glass);
    part(
        &mut m,
        "box",
        [0., 3.356, -2.839],
        [2.73, 0.874, 0.098],
        [11., 0., 0.],
        "#759098",
    );
    slab(&mut m, [0., 3.82, -1.46], [3.05, 0.164, 3.16], cream);
    slab(&mut m, [0., 3.906, -1.46], [2.84, 0.068, 2.93], "#a9ac96");
    for x in [-0.85, 0., 0.85] {
        part(
            &mut m,
            "box",
            [x, 3.342, -2.897],
            [0.091, 0.89, 0.091],
            [11., 0., 0.],
            cream,
        );
    }
    for sign in [-1., 1.] {
        for z in [-2.71, -1.69, -0.62, -0.108] {
            slab(
                &mut m,
                [sign * 1.363, 3.334, z],
                [0.081, 0.932, 0.104],
                cream,
            );
        }
        for z in [-1.94, -0.65, 0.67] {
            part(
                &mut m,
                "cylinder",
                [sign * 1.708, 1.739, z],
                [0.40, 0.10, 0.40],
                [0., 0., 90.],
                DARK,
            );
            part(
                &mut m,
                "cylinder",
                [sign * 1.768, 1.739, z],
                [0.27, 0.039, 0.27],
                [0., 0., 90.],
                glass,
            );
        }
        for z in [-4.53, -1.52, 1.48, 4.20] {
            part(
                &mut m,
                "torus",
                [sign * 2.403, 0.655, z],
                [0.69, 0.70, 0.81],
                [0., 90., 0.],
                "#313638",
            );
        }
        for z in [-5.39, -4.18, 3.60, 5.09] {
            drum(&mut m, [sign * 1.30, 1.20, z], [0.078, 0.412, 0.078], BOLT);
        }
        slab(
            &mut m,
            [sign * 1.3, 1.395, -4.785],
            [0.063, 0.06, 1.27],
            BOLT,
        );
        slab(
            &mut m,
            [sign * 1.3, 1.395, 4.345],
            [0.063, 0.06, 1.53],
            BOLT,
        );
        slab(
            &mut m,
            [sign * 1.514, 3.68, -1.128],
            [0.173, 0.171, 0.199],
            if sign < 0. { "#a74c3e" } else { "#547c63" },
        );
    }
    part(
        &mut m,
        "cylinder",
        [0.52, 2.91, 1.43],
        [0.67, 1.14, 0.67],
        [-12., 0., 0.],
        DARK,
    );
    part(
        &mut m,
        "cylinder",
        [0.52, 3.43, 1.32],
        [0.77, 0.24, 0.77],
        [-12., 0., 0.],
        OCHRE,
    );
    drum(&mut m, [0., 4.51, -0.92], [0.121, 1.18, 0.121], STEEL);
    slab(&mut m, [0., 4.994, -0.92], [1.35, 0.083, 0.115], BOLT);
    slab(&mut m, [0., 1.213, 4.22], [1.38, 0.38, 0.85], STEEL);
    part(
        &mut m,
        "cylinder",
        [0., 1.547, 4.22],
        [0.55, 1.13, 0.55],
        [0., 0., 90.],
        "#9c845f",
    );
    for x in [-0.58, 0.58] {
        part(
            &mut m,
            "cylinder",
            [x, 1.547, 4.22],
            [0.68, 0.12, 0.68],
            [0., 0., 90.],
            STEEL,
        );
        drum(&mut m, [x, 1.16, -5.89], [0.20, 0.31, 0.20], STEEL);
    }
    slab(&mut m, [0., 1.332, -5.89], [1.31, 0.108, 0.196], STEEL);
    m
}

fn finger_dock() -> Prefab {
    let mut m = prefab("finger-dock", "Finger dock");
    let timber = ["#8b795f", "#948268", "#9d8c73", "#897b68", "#a18d71"];
    let wet = "#65584b";
    let galvanized = "#879390";
    for z in [-1.183, 1.183] {
        slab(&mut m, [-6.225, 0.415, z], [7.45, 0.214, 0.163], STEEL);
        slab(
            &mut m,
            [-6.225, 0.557, z * 1.105],
            [7.45, 0.082, 0.107],
            wet,
        );
        for x in [-3.03, -6.20, -9.45] {
            drum(&mut m, [x, -0.566, z], [0.284, 2.868, 0.284], wet);
            drum(&mut m, [x, 0.866, z], [0.316, 0.066, 0.316], STEEL);
        }
    }
    for i in 0..21 {
        let x = -2.5 - (i as f32 + 0.5) * (7.4 / 21.);
        let z = if i % 5 == 1 { 0.015 } else { 0. };
        slab(
            &mut m,
            [x, 0.582, z],
            [0.333, 0.116, 2.626],
            timber[(i * 3 + i / 6) % 5],
        );
    }
    slab(&mut m, [-9.938, 0.418, 0.], [0.124, 0.289, 2.69], wet);
    for z in [-0.895, 0., 0.895] {
        slab(&mut m, [-9.96, 0.101, z], [0.080, 0.486, 0.294], DARK);
    }
    for (x, z) in [(-3.45, -1.086), (-6.76, 1.086), (-9.18, -1.086)] {
        slab(&mut m, [x, 0.663, z], [0.258, 0.046, 0.185], STEEL);
        drum(&mut m, [x, 0.762, z], [0.135, 0.181, 0.13], DARK);
        slab(&mut m, [x, 0.842, z], [0.311, 0.079, 0.13], STEEL);
    }
    for x in [-8.65, -8.233] {
        drum(&mut m, [x, -0.040, 1.398], [0.063, 1.89, 0.063], galvanized);
        slab(&mut m, [x, 0.71, 1.32], [0.082, 0.078, 0.25], galvanized);
    }
    for y in [-0.84, -0.55, -0.26, 0.03, 0.32, 0.61] {
        part(
            &mut m,
            "cylinder",
            [-8.4415, y, 1.415],
            [0.047, 0.461, 0.047],
            [0., 0., 90.],
            galvanized,
        );
    }

    let pitch = (0.48_f32 / 2.5).atan().to_degrees();
    let angle = [0., 0., pitch];
    part(
        &mut m,
        "box",
        [-1.244, 0.833, 0.],
        [2.505, 0.093, 1.74],
        angle,
        DARK,
    );
    for i in 0..13 {
        let x = -2.39 + i as f32 * 0.19;
        part(
            &mut m,
            "box",
            [x, 1.115 + x * 0.192, 0.],
            [0.036, 0.020, 1.69],
            angle,
            galvanized,
        );
    }
    for z in [-0.91, 0.91] {
        part(
            &mut m,
            "box",
            [-1.245, 0.907, z],
            [2.48, 0.136, 0.094],
            angle,
            STEEL,
        );
        part(
            &mut m,
            "box",
            [-1.247, 1.795, z],
            [2.47, 0.056, 0.065],
            angle,
            galvanized,
        );
        for x in [-2.37, -1.24, -0.11] {
            drum(
                &mut m,
                [x, 1.562 + x * 0.192, z],
                [0.061, 0.94, 0.061],
                galvanized,
            );
        }
    }
    slab(
        &mut m,
        [-0.026, 1.096, 0.],
        [0.052, 0.048, 1.80],
        galvanized,
    );
    m
}

pub fn models() -> Vec<Prefab> {
    let mut ocean = prefab("ocean-plane", "Open sea");
    slab(&mut ocean, [0., -0.025, 0.], [36., 0.05, 22.], "#255866");
    let mut offshore = prefab("offshore-plane", "Regional ocean");
    slab(&mut offshore, [0., -0.025, 0.], [108., 0.05, 66.], "#255866");
    vec![crane(), container(), tug(), finger_dock(), ocean, offshore]
}
