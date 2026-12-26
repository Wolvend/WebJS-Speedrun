use super::*;
const BARK: &str = "#614634";
const LEAF: [&str; 4] = ["#405c3b", "#657b39", "#865432", "#304937"];
const ROCK: [&str; 4] = ["#706c5f", "#967056", "#625f61", "#7b8178"];
pub(super) const RECIPES: &[Recipe] = &[
    (
        "wood-fir",
        "tree evergreen pine conifer spruce alpine forest woodland",
        |m, i| {
            let h = [6., 9., 5., 12.][i];
            m.part(
                "trunk",
                "cylinder",
                [0., h * 0.25, 0.],
                [h * 0.046, h * 0.5, h * 0.046],
                BARK,
                0,
            );
            for k in 0..(4 + i) {
                let t = k as f32 / (3 + i) as f32;
                let d = h * (0.48 - 0.31 * t) * [1., 0.83, 1.18, 0.65][i];
                m.part(
                    "needles",
                    "cone",
                    [0., h * (0.43 + t * 0.47), 0.],
                    [d, h * (0.50 - 0.3 * t), d * 0.92],
                    ["#193a32", "#255042", "#30604a", "#436a4c"][(t * 3.) as usize],
                    if k == 0 || k == 3 + i || k == 2 { 0 } else { 1 },
                );
            }
        },
    ),
    (
        "wood-oak",
        "tree broadleaf deciduous orchard forest garden park",
        |m, i| {
            let h = [4.5, 6., 8., 5.5][i];
            m.part(
                "trunk",
                "cylinder",
                [0., h * 0.29, 0.],
                [h * 0.066, h * 0.58, h * 0.066],
                BARK,
                0,
            );
            m.part(
                "crown",
                "sphere",
                [0., h * 0.72, 0.],
                [h * 0.73, h * 0.56, h * 0.63],
                LEAF[i],
                0,
            );
            for j in 0..(4 + i) {
                let a = j as f32 * 137.51;
                let (x, z) = a.to_radians().sin_cos();
                let y = h * (0.53 + 0.09 * (j % 3) as f32);
                m.rot(
                    "branch",
                    "cylinder",
                    [x * h * 0.14, y * 0.8, z * h * 0.14],
                    [h * 0.026, h * 0.42, h * 0.026],
                    [0., (90. - a) % 360., -46.],
                    BARK,
                    2,
                );
                m.part(
                    "crown",
                    "sphere",
                    [x * h * 0.27, y, z * h * 0.27],
                    [h * 0.46, h * 0.36, h * 0.41],
                    if j % 2 == 0 {
                        LEAF[i]
                    } else {
                        ["#537147", "#7b8947", "#ad753c", "#40583d"][i]
                    },
                    1,
                );
            }
        },
    ),
    (
        "wood-palm",
        "tree tropical beach rainforest waterfront island fronds",
        |m, i| {
            let h = [4., 7., 6., 9.][i];
            m.part(
                "trunk",
                "cylinder",
                [0., h / 2., 0.],
                [0.28, h, 0.28],
                BARK,
                0,
            );
            for k in 0..10 {
                let a = k as f32 * 137.508;
                let (x, z) = a.to_radians().sin_cos();
                let l = 1.35 + i as f32 * 0.23;
                let rise = if k % 2 == 0 { 0.22 } else { -0.26 };
                m.rot(
                    "fronds",
                    "sphere",
                    [x * l * 0.5, h + rise, z * l * 0.5],
                    [l * 1.3, 0.15, 0.5],
                    [0., (90. - a) % 360., (2. * rise / l).atan().to_degrees()],
                    if rise < 0. { "#345736" } else { "#528345" },
                    if k < 5 { 0 } else { 1 },
                );
            }
        },
    ),
    (
        "geo-outcrop",
        "rock boulder granite formation stone cliff mountain crag",
        |m, i| {
            for k in 0..(5 + i) {
                let a = k as f32 * 137.5;
                let (x, z) = a.to_radians().sin_cos();
                let t = k as f32 / (4 + i) as f32;
                let h = (1. - 0.8 * t) * [1.3, 2.7, 0.84, 4.2][i];
                let w = (1. - 0.55 * t) * [1.8, 1.5, 2.8, 1.2][i];
                m.rot(
                    "rock",
                    "box",
                    [x * t * 1.55, h * 0.37, z * t * 1.2],
                    [w, h, w * 0.83],
                    [9. + i as f32 * 3., a % 75., -13. + t * 20.],
                    if k % 3 == 2 { "#59554c" } else { ROCK[i] },
                    if k < 3 { 0 } else { 1 },
                );
            }
        },
    ),
    (
        "garden-planter",
        "garden street pot planter flower landscaping shrub bush",
        |m, i| {
            let w = [0.65, 1.2, 1.75, 2.4][i];
            let shape = if i == 0 { "cylinder" } else { "box" };
            m.part("pot", shape, [0., 0.21, 0.], [w, 0.42, 0.65], ROCK[i], 0);
            m.part(
                "rim",
                shape,
                [0., 0.42, 0.],
                [w + 0.05, 0.08, 0.7],
                "#b7ad9c",
                1,
            );
            m.part(
                "soil",
                shape,
                [0., 0.46, 0.],
                [w - 0.08, 0.018, 0.57],
                "#352a24",
                1,
            );
            for j in 0..=i {
                let x = (j as f32 - i as f32 * 0.5) * 0.56;
                m.part(
                    "leaves",
                    "sphere",
                    [x, 0.62, 0.],
                    [0.66, 0.56, 0.62],
                    LEAF[i],
                    0,
                );
                for side in [-1., 1.] {
                    m.part(
                        "flowers",
                        "sphere",
                        [x + side * 0.14, 0.84, side * 0.09],
                        [0.15, 0.14, 0.16],
                        "#dc9661",
                        2,
                    );
                }
            }
        },
    ),
    (
        "geo-column",
        "stone basalt pillar volcanic cliffs canyon rock formation",
        |m, i| {
            for j in 0..(5 + i) {
                let h = 1.6 + i as f32 * 0.7 + (j as f32 * 2.1).sin() * 0.62;
                let x = (j as f32 - 2. - i as f32 / 2.) * 0.51;
                let z = if j % 2 == 0 { 0.2 } else { -0.08 };
                m.rot(
                    "stone",
                    "box",
                    [x, h / 2., z],
                    [0.61, h, 0.88],
                    [0., (j % 3) as f32 * 11., 0.],
                    ROCK[i],
                    0,
                );
                m.part("cap", "box", [x, h, z], [0.57, 0.05, 0.8], "#928b7a", 1);
            }
        },
    ),
];
