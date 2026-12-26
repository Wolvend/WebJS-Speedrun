//! Small authored construction recipes, expanded only once at catalog load.
use super::district::panel as b;
use super::*;
const IRON: &str = "#34454c";
const TRIM: &str = "#afbab4";
const BRASS: &str = "#b17c43";
const DARK: &str = "#192d34";
const LIGHT: &str = "#ffc478";
const OAK: &str = "#ab754c";
fn shape(m: &mut Prefab, kind: &str, p: V, s: V, r: V, c: &str) {
    m.parts.push(Part {
        shape: kind.into(),
        p,
        s,
        r,
        color: c.into(),
    });
}
fn post(m: &mut Prefab, p: V, w: f32, h: f32, c: &str) {
    shape(m, "cylinder", p, [w, h, w], [0.; 3], c)
}
fn disk(m: &mut Prefab, p: V, w: f32, h: f32, c: &str) {
    shape(m, "cylinder", p, [w, h, w], [90., 0., 0.], c)
}
fn vent(m: &mut Prefab, [x, y, z]: V, w: f32, n: usize) {
    b(m, [x, y, z], [w, n as f32 * 0.055, 0.024], DARK);
    for i in 0..n {
        b(
            m,
            [x, y + (i as f32 - (n - 1) as f32 * 0.5) * 0.055, z - 0.019],
            [w * 0.96, 0.022, 0.04],
            IRON,
        );
    }
}
fn gauge(m: &mut Prefab, [x, y, z]: V) {
    post(m, [x, y - 0.12, z], 0.055, 0.23, BRASS);
    disk(m, [x, y, z], 0.212, 0.094, IRON);
    disk(m, [x, y, z - 0.05], 0.174, 0.016, "#efe1bf");
    shape(
        m,
        "box",
        [x + 0.019, y + 0.019, z - 0.061],
        [0.012, 0.082, 0.01],
        [0., 0., -43.],
        DARK,
    );
}
fn leaves(m: &mut Prefab, [x, y, z]: V, size: f32) {
    for i in 0..7 {
        let a = i as f32 * 2.4;
        let r = size * (0.23 + 0.08 * (i % 3) as f32);
        shape(
            m,
            "sphere",
            [
                x + a.cos() * r,
                y + size * (i % 3) as f32 * 0.18,
                z + a.sin() * r,
            ],
            [size * 0.69, size * 0.58, size * 0.62],
            [0., i as f32 * 27., 12.],
            ["#435834", "#677840", "#2f5443"][i % 3],
        );
    }
}
fn branch(m: &mut Prefab, base: V, tip: V, width: f32, color: &str) {
    let [dx, dy, dz] = std::array::from_fn(|i| tip[i] - base[i]);
    // Rotate the cylinder's local Y axis onto the branch direction.
    let rise = dy.hypot(dz);
    shape(
        m,
        "cylinder",
        std::array::from_fn(|i| (base[i] + tip[i]) * 0.5),
        [width, dx.hypot(rise), width],
        [
            dz.atan2(dy).to_degrees(),
            0.,
            (-dx).atan2(rise).to_degrees(),
        ],
        color,
    );
}

fn shade_tree(m: &mut Prefab) {
    m.parts.clear();
    let bark = "#77583e";
    let twig = "#826449";
    branch(m, [0., 0., 0.], [0., 1.11, 0.], 0.236, bark);
    branch(m, [0., 1.04, 0.], [-0.11, 1.94, 0.07], 0.194, bark);
    branch(m, [-0.10, 1.87, 0.06], [0.16, 2.88, 0.03], 0.127, bark);
    branch(m, [-0.07, 1.63, 0.04], [-0.72, 2.35, -0.17], 0.115, bark);
    branch(m, [-0.65, 2.27, -0.14], [-1.00, 2.58, -0.26], 0.063, twig);
    branch(m, [-0.10, 1.89, 0.06], [0.76, 2.39, 0.42], 0.112, bark);
    branch(m, [0.52, 2.26, 0.32], [1.04, 2.56, 0.39], 0.064, twig);
    branch(m, [-0.05, 2.06, 0.06], [0.05, 2.67, -0.69], 0.10, bark);
    branch(m, [-0.08, 1.94, 0.08], [-0.31, 2.39, 0.66], 0.087, twig);
    branch(m, [0.08, 2.57, 0.04], [0.52, 2.97, -0.24], 0.063, twig);

    // Different crown heights leave gaps between the low limbs and upright leader.
    let greens = ["#34543a", "#486641", "#5b7642", "#6d824a"];
    for (p, s, r, tint) in [
        ([-0.76, 2.52, -0.21], [1.16, 0.42, 0.75], [9., 17., 15.], 0),
        (
            [-0.94, 2.68, -0.16],
            [0.87, 0.37, 0.56],
            [-7., -19., -12.],
            2,
        ),
        ([-0.63, 2.77, -0.34], [0.85, 0.36, 0.59], [13., -31., 9.], 1),
        ([-1.13, 2.57, -0.06], [0.48, 0.25, 0.34], [6., 37., -19.], 2),
        ([0.76, 2.51, 0.44], [1.14, 0.43, 0.73], [-5., 9., 10.], 0),
        ([0.88, 2.68, 0.50], [1.03, 0.34, 0.64], [12., -29., 11.], 2),
        ([0.52, 2.71, 0.37], [0.78, 0.41, 0.65], [9., 32., -12.], 1),
        ([1.15, 2.72, 0.33], [0.47, 0.25, 0.44], [14., -45., 13.], 3),
        ([-0.27, 2.48, 0.67], [0.79, 0.37, 0.67], [22., 10., -10.], 0),
        (
            [-0.40, 2.60, 0.78],
            [0.67, 0.30, 0.50],
            [-17., -21., 16.],
            2,
        ),
        ([0.07, 2.71, -0.61], [0.86, 0.46, 0.71], [17., -30., -7.], 0),
        ([-0.08, 2.88, -0.67], [0.66, 0.33, 0.65], [11., 49., 14.], 1),
        ([0.26, 2.85, -0.74], [0.49, 0.27, 0.46], [-10., 18., 22.], 2),
        ([0.11, 2.90, 0.03], [1.05, 0.47, 0.72], [-11., 19., 6.], 0),
        ([0.21, 3.12, 0.11], [0.84, 0.44, 0.62], [13., -16., 20.], 2),
        (
            [-0.15, 3.03, 0.13],
            [0.64, 0.41, 0.56],
            [-14., 24., -17.],
            1,
        ),
        ([0.50, 3.08, -0.22], [0.68, 0.31, 0.55], [13., -32., 9.], 3),
    ] {
        shape(m, "sphere", p, s, r, greens[tint]);
    }
}

pub fn refine(m: &mut Prefab) {
    let both = [-1., 1.];
    match m.id.as_str() {
        "pump-room" => {
            for z in [-3.34, 0., 3.27] {
                for d in both {
                    b(m, [d * 2.36, 1.76, z], [0.19, 3.26, 0.21], IRON);
                }
                b(m, [0., 3.24, z], [4.8, 0.26, 0.22], IRON);
                b(m, [0., 3.07, z], [1.81, 0.08, 0.16], LIGHT);
            }
            for x in [-1.6, 1.6] {
                post(m, [x, 1.42, 2.6], 0.82, 2.55, "#617c79");
                for y in [0.33, 1.4, 2.59] {
                    post(m, [x, y, 2.6], 0.88, 0.1, IRON);
                }
                post(m, [x, 2.91, 2.6], 0.2, 0.53, BRASS);
                gauge(m, [x, 1.85, 2.13]);
                b(m, [x, 1.43, 2.15], [0.34, 0.18, 0.04], TRIM);
            }
            for i in 0..8 {
                b(
                    m,
                    [0., 0.145, i as f32 * 0.85 - 3.05],
                    [0.64, 0.025, 0.66],
                    IRON,
                );
            }
        }
        "observation-window" => {
            for d in both {
                b(m, [0., 1.52 + d * 0.747, -0.211], [2.28, 0.09, 0.11], TRIM);
                for i in 0..7 {
                    disk(
                        m,
                        [-1.05 + i as f32 * 0.35, 1.52 + d * 0.747, -0.274],
                        0.046,
                        0.03,
                        IRON,
                    );
                }
                b(m, [d * 0.53, 1.52, -0.201], [0.04, 1.43, 0.05], IRON);
            }
            b(m, [0., 0.68, -0.23], [2.48, 0.1, 0.34], IRON);
        }
        "circular-hatch" => {
            for i in 0..12 {
                let a = i as f32 * std::f32::consts::TAU / 12.;
                disk(
                    m,
                    [a.cos() * 0.685, 0.76 + a.sin() * 0.685, -0.115],
                    0.064,
                    0.05,
                    TRIM,
                );
                if i % 3 == 0 {
                    shape(
                        m,
                        "box",
                        [a.cos() * 0.094, 0.76 + a.sin() * 0.094, -0.2],
                        [0.19, 0.029, 0.03],
                        [0., 0., i as f32 * 30.],
                        BRASS,
                    );
                }
            }
            disk(m, [0., 0.76, -0.21], 0.09, 0.09, BRASS);
            for y in [0.48, 1.04] {
                b(m, [-0.62, y, -0.178], [0.29, 0.105, 0.09], IRON);
            }
        }
        "bridge-span" => {
            for d in both {
                for y in [0.065, 0.48] {
                    b(m, [0., y, d * 0.84], [5., 0.068, 0.085], IRON);
                }
                for i in 0..10 {
                    let x = -2.25 + i as f32 * 0.5;
                    shape(
                        m,
                        "box",
                        [x, 0.27, d * 0.841],
                        [0.605, 0.048, 0.052],
                        [0., 0., if i % 2 == 0 { 38. } else { -38. }],
                        IRON,
                    );
                }
                for x in [-2.28, 2.28] {
                    b(m, [x, 0.56, d * 0.78], [0.23, 0.09, 0.13], LIGHT);
                }
            }
        }
        "street-lamp" => {
            for (y, w, h) in [
                (0.16, 0.32, 0.32),
                (0.37, 0.23, 0.16),
                (2.89, 0.18, 0.1),
                (3.36, 0.18, 0.16),
            ] {
                post(m, [0., y, 0.], w, h, IRON);
            }
            shape(
                m,
                "box",
                [0., 3.09, -0.245],
                [0.055, 0.055, 0.64],
                [38., 0., 0.],
                IRON,
            );
            b(m, [0., 3.174, -0.65], [0.32, 0.032, 0.205], LIGHT);
        }
        "pump" | "motor" | "pressure-vessel" | "compressor" => {
            let (y, z) = match m.id.as_str() {
                "motor" => (0.39, -0.38),
                "compressor" => (0.28, -0.26),
                "pressure-vessel" => (0.67, -0.51),
                _ => (0.56, -0.35),
            };
            let w = if y < 0.4 { 0.22 } else { 0.34 };
            disk(m, [0., y, z], w, 0.1, IRON);
            disk(m, [0., y, z - 0.064], w * 0.64, 0.046, BRASS);
            for i in 0..6 {
                let a = i as f32 * std::f32::consts::TAU / 6.;
                disk(
                    m,
                    [a.cos() * w * 0.41, y + a.sin() * w * 0.41, z - 0.057],
                    0.032,
                    0.038,
                    TRIM,
                );
            }
            gauge(m, [0.16, y - z + 0.11, z * 0.47]);
            if m.id == "compressor" {
                for i in 0..5 {
                    b(
                        m,
                        [-0.19 + 0.094 * i as f32, 0.711, 0.],
                        [0.042, 0.316, 0.443],
                        IRON,
                    );
                }
            }
        }
        "vent-stack" | "barrel" => {
            let barrel = m.id == "barrel";
            let w = if barrel { 0.55 } else { 0.53 };
            let h = if barrel { 0.88 } else { 1.27 };
            for y in [0.034, h - 0.023] {
                post(m, [0., y, 0.], w, 0.05, IRON);
            }
            if barrel {
                post(m, [0.13, 0.892, 0.], 0.085, 0.035, BRASS);
                b(m, [0., 0.57, -0.264], [0.16, 0.145, 0.018], "#ceb889");
            } else {
                for i in 0..4 {
                    post(m, [0., 0.91 + i as f32 * 0.082, 0.], 0.556, 0.042, TRIM);
                }
            }
        }
        "meter-box" | "door-panel" | "cabinet" => match m.id.as_str() {
            "cabinet" => {
                for x in [-0.235, 0.235] {
                    vent(m, [x, 1.43, -0.297], 0.29, 4);
                    b(m, [x, 1.16, -0.293], [0.15, 0.063, 0.027], BRASS);
                }
            }
            "meter-box" => {
                vent(m, [-0.052, 0.254, -0.152], 0.32, 3);
                for i in 0..3 {
                    disk(
                        m,
                        [-0.13 + i as f32 * 0.13, 0.441, -0.152],
                        0.048,
                        0.044,
                        [LIGHT, "#448b65", "#b44d34"][i],
                    );
                }
            }
            _ => {
                vent(m, [0., 0.4, -0.055], 0.56, 4);
                for d in both {
                    b(m, [0., 1.18 + d * 0.18, -0.08], [0.55, 0.041, 0.066], IRON);
                }
            }
        },

        "desk" => {
            b(m, [0.44, 0.412, 0.], [0.42, 0.62, 0.58], IRON);
            for i in 0..3 {
                let y = 0.22 + i as f32 * 0.197;
                b(m, [0.44, y, -0.31], [0.39, 0.18, 0.04], TRIM);
                b(m, [0.44, y + 0.02, -0.347], [0.17, 0.034, 0.045], IRON);
            }
            b(m, [0., 0.578, 0.282], [1.32, 0.29, 0.046], OAK);
        }
        "bench" | "chair" => {
            let bench = m.id == "bench";
            let w = if bench { 1.82 } else { 0.46 };
            m.parts.remove(0);
            m.parts.remove(0);
            for i in 0..4 {
                b(
                    m,
                    [0., if bench { 0.48 } else { 0.46 }, -0.18 + i as f32 * 0.12],
                    [w, 0.057, 0.106],
                    if i % 2 == 0 { OAK } else { "#926344" },
                );
            }
            for d in both {
                let x = d * if bench { 0.68 } else { 0.19 };
                b(m, [x, 0.741, 0.218], [0.045, 0.636, 0.053], IRON);
                b(m, [x, 0.417, 0.], [0.058, 0.049, 0.46], IRON);
                if bench {
                    b(m, [x, 0.68, 0.], [0.058, 0.045, 0.48], IRON);
                    b(m, [x, 0.58, -0.2], [0.05, 0.19, 0.05], IRON);
                }
            }
            for i in 0..3 {
                b(
                    m,
                    [0., 0.691 + i as f32 * 0.143, 0.18],
                    [w, 0.118, 0.046],
                    OAK,
                );
            }
        }
        "shelf" => {
            for (i, x) in [-0.41, -0.12, 0.17].into_iter().enumerate() {
                for j in 0..(i + 1) {
                    let y = 0.315 + j as f32 * 0.4;
                    b(
                        m,
                        [x, y, 0.],
                        [0.26, 0.25, 0.31],
                        ["#a68864", "#667870", "#93624e"][i],
                    );
                    b(m, [x, y + 0.091, -0.164], [0.26, 0.025, 0.03], IRON);
                    b(m, [x, y, -0.161], [0.114, 0.059, 0.015], TRIM);
                }
            }
        }
        "toolbox" | "tool-crate" => {
            let big = m.id == "tool-crate";
            let (x, y, z) = if big {
                (0.244, 0.447, 0.319)
            } else {
                (0.171, 0.346, 0.18)
            };
            for d in both {
                b(m, [x * d, y, -z], [0.074, 0.126, 0.036], TRIM);
                b(
                    m,
                    [x * d, y + 0.016, -z - 0.023],
                    [0.049, 0.035, 0.022],
                    IRON,
                );
            }
            b(m, [0., y - 0.137, -z + 0.029], [0.178, 0.074, 0.032], BRASS);
        }
        "bed" => {
            for d in both {
                for e in both {
                    post(m, [d * 0.403, 0.145, e * 0.91], 0.064, 0.29, IRON);
                }
            }
            b(m, [0., 0.65, -0.297], [0.916, 0.09, 1.38], "#46656a");
            b(m, [0., 0.697, 0.32], [0.92, 0.038, 0.18], "#99b3ad");
            for d in both {
                b(
                    m,
                    [d * 0.466, 0.566, -0.297],
                    [0.046, 0.247, 1.38],
                    "#46656a",
                );
            }
        }
        "palm" | "potted-palm" => {
            let h = m.parts.last().unwrap().p[1];
            m.parts.retain(|p| p.shape != "sphere");
            for i in 0..10 {
                let a = i as f32 * 137.5;
                let (sn, cs) = a.to_radians().sin_cos();
                let dy = if i % 2 == 0 { 0.18 } else { -0.04 };
                let s = 0.84 + 0.061 * (i % 4) as f32;
                for (r, y, angle) in [(0.36, dy, dy * 143.), (0.94, dy * 1.55 - 0.106, -24.)] {
                    shape(
                        m,
                        "sphere",
                        [r * cs * s, h + y, -r * sn * s],
                        [0.84 * s, 0.106, 0.291],
                        [0., a, angle],
                        ["#406346", "#698045", "#345449"][i % 3],
                    );
                }
            }
            for i in 0..5 {
                post(
                    m,
                    [0., h - 0.149 - i as f32 * 0.11, 0.],
                    0.239,
                    0.046,
                    "#6a4f36",
                );
            }
        }
        "small-tree" => {
            shade_tree(m);
        }
        "planter-bed" => {
            for i in 0..3 {
                leaves(m, [-0.62 + i as f32 * 0.62, 0.647, 0.], 0.51);
            }
        }
        _ => {}
    }
}
#[test]
fn catalog_budget() {
    let base: Vec<Prefab> = serde_json::from_str(include_str!("catalog.json")).unwrap();
    let mut upgraded = 0;
    for m in base {
        let result = prefab(&m.id).unwrap();
        if result.parts != m.parts {
            upgraded += 1;
            assert!(result.parts.len() <= m.parts.len() + 48);
        }
    }
    assert!(upgraded >= 24);
}
