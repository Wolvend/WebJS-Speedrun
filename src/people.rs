use super::*;

const ZERO: V = [0.; 3];
const SOLE: &str = "#24292b";
const STEEL: &str = "#a8b5b4";

fn part(m: &mut Prefab, shape: &str, p: V, s: V, r: V, color: &str) {
    m.parts.push(Part {
        shape: shape.into(),
        p,
        s,
        r,
        color: color.into(),
    });
}

fn oval(m: &mut Prefab, p: V, s: V, color: &str) {
    part(m, "sphere", p, s, ZERO, color);
}

fn plate(m: &mut Prefab, p: V, s: V, color: &str) {
    part(m, "box", p, s, ZERO, color);
}

fn rod(m: &mut Prefab, from: V, to: V, width: f32, depth: f32, color: &str) {
    let [dx, dy, dz]: V = std::array::from_fn(|axis| to[axis] - from[axis]);
    let length = (dx * dx + dy * dy + dz * dz).sqrt();
    let center = std::array::from_fn(|axis| (from[axis] + to[axis]) * 0.5);
    let pitch = dz.atan2(dy).to_degrees();
    let roll = (-dx / length).clamp(-1., 1.).asin().to_degrees();
    part(
        m,
        "cylinder",
        center,
        [width, length, depth],
        [pitch, 0., roll],
        color,
    );
}

struct Look {
    skin: &'static str,
    hair: &'static str,
    jacket: &'static str,
    cuff: &'static str,
    pants: &'static str,
    boot: &'static str,
}

struct Pose {
    shoulder: f32,
    chest_width: f32,
    head_x: f32,
    head_z: f32,
    hips: [V; 2],
    knees: [V; 2],
    ankles: [V; 2],
    elbows: [V; 2],
    hands: [V; 2],
}

impl Pose {
    fn standing(shoulder: f32, chest_width: f32) -> Self {
        Self {
            shoulder,
            chest_width,
            head_x: 0.,
            head_z: 0.,
            hips: [[-0.105, 0.946, 0.], [0.105, 0.946, 0.]],
            knees: [[-0.117, 0.534, -0.012], [0.118, 0.531, -0.015]],
            ankles: [[-0.123, 0.142, 0.], [0.124, 0.142, 0.]],
            elbows: [
                [-0.262, shoulder - 0.274, -0.011],
                [0.263, shoulder - 0.274, -0.009],
            ],
            hands: [
                [-0.251, shoulder - 0.51, -0.025],
                [0.254, shoulder - 0.51, -0.022],
            ],
        }
    }

    fn head(&self) -> V {
        [self.head_x, self.shoulder + 0.227, self.head_z]
    }
}

fn body(m: &mut Prefab, pose: &Pose, look: &Look) {
    let shoulder = pose.shoulder;
    let w = pose.chest_width;
    let waist = 0.5 * (shoulder + 0.85);
    oval(m, [0., 0.957, 0.], [0.332, 0.245, 0.233], look.pants);
    oval(
        m,
        [0., waist + 0.012, 0.001],
        [w * 0.83, shoulder - 0.83, 0.242],
        look.jacket,
    );
    oval(
        m,
        [0., shoulder - 0.098, 0.],
        [w, 0.366, 0.275],
        look.jacket,
    );
    oval(
        m,
        [pose.head_x * 0.6, shoulder + 0.093, pose.head_z],
        [0.10, 0.157, 0.102],
        look.skin,
    );

    for (i, sign) in [-1., 1.].into_iter().enumerate() {
        let hip = pose.hips[i];
        let knee = pose.knees[i];
        let ankle = pose.ankles[i];
        let upper = [sign * w * 0.5, shoulder - 0.021, 0.004];
        let elbow = pose.elbows[i];
        let hand = pose.hands[i];
        let wrist = std::array::from_fn(|axis| elbow[axis] * 0.18 + hand[axis] * 0.82);

        rod(m, hip, knee, 0.173, 0.184, look.pants);
        oval(m, knee, [0.157, 0.161, 0.164], look.pants);
        rod(m, knee, ankle, 0.132, 0.143, look.pants);
        oval(m, ankle, [0.133, 0.183, 0.159], look.boot);
        oval(
            m,
            [ankle[0], 0.074, ankle[2] - 0.064],
            [0.147, 0.12, 0.276],
            look.boot,
        );
        plate(
            m,
            [ankle[0], 0.016, ankle[2] - 0.068],
            [0.147, 0.032, 0.264],
            SOLE,
        );

        oval(m, upper, [0.146, 0.163, 0.156], look.jacket);
        rod(m, upper, elbow, 0.139, 0.147, look.jacket);
        oval(m, elbow, [0.122, 0.123, 0.117], look.jacket);
        rod(m, elbow, wrist, 0.115, 0.112, look.jacket);
        rod(m, wrist, hand, 0.104, 0.103, look.cuff);
        oval(m, hand, [0.077, 0.114, 0.068], look.skin);
    }
}

fn face(m: &mut Prefab, [x, y, z]: V, look: &Look) {
    oval(m, [x, y, z], [0.195, 0.244, 0.194], look.skin);
    oval(
        m,
        [x, y - 0.047, z - 0.035],
        [0.151, 0.146, 0.139],
        look.skin,
    );
    oval(
        m,
        [x, y + 0.047, z + 0.019],
        [0.204, 0.166, 0.184],
        look.hair,
    );
    oval(
        m,
        [x, y - 0.008, z - 0.107],
        [0.036, 0.056, 0.048],
        look.skin,
    );
    oval(
        m,
        [x, y - 0.06, z - 0.101],
        [0.053, 0.012, 0.016],
        "#80605a",
    );

    for sign in [-1., 1.] {
        oval(
            m,
            [x + sign * 0.092, y - 0.006, z],
            [0.035, 0.065, 0.039],
            look.skin,
        );
        oval(
            m,
            [x + sign * 0.039, y + 0.023, z - 0.093],
            [0.027, 0.012, 0.017],
            "#303034",
        );
        oval(
            m,
            [x + sign * 0.038, y + 0.042, z - 0.092],
            [0.041, 0.01, 0.015],
            look.hair,
        );
    }
}

fn cap(m: &mut Prefab, [x, y, z]: V, crown: &str, brim: &str) {
    oval(m, [x, y + 0.075, z], [0.219, 0.132, 0.213], crown);
    oval(m, [x, y + 0.057, z - 0.087], [0.215, 0.028, 0.188], brim);
}

fn uniform(m: &mut Prefab, shoulder: f32, width: f32, trim: &str, fastener: &str) {
    plate(m, [0., 1.018, -0.11], [width * 0.73, 0.047, 0.076], trim);
    plate(m, [0., 1.019, -0.156], [0.059, 0.039, 0.024], fastener);
    plate(
        m,
        [0., shoulder - 0.105, -0.135],
        [0.018, 0.303, 0.021],
        trim,
    );

    for sign in [-1., 1.] {
        part(
            m,
            "box",
            [sign * 0.045, shoulder + 0.004, -0.108],
            [0.054, 0.108, 0.025],
            [0., 0., sign * 22.],
            trim,
        );
    }
}

pub fn refine(m: &mut Prefab) {
    let (mut pose, look) = match m.id.as_str() {
        "human-scale" => (
            Pose::standing(1.417, 0.378),
            Look {
                skin: "#af846a",
                hair: "#473229",
                jacket: "#68817e",
                cuff: "#4f6865",
                pants: "#394647",
                boot: "#414147",
            },
        ),
        "mannequin" => (
            Pose::standing(1.410, 0.332),
            Look {
                skin: "#c2b9a8",
                hair: "#c2b9a8",
                jacket: "#c0b7a7",
                cuff: "#9d978d",
                pants: "#b4ad9f",
                boot: "#a9a298",
            },
        ),
        "maintenance-worker" => (
            Pose::standing(1.405, 0.393),
            Look {
                skin: "#946d56",
                hair: "#47423a",
                jacket: "#aa6335",
                cuff: "#855133",
                pants: "#464f4c",
                boot: "#303837",
            },
        ),
        "ferry-pilot" => (
            Pose::standing(1.415, 0.365),
            Look {
                skin: "#c59d7c",
                hair: "#746f65",
                jacket: "#405262",
                cuff: "#344552",
                pants: "#333d43",
                boot: "#36363c",
            },
        ),
        "diver" => (
            Pose::standing(1.415, 0.419),
            Look {
                skin: "#333e42",
                hair: "#283239",
                jacket: "#3b4b4d",
                cuff: "#595d49",
                pants: "#333e42",
                boot: "#2b373b",
            },
        ),
        "cyborg-operator" => (
            Pose::standing(1.418, 0.388),
            Look {
                skin: "#ac7e71",
                hair: "#3b3136",
                jacket: "#552e33",
                cuff: "#616468",
                pants: "#30373c",
                boot: "#3b4246",
            },
        ),
        "security-guard" => (
            Pose::standing(1.425, 0.415),
            Look {
                skin: "#a17258",
                hair: "#392a2b",
                jacket: "#34414e",
                cuff: "#303b48",
                pants: "#28353e",
                boot: "#30363a",
            },
        ),
        "technician" => (
            Pose::standing(1.366, 0.343),
            Look {
                skin: "#c09072",
                hair: "#41332e",
                jacket: "#b4ad96",
                cuff: "#87928d",
                pants: "#455453",
                boot: "#41474b",
            },
        ),
        "dock-worker" => (
            Pose::standing(1.394, 0.394),
            Look {
                skin: "#8b5d46",
                hair: "#332923",
                jacket: "#74664c",
                cuff: "#514c42",
                pants: "#53594b",
                boot: "#45413a",
            },
        ),
        "silhouette" => (
            Pose::standing(1.415, 0.35),
            Look {
                skin: "#333e45",
                hair: "#29343b",
                jacket: "#36434a",
                cuff: "#2e3b42",
                pants: "#303c43",
                boot: "#29363c",
            },
        ),
        _ => return,
    };

    match m.id.as_str() {
        "human-scale" => {
            pose.head_x = -0.016;
            pose.ankles[0][2] = -0.043;
            pose.knees[0][2] = -0.048;
            pose.hands[1][0] = 0.221;
        }
        "mannequin" => {
            pose.elbows[0][0] = -0.236;
            pose.hands[0][0] = -0.215;
            pose.elbows[1][0] = 0.252;
            pose.hands[1][0] = 0.255;
        }
        "maintenance-worker" => {
            pose.elbows[0] = [-0.268, 1.102, -0.045];
            pose.hands[0] = [-0.248, 1.026, -0.193];
        }
        "ferry-pilot" => {
            pose.elbows[1] = [0.24, 1.146, -0.026];
            pose.hands[1] = [0.17, 1.212, -0.21];
            pose.head_x = 0.018;
        }
        "diver" => {
            pose.elbows = [[-0.278, 1.14, -0.04], [0.275, 1.145, -0.042]];
            pose.hands = [[-0.234, 1.117, -0.222], [0.233, 1.14, -0.222]];
        }
        "cyborg-operator" => {
            pose.elbows[1] = [0.253, 1.148, -0.071];
            pose.hands[1] = [0.223, 1.19, -0.204];
            pose.head_x = -0.014;
        }
        "security-guard" => {
            pose.ankles[0][0] = -0.155;
            pose.ankles[1][0] = 0.153;
            pose.elbows[0] = [-0.245, 1.182, -0.03];
            pose.hands[0] = [-0.138, 1.375, -0.175];
        }
        "technician" => {
            pose.elbows = [[-0.227, 1.087, -0.038], [0.227, 1.094, -0.041]];
            pose.hands = [[-0.114, 1.129, -0.244], [0.092, 1.177, -0.226]];
            pose.head_z = -0.041;
        }
        "dock-worker" => {
            pose.elbows[1] = [0.239, 1.12, -0.035];
            pose.hands[1] = [0.208, 1.131, -0.161];
            pose.head_x = 0.013;
        }
        "silhouette" => {
            pose.ankles[0][2] = -0.11;
            pose.ankles[1][2] = 0.063;
            pose.knees[0][2] = -0.071;
            pose.knees[1][2] = 0.028;
            pose.hands[0][2] = 0.063;
            pose.hands[1][2] = -0.128;
        }
        _ => {}
    }

    m.parts.clear();
    body(m, &pose, &look);
    let head = pose.head();
    let [x, y, z] = head;
    if !matches!(m.id.as_str(), "mannequin" | "diver" | "silhouette") {
        face(m, head, &look);
    }

    match m.id.as_str() {
        "human-scale" => {
            oval(m, [0., 1.468, 0.], [0.225, 0.068, 0.164], look.cuff);
            plate(m, [0.086, 1.329, -0.131], [0.071, 0.061, 0.022], look.cuff);
        }
        "mannequin" => {
            oval(m, head, [0.177, 0.239, 0.183], look.skin);
            oval(
                m,
                [x, y - 0.046, z - 0.016],
                [0.145, 0.153, 0.168],
                look.skin,
            );
            oval(m, [0., 1.458, 0.], [0.16, 0.05, 0.152], look.cuff);
            for sign in [-1., 1.] {
                oval(
                    m,
                    [sign * 0.176, 1.392, 0.004],
                    [0.116, 0.122, 0.12],
                    look.cuff,
                );
                oval(
                    m,
                    [sign * 0.118, 0.533, -0.05],
                    [0.112, 0.132, 0.085],
                    look.cuff,
                );
            }
        }
        "maintenance-worker" => {
            cap(m, head, "#e2b23d", "#d0a540");
            oval(
                m,
                [x, y + 0.141, z + 0.012],
                [0.059, 0.034, 0.122],
                "#edbc4e",
            );
            uniform(m, pose.shoulder, pose.chest_width, "#6b5244", "#9c997e");
            for sign in [-1., 1.] {
                plate(
                    m,
                    [sign * 0.115, 1.293, -0.118],
                    [0.043, 0.252, 0.026],
                    "#cfc387",
                );
                plate(
                    m,
                    [sign * 0.216, 1.31, 0.063],
                    [0.034, 0.241, 0.038],
                    "#cfc387",
                );
            }
            plate(m, [0.168, 0.99, -0.069], [0.092, 0.175, 0.088], "#745448");
            rod(
                m,
                [-0.247, 0.955, -0.197],
                [-0.247, 1.126, -0.197],
                0.027,
                0.027,
                STEEL,
            );
        }
        "ferry-pilot" => {
            cap(m, head, "#b0bac0", "#394655");
            plate(
                m,
                [x, y + 0.092, z - 0.109],
                [0.049, 0.037, 0.015],
                "#bc9e59",
            );
            uniform(m, pose.shoulder, pose.chest_width, "#303d4e", "#af995e");
            for sign in [-1., 1.] {
                plate(
                    m,
                    [sign * 0.145, 1.432, -0.003],
                    [0.067, 0.026, 0.122],
                    "#b29a5d",
                );
            }
        }
        "diver" => {
            oval(m, [x, y, z], [0.245, 0.279, 0.24], "#29343a");
            oval(
                m,
                [x, y + 0.028, z - 0.102],
                [0.205, 0.114, 0.069],
                "#65787a",
            );
            oval(
                m,
                [x, y + 0.031, z - 0.126],
                [0.169, 0.079, 0.037],
                "#779b9a",
            );
            oval(m, [x, y - 0.072, z - 0.11], [0.10, 0.076, 0.076], "#212d31");
            plate(m, [0., 1.26, 0.169], [0.26, 0.491, 0.155], "#465658");
            plate(m, [0., 1.256, -0.149], [0.139, 0.215, 0.071], "#4a5754");
            for sign in [-1., 1.] {
                oval(
                    m,
                    [sign * 0.098, 1.258, 0.196],
                    [0.135, 0.511, 0.152],
                    "#8e8969",
                );
                rod(
                    m,
                    [sign * 0.049, y - 0.074, -0.116],
                    [sign * 0.159, y - 0.174, -0.083],
                    0.043,
                    0.041,
                    "#252f35",
                );
                rod(
                    m,
                    [sign * 0.159, y - 0.174, -0.083],
                    [sign * 0.152, 1.247, -0.105],
                    0.043,
                    0.041,
                    "#252f35",
                );
                plate(
                    m,
                    [sign * 0.111, 1.294, -0.119],
                    [0.043, 0.28, 0.03],
                    "#83816a",
                );
            }
        }
        "cyborg-operator" => {
            oval(
                m,
                [x + 0.076, y + 0.007, z - 0.051],
                [0.102, 0.16, 0.135],
                "#778283",
            );
            plate(
                m,
                [x + 0.052, y + 0.024, z - 0.115],
                [0.069, 0.027, 0.019],
                "#afc5a5",
            );
            plate(m, [0.09, 1.307, -0.133], [0.134, 0.138, 0.033], "#858280");
            rod(m, pose.elbows[1], pose.hands[1], 0.122, 0.12, "#757d7c");
            oval(m, pose.elbows[1], [0.133, 0.128, 0.123], "#535b60");
            plate(m, [0.115, 1.21, -0.19], [0.079, 0.048, 0.034], "#42635e");
        }
        "security-guard" => {
            cap(m, head, "#404c57", "#303944");
            uniform(m, pose.shoulder, pose.chest_width, "#242f3b", "#80868c");
            plate(m, [0., 1.23, -0.124], [0.265, 0.245, 0.053], "#46545e");
            plate(m, [-0.123, 1.374, -0.124], [0.052, 0.113, 0.045], "#2b3338");
            rod(
                m,
                [-0.12, 1.413, -0.126],
                [-0.121, 1.524, -0.116],
                0.01,
                0.012,
                "#2b3338",
            );
            plate(m, [0.089, 1.336, -0.154], [0.061, 0.033, 0.018], "#85958d");
        }
        "technician" => {
            oval(
                m,
                [x, y - 0.034, z + 0.095],
                [0.092, 0.083, 0.108],
                look.hair,
            );
            plate(
                m,
                [x, y + 0.027, z - 0.106],
                [0.155, 0.045, 0.026],
                "#6f8886",
            );
            plate(
                m,
                [x, y + 0.028, z - 0.124],
                [0.103, 0.026, 0.013],
                "#aabbb0",
            );
            uniform(m, pose.shoulder, pose.chest_width, "#8e937e", STEEL);
            part(
                m,
                "box",
                [-0.035, 1.145, -0.247],
                [0.219, 0.158, 0.027],
                [-27., 0., -8.],
                "#525e60",
            );
            part(
                m,
                "box",
                [-0.035, 1.151, -0.263],
                [0.179, 0.117, 0.01],
                [-27., 0., -8.],
                "#7c9696",
            );
        }
        "dock-worker" => {
            oval(
                m,
                [x, y + 0.071, z + 0.004],
                [0.211, 0.126, 0.212],
                "#79433a",
            );
            uniform(m, pose.shoulder, pose.chest_width, "#686348", "#a89a6e");
            for sign in [-1., 1.] {
                plate(
                    m,
                    [sign * 0.112, 1.294, -0.116],
                    [0.04, 0.246, 0.027],
                    "#a09264",
                );
            }
            for offset in [-0.037, 0., 0.037] {
                part(
                    m,
                    "torus",
                    [0.222, 0.998, -0.144 + offset],
                    [0.179, 0.245, 0.135],
                    [0., 14., -18.],
                    "#b29b72",
                );
            }
        }
        "silhouette" => {
            oval(m, head, [0.19, 0.235, 0.196], look.skin);
            oval(
                m,
                [x, y + 0.038, z + 0.024],
                [0.21, 0.183, 0.193],
                look.hair,
            );
            oval(m, [0., 0.985, 0.028], [0.398, 0.55, 0.289], look.jacket);
            part(
                m,
                "box",
                [0., 0.93, -0.114],
                [0.272, 0.316, 0.055],
                [0., 0., -4.],
                look.jacket,
            );
        }
        _ => {}
    }
}
