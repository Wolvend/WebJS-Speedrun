//! Trees and reeds for water edges, walks, and wet ground.
use super::*;

fn landscape(id: &str, name: &str) -> Prefab {
    Prefab {
        id: id.into(),
        name: name.into(),
        category: "Landscape".into(),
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

fn member(m: &mut Prefab, kind: &str, base: V, tip: V, cross: [f32; 2], color: &str) {
    let [dx, dy, dz] = std::array::from_fn(|i| tip[i] - base[i]);
    let rise = dy.hypot(dz);
    shape(
        m,
        kind,
        std::array::from_fn(|i| (base[i] + tip[i]) * 0.5),
        [cross[0], dx.hypot(rise), cross[1]],
        [
            dz.atan2(dy).to_degrees(),
            0.,
            (-dx).atan2(rise).to_degrees(),
        ],
        color,
    );
}

fn limb(m: &mut Prefab, base: V, tip: V, diameter: f32, color: &str) {
    member(m, "cylinder", base, tip, [diameter; 2], color);
}

fn willow() -> Prefab {
    let mut m = landscape("river-willow", "Weeping river willow");
    let bark = "#645943";
    let young = "#78664c";
    for (base, tip, diameter, tint) in [
        ([0., 0., 0.], [0., 0.84, 0.], 0.96, bark),
        ([0., 0.75, 0.], [0.25, 2.3, -0.08], 0.78, bark),
        ([0.22, 2.16, -0.07], [0.46, 4.09, -0.4], 0.58, bark),
        ([0.42, 3.97, -0.38], [0.03, 5.29, -0.23], 0.34, young),
        ([0.02, 5.19, -0.24], [0.44, 6.4, -0.5], 0.19, young),
        ([0.23, 2.19, -0.07], [-1.32, 3.83, 0.17], 0.43, bark),
        ([-1.21, 3.73, 0.14], [-2.49, 4.73, 0.56], 0.26, young),
        ([-2.38, 4.66, 0.5], [-3.06, 4.47, 0.68], 0.135, young),
        ([0.36, 3.49, -0.29], [1.77, 4.95, -0.3], 0.42, bark),
        ([1.67, 4.85, -0.3], [2.86, 5.29, -0.84], 0.25, young),
        ([0.08, 4.99, -0.2], [-1.0, 5.78, -1.32], 0.28, young),
        ([-0.91, 5.69, -1.21], [-2.06, 5.87, -1.99], 0.15, young),
        ([0.38, 3.79, -0.34], [0.66, 4.75, 1.42], 0.33, bark),
        ([0.64, 4.68, 1.33], [1.28, 5.06, 2.35], 0.21, young),
        ([-0.42, 2.87, 0.03], [-1.28, 4.1, 1.36], 0.28, young),
    ] {
        limb(&mut m, base, tip, diameter, tint);
    }

    let leaf = ["#4a654c", "#687f5b", "#778e65", "#879b72", "#597457"];
    // Overlapping, bending curtains leave sightlines to the spreading limbs.
    for (i, (x, y, z, length, width, drift)) in [
        (-2.86, 4.84, 0.65, 2.84, 1.27, -0.63),
        (-2.20, 5.31, 1.34, 3.24, 1.41, -0.52),
        (-1.58, 5.39, -1.78, 3.17, 1.42, -0.66),
        (-0.91, 6.12, -1.27, 3.49, 1.68, -0.23),
        (0.22, 6.61, -0.39, 3.09, 1.76, 0.37),
        (1.18, 5.97, -0.81, 3.13, 1.46, 0.83),
        (2.36, 5.59, -0.75, 3.38, 1.54, 0.71),
        (1.30, 5.21, 2.06, 2.82, 1.31, 0.44),
        (0.33, 5.40, 1.46, 3.42, 1.46, 0.19),
        (-0.68, 5.32, 1.75, 2.53, 1.16, -0.39),
    ]
    .into_iter()
    .enumerate()
    {
        let head = [x, y + 0.48, z];
        let shoulder = [x - drift * 0.32, y - length * 0.39, z + 0.12];
        let tip = [x + drift, y - length, z + 0.28];
        let whisk = [x + drift * 0.61 + 0.18, y - length * 0.77, z - 0.27];
        member(
            &mut m,
            "sphere",
            shoulder,
            head,
            [width, width * 0.86],
            leaf[(i * 3 + 1) % 5],
        );
        member(
            &mut m,
            "sphere",
            tip,
            [x - 0.17, y - length * 0.23, z + 0.16],
            [width * 0.64, width * 0.58],
            leaf[(i + 2) % 5],
        );
        member(
            &mut m,
            "sphere",
            whisk,
            [x + 0.27, y - length * 0.04, z - 0.2],
            [width * 0.58, width * 0.42],
            leaf[(i * 2 + 3) % 5],
        );
    }
    m
}

fn poplar() -> Prefab {
    let mut m = landscape("column-poplar", "Columnar street poplar");
    let bark = "#6f6455";
    for (base, tip, diameter) in [
        ([0., 0., 0.], [0., 2.28, 0.], 0.48),
        ([0., 2.17, 0.], [0.13, 4.4, -0.11], 0.36),
        ([0.13, 4.32, -0.11], [0.28, 6.87, -0.07], 0.26),
        ([0.27, 6.71, -0.07], [0.16, 9.91, 0.16], 0.124),
        ([0.05, 2.91, -0.05], [-0.57, 5.24, 0.22], 0.17),
        ([0.1, 3.4, -0.08], [0.86, 5.69, 0.25], 0.15),
        ([0.16, 4.73, -0.1], [0.55, 7.11, -0.71], 0.12),
        ([0.15, 4.63, -0.1], [-0.28, 6.67, 0.56], 0.14),
        ([0.28, 6.15, -0.08], [-0.43, 8.54, -0.25], 0.089),
    ] {
        limb(&mut m, base, tip, diameter, bark);
    }
    let leaf = ["#3c603b", "#577243", "#6d874c", "#799355", "#446443"];
    for (tier, (height, spread, count)) in [
        (3.54, 0.61, 4),
        (4.47, 0.7, 5),
        (5.63, 0.68, 5),
        (6.76, 0.56, 5),
        (7.83, 0.46, 4),
        (8.83, 0.33, 4),
        (9.59, 0.22, 2),
    ]
    .into_iter()
    .enumerate()
    {
        for i in 0..count {
            let angle = i as f32 * std::f32::consts::TAU / count as f32 + tier as f32 * 0.64;
            let (z, x) = angle.sin_cos();
            let offset = (i % 3) as f32 * 0.12;
            let p = [0.14 + spread * x, height + offset, spread * z * 0.89];
            let size = [
                spread * (1.92 + offset),
                (1.65 + spread * 0.75 - tier as f32 * 0.126) * (1. - offset * 0.59),
                spread * (1.57 + offset),
            ];
            shape(
                &mut m,
                "sphere",
                p,
                size,
                [4. + z * 15., angle.to_degrees(), -x * 16.],
                leaf[(tier + 2 * i) % 5],
            );
        }
    }
    m
}

fn rushes() -> Prefab {
    let mut m = landscape("rushes", "Shore rushes and seed heads");
    let stem = ["#4b613f", "#647448", "#718655", "#556f47"];
    limb(&mut m, [0., 0., 0.], [0., 0.14, 0.], 0.11, stem[0]);
    for (i, (x, z, bend, reach, h)) in [
        (-0.20, 0.11, -0.25, 0.17, 0.87),
        (-0.17, -0.14, -0.16, -0.17, 1.24),
        (-0.10, 0.19, -0.02, 0.19, 1.16),
        (-0.06, -0.10, -0.07, 0.05, 1.39),
        (0.01, 0.02, 0.01, 0.07, 1.49),
        (0.08, 0.12, 0.10, 0.19, 1.03),
        (0.13, -0.12, 0.26, -0.19, 1.35),
        (0.21, 0.03, 0.26, 0.03, 1.12),
        (0.18, 0.18, 0.21, 0.25, 0.82),
        (-0.13, -0.21, -0.06, -0.20, 0.97),
        (0.08, -0.22, 0.21, -0.24, 1.11),
    ]
    .into_iter()
    .enumerate()
    {
        let mid = [x + bend * 0.28, h * 0.57, z + reach * 0.45];
        let tip = [x + bend, h, z + reach];
        limb(&mut m, [x, 0.055, z], mid, 0.025, stem[i % 4]);
        limb(
            &mut m,
            [mid[0], mid[1] - 0.018, mid[2]],
            tip,
            0.017,
            stem[(i + 1) % 4],
        );
        let side = if i % 2 == 0 { 1. } else { -1. };
        member(
            &mut m,
            "sphere",
            [x + bend * 0.24, h * 0.26, z + reach * 0.27],
            [x + bend * 0.8 + side * 0.19, h * 0.76, z + reach * 0.76],
            [0.068, 0.023],
            stem[(i + 2) % 4],
        );
        if i % 3 != 2 {
            let head = [x + bend * 0.91, h - 0.024, z + reach * 0.95];
            member(
                &mut m,
                "sphere",
                [
                    head[0] - bend * 0.14,
                    head[1] - 0.14,
                    head[2] - reach * 0.14,
                ],
                head,
                [0.048, 0.048],
                ["#736045", "#836a46", "#8c7950"][i % 3],
            );
        }
    }
    m
}

fn verge_grass() -> Prefab {
    let mut m = landscape("verge-grass", "Wavy verge grasses");
    let blade = ["#687945", "#788651", "#4f6a46", "#8d894f"];
    shape(
        &mut m,
        "sphere",
        [0., 0.041, 0.],
        [0.51, 0.082, 0.42],
        [0.; 3],
        "#586446",
    );
    for (i, (x, z, bend, drift, height)) in [
        (-0.19, 0.04, -0.15, 0.1, 0.36),
        (-0.12, -0.07, -0.08, -0.11, 0.50),
        (-0.07, 0.12, -0.07, 0.13, 0.43),
        (-0.03, -0.10, -0.06, -0.03, 0.618),
        (0.02, 0.03, 0.08, 0.065, 0.574),
        (0.07, -0.11, 0.13, -0.12, 0.469),
        (0.115, 0.10, 0.14, 0.048, 0.385),
        (0.16, -0.01, 0.185, -0.068, 0.34),
        (0.21, 0.055, 0.14, 0.11, 0.289),
    ]
    .into_iter()
    .enumerate()
    {
        let knee = [x + bend * 0.23, height * 0.58, z + drift * 0.39];
        let upper = [x + bend * 0.79, height * 0.89, z + drift * 0.74];
        let tip = [x + bend, height, z + drift];
        member(
            &mut m,
            "sphere",
            [x, 0.036, z],
            [knee[0], knee[1] + 0.042, knee[2]],
            [0.041, 0.021],
            blade[i % 4],
        );
        limb(
            &mut m,
            [knee[0], knee[1] - 0.01, knee[2]],
            upper,
            0.012,
            blade[(i + 1) % 4],
        );
        member(
            &mut m,
            "sphere",
            [upper[0] - bend * 0.06, upper[1] - 0.028, upper[2]],
            tip,
            [0.038, 0.024],
            ["#ae9a68", "#968956", "#c3ae76"][i % 3],
        );
    }
    m
}

fn rain_garden() -> Prefab {
    let mut m = landscape("rain-garden", "Curbside rain garden");
    let soil = "#716352";
    shape(
        &mut m,
        "box",
        [0., 0.045, 0.],
        [1.25, 0.09, 2.25],
        [0.; 3],
        soil,
    );
    for end in [-1.125, 1.125] {
        shape(
            &mut m,
            "cylinder",
            [0., 0.045, end],
            [1.25, 0.09, 1.25],
            [0.; 3],
            soil,
        );
    }
    shape(
        &mut m,
        "sphere",
        [0., 0.086, 0.],
        [0.67, 0.052, 2.81],
        [0.; 3],
        "#514e43",
    );

    let stone = ["#9e9982", "#797c6d", "#8f8d7e"];
    // Group cobbles where runoff enters and leaves the depression.
    for (i, (x, z, w, d)) in [
        (-0.26, -1.34, 0.29, 0.25),
        (0.035, -1.49, 0.26, 0.26),
        (0.23, -1.34, 0.29, 0.28),
        (-0.43, -0.71, 0.27, 0.32),
        (0.43, -0.29, 0.24, 0.32),
        (-0.42, 0.67, 0.29, 0.28),
        (-0.20, 1.40, 0.30, 0.26),
        (0.15, 1.40, 0.33, 0.28),
    ]
    .into_iter()
    .enumerate()
    {
        shape(
            &mut m,
            "sphere",
            [x, 0.105, z],
            [w, 0.125 + (i % 3) as f32 * 0.019, d],
            [0., i as f32 * 31., 0.],
            stone[i % 3],
        );
    }

    let shoots = ["#3f644f", "#638354", "#7d8e58", "#617a61"];
    for (i, (x, z, h)) in [
        (-0.28, -0.99, 0.46),
        (0.26, -0.77, 0.64),
        (-0.15, -0.37, 0.55),
        (0.18, 0.27, 0.46),
        (-0.29, 0.76, 0.63),
        (0.23, 1.02, 0.49),
    ]
    .into_iter()
    .enumerate()
    {
        let side = if i % 2 == 0 { 1. } else { -1. };
        for (j, (dx, dz, scale, blade)) in [
            (-0.21, 0.19, 0.78, 0.085),
            (0.045, -0.075, 1., 0.067),
            (0.19, 0.26, 0.69, 0.094),
        ]
        .into_iter()
        .enumerate()
        {
            member(
                &mut m,
                "sphere",
                [x, 0.088, z],
                [x + dx * side, h * scale, z + dz],
                [blade, 0.033],
                shoots[(i + j) % 4],
            );
        }
    }
    m
}

pub fn models() -> Vec<Prefab> {
    vec![willow(), poplar(), rushes(), verge_grass(), rain_garden()]
}
