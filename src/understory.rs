//! Small, inexpensive forest floor prefabs.
use super::*;

fn model(id: &str, name: &str) -> Prefab {
    Prefab {
        id: id.into(),
        name: name.into(),
        category: "Forest floor".into(),
        parts: Vec::new(),
    }
}

fn shape(m: &mut Prefab, kind: &str, p: V, s: V, r: V, color: &str) {
    m.parts.push(Part {
        shape: kind.into(),
        p,
        s,
        r,
        color: color.into(),
    });
}

fn axis(m: &mut Prefab, kind: &str, from: V, to: V, cross: [f32; 2], color: &str) {
    let [x, y, z] = std::array::from_fn(|i| to[i] - from[i]);
    let run = x.hypot(z);
    shape(
        m,
        kind,
        std::array::from_fn(|i| (from[i] + to[i]) * 0.5),
        [cross[0], run.hypot(y), cross[1]],
        [0., -z.atan2(x).to_degrees(), -run.atan2(y).to_degrees()],
        color,
    );
}

fn sword_fern() -> Prefab {
    let mut m = model("sword-fern", "Sword fern");
    shape(
        &mut m,
        "sphere",
        [0., 0.054, 0.],
        [0.17, 0.108, 0.16],
        [0.; 3],
        "#4d5331",
    );
    for (azimuth, spread, rise, color) in [
        (0_f32, 0.74, 0.35, "#426341"),
        (56., 0.65, 0.51, "#527b43"),
        (117., 0.76, 0.39, "#486b3c"),
        (177., 0.61, 0.54, "#53783f"),
        (249., 0.80, 0.38, "#3e653d"),
        (308., 0.68, 0.46, "#63884a"),
    ] {
        let (sin, cos) = azimuth.to_radians().sin_cos();
        let along = |fraction: f32, height: f32| {
            [
                cos * spread * fraction,
                rise * height,
                sin * spread * fraction,
            ]
        };
        axis(
            &mut m,
            "sphere",
            along(0.02, 0.11),
            along(0.54, 1.03),
            [0.047, 0.14],
            color,
        );
        axis(
            &mut m,
            "sphere",
            along(0.30, 0.77),
            along(0.86, 1.02),
            [0.039, 0.19],
            color,
        );
        axis(
            &mut m,
            "cone",
            along(0.69, 1.015),
            along(1., 0.87),
            [0.031, 0.123],
            color,
        );
    }
    axis(
        &mut m,
        "cylinder",
        [0.01, 0.04, 0.02],
        [0.08, 0.34, -0.07],
        [0.022, 0.022],
        "#77934c",
    );
    shape(
        &mut m,
        "sphere",
        [0.079, 0.35, -0.071],
        [0.071, 0.089, 0.070],
        [0.; 3],
        "#819a51",
    );
    m
}

fn meadow_grass() -> Prefab {
    let mut m = model("meadow-grass", "Meadow grass and wildflowers");
    let greens = ["#586948", "#788353", "#79834b", "#4e6642", "#8b8651"];
    for i in 0..15 {
        let (sin, cos) = (i as f32 * 137.5).to_radians().sin_cos();
        let root = (i % 5) as f32 * 0.023;
        let spread = 0.17 + (i % 4) as f32 * 0.063;
        let height = 0.29 + (i * 3 % 7) as f32 * 0.049;
        axis(
            &mut m,
            "cone",
            [cos * root, 0., sin * root],
            [cos * spread, height, sin * spread],
            [0.018, 0.032 + (i % 3) as f32 * 0.008],
            greens[i % greens.len()],
        );
    }
    for (p, color) in [
        ([-0.19, 0.51, 0.07], "#e1d9b8"),
        ([0.22, 0.43, -0.08], "#cfbfce"),
        ([0.034, 0.62, 0.19], "#dbcfaa"),
    ] {
        axis(
            &mut m,
            "cylinder",
            [p[0] * 0.27, 0., p[2] * 0.25],
            p,
            [0.012, 0.012],
            "#71804f",
        );
        shape(
            &mut m,
            "sphere",
            p,
            [0.064, 0.035, 0.056],
            [7., 0., -11.],
            color,
        );
    }
    m
}

fn moss_rock() -> Prefab {
    let mut m = model("moss-rock", "Moss-covered rock outcrop");
    for (kind, p, s, r, color) in [
        (
            "cylinder",
            [-0.03, 0.14, 0.02],
            [1.20, 0.28, 0.80],
            [0., 14., 0.],
            "#666861",
        ),
        (
            "cylinder",
            [-0.15, 0.28, -0.02],
            [0.98, 0.24, 0.70],
            [8., 23., -15.],
            "#777a70",
        ),
        (
            "cylinder",
            [-0.22, 0.40, -0.08],
            [0.74, 0.22, 0.50],
            [14., 33., -13.],
            "#87897b",
        ),
        (
            "cylinder",
            [0.36, 0.22, 0.05],
            [0.57, 0.25, 0.55],
            [-11., 24., 25.],
            "#6c7168",
        ),
        (
            "cylinder",
            [0.56, 0.12, -0.12],
            [0.36, 0.15, 0.36],
            [12., 38., -11.],
            "#777a70",
        ),
        (
            "cylinder",
            [-0.47, 0.15, 0.19],
            [0.44, 0.15, 0.49],
            [10., 25., 12.],
            "#60675f",
        ),
        (
            "sphere",
            [-0.31, 0.51, -0.13],
            [0.44, 0.12, 0.34],
            [14., 15., -12.],
            "#64774b",
        ),
        (
            "sphere",
            [-0.19, 0.49, 0.07],
            [0.39, 0.10, 0.28],
            [0., 28., -14.],
            "#75824d",
        ),
        (
            "sphere",
            [0.21, 0.37, 0.15],
            [0.32, 0.10, 0.34],
            [-12., 17., 20.],
            "#586d43",
        ),
        (
            "sphere",
            [0.44, 0.34, 0.02],
            [0.29, 0.09, 0.25],
            [-19., 0., 18.],
            "#697949",
        ),
        (
            "sphere",
            [-0.51, 0.28, -0.21],
            [0.28, 0.10, 0.24],
            [14., 8., -26.],
            "#536442",
        ),
        (
            "sphere",
            [0.03, 0.28, -0.35],
            [0.31, 0.11, 0.16],
            [-25., 0., -10.],
            "#556945",
        ),
    ] {
        shape(&mut m, kind, p, s, r, color);
    }
    m
}

fn fallen_log() -> Prefab {
    let mut m = model("fallen-log", "Fallen snag");
    shape(
        &mut m,
        "cylinder",
        [0., 0.24, 0.],
        [0.48, 2.50, 0.51],
        [0., 0., 90.],
        "#574a3a",
    );
    for side in [-1., 1.] {
        for (end, diameter, color) in [
            (1.251, 0.415, "#a68a63"),
            (1.261, 0.329, "#795e44"),
            (1.271, 0.257, "#b1936b"),
        ] {
            shape(
                &mut m,
                "cylinder",
                [side * end, 0.24, -0.015],
                [diameter, 0.014, diameter * 0.94],
                [0., 0., 90.],
                color,
            );
        }
        axis(
            &mut m,
            "cone",
            [side * 1.280, 0.21, -0.100],
            [side * 1.280, 0.267, -0.008],
            [0.011, 0.036],
            "#71583f",
        );
    }
    for (from, to, width) in [
        ([-0.72, 0.31, 0.04], [-0.93, 0.64, 0.29], 0.14),
        ([0.24, 0.33, -0.09], [0.49, 0.56, -0.39], 0.18),
        ([0.66, 0.25, 0.13], [0.96, 0.31, 0.46], 0.14),
    ] {
        let broken = std::array::from_fn(|i| from[i] + (to[i] - from[i]) * 0.88);
        axis(&mut m, "cylinder", from, broken, [width, width], "#665440");
        axis(
            &mut m,
            "cone",
            broken,
            to,
            [width * 0.88, width * 0.79],
            "#a88c63",
        );
    }
    for (p, s, r, color) in [
        (
            [-0.73, 0.45, -0.07],
            [0.66, 0.09, 0.29],
            [13., 0., -2.],
            "#637047",
        ),
        (
            [-0.29, 0.45, -0.10],
            [0.54, 0.095, 0.23],
            [22., 0., 6.],
            "#75804d",
        ),
        (
            [0.63, 0.45, 0.013],
            [0.61, 0.09, 0.27],
            [-9., 0., 1.],
            "#5b6c43",
        ),
        (
            [-0.47, 0.29, 0.235],
            [1.23, 0.065, 0.04],
            [0., -1., -2.],
            "#6b5944",
        ),
        (
            [0.35, 0.19, 0.247],
            [1.50, 0.039, 0.033],
            [0., 1., 1.],
            "#463c32",
        ),
    ] {
        shape(&mut m, "sphere", p, s, r, color);
    }
    m
}

pub fn models() -> Vec<Prefab> {
    vec![sword_fern(), meadow_grass(), moss_rock(), fallen_log()]
}
