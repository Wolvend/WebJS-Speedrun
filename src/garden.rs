//! Hand-built stonework, orchard planting, and village infrastructure.
use super::district::panel;
use super::*;

const STONE: [&str; 5] = ["#817b6e", "#9a907d", "#6f7065", "#a39a86", "#928976"];
const BARK: &str = "#624b37";
const TIMBER: &str = "#614837";

fn prefab(id: &str, name: &str) -> Prefab {
    Prefab {
        id: id.into(),
        name: name.into(),
        category: "Village grounds".into(),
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

fn dry_stone_wall() -> Prefab {
    let mut m = prefab("dry-stone-wall", "Dry stone wall");
    panel(&mut m, [0., 0.42, 0.], [3.56, 0.84, 0.34], "#514d43");
    let courses: [(&[f32], f32, f32, f32); 4] = [
        (&[0.57, 0.49, 0.64, 0.48, 0.67, 0.75], 0., 0.25, 0.61),
        (
            &[0.36, 0.68, 0.52, 0.72, 0.54, 0.48, 0.30],
            0.25,
            0.25,
            0.55,
        ),
        (&[0.54, 0.57, 0.49, 0.60, 0.68, 0.72], 0.5, 0.25, 0.49),
        (
            &[0.41, 0.45, 0.52, 0.49, 0.56, 0.59, 0.58],
            0.75,
            0.23,
            0.62,
        ),
    ];
    for (course, (widths, bottom, height, depth)) in courses.into_iter().enumerate() {
        let mut edge = -1.8;
        for (i, &width) in widths.iter().enumerate() {
            let left = edge + if i == 0 { 0. } else { 0.011 };
            edge += width;
            let right = edge - if i + 1 == widths.len() { 0. } else { 0.011 };
            let offset = ((i * 3 + course) % 5) as f32 - 2.;
            let variation = if course == 0 { 0. } else { offset * 0.015 };
            shape(
                &mut m,
                "box",
                [
                    (left + right) * 0.5,
                    bottom + (height + variation) * 0.5,
                    offset * 0.016,
                ],
                [
                    right - left,
                    height - 0.012 + variation,
                    depth + offset * 0.025,
                ],
                [if course > 0 { offset * 2.5 } else { 0. }, 0., 0.],
                STONE[(i * 2 + course) % STONE.len()],
            );
        }
    }
    m
}

fn limb(m: &mut Prefab, from: V, to: V, width: f32) {
    let [x, y, z] = std::array::from_fn(|i| to[i] - from[i]);
    shape(
        m,
        "cylinder",
        std::array::from_fn(|i| (from[i] + to[i]) * 0.5),
        [width, x.hypot(y.hypot(z)), width],
        [
            z.atan2(y).to_degrees(),
            0.,
            -x.atan2(y.hypot(z)).to_degrees(),
        ],
        BARK,
    );
}

fn orchard_tree() -> Prefab {
    let mut m = prefab("orchard-tree", "Orchard apple tree");
    shape(
        &mut m,
        "cylinder",
        [0., 0.66, 0.],
        [0.34, 1.32, 0.34],
        [0.; 3],
        BARK,
    );
    let fork = [0.10, 1.9, -0.12];
    limb(&mut m, [0., 1.15, 0.], fork, 0.29);
    let branches = [
        (
            [-0.79, 2.63, 0.13],
            [-1.35, 3.18, 0.28],
            [-0.65, 3.32, -0.50],
        ),
        ([0.80, 2.59, 0.34], [1.34, 3.18, 0.58], [0.79, 3.31, -0.10]),
        (
            [0.19, 2.71, -0.77],
            [0.42, 3.42, -1.20],
            [-0.38, 3.36, -0.96],
        ),
        ([-0.19, 2.63, 0.67], [-0.33, 3.30, 1.10], [0.30, 3.48, 0.71]),
    ];
    for (joint, tip, spur) in branches {
        limb(&mut m, fork, joint, 0.19);
        limb(&mut m, joint, tip, 0.105);
        limb(&mut m, joint, spur, 0.083);
    }
    let crown = [
        ([-1.13, 3.31, 0.23], [1.52, 1.19, 1.42], "#52683e"),
        ([-0.68, 3.60, -0.44], [1.54, 1.43, 1.39], "#6b7b42"),
        ([0.44, 3.49, -1.04], [1.65, 1.29, 1.33], "#566e3f"),
        ([1.15, 3.29, 0.43], [1.54, 1.19, 1.50], "#60743e"),
        ([0.70, 3.60, -0.13], [1.66, 1.39, 1.54], "#687c46"),
        ([-0.24, 3.42, 0.94], [1.65, 1.32, 1.52], "#556c43"),
        ([-0.04, 3.86, 0.17], [1.95, 1.28, 1.74], "#718249"),
        ([-0.49, 3.23, -0.92], [1.08, 0.96, 1.34], "#495e37"),
    ];
    for (p, s, color) in crown {
        shape(&mut m, "sphere", p, s, [0.; 3], color);
    }
    let apples = [
        [-1.56, 3.13, 0.72],
        [-0.96, 2.91, 0.68],
        [-1.67, 3.49, 0.24],
        [-0.85, 3.20, -1.36],
        [-0.56, 3.62, -1.39],
        [0.27, 3.12, -1.54],
        [0.97, 3.37, -1.13],
        [1.62, 3.22, 0.99],
        [1.74, 3.58, 0.60],
        [0.88, 2.91, 0.85],
        [0.30, 3.16, 1.58],
        [-0.71, 3.26, 1.53],
        [0.08, 3.62, 1.54],
        [-0.32, 2.84, 1.06],
    ];
    for (i, p) in apples.into_iter().enumerate() {
        let color = ["#af4336", "#c05c3e", "#c99b4f"][i % 3];
        shape(&mut m, "sphere", p, [0.17, 0.16, 0.17], [0.; 3], color);
    }
    m
}

fn village_well() -> Prefab {
    let mut m = prefab("village-well", "Timber-roofed village well");
    shape(
        &mut m,
        "cylinder",
        [0., 0.046, 0.],
        [1.54, 0.092, 1.54],
        [0.; 3],
        "#3d514d",
    );
    for (course, (y, radius, width, height, depth)) in [
        (0.15, 0.79, 0.55, 0.30, 0.34),
        (0.44, 0.79, 0.55, 0.28, 0.32),
        (0.66, 0.80, 0.58, 0.16, 0.42),
    ]
    .into_iter()
    .enumerate()
    {
        for i in 0..9 {
            let angle = i as f32 * 40. + course as f32 * 20.;
            let (sin, cos) = angle.to_radians().sin_cos();
            shape(
                &mut m,
                "box",
                [sin * radius, y, cos * radius],
                [width, height, depth],
                [0., angle, 0.],
                STONE[(i + course * 3) % STONE.len()],
            );
        }
    }
    for x in [-0.76, 0.76] {
        panel(&mut m, [x, 1.58, 0.], [0.18, 1.91, 0.20], TIMBER);
        shape(
            &mut m,
            "box",
            [x * 0.79, 2.12, 0.],
            [0.13, 0.47, 0.13],
            [0., 0., x.signum() * 42.],
            "#7e5b41",
        );
    }
    panel(&mut m, [0., 2.47, 0.], [1.94, 0.16, 0.20], TIMBER);
    for side in [-1., 1.] {
        shape(
            &mut m,
            "box",
            [0., 2.66, side * 0.51],
            [2.31, 0.12, 1.21],
            [side * 32., 0., 0.],
            "#775044",
        );
        shape(
            &mut m,
            "box",
            [0., 2.53, side * 0.79],
            [2.36, 0.073, 0.25],
            [side * 32., 0., 0.],
            "#996858",
        );
        panel(&mut m, [0., 2.32, side * 0.99], [2.33, 0.13, 0.088], TIMBER);
    }
    panel(&mut m, [0., 3.01, 0.], [2.37, 0.10, 0.19], "#543e39");
    shape(
        &mut m,
        "cylinder",
        [0., 1.63, 0.],
        [0.13, 1.68, 0.13],
        [0., 0., 90.],
        TIMBER,
    );
    shape(
        &mut m,
        "cylinder",
        [0.09, 1.29, 0.],
        [0.028, 0.67, 0.028],
        [0.; 3],
        "#b29a74",
    );
    shape(
        &mut m,
        "cylinder",
        [0.09, 0.86, 0.],
        [0.29, 0.24, 0.29],
        [0.; 3],
        "#775a45",
    );
    shape(
        &mut m,
        "cylinder",
        [0.09, 0.98, 0.],
        [0.30, 0.035, 0.30],
        [0.; 3],
        "#3f4544",
    );
    m
}

pub fn models() -> Vec<Prefab> {
    vec![dry_stone_wall(), orchard_tree(), village_well()]
}
