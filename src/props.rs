//! Finishes for furnishings, planting, and workshop equipment.
use super::district::panel as b;
use super::{Part, Prefab, V};

const IRON: &str = "#34454c";
const DARK: &str = "#263237";
const TRIM: &str = "#a5afa9";
const ALLOY: &str = "#c2beb0";
const AMBER: &str = "#d6a05a";
const GREEN: [&str; 4] = ["#4f7453", "#70854c", "#386048", "#62805a"];

fn shape(m: &mut Prefab, kind: &str, p: V, s: V, r: V, tint: &str) {
    m.parts.push(Part {
        shape: kind.into(),
        p,
        s,
        r,
        color: tint.into(),
    });
}

fn cylinder(m: &mut Prefab, p: V, diameter: f32, h: f32, r: V, tint: &str) {
    shape(m, "cylinder", p, [diameter, h, diameter], r, tint);
}

fn foliage(m: &mut Prefab, p: V, s: V, turn: f32, tint: &str) {
    shape(m, "sphere", p, s, [0., turn, 12.], tint);
}

fn condenser(m: &mut Prefab, offset: f32) {
    // Small details sit behind the existing grille and between the feet and roof.
    for i in 0..5 {
        let y = 0.157 + i as f32 * 0.032;
        b(m, [offset + 0.266, y, -0.196], [0.122, 0.013, 0.011], IRON);
    }
    b(
        m,
        [offset + 0.253, 0.403, -0.197],
        [0.15, 0.063, 0.013],
        "#557477",
    );
    b(
        m,
        [offset + 0.274, 0.405, -0.205],
        [0.076, 0.009, 0.009],
        ALLOY,
    );
    for x in [-0.32, 0.323] {
        for y in [0.091, 0.458] {
            cylinder(
                m,
                [offset + x, y, -0.196],
                0.023,
                0.012,
                [90., 0., 0.],
                TRIM,
            );
        }
    }
}

pub fn refine(m: &mut Prefab) {
    match m.id.as_str() {
        "condenser" => condenser(m, 0.),
        "twin-condenser" => {
            for x in [-0.43, 0.43] {
                condenser(m, x);
            }
        }
        "fan-grille" => {
            for x in [-0.427, 0.427] {
                for y in [0.104, 0.951] {
                    cylinder(m, [x, y, -0.081], 0.044, 0.025, [90., 0., 0.], IRON);
                }
                b(m, [x * 0.72, 0.528, -0.149], [0.025, 0.74, 0.03], TRIM);
            }
        }
        "window-planter" => {
            b(m, [0., 0.266, 0.], [1.06, 0.032, 0.315], "#a17b5a");
            for i in 0..9 {
                let x = -0.47 + i as f32 * 0.115;
                let z = if i % 2 == 0 { -0.09 } else { 0.076 };
                foliage(
                    m,
                    [x, 0.42, z],
                    [0.12, 0.14, 0.09],
                    i as f32 * 47.,
                    GREEN[i % 4],
                );
                if i % 2 == 0 {
                    foliage(m, [x, 0.496, z], [0.052, 0.042, 0.048], 0., "#be826c");
                }
            }
        }
        "cable-tray" => {
            for (i, z) in [-0.078, -0.028, 0.022, 0.077].into_iter().enumerate() {
                cylinder(
                    m,
                    [0., 0.182, z],
                    0.032,
                    2.57,
                    [0., 0., 90.],
                    [DARK, AMBER, DARK, "#59817d"][i],
                );
            }
            for x in [-0.86, 0., 0.84] {
                b(m, [x, 0.198, 0.], [0.035, 0.023, 0.205], TRIM);
            }
        }
        "drain-pipe" | "elbow-pipe" => {
            let drain = m.id == "drain-pipe";
            let (ys, width, cap_x, cap_y) = if drain {
                ([0.21, 0.73, 1.31], 0.107, 0.37, 1.41)
            } else {
                ([0.08, 0.6, 1.02], 0.321, 0.695, 1.08)
            };
            for y in ys {
                cylinder(m, [0., y, 0.], width, 0.041, [0.; 3], IRON);
            }
            cylinder(m, [cap_x, cap_y, 0.], width, 0.056, [0., 0., 90.], TRIM);
            cylinder(
                m,
                [cap_x + 0.029, cap_y, 0.],
                width * 0.72,
                0.005,
                [0., 0., 90.],
                DARK,
            );
        }
        "laundry-rack" => {
            for (x, y, z, w, h, tint) in [
                (0.21, 0.985, -0.213, 0.41, 0.43, "#708e8c"),
                (0.31, 1.031, 0.195, 0.31, 0.35, "#9d7068"),
                (-0.23, 1.06, -0.083, 0.26, 0.29, "#aab4a9"),
            ] {
                b(m, [x, y, z], [w, h, 0.028], tint);
                b(
                    m,
                    [x, y - h * 0.42, z - 0.012],
                    [w * 0.96, 0.022, 0.012],
                    ALLOY,
                );
                for side in [-0.35, 0.35] {
                    b(m, [x + w * side, 1.218, z], [0.021, 0.042, 0.034], AMBER);
                }
            }
        }
        "valve" => {
            for side in [-1., 1.] {
                cylinder(
                    m,
                    [side * 0.37, 0.42, 0.],
                    0.404,
                    0.068,
                    [0., 0., 90.],
                    IRON,
                );
                for bolt in 0..5 {
                    let a = bolt as f32 * std::f32::consts::TAU / 5.;
                    cylinder(
                        m,
                        [side * 0.396, 0.42 + a.cos() * 0.177, a.sin() * 0.177],
                        0.041,
                        0.025,
                        [0., 0., 90.],
                        TRIM,
                    );
                }
            }
            cylinder(m, [0., 0.752, 0.], 0.156, 0.062, [0.; 3], IRON);
            cylinder(m, [0., 0.855, 0.], 0.09, 0.055, [0.; 3], AMBER);
        }
        "transformer" => {
            for x in [-0.23, 0., 0.23] {
                for y in [1.127, 1.176, 1.225, 1.274, 1.323] {
                    cylinder(m, [x, y, 0.], 0.133, 0.025, [0.; 3], "#74665b");
                }
                cylinder(m, [x, 1.407, 0.], 0.107, 0.035, [0.; 3], AMBER);
            }
            b(m, [0.14, 0.69, 0.329], [0.17, 0.12, 0.018], AMBER);
            b(m, [0.14, 0.69, 0.34], [0.018, 0.074, 0.008], IRON);
            for x in [-0.31, 0.31] {
                b(m, [x, 0.171, 0.], [0.11, 0.104, 0.64], IRON);
            }
        }
        "duct" => {
            for x in [-0.85, 0., 0.85] {
                for y in [0.065, 0.655] {
                    cylinder(m, [x, y, -0.346], 0.047, 0.022, [90., 0., 0.], TRIM);
                }
            }
            for x in [-0.47, 0.47] {
                shape(
                    m,
                    "box",
                    [x, 0.361, -0.308],
                    [0.864, 0.018, 0.026],
                    [0., 0., 39.],
                    TRIM,
                );
                shape(
                    m,
                    "box",
                    [x, 0.361, -0.309],
                    [0.864, 0.018, 0.026],
                    [0., 0., -39.],
                    TRIM,
                );
            }
        }
        "equipment-rack" => {
            for (i, y) in [0.49, 0.888, 1.251, 1.578].into_iter().enumerate() {
                b(
                    m,
                    [0., y, -0.012],
                    [0.8, 0.159, 0.43],
                    ["#607472", "#425455", "#55686a", "#778985"][i],
                );
                b(m, [0., y, -0.226], [0.755, 0.091, 0.013], IRON);
                for n in 0..5 {
                    b(
                        m,
                        [-0.029 + n as f32 * 0.041, y, -0.235],
                        [0.023, 0.053, 0.01],
                        DARK,
                    );
                }
                b(
                    m,
                    [0.275, y, -0.234],
                    [0.08, 0.024, 0.012],
                    ["#85ad83", AMBER][i % 2],
                );
                b(m, [-0.248, y + 0.003, -0.234], [0.109, 0.035, 0.012], TRIM);
            }
        }
        "stool" => {
            cylinder(m, [0., 0.596, 0.], 0.46, 0.021, [0.; 3], "#a27455");
            cylinder(m, [0., 0.536, 0.], 0.168, 0.112, [0.; 3], TRIM);
            shape(
                m,
                "torus",
                [0., 0.252, 0.],
                [0.375, 0.375, 0.33],
                [90., 0., 0.],
                IRON,
            );
            for x in [-0.102, 0.102] {
                b(m, [x, 0.253, 0.], [0.14, 0.031, 0.029], TRIM);
            }
        }
        "utility-cart" => {
            for y in [0.344, 0.809] {
                for side in [-1., 1.] {
                    b(m, [side * 0.404, y, 0.], [0.03, 0.081, 0.55], TRIM);
                    b(m, [0., y, side * 0.261], [0.81, 0.081, 0.028], IRON);
                }
            }
            for x in [-0.38, 0.38] {
                for z in [-0.24_f32, 0.24] {
                    cylinder(
                        m,
                        [x, 0.105, z + z.signum() * 0.029],
                        0.064,
                        0.021,
                        [90., 0., 0.],
                        TRIM,
                    );
                }
            }
            b(m, [-0.389, 0.905, 0.], [0.051, 0.048, 0.491], DARK);
            for z in [-0.228, 0.228] {
                b(m, [-0.389, 0.85, z], [0.05, 0.105, 0.045], IRON);
            }
        }
        "sink" => {
            for side in [-1., 1.] {
                b(m, [side * 0.322, 0.963, 0.], [0.035, 0.061, 0.47], ALLOY);
                b(m, [0., 0.963, side * 0.221], [0.638, 0.061, 0.035], ALLOY);
                cylinder(m, [side * 0.157, 1.001, 0.146], 0.062, 0.071, [0.; 3], TRIM);
                b(m, [side * 0.157, 1.039, 0.146], [0.095, 0.025, 0.035], IRON);
            }
            cylinder(m, [0., 0.965, -0.032], 0.059, 0.016, [0.; 3], DARK);
            cylinder(m, [0., 1.209, 0.081], 0.027, 0.161, [90., 0., 0.], TRIM);
        }
        "trolley" => {
            for side in [-1., 1.] {
                cylinder(
                    m,
                    [side * 0.267, 0.12, 0.16],
                    0.091,
                    0.026,
                    [0., 0., 90.],
                    TRIM,
                );
                b(m, [side * 0.266, 0.219, -0.068], [0.038, 0.05, 0.324], IRON);
            }
            for y in [0.452, 0.782] {
                b(
                    m,
                    [0., y, 0.16 + (y - 0.59) * 0.213],
                    [0.465, 0.054, 0.043],
                    ALLOY,
                );
            }
            b(m, [0., 1.13, 0.29], [0.25, 0.062, 0.062], DARK);
        }
        "rooftop-garden" | "grow-rack" => {
            let rooftop = m.id == "rooftop-garden";
            for i in 0..3 {
                let x = if rooftop { i as f32 - 1. } else { 0. };
                let y = if rooftop {
                    0.63
                } else {
                    0.465 + i as f32 * 0.5
                };
                let (width, depth) = if rooftop { (0.77, 0.99) } else { (1.13, 0.524) };
                b(
                    m,
                    [x, y - 0.167, -depth * 0.49],
                    [width, 0.049, 0.025],
                    "#a17655",
                );
                for j in 0..7 {
                    let a = j as f32 * 2.4 + i as f32;
                    foliage(
                        m,
                        [
                            x + a.cos() * width * 0.322,
                            y + 0.027 * (j % 3) as f32,
                            a.sin() * depth * 0.334,
                        ],
                        [width * 0.26, depth * 0.235, depth * 0.35],
                        a.to_degrees(),
                        GREEN[j % 4],
                    );
                }
            }
            if !rooftop {
                for y in [0.731, 1.231] {
                    b(m, [0., y, -0.087], [0.9, 0.029, 0.045], "#d9c6a2");
                }
            }
        }
        "hedge" => {
            for i in 0..15 {
                let x = -1.16 + i as f32 * 0.166;
                let z = if i % 2 == 0 { 0.13 } else { -0.139 };
                let y = 0.683 + (i % 4) as f32 * 0.04;
                foliage(
                    m,
                    [x, y, z],
                    [0.315, 0.248, 0.27],
                    i as f32 * 49.,
                    GREEN[i % 4],
                );
            }
        }
        "shrub" | "citrus-tree" => {
            let citrus = m.id == "citrus-tree";
            let y = if citrus { 1.86 } else { 0.795 };
            let radius = if citrus { 0.426 } else { 0.347 };
            cylinder(m, [0., 0.437, 0.], 0.585, 0.049, [0.; 3], "#a07a60");
            for i in 0..12 {
                let a = i as f32 * 2.4;
                let h = y + (i % 3) as f32 * 0.134 - 0.074;
                foliage(
                    m,
                    [a.cos() * radius, h, a.sin() * radius * 0.67],
                    [0.353, 0.256, 0.271],
                    a.to_degrees(),
                    GREEN[i % 4],
                );
                if citrus && i % 3 == 1 {
                    foliage(
                        m,
                        [a.cos() * radius * 1.17, h - 0.087, a.sin() * radius],
                        [0.118, 0.127, 0.118],
                        0.,
                        "#c58d45",
                    );
                }
            }
        }
        "reed-cluster" => {
            let stems: Vec<_> = m
                .parts
                .iter()
                .map(|stem| (stem.p, stem.s[1], stem.r[2]))
                .collect();
            for (i, (p, height, angle)) in stems.into_iter().enumerate() {
                let (sin, cos) = angle.to_radians().sin_cos();
                if i % 2 == 0 {
                    let reach = height * 0.42;
                    shape(
                        m,
                        "sphere",
                        [p[0] - sin * reach, p[1] + cos * reach, p[2]],
                        [0.038, 0.139, 0.038],
                        [0., 0., angle],
                        "#866c43",
                    );
                }
                let side = if i % 2 == 0 { -1. } else { 1. };
                shape(
                    m,
                    "sphere",
                    [p[0] + side * 0.068, p[1] + 0.061, p[2]],
                    [0.04, 0.32, 0.026],
                    [0., 0., angle - side * 31.],
                    GREEN[i % 4],
                );
            }
        }
        "traffic-cone" => {
            m.parts[1].color = "#c15b3d".into();
            m.parts[2].color = "#ddd2b7".into();
            cylinder(m, [0., 0.365, 0.], 0.132, 0.036, [0.; 3], ALLOY);
            for x in [-0.135, 0.135] {
                for z in [-0.135, 0.135] {
                    b(m, [x, 0.07, z], [0.056, 0.012, 0.038], IRON);
                }
            }
        }
        "safety-barrier" => {
            for x in [-0.71, -0.43, -0.145, 0.14, 0.425, 0.71] {
                shape(
                    m,
                    "box",
                    [x, 0.78, -0.086],
                    [0.086, 0.268, 0.012],
                    [0., 0., -31.],
                    IRON,
                );
            }
            for x in [-0.695, 0.695] {
                b(m, [x, 0.92, -0.045], [0.088, 0.042, 0.071], ALLOY);
            }
        }
        "floodlight" | "service-lantern" => {
            let y = if m.id == "floodlight" { 0.44 } else { 0.34 };
            for x in [-0.248, 0.248] {
                b(m, [x, y, -0.125], [0.029, 0.205, 0.034], TRIM);
            }
            for d in [-0.092, 0.092] {
                b(m, [0., y + d, -0.125], [0.496, 0.029, 0.034], TRIM);
            }
            for i in 0..5 {
                b(
                    m,
                    [-0.196 + i as f32 * 0.098, y, -0.142],
                    [0.016, 0.188, 0.017],
                    IRON,
                );
            }
            for offset in [-0.065, 0., 0.065] {
                b(m, [0., y + offset, 0.111], [0.473, 0.026, 0.029], DARK);
            }
        }
        "road-sign" => {
            for x in [-0.257, 0.257] {
                b(m, [x, 1.88, -0.08], [0.013, 0.377, 0.009], ALLOY);
            }
            for y in [1.692, 2.068] {
                b(m, [0., y, -0.08], [0.524, 0.014, 0.009], ALLOY);
            }
            b(m, [-0.014, 1.91, -0.082], [0.332, 0.028, 0.01], ALLOY);
            for side in [-1., 1.] {
                shape(
                    m,
                    "box",
                    [0.107, 1.91 + side * 0.048, -0.084],
                    [0.124, 0.029, 0.011],
                    [0., 0., -side * 39.],
                    ALLOY,
                );
            }
        }
        "extinguisher" => {
            cylinder(m, [0., 0.111, 0.], 0.267, 0.075, [0.; 3], IRON);
            b(m, [0., 0.403, -0.129], [0.137, 0.19, 0.021], "#e0ccb2");
            for y in [0.366, 0.405, 0.443] {
                b(m, [0., y, -0.139], [0.099, 0.012, 0.01], IRON);
            }
            cylinder(m, [0.043, 0.791, -0.055], 0.082, 0.037, [90., 0., 0.], IRON);
            cylinder(
                m,
                [0.043, 0.791, -0.075],
                0.047,
                0.013,
                [90., 0., 0.],
                ALLOY,
            );
        }
        "mooring-ring" => {
            for x in [-0.128, 0.128] {
                for y in [0.158, 0.525] {
                    cylinder(m, [x, y, -0.064], 0.052, 0.027, [90., 0., 0.], TRIM);
                }
            }
            b(m, [0., 0.449, -0.103], [0.109, 0.135, 0.107], IRON);
        }
        "rope" => {
            for i in 0..27 {
                let x = -1.056 + i as f32 * 0.081;
                shape(
                    m,
                    "torus",
                    [x, 0.075, 0.],
                    [0.116, 0.116, 0.083],
                    [0., 78., 21.],
                    ["#a08a6c", "#9c876d"][i % 2],
                );
            }
        }
        _ => {}
    }
}
