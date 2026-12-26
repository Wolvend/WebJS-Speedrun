//! Catalog geometry for façades, circulation and public buildings.
use super::district::panel;
use super::*;

const STEEL: &str = "#424f50";
const ZINC: &str = "#8c9691";
const SEAL: &str = "#292f2f";
const STONE: &str = "#827e6e";
const GLASS: &str = "#415961";
const LAMP: &str = "#ffc478";

fn fixture(m: &mut Prefab, [x, y, z]: V, length: f32) {
    panel(m, [x, y, z], [length, 0.12, 0.23], STEEL);
    panel(m, [x, y - 0.071, z], [length - 0.12, 0.03, 0.17], LAMP);
}

fn pitched(m: &mut Prefab, p: V, s: V, axis: usize, angle: f32, color: &str) {
    panel(m, p, s, color);
    m.parts.last_mut().unwrap().r[axis] = angle;
}

fn tower(m: &mut Prefab) {
    for (x, z, floors, trim) in [(-3.4_f32, 2.5, 6, "#918879"), (3.4, 3.4, 5, "#737e78")] {
        let back = z + 2.3;
        let outer = x + x.signum() * 2.625;
        for floor in 0..floors {
            let y = 1.63 + floor as f32 * 3.;
            panel(m, [x, y, back], [3.76, 1.55, 0.07], SEAL);
            for (i, (bay, width)) in [(-1.07, 1.43), (0.74, 2.03)].into_iter().enumerate() {
                let glass = ["#536e72", "#3c505b", "#686e65"][(i + floor) % 3];
                panel(m, [x + bay, y, back + 0.036], [width, 1.39, 0.028], glass);
            }
        }
        for dz in [-1.32, 1.32] {
            panel(m, [outer, 1.73, z + dz], [0.09, 1.5, 1.45], GLASS);
        }
        let y = floors as f32 * 3.;
        panel(m, [x, 0.35, back], [4.97, 0.69, 0.19], trim);
        panel(m, [x, y + 0.36, z + 0.34], [1.28, 0.62, 1.7], trim);
        panel(m, [x, y + 0.69, z + 0.34], [1.44, 0.1, 1.79], STEEL);
    }
    panel(m, [0., 7.97, 0.82], [1.93, 1.56, 0.15], GLASS);
    panel(m, [0., 7.97, 0.83], [0.08, 1.63, 0.16], STEEL);
    panel(m, [0., 8.77, 0.39], [2.1, 0.16, 1.1], STEEL);
}

pub fn refine(m: &mut Prefab) {
    match m.id.as_str() {
        "wall-panel" | "corner-bay" => {
            for x in [-0.74, 0.74] {
                panel(m, [x, 1.62, -0.1], [0.018, 2.7, 0.022], STEEL);
            }
            panel(m, [0., 2.94, -0.1], [2.95, 0.08, 0.04], ZINC);
            panel(m, [0., 0.29, -0.1], [2.95, 0.061, 0.037], STONE);
            if m.id == "corner-bay" {
                panel(m, [1.292, 2.94, 1.49], [0.035, 0.08, 2.9], ZINC);
                panel(m, [1.292, 0.29, 1.49], [0.037, 0.061, 2.9], STONE);
            }
        }
        "door-bay" => {
            for y in [0.42, 1.78] {
                panel(m, [-0.49, y, -0.076], [0.075, 0.22, 0.045], ZINC);
            }
            panel(m, [0., 0.16, -0.071], [0.93, 0.24, 0.028], ZINC);
            panel(m, [0.27, 1.83, -0.069], [0.36, 0.17, 0.03], STEEL);
            panel(m, [0.27, 1.83, -0.087], [0.3, 0.11, 0.017], GLASS);
        }
        "window-bay" => {
            m.parts[4].color = GLASS.into();
            panel(m, [0., 1.033, -0.097], [1.78, 0.085, 0.26], STONE);
            panel(m, [0., 2.56, -0.098], [1.86, 0.11, 0.23], ZINC);
            panel(m, [0.362, 2.28, -0.157], [0.63, 0.41, 0.014], "#716f62");
            for y in [2.16, 2.24, 2.32, 2.4] {
                panel(m, [0.362, y, -0.167], [0.62, 0.014, 0.012], "#a19983");
            }
        }
        "corridor" => {
            for x in [-1.328, 1.328] {
                panel(m, [x, 0.24, 0.], [0.045, 0.24, 4.96], SEAL);
                panel(m, [x, 1.02, 0.], [0.069, 0.11, 4.96], ZINC);
                panel(m, [x, 2.65, 0.], [0.075, 0.14, 4.96], STEEL);
                for z in [-2.35, -0.79, 0.79, 2.35] {
                    panel(m, [x, 1.78, z], [0.057, 1.44, 0.035], STEEL);
                }
            }
            fixture(m, [0., 2.87, -1.12], 1.33);
            fixture(m, [0., 2.87, 2.14], 1.33);
        }
        "stair-flight" => {
            for i in 0..7 {
                let z = -0.84 + i as f32 * 0.28;
                let y = 0.2 + i as f32 * 0.2;
                panel(m, [0., y - 0.014, z - 0.134], [1.235, 0.035, 0.045], STEEL);
                panel(m, [0., y + 0.007, z - 0.127], [1.18, 0.014, 0.029], ZINC);
            }
        }
        "ladder" => {
            for x in [-0.24, 0.24] {
                for y in [0.18, 1.5, 2.82] {
                    panel(m, [x, y, 0.043], [0.13, 0.18, 0.075], STEEL);
                    panel(m, [x, y + 0.058, 0.086], [0.035, 0.031, 0.022], ZINC);
                }
            }
        }
        "catwalk" => {
            for z in [-0.55, 0.55] {
                panel(m, [0., 0.285, z], [2.94, 0.12, 0.061], ZINC);
                for x in [-1.44, 0., 1.44] {
                    panel(m, [x, 0.232, z], [0.12, 0.056, 0.075], ZINC);
                }
            }
            for i in 0..11 {
                panel(
                    m,
                    [-1.25 + i as f32 * 0.25, 0.219, 0.],
                    [0.027, 0.016, 0.99],
                    STEEL,
                );
            }
        }
        "roof-parapet" => {
            for x in [-1., 0., 1.] {
                panel(m, [x, 0.873, 0.], [0.018, 0.12, 0.313], STEEL);
            }
            panel(m, [0., 0.052, 0.115], [2.98, 0.104, 0.028], SEAL);
        }
        "canal-wall" | "floodwall-overlook" => {
            let (face, span, cap_y) = if m.id == "canal-wall" {
                (0.362, 4., 1.79)
            } else {
                (0.526, 8., 2.94)
            };
            for row in 0..4 {
                let y = 0.34 + row as f32 * (cap_y - 0.35) / 4.;
                panel(m, [0., y, face], [span - 0.045, 0.022, 0.017], "#595e55");
                for x in [-span * 0.32, 0., span * 0.31] {
                    panel(
                        m,
                        [x + row as f32 * 0.11, y + 0.18, face],
                        [0.025, 0.34, 0.017],
                        "#595e55",
                    );
                }
            }
            panel(
                m,
                [0., 0.23, face + 0.003],
                [span - 0.07, 0.17, 0.021],
                "#526358",
            );
        }
        "floodgate" => {
            for x in [-1.32, 1.32] {
                panel(m, [x, 1.47, -0.229], [0.13, 2.88, 0.062], ZINC);
                for i in 0..7 {
                    panel(
                        m,
                        [x, 0.29 + i as f32 * 0.39, -0.269],
                        [0.052, 0.04, 0.022],
                        SEAL,
                    );
                }
            }
            panel(m, [0., 3.2, 0.], [3.24, 0.22, 0.37], STEEL);
            panel(m, [0., 3.03, -0.002], [0.44, 0.18, 0.29], SEAL);
            panel(m, [0., 1.75, 0.177], [0.13, 2.63, 0.119], ZINC);
        }
        "railway-pier" => {
            for z in [-0.46, 0.46] {
                panel(m, [0., 4.301, z], [0.97, 0.06, 0.31], SEAL);
                for x in [-0.31, 0.31] {
                    panel(m, [x, 4.337, z], [0.115, 0.052, 0.15], ZINC);
                }
            }
            for y in [0.23, 3.78] {
                panel(m, [0., y, 0.], [0.52, 0.09, 0.53], STONE);
            }
        }
        "rail-track" => {
            for x in [-0.64, 0.64] {
                panel(m, [x, 0.318, 0.], [0.072, 0.014, 3.], ZINC);
                for i in 0..10 {
                    panel(
                        m,
                        [x, 0.178, -1.35 + i as f32 * 0.3],
                        [0.23, 0.06, 0.12],
                        STEEL,
                    );
                }
            }
        }
        "storm-inlet" => {
            for z in [-0.294, 0.294] {
                panel(m, [0., 0.282, z], [0.75, 0.043, 0.03], STEEL);
                for x in [-0.285, 0.285] {
                    panel(m, [x, 0.308, z], [0.064, 0.017, 0.035], ZINC);
                }
            }
        }
        "pier" => {
            for x in [-0.9, 0.9] {
                panel(m, [x, 0.83, 0.], [0.23, 0.19, 3.7], STEEL);
                for z in [-1.55, 1.55] {
                    panel(m, [x, 0.32, z], [0.24, 0.07, 0.24], SEAL);
                }
            }
            for z in [-0.95, 0., 0.95] {
                panel(m, [0., 1.073, z], [2.25, 0.015, 0.026], STONE);
            }
        }
        "curb" | "bollard" => {
            let first = &m.parts[0];
            let [x, y, z] = first.p;
            let [w, h, d] = first.s;
            if m.id == "curb" {
                panel(m, [x, y + h * 0.48, z], [w * 0.89, 0.02, d * 0.78], STONE);
            } else {
                panel(m, [x, y - h * 0.39, z], [w * 0.54, 0.065, d * 0.54], ZINC);
            }
        }
        "twin-tower" => tower(m),
        "roof-greenhouse" => {
            for x in [-2.125, 2.125] {
                panel(m, [x, 0.24, 0.], [0.12, 0.17, 5.42], STEEL);
                panel(m, [x, 1.44, 0.], [0.12, 0.06, 5.42], ZINC);
                panel(m, [x, 3.11, 0.], [0.13, 0.09, 5.42], STEEL);
                panel(m, [x * 0.66, 0.75, 0.16], [1.11, 0.1, 3.97], STONE);
                for z in [-1.61, 1.92] {
                    panel(m, [x * 0.66, 0.43, z], [0.98, 0.56, 0.1], STEEL);
                }
            }
            for z in [-2.5, -1.25, 0., 1.25, 2.5] {
                panel(m, [0., 3.111, z], [4.27, 0.07, 0.08], STEEL);
            }
        }
        "ferry-stop" => {
            for x in [-1.58, 1.58] {
                for z in [-1.1, 1.1] {
                    panel(m, [x, 2.64, z], [0.53, 0.092, 0.12], STEEL);
                }
                panel(m, [x * 0.7, 0.41, 1.], [0.098, 0.38, 0.32], STEEL);
            }
            panel(m, [0., 1.24, 1.114], [3.04, 0.95, 0.076], GLASS);
            panel(m, [0., 1.73, 1.114], [3.04, 0.063, 0.097], ZINC);
            panel(m, [0., 0.89, 1.03], [2.72, 0.3, 0.08], "#725943");
            fixture(m, [0., 2.62, 0.12], 1.84);
            panel(m, [0., 2.24, 1.097], [0.9, 0.28, 0.08], STEEL);
        }
        "substation" => {
            for x in [-1.15, 0., 1.15] {
                panel(m, [x, 0.61, -0.46], [0.63, 0.29, 0.038], SEAL);
                for y in [0.51, 0.56, 0.61, 0.66, 0.71] {
                    panel(m, [x, y, -0.485], [0.55, 0.019, 0.031], ZINC);
                }
                panel(m, [x, 1.56, 0.], [0.96, 0.09, 0.95], STEEL);
                for y in [1.67, 1.78, 1.89] {
                    panel(m, [x, y, 0.], [0.23, 0.057, 0.23], "#857969");
                }
            }
            panel(m, [0., 1.96, 0.], [2.43, 0.071, 0.075], STEEL);
        }
        "elevated-platform" => {
            for x in [-1.11, 1.11] {
                panel(m, [x, 3.01, 0.], [0.37, 0.29, 5.95], STEEL);
                for z in [-2.35, 2.35] {
                    panel(m, [x, 0.13, z], [0.52, 0.26, 0.52], STONE);
                }
            }
            for i in 0..11 {
                let z = -2.7 + i as f32 * 0.54;
                panel(m, [-1.24, 3.49, z], [0.26, 0.024, 0.51], "#ae925e");
            }
            for z in [-2.28, -0.76, 0.76, 2.28] {
                panel(m, [0., 3.045, z], [2.7, 0.23, 0.18], STEEL);
            }
        }
        "flooded-basin" => {
            for x in [-3.47, 3.47] {
                for z in [-2.24, -0.75, 0.75, 2.24] {
                    panel(m, [x, 0.944, z], [0.351, 0.025, 1.48], STONE);
                }
                panel(m, [x * 0.947, 0.22, 0.], [0.031, 0.13, 5.69], "#52645b");
            }
            for z in [-3., 3.] {
                panel(m, [0., 0.947, z], [6.56, 0.03, 0.298], STONE);
                panel(m, [0., 0.22, z * 0.95], [6.55, 0.13, 0.024], "#52645b");
            }
        }
        "clinic-intake" => {
            for x in [-2.374, 2.374] {
                panel(m, [x, 0.23, 0.], [0.071, 0.19, 4.78], SEAL);
                panel(m, [x, 0.94, 0.], [0.085, 0.14, 4.78], "#a8afa1");
            }
            panel(m, [0., 0.94, 2.381], [4.71, 0.14, 0.063], "#a8afa1");
            panel(m, [0., 0.29, 2.381], [4.71, 0.23, 0.037], SEAL);
            for x in [0.08, 1.92] {
                panel(m, [x, 0.47, 1.3], [0.18, 0.66, 0.57], STEEL);
            }
            panel(m, [1., 0.62, 1.66], [2.19, 0.36, 0.052], "#777f75");
            panel(m, [1., 0.65, 1.278], [0.034, 0.29, 0.56], STEEL);
            panel(m, [0., 1.67, -2.56], [0.056, 1.19, 0.058], STEEL);
            panel(m, [0., 1.083, -2.46], [1.62, 0.099, 0.24], ZINC);
            for z in [-1.65, 1.65] {
                panel(m, [0., 2.8, z], [4.78, 0.14, 0.13], STEEL);
                fixture(m, [0., 2.71, z], 2.08);
            }
        }
        "waterpark-hall" => {
            for z in [-2.65, 0., 2.65] {
                panel(m, [0., 3.94, z], [7.12, 0.23, 0.34], STEEL);
                fixture(m, [0., 3.77, z], 1.8);
            }
            for x in [-2.46, 2.46] {
                panel(m, [x, 0.163, 0.], [0.19, 0.13, 5.61], "#919786");
                panel(m, [x * 1.14, 0.125, 0.], [0.092, 0.022, 5.66], SEAL);
                for z in [-2.65, 0., 2.65] {
                    panel(m, [x * 1.382, 0.63, z], [0.46, 0.13, 0.483], "#66817c");
                }
            }
            for z in [-2.74, 2.74] {
                panel(m, [0., 0.163, z], [4.81, 0.13, 0.19], "#919786");
            }
            for x in [-1.97, 1.97] {
                for z in [-0.79, 0.31] {
                    pitched(m, [x, 0.39, z], [0.058, 0.62, 0.058], 0, -18., ZINC);
                }
                panel(m, [x, 0.68, -0.24], [0.059, 0.059, 1.18], ZINC);
            }
            for x in [-3.74, 3.74] {
                panel(m, [x, 4.10, 0.], [0.14, 0.21, 7.04], ZINC);
            }
        }
        "lantern-flats" => {
            for x in [-3.9, 3.9] {
                for y in [1.6, 4.6, 7.6, 10.6] {
                    panel(m, [x, y, 3.98], [0.11, 2.75, 0.083], STONE);
                }
            }
            for y in [1.65, 4.65, 7.65, 10.65] {
                for x in [-2.58, 0., 2.58] {
                    panel(m, [x, y, 4.018], [1.41, 1.38, 0.085], GLASS);
                    panel(m, [x, y - 0.72, 4.025], [1.51, 0.084, 0.13], ZINC);
                }
            }
        }
        "chiller-bank" => {
            for x in [-1.15, 0., 1.15] {
                panel(m, [x, 0.61, 0.807], [0.89, 0.85, 0.05], STEEL);
                panel(m, [x, 0.61, 0.842], [0.81, 0.77, 0.039], ZINC);
                for y in [0.38, 0.85] {
                    panel(m, [x + 0.28, y, 0.865], [0.075, 0.06, 0.027], SEAL);
                }
            }
        }
        "market-arcade" => {
            for x in [-3., 0., 3.] {
                for d in [-1., 1.] {
                    panel(m, [x + d * 1.155, 1.52, -1.29], [0.095, 2.96, 0.11], ZINC);
                    pitched(
                        m,
                        [x + d * 1.14, 2.72, -1.6],
                        [0.058, 0.66, 0.055],
                        0,
                        -51.,
                        STEEL,
                    );
                }
                panel(m, [x, 0.18, -1.26], [2.87, 0.35, 0.072], STONE);
                fixture(m, [x, 2.834, -1.77], 1.58);
            }
        }
        "tidewalk" => {
            for x in [-1.3, 1.3] {
                for z in [-2.6, 2.6] {
                    panel(m, [x, 0.21, z], [0.27, 0.23, 0.27], SEAL);
                    pitched(
                        m,
                        [x, 0.85, z * 0.9],
                        [0.095, 0.67, 0.095],
                        0,
                        z.signum() * 50.,
                        STEEL,
                    );
                }
                for z in [-2., 0., 2.] {
                    panel(m, [x, 1.415, z], [0.1, 0.015, 0.07], ZINC);
                }
            }
        }
        _ => {}
    }
}
