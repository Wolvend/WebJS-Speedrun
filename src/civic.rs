use super::*;

const MORTAR: &str = "#d7c9ae";
const STONE: &str = "#aa9f8a";
const IRON: &str = "#38494e";
const DARK_GLASS: &str = "#4e6e78";
const PALE_GLASS: &str = "#83a0a5";
const BRONZE: &str = "#a37b52";

fn prefab(id: &str, name: &str) -> Prefab {
    Prefab {
        id: id.into(),
        name: name.into(),
        category: "Civic".into(),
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

#[derive(Clone, Copy)]
struct Wall {
    p: V,
    yaw: f32,
}

impl Wall {
    fn front(p: V) -> Self {
        Self { p, yaw: 0. }
    }

    fn slab(self, m: &mut Prefab, [x, y, z]: V, s: V, roll: f32, color: &str) {
        let (sine, cosine) = self.yaw.to_radians().sin_cos();
        let [a, b, c] = self.p;
        let p = [a + x * cosine + z * sine, b + y, c - x * sine + z * cosine];
        part(m, "box", p, s, [0., self.yaw, roll], color);
    }
}

fn sash(m: &mut Prefab, wall: Wall, [w, h]: [f32; 2]) {
    wall.slab(m, [0., 0., -0.036], [w + 0.125, h + 0.13, 0.11], 0., MORTAR);
    wall.slab(m, [0., 0., -0.106], [w, h, 0.055], 0., IRON);
    for (side, shade) in [(-1., DARK_GLASS), (1., PALE_GLASS)] {
        wall.slab(
            m,
            [side * w * 0.24, 0., -0.145],
            [w * 0.427, h - 0.11, 0.032],
            0.,
            shade,
        );
    }
    wall.slab(
        m,
        [0., -0.5 * h - 0.072, -0.141],
        [w + 0.23, 0.108, 0.29],
        0.,
        STONE,
    );
}

fn doors(m: &mut Prefab, wall: Wall, w: f32, trim: &str) {
    wall.slab(m, [0., 1.15, -0.041], [w + 0.17, 2.30, 0.094], 0., MORTAR);
    wall.slab(m, [0., 1.134, -0.102], [w, 2.18, 0.069], 0., trim);
    for side in [-1., 1.] {
        wall.slab(
            m,
            [side * w * 0.24, 1.505, -0.153],
            [w * 0.379, 1.23, 0.033],
            0.,
            DARK_GLASS,
        );
        wall.slab(
            m,
            [side * 0.074, 1.021, -0.157],
            [0.036, 0.172, 0.065],
            0.,
            BRONZE,
        );
    }
}

fn gable(m: &mut Prefab, frame: Wall, span: f32, depth: f32, rise: f32, wall: &str, roof: &str) {
    for course in 0..5 {
        let t = (course as f32 + 0.5) / 5.;
        for side in [-1., 1.] {
            frame.slab(
                m,
                [0., t * rise, side * (depth - 0.20)],
                [span * (1. - t) * 2. - 0.16, rise / 5. + 0.03, 0.19],
                0.,
                wall,
            );
        }
    }
    let pitch = (rise / span).atan().to_degrees();
    let length = span.hypot(rise) + 0.15;
    for side in [-1., 1.] {
        frame.slab(
            m,
            [side * span * 0.5, rise * 0.5, 0.],
            [length, 0.17, depth * 2.],
            -side * pitch,
            roof,
        );
        frame.slab(
            m,
            [side * span * 0.5, rise * 0.5, -depth],
            [length, 0.206, 0.09],
            -side * pitch,
            "#64584e",
        );
    }
    frame.slab(
        m,
        [0., rise + 0.037, 0.],
        [0.14, 0.134, depth * 2.01],
        0.,
        roof,
    );
}

fn lancet(m: &mut Prefab, wall: Wall, w: f32, h: f32) {
    wall.slab(
        m,
        [0., -0.18, -0.029],
        [w + 0.18, h - 0.30, 0.11],
        0.,
        MORTAR,
    );
    wall.slab(
        m,
        [0., h * 0.365, -0.048],
        [w * 0.72, w * 0.72, 0.102],
        45.,
        MORTAR,
    );
    wall.slab(m, [0., -0.17, -0.096], [w, h - 0.39, 0.053], 0., DARK_GLASS);
    wall.slab(
        m,
        [0., h * 0.315, -0.094],
        [w * 0.62, w * 0.62, 0.054],
        45.,
        "#738e8e",
    );
    wall.slab(m, [0., 0.071, -0.137], [0.066, h - 0.17, 0.05], 0., IRON);
    wall.slab(
        m,
        [0., -h * 0.5 - 0.068, -0.118],
        [w + 0.27, 0.12, 0.30],
        0.,
        STONE,
    );
}

fn chapel() -> Prefab {
    let mut m = prefab("village-chapel", "Village chapel");
    let plaster = "#b0a68e";
    let slate = "#516164";
    slab(&mut m, [0., 0.136, 0.49], [6.9, 0.272, 9.52], STONE);
    slab(&mut m, [0., 2.132, 0.63], [6.08, 3.72, 8.58], plaster);
    gable(
        &mut m,
        Wall::front([0., 3.958, 0.63]),
        3.25,
        4.53,
        1.72,
        plaster,
        slate,
    );
    slab(&mut m, [0., 0.139, -4.71], [2.25, 0.278, 1.52], STONE);
    slab(&mut m, [0., 0.295, -4.44], [1.99, 0.18, 1.01], MORTAR);
    doors(&mut m, Wall::front([0., 0.375, -3.66]), 1.37, "#695748");
    gable(
        &mut m,
        Wall::front([0., 2.82, -4.13]),
        1.22,
        0.89,
        0.695,
        plaster,
        slate,
    );
    for x in [-0.942, 0.942] {
        slab(&mut m, [x, 1.516, -4.888], [0.20, 2.30, 0.21], "#756457");
        slab(&mut m, [x, 0.465, -4.888], [0.34, 0.26, 0.32], STONE);
    }
    lancet(&mut m, Wall::front([0., 4.52, -3.73]), 0.75, 0.89);
    for side in [-1., 1.] {
        for z in [-2.16, 0.46] {
            lancet(
                &mut m,
                Wall {
                    p: [side * 3.04, 2.23, z],
                    yaw: -side * 90.,
                },
                0.86,
                1.93,
            );
        }
        for z in [-3.09, -0.805, 1.75, 4.55] {
            slab(&mut m, [side * 3.10, 1.34, z], [0.38, 2.14, 0.35], STONE);
            part(
                &mut m,
                "box",
                [side * 3.09, 2.45, z],
                [0.44, 0.153, 0.42],
                [0., 0., side * -14.],
                MORTAR,
            );
        }
    }
    let (tx, tz) = (-3.69, 2.72);
    slab(&mut m, [tx, 0.136, tz], [2.69, 0.272, 2.76], STONE);
    slab(&mut m, [tx, 3.22, tz], [2.41, 5.91, 2.48], plaster);
    slab(&mut m, [tx, 6.187, tz], [2.55, 0.176, 2.58], MORTAR);
    for x in [-0.963, 0.963] {
        for z in [-0.989, 0.989] {
            slab(
                &mut m,
                [tx + x, 6.997, tz + z],
                [0.323, 1.462, 0.327],
                STONE,
            );
        }
    }
    for yaw in [0., 90., 180., 270.] {
        Wall {
            p: [tx, 7.75, tz],
            yaw,
        }
        .slab(&mut m, [0., 0., -1.025], [2.45, 0.236, 0.35], 0., MORTAR);
    }
    part(
        &mut m,
        "cone",
        [tx, 8.78, tz],
        [3.23, 2.02, 3.23],
        [0.; 3],
        slate,
    );
    part(
        &mut m,
        "cone",
        [tx, 6.813, tz],
        [0.84, 0.60, 0.84],
        [0.; 3],
        BRONZE,
    );
    part(
        &mut m,
        "cylinder",
        [tx, 6.517, tz],
        [0.94, 0.13, 0.94],
        [0.; 3],
        BRONZE,
    );
    part(
        &mut m,
        "cylinder",
        [tx, 7.29, tz],
        [0.09, 0.56, 0.09],
        [0.; 3],
        IRON,
    );
    slab(&mut m, [tx, 10.04, tz], [0.083, 0.64, 0.088], BRONZE);
    slab(&mut m, [tx, 10.11, tz], [0.43, 0.08, 0.086], BRONZE);
    lancet(&mut m, Wall::front([tx, 4.73, 1.475]), 0.56, 1.26);
    slab(&mut m, [3.99, 0.136, 2.91], [2.60, 0.272, 2.98], STONE);
    slab(&mut m, [3.91, 1.636, 2.91], [2.56, 2.76, 2.83], plaster);
    slab(&mut m, [3.59, 3.101, 2.91], [1.76, 0.21, 2.83], plaster);
    part(
        &mut m,
        "box",
        [3.96, 3.36, 2.91],
        [2.94, 0.16, 3.07],
        [0., 0., -15.],
        slate,
    );
    part(
        &mut m,
        "box",
        [3.96, 3.35, 1.38],
        [2.97, 0.184, 0.086],
        [0., 0., -15.],
        "#64584e",
    );
    sash(&mut m, Wall::front([4.12, 1.87, 1.495]), [0.74, 1.21]);
    sash(
        &mut m,
        Wall {
            p: [5.19, 1.87, 2.9],
            yaw: -90.,
        },
        [0.83, 1.14],
    );
    m
}

fn garage(m: &mut Prefab, x: f32, z: f32) {
    slab(m, [x, 1.78, z - 0.032], [3.16, 3.144, 0.145], STONE);
    slab(m, [x, 1.693, z - 0.124], [2.83, 2.98, 0.093], "#943f36");
    for y in [0.51, 0.88, 1.24, 1.61, 1.98, 2.36, 2.72] {
        slab(m, [x, y, z - 0.181], [2.79, 0.057, 0.039], "#723c36");
    }
    for dx in [-0.827, 0., 0.827] {
        slab(m, [x + dx, 2.551, z - 0.191], [0.69, 0.27, 0.071], IRON);
        slab(
            m,
            [x + dx, 2.551, z - 0.235],
            [0.595, 0.177, 0.023],
            PALE_GLASS,
        );
    }
    slab(m, [x, 0.201, z - 0.197], [2.89, 0.134, 0.254], IRON);
}

fn fire_station() -> Prefab {
    let mut m = prefab("fire-station", "Fire station");
    let brick = "#a26b55";
    slab(&mut m, [0., 0.087, 0.], [11.16, 0.174, 11.46], STONE);
    slab(&mut m, [0., 2.839, 0.69], [10.36, 5.33, 8.45], brick);
    slab(&mut m, [0., 3.49, 0.69], [10.54, 0.167, 8.59], MORTAR);
    slab(&mut m, [0., 5.508, 0.69], [10.59, 0.252, 8.61], MORTAR);
    slab(
        &mut m,
        [-0.968, 5.727, 0.68],
        [8.43, 0.235, 8.38],
        "#68736d",
    );
    for x in [-3.036, 0.431] {
        garage(&mut m, x, -3.535);
        slab(&mut m, [x, 0.177, -4.595], [3.24, 0.045, 1.91], "#b6ab94");
        slab(&mut m, [x, 3.356, -3.693], [2.09, 0.15, 0.167], IRON);
        slab(&mut m, [x, 3.361, -3.786], [0.66, 0.097, 0.049], "#bc694e");
    }
    doors(&mut m, Wall::front([3.65, 0.174, -3.535]), 1.17, IRON);
    for x in [-4.83, -1.30, 2.19, 4.84] {
        slab(&mut m, [x, 1.809, -3.571], [0.247, 3.28, 0.20], "#a77e65");
        slab(&mut m, [x, 0.385, -3.624], [0.377, 0.30, 0.27], STONE);
    }
    for x in [-3.93, -2.35, -0.45, 1.13, 3.65] {
        sash(&mut m, Wall::front([x, 4.423, -3.535]), [0.94, 1.16]);
    }
    for (side, z) in [(-1., -1.3), (-1., 1.34), (1., -1.37), (1., 1.14)] {
        sash(
            &mut m,
            Wall {
                p: [side * 5.18, 2.36, z],
                yaw: -side * 90.,
            },
            [1.09, 1.26],
        );
    }
    for side in [-1., 1.] {
        slab(
            &mut m,
            [side * 3.65, 2.451, -3.650],
            [0.112, 0.273, 0.235],
            IRON,
        );
    }
    let (x, z) = (3.62, 3.02);
    slab(&mut m, [x, 5.878, z], [2.78, 6.48, 2.81], brick);
    slab(&mut m, [x, 7.462, z], [2.90, 0.127, 2.95], STONE);
    slab(&mut m, [x, 9.148, z], [2.98, 0.249, 3.03], MORTAR);
    slab(&mut m, [x, 9.344, z], [3.16, 0.151, 3.18], IRON);
    for (p, yaw) in [
        ([x, 8.28, 1.615], 0.),
        ([5.01, 8.28, z], -90.),
        ([x, 8.28, 4.425], 180.),
    ] {
        let grille = Wall { p, yaw };
        grille.slab(&mut m, [0., 0., -0.062], [1.15, 0.93, 0.126], 0., IRON);
        for y in [-0.32, -0.11, 0.1, 0.31] {
            grille.slab(&mut m, [0., y, -0.133], [1.05, 0.088, 0.04], 0., "#797b70");
        }
    }
    part(
        &mut m,
        "cylinder",
        [x - 0.74, 9.59, z + 0.81],
        [0.22, 0.36, 0.22],
        [0.; 3],
        "#a56a56",
    );
    m
}

fn reading_bays(m: &mut Prefab, face: Wall) {
    face.slab(m, [0., 0., -0.048], [2.59, 3.29, 0.134], 0., MORTAR);
    face.slab(m, [0., 0., -0.134], [2.41, 3.10, 0.06], 0., IRON);
    for i in -1..=1 {
        face.slab(
            m,
            [i as f32 * 0.765, -0.427, -0.181],
            [0.69, 2.10, 0.048],
            0.,
            DARK_GLASS,
        );
        face.slab(
            m,
            [i as f32 * 0.765, 1.115, -0.179],
            [0.69, 0.72, 0.042],
            0.,
            PALE_GLASS,
        );
    }
    face.slab(m, [0., -1.671, -0.19], [2.70, 0.13, 0.40], 0., STONE);
}

fn library() -> Prefab {
    let mut m = prefab("town-library", "Town library");
    let brick = "#ad8b75";
    let concrete = "#b8b09d";
    slab(&mut m, [0., 0.158, 0.14], [11.36, 0.316, 10.48], STONE);
    slab(&mut m, [0., 2.782, 0.51], [10.49, 4.929, 8.62], brick);
    slab(&mut m, [0., 5.206, 0.51], [10.79, 0.269, 8.87], MORTAR);
    slab(&mut m, [0., 5.393, 0.51], [10.51, 0.116, 8.64], "#697872");
    slab(&mut m, [0., 5.635, 0.93], [7.81, 0.47, 6.65], IRON);
    slab(&mut m, [0., 5.973, 0.93], [8.15, 0.215, 6.93], concrete);
    slab(&mut m, [0., 5.973, 0.93], [7.79, 0.236, 6.61], "#73807a");
    for x in [-3.42, 0., 3.42] {
        slab(&mut m, [x, 5.636, -2.41], [1.76, 0.328, 0.051], PALE_GLASS);
    }
    for x in [-3.52, 3.52] {
        reading_bays(&mut m, Wall::front([x, 2.70, -3.80]));
    }
    for side in [-1., 1.] {
        for z in [-1.92, 1.52] {
            reading_bays(
                &mut m,
                Wall {
                    p: [side * 5.245, 2.71, z],
                    yaw: -side * 90.,
                },
            );
        }
        for dx in [-0.94, 0.94] {
            slab(
                &mut m,
                [side * 3.52 + dx, 3.093, -4.034],
                [0.104, 2.25, 0.291],
                "#8f765c",
            );
        }
    }

    slab(&mut m, [0., 0.355, -4.17], [3.45, 0.204, 1.54], MORTAR);
    for i in 0..3 {
        slab(
            &mut m,
            [0., 0.06 * (i as f32 + 1.), -5.52 + i as f32 * 0.21],
            [3.62 - i as f32 * 0.085, 0.12 * (i as f32 + 1.), 0.49],
            STONE,
        );
    }
    doors(&mut m, Wall::front([0., 0.447, -3.80]), 1.85, IRON);
    slab(&mut m, [0., 3.342, -3.94], [1.95, 0.664, 0.259], MORTAR);
    slab(
        &mut m,
        [0., 3.343, -4.083],
        [1.78, 0.494, 0.044],
        PALE_GLASS,
    );
    for x in [-0.551, 0., 0.551] {
        slab(&mut m, [x, 3.343, -4.117], [0.047, 0.478, 0.042], IRON);
    }
    slab(&mut m, [0., 4.122, -4.40], [3.93, 0.286, 1.82], MORTAR);
    slab(&mut m, [0., 4.307, -4.40], [4.054, 0.138, 1.91], concrete);
    slab(&mut m, [0., 3.984, -5.228], [3.84, 0.095, 0.083], "#9d8769");
    for side in [-1., 1.] {
        let x = side * 1.66;
        slab(&mut m, [x, 2.178, -4.91], [0.277, 3.39, 0.30], MORTAR);
        slab(&mut m, [x, 0.62, -4.91], [0.425, 0.287, 0.439], STONE);
        slab(&mut m, [x, 3.843, -4.91], [0.416, 0.178, 0.452], STONE);
        slab(
            &mut m,
            [side * 3.94, 0.445, -4.566],
            [1.58, 0.292, 0.59],
            concrete,
        );
        slab(
            &mut m,
            [side * 3.94, 0.599, -4.566],
            [1.70, 0.08, 0.66],
            "#8b785d",
        );
        for dx in [-0.45, 0., 0.45] {
            part(
                &mut m,
                "sphere",
                [side * 3.94 + dx, 0.776, -4.566],
                [0.64, 0.44, 0.55],
                [0.; 3],
                "#6d815b",
            );
        }
    }
    for x in [-3.23, 3.23] {
        sash(
            &mut m,
            Wall {
                p: [x, 3.12, 4.82],
                yaw: 180.,
            },
            [1.88, 2.02],
        );
    }
    m
}

pub fn models() -> Vec<Prefab> {
    vec![chapel(), fire_station(), library()]
}
