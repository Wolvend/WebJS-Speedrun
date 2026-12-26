use super::district::panel;
use super::*;

const INK: &str = "#343e43";
const GLASS: &str = "#567783";
const SKY_GLASS: &str = "#72919a";
const LIMESTONE: &str = "#bcb5a3";
const MORTAR: &str = "#dad1ba";
const SLATE: &str = "#485b60";
const DARK_TILE: &str = "#6e5148";
const TERRACOTTA: &str = "#9a5746";

fn prefab(id: &str, name: &str) -> Prefab {
    Prefab {
        id: id.into(),
        name: name.into(),
        category: "Neighborhood".into(),
        parts: Vec::new(),
    }
}

fn primitive(m: &mut Prefab, shape: &str, p: V, s: V, r: V, color: &str) {
    m.parts.push(Part {
        shape: shape.into(),
        p,
        s,
        r,
        color: color.into(),
    });
}

fn cylinder(m: &mut Prefab, p: V, s: V, color: &str) {
    primitive(m, "cylinder", p, s, [0.; 3], color);
}

#[derive(Clone, Copy)]
struct Face {
    origin: V,
    yaw: f32,
}

impl Face {
    fn front(origin: V) -> Self {
        Self { origin, yaw: 0. }
    }

    fn point(self, [x, y, z]: V) -> V {
        let (sine, cosine) = self.yaw.to_radians().sin_cos();
        [
            self.origin[0] + cosine * x + sine * z,
            self.origin[1] + y,
            self.origin[2] - sine * x + cosine * z,
        ]
    }

    fn slab(self, m: &mut Prefab, p: V, s: V, pitch: f32, roll: f32, color: &str) {
        primitive(m, "box", self.point(p), s, [pitch, self.yaw, roll], color);
    }
}

fn sash(m: &mut Prefab, face: Face, [w, h]: [f32; 2], trim: &str) {
    face.slab(
        m,
        [0., 0., -0.029],
        [w + 0.14, h + 0.14, 0.09],
        0.,
        0.,
        trim,
    );
    face.slab(m, [0., 0., -0.084], [w, h, 0.037], 0., 0., INK);
    for (side, glass) in [(-1., GLASS), (1., SKY_GLASS)] {
        face.slab(
            m,
            [side * w * 0.25, 0., -0.109],
            [w * 0.446, h - 0.075, 0.023],
            0.,
            0.,
            glass,
        );
    }
    face.slab(m, [0., h * 0.18, -0.128], [w, 0.046, 0.029], 0., 0., trim);
    face.slab(
        m,
        [0., -h * 0.5 - 0.092, -0.118],
        [w + 0.28, 0.098, 0.29],
        0.,
        0.,
        trim,
    );
}

fn entry(m: &mut Prefab, face: Face, width: f32, color: &str) {
    face.slab(
        m,
        [0., 1.1, -0.029],
        [width + 0.24, 2.20, 0.105],
        0.,
        0.,
        LIMESTONE,
    );
    face.slab(m, [0., 1.09, -0.091], [width, 2.07, 0.069], 0., 0., color);
    face.slab(
        m,
        [0., 1.648, -0.136],
        [width * 0.72, 0.72, 0.03],
        0.,
        0.,
        GLASS,
    );
    face.slab(m, [0., 1.648, -0.153], [0.04, 0.72, 0.029], 0., 0., color);
    face.slab(
        m,
        [width * 0.34, 1.052, -0.14],
        [0.035, 0.14, 0.058],
        0.,
        0.,
        "#b28b56",
    );
    face.slab(
        m,
        [0., 0.067, -0.184],
        [width + 0.33, 0.134, 0.40],
        0.,
        0.,
        MORTAR,
    );
}

fn gabled(
    m: &mut Prefab,
    face: Face,
    [half_span, half_depth]: [f32; 2],
    rise: f32,
    wall: &str,
    roof: &str,
) {
    let pitch = (rise / half_span).atan().to_degrees();
    let length = half_span.hypot(rise);
    // Graduated courses sit beneath the pitched roof and continue the masonry at the gable.
    for course in 0..6 {
        let low = course as f32 / 6.;
        let high = (course as f32 + 1.) / 6.;
        let width = half_span * (1. - (low + high) * 0.5) * 2. - 0.19;
        if width > 0. {
            for end in [-1., 1.] {
                face.slab(
                    m,
                    [0., (low + high) * rise * 0.5, end * (half_depth - 0.24)],
                    [width, rise / 6. + 0.016, 0.18],
                    0.,
                    0.,
                    wall,
                );
            }
        }
    }
    for side in [-1., 1.] {
        face.slab(
            m,
            [side * half_span * 0.5, rise * 0.5, 0.],
            [length + 0.25, 0.19, half_depth * 2.],
            0.,
            -side * pitch,
            roof,
        );
        for end in [-1., 1.] {
            face.slab(
                m,
                [
                    side * half_span * 0.5,
                    rise * 0.5 - 0.018,
                    end * (half_depth + 0.016),
                ],
                [length + 0.25, 0.22, 0.09],
                0.,
                -side * pitch,
                DARK_TILE,
            );
        }
    }
    face.slab(
        m,
        [0., rise + 0.026, 0.],
        [0.151, 0.144, half_depth * 2.05],
        0.,
        0.,
        roof,
    );
}

fn arch(m: &mut Prefab, face: Face, radius: f32, spring: f32, depth: f32, stone: &str) {
    let pier = 0.25;
    for side in [-1., 1.] {
        face.slab(
            m,
            [side * radius, spring * 0.5, 0.],
            [pier, spring, depth],
            0.,
            0.,
            stone,
        );
        face.slab(
            m,
            [side * radius, 0.115, 0.],
            [pier + 0.12, 0.23, depth + 0.12],
            0.,
            0.,
            LIMESTONE,
        );
    }
    for i in 0..7 {
        let t = (i as f32 + 0.5) * std::f32::consts::PI / 7.;
        let length = 2. * radius * (std::f32::consts::PI / 14.).tan() + 0.027;
        face.slab(
            m,
            [t.cos() * radius, spring + t.sin() * radius, 0.],
            [length, 0.255, depth],
            0.,
            t.to_degrees() + 90.,
            if i == 3 { MORTAR } else { stone },
        );
    }
}

fn planter(m: &mut Prefab, [x, y, z]: V, width: f32, color: &str) {
    panel(m, [x, y + 0.167, z], [width, 0.334, 0.48], color);
    panel(m, [x, y + 0.334, z], [width + 0.052, 0.069, 0.53], color);
    for (i, foliage) in ["#5c7150", "#718157", "#4e684c"].into_iter().enumerate() {
        primitive(
            m,
            "sphere",
            [x + (i as f32 - 1.) * width * 0.30, y + 0.471, z],
            [width * 0.49, 0.34 + i as f32 * 0.024, 0.50],
            [0.; 3],
            foliage,
        );
    }
}

fn shutters(m: &mut Prefab, face: Face, [window_w, h]: [f32; 2], color: &str) {
    for side in [-1., 1.] {
        let leaf = Face {
            origin: face.point([side * (window_w * 0.5 + 0.265), 0., -0.10]),
            yaw: face.yaw + side * 13.,
        };
        leaf.slab(m, [0.; 3], [0.37, h + 0.045, 0.079], 0., 0., color);
        for y in [-h * 0.32, h * 0.31] {
            leaf.slab(m, [0., y, -0.05], [0.38, 0.075, 0.038], 0., 0., "#777363");
        }
    }
}

fn vine(m: &mut Prefab, face: Face) {
    face.slab(
        m,
        [0.08, 0.82, -0.052],
        [0.058, 1.69, 0.09],
        0.,
        -11.,
        "#6d6248",
    );
    for (x, y, w, h, color) in [
        (-0.08, 0.44, 0.31, 0.43, "#465e44"),
        (0.12, 0.75, 0.35, 0.45, "#637950"),
        (0.08, 1.10, 0.44, 0.50, "#49674c"),
        (0.35, 1.41, 0.40, 0.43, "#658054"),
        (0.18, 1.67, 0.41, 0.46, "#54714e"),
        (0.45, 1.85, 0.34, 0.30, "#72875a"),
    ] {
        primitive(
            m,
            "sphere",
            face.point([x, y, -0.14]),
            [w, h, 0.22],
            [0., face.yaw, -18.],
            color,
        );
    }
}

fn downspout(m: &mut Prefab, face: Face, height: f32) {
    face.slab(
        m,
        [0., height - 0.13, -0.21],
        [0.20, 0.26, 0.24],
        0.,
        0.,
        "#776e59",
    );
    face.slab(
        m,
        [0., (height + 0.18) * 0.5, -0.19],
        [0.093, height - 0.24, 0.10],
        0.,
        0.,
        "#625d50",
    );
    face.slab(
        m,
        [0., 0.22, -0.266],
        [0.105, 0.31, 0.11],
        -33.,
        0.,
        "#625d50",
    );
}

fn cottage() -> Prefab {
    let mut m = prefab("village-cottage", "Village cottage");
    panel(&mut m, [0., 0.169, 0.], [5.39, 0.338, 5.72], LIMESTONE);
    panel(&mut m, [0., 1.725, 0.], [5.2, 2.92, 5.54], "#cab897");
    gabled(
        &mut m,
        Face::front([0., 3.16, 0.]),
        [2.77, 3.06],
        1.52,
        "#cab897",
        TERRACOTTA,
    );
    gabled(
        &mut m,
        Face::front([-1.66, 2.34, -3.35]),
        [1.23, 0.96],
        0.63,
        "#cab897",
        TERRACOTTA,
    );
    panel(&mut m, [-1.66, 0.125, -3.45], [2.34, 0.25, 1.66], LIMESTONE);
    entry(&mut m, Face::front([-1.66, 0.06, -2.77]), 0.94, "#506b65");
    for x in [-2.67, -0.65] {
        panel(&mut m, [x, 1.268, -4.02], [0.155, 2.26, 0.169], "#68564a");
        panel(&mut m, [x, 0.285, -4.02], [0.254, 0.13, 0.24], MORTAR);
        primitive(
            &mut m,
            "box",
            [x * 0.80 - 0.33, 2.12, -4.02],
            [0.116, 0.565, 0.147],
            [0., 0., if x < -1. { -39. } else { 39. }],
            "#68564a",
        );
    }
    for (origin, yaw) in [
        ([1.09, 1.75, -2.77], 0.),
        ([2.6, 1.73, -0.89], -90.),
        ([2.6, 1.73, 1.16], -90.),
        ([1.04, 1.75, 2.77], 180.),
        ([-1.15, 1.75, 2.77], 180.),
    ] {
        sash(&mut m, Face { origin, yaw }, [0.89, 1.00], "#e3d9bd");
    }
    sash(
        &mut m,
        Face::front([0., 3.69, -2.83]),
        [0.55, 0.55],
        "#d3c4a6",
    );
    panel(&mut m, [1.51, 4.10, 1.36], [0.67, 1.46, 0.65], "#80685d");
    panel(&mut m, [1.51, 4.865, 1.36], [0.79, 0.15, 0.77], LIMESTONE);
    for x in [1.36, 1.66] {
        cylinder(&mut m, [x, 5.04, 1.36], [0.218, 0.24, 0.219], DARK_TILE);
    }
    planter(&mut m, [1.10, 0., -3.24], 1.52, "#746357");
    for z in [-1.22, 1.22] {
        sash(
            &mut m,
            Face {
                origin: [-2.6, 1.67, z],
                yaw: 90.,
            },
            [0.86, 1.14],
            MORTAR,
        );
    }
    for x in [-2.34, 2.34] {
        panel(&mut m, [x, 1.62, 2.84], [0.105, 3.17, 0.12], INK);
    }
    for (origin, yaw) in [
        ([1.09, 1.75, -2.77], 0.),
        ([2.6, 1.73, -0.89], -90.),
        ([-2.6, 1.67, 1.22], 90.),
    ] {
        shutters(&mut m, Face { origin, yaw }, [0.89, 1.02], "#59716a");
    }
    for side in [-1., 1.] {
        panel(
            &mut m,
            [side * 2.877, 3.125, 0.],
            [0.156, 0.129, 6.16],
            "#766455",
        );
        panel(
            &mut m,
            [side * 2.855, 3.052, 0.],
            [0.109, 0.062, 6.12],
            "#9a8b71",
        );
        for z in [-2.35, -0.76, 0.81, 2.36] {
            panel(
                &mut m,
                [side * 2.71, 3.114, z],
                [0.29, 0.145, 0.10],
                "#69564b",
            );
        }
    }
    for x in [1.36, 1.66] {
        cylinder(&mut m, [x, 5.163, 1.36], [0.254, 0.063, 0.254], TERRACOTTA);
        cylinder(&mut m, [x, 5.197, 1.36], [0.139, 0.008, 0.139], "#493731");
    }
    for z in [-1.1, 1.44] {
        panel(&mut m, [-2.726, 0.41, z], [0.21, 0.083, 0.33], "#8c826a");
    }
    m
}

fn row_house() -> Prefab {
    let mut m = prefab("row-house", "Row house");
    panel(&mut m, [0., 0.156, 0.], [5.10, 0.312, 7.0], "#8a8377");
    panel(&mut m, [0., 2.79, 0.], [4.98, 5.03, 6.77], "#986757");
    panel(&mut m, [0., 2.98, 0.], [5.10, 0.13, 6.86], LIMESTONE);
    panel(&mut m, [0., 5.29, 0.], [5.15, 0.17, 6.94], MORTAR);
    gabled(
        &mut m,
        Face {
            origin: [0., 5.32, 0.],
            yaw: 90.,
        },
        [3.58, 2.60],
        1.66,
        "#986757",
        SLATE,
    );
    panel(&mut m, [1.76, 6.25, 0.80], [0.6, 1.45, 0.76], "#825a4b");
    panel(&mut m, [1.76, 7.02, 0.8], [0.72, 0.13, 0.88], LIMESTONE);
    entry(&mut m, Face::front([-1.30, 0.38, -3.385]), 0.91, "#384e58");
    for (i, width) in [1.32, 1.24, 1.16].into_iter().enumerate() {
        panel(
            &mut m,
            [-1.30, 0.062 * (i as f32 + 1.), -3.96 + i as f32 * 0.16],
            [width, 0.124 * (i as f32 + 1.), 0.36],
            LIMESTONE,
        );
    }
    for x in [-1.66, 0., 1.66] {
        sash(&mut m, Face::front([x, 4.05, -3.385]), [0.84, 1.50], MORTAR);
    }
    for x in [0.24, 1.63] {
        sash(&mut m, Face::front([x, 1.72, -3.385]), [0.92, 1.62], MORTAR);
    }
    for z in [-1.88, 0., 1.92] {
        sash(
            &mut m,
            Face {
                origin: [2.49, 4.08, z],
                yaw: -90.,
            },
            [0.91, 1.45],
            LIMESTONE,
        );
    }
    for side in [-1., 1.] {
        for course in 0..10 {
            panel(
                &mut m,
                [side * 2.4, 0.551 + course as f32 * 0.462, -3.407],
                [if course % 2 == 0 { 0.26 } else { 0.15 }, 0.402, 0.16],
                "#b1826e",
            );
        }
    }
    panel(&mut m, [0.9, 5.73, -2.34], [1.33, 0.99, 1.09], "#878175");
    gabled(
        &mut m,
        Face::front([0.90, 6.10, -2.34]),
        [0.74, 0.63],
        0.48,
        "#878175",
        SLATE,
    );
    sash(
        &mut m,
        Face::front([0.90, 5.83, -2.885]),
        [0.62, 0.54],
        LIMESTONE,
    );
    for x in [-1.21, 1.21] {
        for y in [1.7, 4.06] {
            sash(
                &mut m,
                Face {
                    origin: [x, y, 3.385],
                    yaw: 180.,
                },
                [0.92, 1.46],
                MORTAR,
            );
        }
    }
    m
}

fn courtyard() -> Prefab {
    let mut m = prefab("courtyard-house", "Courtyard house");
    panel(&mut m, [0., 0.073, 0.05], [9.96, 0.146, 9.75], "#a39c8a");
    panel(&mut m, [0., 1.59, 3.14], [9.47, 2.9, 3.09], "#b9a084");
    gabled(
        &mut m,
        Face {
            origin: [0., 3.045, 3.14],
            yaw: 90.,
        },
        [1.77, 4.96],
        0.80,
        "#b9a084",
        TERRACOTTA,
    );
    for side in [-1., 1.] {
        let x = side * 3.39;
        panel(&mut m, [x, 1.585, -1.36], [2.7, 2.89, 5.92], "#c4ac8f");
        gabled(
            &mut m,
            Face::front([x, 3.035, -1.36]),
            [1.52, 3.17],
            0.79,
            "#c4ac8f",
            TERRACOTTA,
        );
        sash(&mut m, Face::front([x, 1.7, -4.32]), [1.11, 1.32], MORTAR);
        for z in [-2.48, -0.05] {
            sash(
                &mut m,
                Face {
                    origin: [side * 2.04, 1.71, z],
                    yaw: side * 90.,
                },
                [1.07, 1.19],
                MORTAR,
            );
        }
        planter(&mut m, [side * 1.41, 0.146, -2.96], 1.0, "#9a6a59");
    }
    panel(&mut m, [0., 2.61, 0.94], [4.22, 0.15, 1.49], DARK_TILE);
    for x in [-1.35, 0., 1.35] {
        arch(
            &mut m,
            Face::front([x, 0.146, 0.21]),
            0.645,
            1.76,
            0.34,
            "#b7a388",
        );
    }
    entry(&mut m, Face::front([0., 0.156, 1.595]), 0.98, "#607266");
    cylinder(&mut m, [0., 0.274, -1.65], [1.23, 0.26, 1.09], LIMESTONE);
    cylinder(&mut m, [0., 0.418, -1.65], [1.13, 0.124, 0.98], MORTAR);
    cylinder(&mut m, [0., 0.486, -1.65], [0.97, 0.023, 0.85], "#568089");
    cylinder(&mut m, [0., 0.594, -1.65], [0.13, 0.22, 0.13], LIMESTONE);
    for i in 0..3 {
        panel(
            &mut m,
            [0., 0.157, -4.30 + i as f32 * 0.61],
            [1.26, 0.036, 0.28],
            "#c2b9a5",
        );
    }
    for x in [-3.55, -1.2, 1.2, 3.55] {
        sash(
            &mut m,
            Face {
                origin: [x, 1.62, 4.685],
                yaw: 180.,
            },
            [0.91, 1.24],
            MORTAR,
        );
    }
    for side in [-1., 1.] {
        for z in [-2.75, 0.2, 2.85] {
            sash(
                &mut m,
                Face {
                    origin: [side * 4.74, 1.58, z],
                    yaw: -90. * side,
                },
                [0.8, 1.16],
                MORTAR,
            );
        }
        shutters(
            &mut m,
            Face::front([side * 3.39, 1.7, -4.32]),
            [1.11, 1.32],
            "#697763",
        );
        panel(
            &mut m,
            [side * 4.89, 2.994, -1.35],
            [0.14, 0.134, 6.22],
            "#8b765e",
        );
        panel(
            &mut m,
            [side * 1.895, 2.994, -1.35],
            [0.14, 0.134, 6.22],
            "#8b765e",
        );
        downspout(
            &mut m,
            Face {
                origin: [side * 2.04, 0.146, -3.8],
                yaw: side * 90.,
            },
            2.75,
        );
    }
    vine(
        &mut m,
        Face {
            origin: [2.04, 0.15, -1.42],
            yaw: 90.,
        },
    );
    panel(&mut m, [-2.61, 3.75, 2.94], [0.51, 1.07, 0.63], "#9c7664");
    panel(&mut m, [-2.61, 4.31, 2.94], [0.61, 0.12, 0.72], LIMESTONE);
    cylinder(&mut m, [-2.61, 4.44, 2.94], [0.245, 0.20, 0.24], DARK_TILE);
    cylinder(
        &mut m,
        [-2.61, 4.547, 2.94],
        [0.285, 0.048, 0.28],
        TERRACOTTA,
    );
    panel(&mut m, [-0.71, 0.46, 0.94], [0.91, 0.085, 0.36], "#92755d");
    for x in [-0.96, -0.46] {
        panel(&mut m, [x, 0.292, 0.94], [0.135, 0.292, 0.255], LIMESTONE);
    }
    m
}

fn shop() -> Prefab {
    let mut m = prefab("corner-shop", "Corner shop");
    let upper = "#ae785f";
    let base = "#667b73";
    panel(&mut m, [0., 0.111, 0.], [9.20, 0.222, 8.95], "#9e9a8b");
    panel(&mut m, [0., 1.656, 1.55], [7.72, 2.87, 5.25], base);
    panel(&mut m, [-1.09, 1.656, -2.18], [5.53, 2.87, 2.24], base);
    panel(&mut m, [2.08, 1.652, -1.46], [0.91, 2.86, 1.28], base);
    let corner = Face {
        origin: [2.763, 0.22, -2.18],
        yaw: -44.5,
    };
    corner.slab(&mut m, [0., 1.43, 0.091], [3.04, 2.86, 0.32], 0., 0., base);
    entry(&mut m, corner, 1.27, "#4f655c");
    let front = Face::front([-1.05, 0.22, -3.30]);
    for face in [
        front,
        Face {
            origin: [3.86, 0.22, 1.36],
            yaw: -90.,
        },
    ] {
        for offset in [-1.20, 1.20] {
            sash(
                &mut m,
                Face {
                    origin: face.point([offset, 1.51, 0.]),
                    yaw: face.yaw,
                },
                [1.80, 1.64],
                "#d6ceae",
            );
        }
        face.slab(
            &mut m,
            [0., 2.49, -0.04],
            [5.02, 0.39, 0.155],
            0.,
            0.,
            "#3f5f57",
        );
        face.slab(
            &mut m,
            [0., 2.10, -0.55],
            [4.97, 0.09, 1.11],
            -11.,
            0.,
            "#a0644f",
        );
        for i in 0..8 {
            let x = (i as f32 - 3.5) * 0.60;
            face.slab(
                &mut m,
                [x, 2.092, -0.563],
                [0.26, 0.108, 1.10],
                -11.,
                0.,
                "#d9c6a2",
            );
        }
        face.slab(
            &mut m,
            [0., 1.979, -1.092],
            [4.97, 0.145, 0.064],
            0.,
            0.,
            "#ae7458",
        );
    }
    corner.slab(
        &mut m,
        [0., 2.31, -0.39],
        [2.55, 0.20, 0.93],
        -8.,
        0.,
        "#49635b",
    );
    for x in [-1.06, 1.06] {
        corner.slab(&mut m, [x, 1.88, -0.21], [0.078, 0.065, 0.57], 44., 0., INK);
    }
    panel(&mut m, [-0.38, 4.266, 0.72], [6.9, 2.35, 6.0], upper);
    panel(&mut m, [-0.38, 3.131, 0.3], [7.27, 0.183, 7.00], LIMESTONE);
    panel(&mut m, [-0.38, 5.449, 0.72], [7.22, 0.173, 6.3], MORTAR);
    gabled(
        &mut m,
        Face {
            origin: [-0.38, 5.515, 0.72],
            yaw: 90.,
        },
        [3.18, 3.64],
        0.97,
        upper,
        SLATE,
    );
    for x in [-2.47, -0.40, 1.69] {
        sash(&mut m, Face::front([x, 4.25, -2.28]), [0.90, 1.49], MORTAR);
    }
    for z in [-0.92, 1.53] {
        sash(
            &mut m,
            Face {
                origin: [3.07, 4.27, z],
                yaw: -90.,
            },
            [0.91, 1.45],
            MORTAR,
        );
    }
    planter(&mut m, [3.09, 0.22, -2.94], 0.88, "#59695b");
    for x in [-2.45, -0.38, 1.69] {
        sash(
            &mut m,
            Face {
                origin: [x, 4.27, 3.72],
                yaw: 180.,
            },
            [0.92, 1.42],
            MORTAR,
        );
        sash(
            &mut m,
            Face {
                origin: [x, 1.78, 4.175],
                yaw: 180.,
            },
            [1.19, 1.22],
            LIMESTONE,
        );
    }
    for z in [-0.94, 1.64] {
        sash(
            &mut m,
            Face {
                origin: [-3.83, 4.27, z],
                yaw: 90.,
            },
            [0.82, 1.25],
            MORTAR,
        );
    }
    for x in [-2.47, -0.40, 1.69] {
        shutters(
            &mut m,
            Face::front([x, 4.25, -2.28]),
            [0.9, 1.49],
            "#60756a",
        );
    }
    panel(&mut m, [-0.38, 5.45, -2.51], [7.30, 0.133, 0.15], "#746e63");
    panel(&mut m, [-0.38, 5.45, 3.95], [7.30, 0.133, 0.15], "#746e63");
    downspout(
        &mut m,
        Face {
            origin: [-3.40, 3.24, 3.72],
            yaw: 180.,
        },
        2.19,
    );
    panel(&mut m, [2.19, 6.30, 1.53], [0.76, 1.22, 0.54], "#876451");
    panel(&mut m, [2.19, 6.946, 1.53], [0.85, 0.125, 0.66], MORTAR);
    for x in [2.01, 2.37] {
        cylinder(&mut m, [x, 7.117, 1.53], [0.244, 0.22, 0.242], DARK_TILE);
        cylinder(&mut m, [x, 7.238, 1.53], [0.279, 0.06, 0.278], TERRACOTTA);
    }
    let sign = Face {
        origin: corner.point([0.93, 2.68, -0.50]),
        yaw: corner.yaw + 90.,
    };
    sign.slab(&mut m, [0., 0.24, 0.], [0.91, 0.08, 0.083], 0., 0., INK);
    sign.slab(&mut m, [0., 0.035, 0.], [0.72, 0.063, 0.071], 0., -31., INK);
    for x in [-0.23, 0.27] {
        sign.slab(&mut m, [x, 0.084, 0.], [0.031, 0.245, 0.034], 0., 0., INK);
    }
    sign.slab(
        &mut m,
        [0.02, -0.15, 0.],
        [0.68, 0.37, 0.084],
        0.,
        0.,
        "#82634a",
    );
    for side in [-1., 1.] {
        primitive(
            &mut m,
            "sphere",
            sign.point([0.02, -0.15, side * 0.049]),
            [0.34, 0.15, 0.052],
            [0., sign.yaw, -14.],
            "#d4b479",
        );
    }
    m
}

fn arcology() -> Prefab {
    let mut m = prefab("arcology", "Garden arcology");
    let concrete = "#b3aca0";
    let dark = "#465d63";
    let glazing = "#597b82";
    cylinder(&mut m, [0., 0.13, 0.], [11.14, 0.26, 10.95], LIMESTONE);
    cylinder(&mut m, [0., 0.563, 0.41], [9.01, 0.61, 8.66], concrete);
    cylinder(&mut m, [0., 2.26, 0.45], [8.39, 2.82, 8.03], dark);
    cylinder(&mut m, [0., 3.715, 0.46], [9.20, 0.31, 8.73], concrete);
    cylinder(&mut m, [0., 11.62, 0.54], [6.43, 16.2, 5.65], "#75888a");
    for floor in 0..7 {
        let y = 4.02 + floor as f32 * 2.27;
        let radius = 3.94 - floor as f32 * 0.061;
        cylinder(
            &mut m,
            [0., y + 0.83, 0.54],
            [radius * 1.77, 1.64, radius * 1.58],
            if floor % 2 == 0 { glazing } else { "#627e83" },
        );
        cylinder(
            &mut m,
            [0., y, 0.54],
            [radius * 2., 0.28, radius * 1.84],
            concrete,
        );
        cylinder(
            &mut m,
            [0., y - 0.193, 0.54],
            [radius * 1.91, 0.136, radius * 1.76],
            dark,
        );
        for side in [-1., 1.] {
            panel(
                &mut m,
                [side * 2.52, y + 0.34, -1.24],
                [1.18, 0.34, 0.83],
                "#857d68",
            );
            primitive(
                &mut m,
                "sphere",
                [side * 2.52, y + 0.615, -1.24],
                [1.11, 0.41, 0.79],
                [0.; 3],
                if floor % 2 == 0 { "#647754" } else { "#788361" },
            );
        }
    }
    for i in 0..12 {
        let a = i as f32 * 30.;
        let (sin, cos) = a.to_radians().sin_cos();
        let face = Face {
            origin: [sin * 3.10, 0., 0.54 - cos * 2.82],
            yaw: -a,
        };
        face.slab(
            &mut m,
            [0., 11.86, 0.],
            [0.17, 16.42, 0.23],
            0.,
            0.,
            "#aab1a7",
        );
        face.slab(
            &mut m,
            [0., 2.22, -0.68],
            [0.30, 2.88, 0.38],
            0.,
            0.,
            concrete,
        );
    }
    arch(
        &mut m,
        Face::front([0., 0.26, -3.84]),
        1.28,
        2.02,
        0.56,
        concrete,
    );
    panel(&mut m, [0., 1.44, -3.512], [2.39, 2.36, 0.29], dark);
    for side in [-1., 1.] {
        sash(
            &mut m,
            Face::front([side * 0.58, 1.54, -3.66]),
            [1.01, 1.94],
            "#a5a99d",
        );
        planter(&mut m, [side * 3.11, 0.26, -3.04], 1.45, "#92836f");
    }
    cylinder(&mut m, [0., 20.09, 0.54], [7.11, 0.32, 6.47], concrete);
    cylinder(&mut m, [0., 20.37, 0.54], [6.61, 0.21, 6.08], "#6d7965");
    cylinder(&mut m, [0., 20.99, 0.67], [4.37, 1.15, 3.97], glazing);
    cylinder(&mut m, [0., 21.653, 0.67], [4.69, 0.25, 4.18], concrete);
    cylinder(&mut m, [0., 21.845, 0.67], [3.34, 0.15, 3.02], "#687a74");
    for side in [-1., 1.] {
        cylinder(
            &mut m,
            [side * 1.48, 21.12, 2.51],
            [0.35, 1.13, 0.35],
            "#9eaa9a",
        );
    }
    m
}

pub fn models() -> Vec<Prefab> {
    vec![cottage(), row_house(), courtyard(), shop(), arcology()]
}
