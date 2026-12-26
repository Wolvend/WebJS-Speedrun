use super::*;

const BEAM: &str = "#564339";
const TIMBER: &str = "#866446";
const MASONRY: &str = "#b7a68c";
const STONE: &str = "#d3c3a5";
const IRON: &str = "#41504f";
const SLATE: &str = "#536367";
const GLASS: &str = "#54767d";
const SKY: &str = "#86a1a0";

fn building(id: &str, name: &str) -> Prefab {
    Prefab {
        id: id.into(),
        name: name.into(),
        category: "Main street".into(),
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

fn disk(m: &mut Prefab, p: V, s: V, color: &str) {
    part(m, "cylinder", p, s, [0.; 3], color);
}

fn slope(
    m: &mut Prefab,
    outer: [f32; 2],
    inner: [f32; 2],
    z: f32,
    depth: f32,
    thickness: f32,
    color: &str,
) {
    let [ax, ay] = outer;
    let [bx, by] = inner;
    let (dx, dy) = (bx - ax, by - ay);
    part(
        m,
        "box",
        [(ax + bx) * 0.5, (ay + by) * 0.5, z],
        [dx.hypot(dy), thickness, depth],
        [0., 0., dy.atan2(dx).to_degrees()],
        color,
    );
}

fn stall(m: &mut Prefab, x: f32, z: f32, goods: [&str; 3]) {
    slab(m, [x, 1.031, z], [2.05, 0.105, 0.86], TIMBER);
    slab(m, [x, 0.86, z - 0.382], [1.97, 0.22, 0.117], "#6c503a");
    for side in [-1., 1.] {
        slab(
            m,
            [x + side * 0.832, 0.572, z + 0.05],
            [0.142, 0.94, 0.674],
            BEAM,
        );
    }
    for (i, color) in goods.into_iter().enumerate() {
        let px = x + (i as f32 - 1.) * 0.595;
        slab(m, [px, 1.128, z], [0.55, 0.101, 0.54], "#a78058");
        part(
            m,
            "sphere",
            [px - 0.036, 1.229, z],
            [0.465, 0.22, 0.449],
            [0.; 3],
            color,
        );
    }
}

fn market() -> Prefab {
    let mut m = building("market-hall", "Market hall");
    slab(&mut m, [0., 0.068, 0.], [10.50, 0.136, 9.85], MASONRY);
    slab(&mut m, [0., 0.152, 0.04], [10.24, 0.036, 9.14], STONE);
    slab(&mut m, [0., 0.164, 0.29], [2.82, 0.036, 8.63], "#a59780");
    slab(&mut m, [0., 1.39, 4.30], [10.19, 2.44, 0.26], "#998672");
    for side in [-1., 1.] {
        for z in [-4.01, -1.29, 1.43, 4.14] {
            slab(&mut m, [side * 4.82, 1.662, z], [0.209, 2.99, 0.225], BEAM);
            slab(
                &mut m,
                [side * 4.82, 0.297, z],
                [0.345, 0.32, 0.345],
                MASONRY,
            );
            slab(&mut m, [side * 2.57, 2.372, z], [0.215, 4.423, 0.236], BEAM);
        }
        slab(
            &mut m,
            [side * 4.82, 3.075, 0.07],
            [0.30, 0.285, 8.63],
            BEAM,
        );
        slab(
            &mut m,
            [side * 2.57, 4.385, 0.07],
            [0.28, 0.254, 8.63],
            BEAM,
        );
        let eave = [side * 5.17, 3.16];
        let aisle_top = [side * 2.59, 4.64];
        slope(&mut m, eave, aisle_top, 0.0, 9.62, 0.174, "#776052");
        slab(
            &mut m,
            [side * 5.182, 3.152, 0.],
            [0.136, 0.16, 9.62],
            "#675048",
        );
        slope(&mut m, eave, aisle_top, -4.82, 0.114, 0.21, BEAM);
        slab(&mut m, [side * 2.58, 4.853, 0.], [0.20, 0.71, 8.81], BEAM);
        for (i, z) in [-3.34, -1.98, -0.62, 0.75, 2.12, 3.49]
            .into_iter()
            .enumerate()
        {
            slab(
                &mut m,
                [side * 2.692, 4.909, z],
                [0.028, 0.438, 1.188],
                if i % 2 == 0 { SKY } else { GLASS },
            );
        }
        let top_eave = [side * 2.87, 5.249];
        let ridge = [0., 6.54];
        slope(&mut m, top_eave, ridge, 0., 9.52, 0.18, SLATE);
        slope(&mut m, top_eave, ridge, -4.77, 0.113, 0.232, "#62625b");
        slab(
            &mut m,
            [side * 2.862, 5.218, 0.],
            [0.123, 0.158, 9.52],
            "#584d49",
        );
        for z in [-4.03, 4.12] {
            slope(
                &mut m,
                [side * 2.56, 5.17],
                [0., 6.41],
                z,
                0.164,
                0.16,
                BEAM,
            );
            slope(
                &mut m,
                [side * 2.55, 3.86],
                [side * 1.74, 4.46],
                z,
                0.166,
                0.135,
                BEAM,
            );
        }
    }
    slab(&mut m, [0., 6.568, 0.], [0.156, 0.14, 9.68], "#67736f");
    for z in [-4.03, 4.12] {
        slab(&mut m, [0., 4.465, z], [5.35, 0.236, 0.21], BEAM);
        slab(&mut m, [0., 5.179, z], [5.35, 0.182, 0.21], BEAM);
        slab(&mut m, [0., 5.776, z], [0.142, 1.214, 0.158], BEAM);
    }

    for (x, z, colors) in [
        (-3.48, -3.18, ["#c97c41", "#a94c38", "#6b8753"]),
        (-3.48, -0.57, ["#9d754a", "#c5a260", "#82975b"]),
        (-3.48, 2.05, ["#bc9251", "#b45e45", "#87664f"]),
        (3.48, -3.18, ["#849051", "#bd5b40", "#bf9150"]),
        (3.48, -0.57, ["#c98344", "#ddae5f", "#668b59"]),
        (3.48, 2.05, ["#846a4e", "#b59062", "#ad664b"]),
    ] {
        stall(&mut m, x, z, colors);
    }
    for (x, canvas) in [(-3.48, "#9d5647"), (3.48, "#667c66")] {
        for dx in [-1.04, 1.04] {
            slab(&mut m, [x + dx, 1.66, -2.76], [0.079, 1.23, 0.081], TIMBER);
        }
        part(
            &mut m,
            "box",
            [x, 2.213, -3.24],
            [2.23, 0.068, 1.31],
            [-10., 0., 0.],
            canvas,
        );
        for dx in [-0.75, 0., 0.75] {
            part(
                &mut m,
                "box",
                [x + dx, 2.222, -3.245],
                [0.28, 0.073, 1.32],
                [-10., 0., 0.],
                "#dccdad",
            );
        }
        slab(&mut m, [x, 2.064, -3.879], [2.25, 0.147, 0.064], canvas);
    }
    part(
        &mut m,
        "cylinder",
        [0., 5.66, -4.15],
        [0.58, 0.116, 0.58],
        [90., 0., 0.],
        "#d5c7a5",
    );
    part(
        &mut m,
        "box",
        [-0.043, 5.719, -4.215],
        [0.035, 0.163, 0.018],
        [0., 0., 38.],
        IRON,
    );
    part(
        &mut m,
        "box",
        [0.088, 5.648, -4.215],
        [0.031, 0.193, 0.018],
        [0., 0., 99.],
        IRON,
    );
    for z in [-2.52, 0.68] {
        slab(&mut m, [0., 4.385, z], [5.28, 0.134, 0.132], BEAM);
        disk(&mut m, [0., 3.942, z], [0.044, 0.818, 0.044], IRON);
        part(
            &mut m,
            "cone",
            [0., 3.52, z],
            [0.36, 0.158, 0.36],
            [0.; 3],
            IRON,
        );
        disk(&mut m, [0., 3.454, z], [0.23, 0.058, 0.23], "#e5c887");
    }
    m
}

#[derive(Clone, Copy)]
struct Front {
    center: V,
    yaw: f32,
}

impl Front {
    fn panel(self, m: &mut Prefab, [x, y, z]: V, s: V, color: &str) {
        let [a, b, c] = self.center;
        let (sin, cos) = self.yaw.to_radians().sin_cos();
        part(
            m,
            "box",
            [a + x * cos + z * sin, b + y, c - x * sin + z * cos],
            s,
            [0., self.yaw, 0.],
            color,
        );
    }
}

fn window(m: &mut Prefab, face: Front, [w, h]: [f32; 2], tall: bool) {
    face.panel(m, [0., 0., -0.042], [w + 0.14, h + 0.1, 0.109], STONE);
    face.panel(m, [0., 0., -0.111], [w, h, 0.041], IRON);
    for (side, glass) in [(-1., GLASS), (1., SKY)] {
        face.panel(
            m,
            [side * w * 0.242, if tall { 0.18 } else { 0. }, -0.141],
            [w * 0.426, h - if tall { 0.40 } else { 0.08 }, 0.025],
            glass,
        );
    }
    face.panel(
        m,
        [0., h * 0.204, -0.159],
        [w, 0.064, 0.034],
        if tall { IRON } else { STONE },
    );
    face.panel(
        m,
        [0., -h * 0.5 - 0.065, -0.137],
        [w + 0.23, 0.103, 0.292],
        STONE,
    );
}

fn balcony(m: &mut Prefab, x: f32, y: f32, wall_z: f32, w: f32) {
    let edge_z = wall_z - 0.65;
    slab(m, [x, y, wall_z - 0.32], [w + 0.16, 0.181, 0.89], STONE);
    slab(m, [x, y + 0.87, edge_z], [w, 0.072, 0.075], IRON);
    for side in [-1., 1.] {
        slab(
            m,
            [x + side * w * 0.47, y + 0.87, wall_z - 0.305],
            [0.079, 0.072, 0.753],
            IRON,
        );
    }
    for height in [0.341, 0.61] {
        slab(m, [x, y + height, edge_z], [w, 0.041, 0.048], IRON);
    }
    let intervals = if w > 2.5 { 6 } else { 4 };
    for i in 0..=intervals {
        let px = x + (i as f32 / intervals as f32 - 0.5) * w * 0.94;
        slab(m, [px, y + 0.48, edge_z], [0.051, 0.75, 0.048], IRON);
    }
}

fn bistro_seat(m: &mut Prefab, x: f32, z: f32) {
    disk(m, [x, 0.583, z], [0.07, 0.834, 0.07], IRON);
    disk(m, [x, 0.991, z], [0.56, 0.073, 0.56], "#947254");
    slab(m, [x + 0.48, 0.389, z], [0.29, 0.438, 0.32], "#80725c");
    part(
        m,
        "box",
        [x + 0.616, 0.663, z],
        [0.066, 0.52, 0.30],
        [0., 0., -8.],
        "#987352",
    );
}

fn cafe() -> Prefab {
    let mut m = building("terrace-cafe", "Terrace café");
    let lower = "#667b72";
    let stucco = "#a97462";
    let top = "#bf8b72";
    let awning = "#57736a";
    slab(&mut m, [0., 0.081, 0.], [10.52, 0.162, 9.86], MASONRY);
    slab(&mut m, [0., 1.724, 0.872], [9.68, 3.124, 6.68], lower);
    slab(&mut m, [-4.334, 1.694, -3.175], [0.996, 3.043, 1.42], lower);
    slab(&mut m, [4.334, 1.694, -3.175], [0.996, 3.043, 1.42], lower);
    slab(&mut m, [0., 3.267, -3.573], [9.85, 0.228, 0.72], STONE);
    slab(&mut m, [0., 4.766, 0.22], [9.48, 2.99, 7.86], stucco);
    slab(&mut m, [0., 6.263, 0.22], [9.63, 0.182, 7.99], STONE);
    slab(&mut m, [0., 7.692, 0.54], [8.76, 2.839, 7.24], top);
    slab(&mut m, [0., 9.174, 0.54], [9.05, 0.212, 7.50], STONE);
    slab(&mut m, [0., 9.301, 0.54], [8.75, 0.099, 7.18], SLATE);
    slab(&mut m, [0., 9.455, 4.105], [8.78, 0.39, 0.17], stucco);
    for side in [-1., 1.] {
        slab(
            &mut m,
            [side * 4.272, 9.455, 0.56],
            [0.21, 0.39, 7.10],
            stucco,
        );
        slab(
            &mut m,
            [side * 4.27, 3.05, -3.92],
            [0.63, 0.20, 0.20],
            STONE,
        );
    }
    slab(&mut m, [-2.42, 9.79, 2.84], [0.64, 0.96, 0.61], "#8f6c5e");
    slab(&mut m, [-2.42, 10.30, 2.84], [0.76, 0.125, 0.74], STONE);
    disk(&mut m, [-2.42, 10.49, 2.84], [0.31, 0.265, 0.31], "#916151");

    for (x, w) in [(-2.31, 2.42), (2.31, 2.42), (0., 1.31)] {
        window(
            &mut m,
            Front {
                center: [x, 1.493, -2.475],
                yaw: 0.,
            },
            [w, if x == 0. { 2.52 } else { 2.12 }],
            x == 0.,
        );
    }
    slab(&mut m, [0., 2.887, -2.546], [6.94, 0.309, 0.13], "#52645b");
    slab(
        &mut m,
        [0.428, 1.194, -2.662],
        [0.059, 0.17, 0.077],
        "#ad905d",
    );
    slab(&mut m, [0., 0.211, -2.644], [1.61, 0.098, 0.397], STONE);
    part(
        &mut m,
        "box",
        [0., 2.729, -3.194],
        [7.56, 0.103, 1.428],
        [-10., 0., 0.],
        awning,
    );
    for i in 0..8 {
        part(
            &mut m,
            "box",
            [(i as f32 - 3.5) * 0.91, 2.739, -3.194],
            [0.457, 0.11, 1.438],
            [-10., 0., 0.],
            "#d7c4a0",
        );
    }
    slab(&mut m, [0., 2.513, -3.914], [7.56, 0.159, 0.072], awning);
    for side in [-1., 1.] {
        part(
            &mut m,
            "box",
            [side * 3.47, 2.38, -3.232],
            [0.073, 0.064, 1.381],
            [20., 0., 0.],
            IRON,
        );
    }

    for (x, y, z, h, tall) in [
        (-2.52, 4.57, -3.71, 2.12, true),
        (0., 4.62, -3.71, 1.56, false),
        (2.52, 4.57, -3.71, 2.12, true),
        (-2.57, 7.82, -3.08, 1.51, false),
        (0., 7.54, -3.08, 2.13, true),
        (2.57, 7.82, -3.08, 1.51, false),
    ] {
        window(
            &mut m,
            Front {
                center: [x, y, z],
                yaw: 0.,
            },
            [1.06, h],
            tall,
        );
    }
    for (x, y, z, width) in [
        (-2.52, 3.48, -3.71, 1.89),
        (2.52, 3.48, -3.71, 1.89),
        (0., 6.43, -3.08, 3.15),
    ] {
        balcony(&mut m, x, y, z, width);
    }
    for (side, y, z) in [
        (-1., 4.65, -0.26),
        (1., 4.65, -0.26),
        (-1., 7.80, 1.74),
        (1., 7.80, 1.74),
    ] {
        window(
            &mut m,
            Front {
                center: [side * if y > 6. { 4.38 } else { 4.74 }, y, z],
                yaw: -side * 90.,
            },
            [1.13, 1.56],
            false,
        );
    }
    for side in [-1., 1.] {
        bistro_seat(&mut m, side * 2.52, -4.23);
        disk(
            &mut m,
            [side * 3.76, 0.37, -4.24],
            [0.48, 0.41, 0.48],
            "#9a6f5e",
        );
        part(
            &mut m,
            "sphere",
            [side * 3.76, 0.684, -4.24],
            [0.54, 0.555, 0.56],
            [0.; 3],
            "#627957",
        );
    }
    m
}

fn grocery_shell(m: &mut Prefab, y: f32, height: f32, color: &str) {
    slab(m, [-0.945, y, 0.18], [5.21, height, 6.68], color);
    slab(m, [2.615, y, 1.145], [1.91, height, 4.75], color);
    part(
        m,
        "box",
        [1.66, y, -1.23],
        [2.70, height, 2.70],
        [0., 45., 0.],
        color,
    );
}

fn produce(m: &mut Prefab, [x, y, z]: V, [w, depth]: [f32; 2], goods: [&str; 3]) {
    slab(m, [x, y + 0.128, z], [w, 0.239, depth], "#987757");
    slab(
        m,
        [x, y + 0.243, z],
        [w - 0.062, 0.063, depth - 0.055],
        "#725c48",
    );
    for (i, color) in goods.into_iter().enumerate() {
        part(
            m,
            "sphere",
            [x + (i as f32 - 1.) * w * 0.27, y + 0.296, z],
            [w * 0.318, 0.172 + 0.024 * i as f32, depth * 0.74],
            [0.; 3],
            color,
        );
    }
}

fn grocer() -> Prefab {
    let mut m = building("corner-grocer", "Corner grocer");
    let brick = "#a87458";
    let trim = "#4c675e";
    let canvas = "#748366";
    slab(&mut m, [0., 0.077, 0.], [7.94, 0.154, 7.94], MASONRY);
    grocery_shell(&mut m, 0.298, 0.289, "#8c7a64");
    grocery_shell(&mut m, 1.884, 2.887, brick);
    grocery_shell(&mut m, 3.428, 0.206, STONE);
    grocery_shell(&mut m, 3.605, 0.152, SLATE);
    slab(&mut m, [-3.50, 3.759, 0.16], [0.18, 0.177, 6.74], brick);
    slab(&mut m, [-0.960, 3.759, -3.17], [5.12, 0.177, 0.18], brick);
    slab(&mut m, [0., 3.759, 3.49], [7.12, 0.177, 0.18], brick);
    slab(&mut m, [3.55, 3.759, 1.18], [0.18, 0.177, 4.63], brick);
    let corner = Front {
        center: [2.615, 0.154, -2.185],
        yaw: -45.,
    };
    corner.panel(&mut m, [0., 3.605, -0.018], [2.79, 0.177, 0.192], brick);

    for (center, yaw) in [
        ([-2.14, 1.66, -3.16], 0.),
        ([0.272, 1.66, -3.16], 0.),
        ([3.57, 1.68, 0.02], -90.),
        ([3.57, 1.68, 2.10], -90.),
    ] {
        window(&mut m, Front { center, yaw }, [1.60, 1.35], false);
    }
    corner.panel(&mut m, [0., 1.226, -0.044], [1.57, 2.44, 0.095], STONE);
    corner.panel(&mut m, [0., 1.185, -0.104], [1.30, 2.35, 0.082], trim);
    for (side, shade) in [(-1., GLASS), (1., SKY)] {
        corner.panel(
            &mut m,
            [side * 0.277, 1.47, -0.157],
            [0.476, 1.549, 0.032],
            shade,
        );
    }
    corner.panel(&mut m, [0., 0.387, -0.153], [1.14, 0.383, 0.046], "#60786b");
    corner.panel(
        &mut m,
        [0.45, 1.029, -0.179],
        [0.056, 0.174, 0.070],
        "#b2966e",
    );
    corner.panel(&mut m, [0., 0.051, -0.16], [1.78, 0.097, 0.31], STONE);
    corner.panel(&mut m, [0., 2.78, -0.063], [2.03, 0.408, 0.123], trim);
    corner.panel(&mut m, [0., 2.782, -0.136], [1.67, 0.261, 0.052], "#8d9a7f");
    for (x, y, w, h) in [
        (-0.25, 2.75, 0.37, 0.145),
        (0., 2.818, 0.39, 0.122),
        (0.26, 2.75, 0.37, 0.145),
    ] {
        corner.panel(&mut m, [x, y, -0.17], [w, h, 0.027], "#d8cd9f");
    }
    for face in [
        Front {
            center: [-0.94, 0., -3.16],
            yaw: 0.,
        },
        Front {
            center: [3.52, 0., 1.04],
            yaw: -90.,
        },
    ] {
        face.panel(&mut m, [0., 2.644, -0.218], [4.55, 0.102, 0.51], canvas);
        face.panel(&mut m, [0., 2.555, -0.448], [4.55, 0.13, 0.049], trim);
        for x in [-1.74, 0., 1.74] {
            face.panel(&mut m, [x, 2.673, -0.22], [0.243, 0.065, 0.49], "#d3c3a0");
        }
    }

    for (x, w, goods) in [
        (-2.57, 0.91, ["#7f8b54", "#c79248", "#c37649"]),
        (-1.56, 0.92, ["#698650", "#899957", "#bca461"]),
        (-0.49, 0.98, ["#b76044", "#b97941", "#d2a050"]),
    ] {
        produce(&mut m, [x, 0.349, -3.618], [w, 0.56], goods);
        slab(
            &mut m,
            [x, 0.246, -3.61],
            [w * 0.77, 0.188, 0.493],
            "#76745b",
        );
    }
    produce(
        &mut m,
        [3.76, 0.184, 1.33],
        [0.33, 0.71],
        ["#b95944", "#d88649", "#b86b42"],
    );
    slab(&mut m, [3.775, 0.358, 2.95], [0.34, 0.398, 0.69], "#807359");
    slab(
        &mut m,
        [3.797, 0.582, 2.95],
        [0.348, 0.117, 0.70],
        "#a1815f",
    );

    let service = Front {
        center: [-1.87, 0.154, 3.52],
        yaw: 180.,
    };
    service.panel(&mut m, [0., 1.162, -0.032], [1.64, 2.29, 0.101], STONE);
    service.panel(&mut m, [0., 1.128, -0.106], [1.42, 2.184, 0.053], "#687673");
    for y in [0.513, 0.892, 1.265, 1.64, 2.012] {
        service.panel(&mut m, [0., y, -0.141], [1.40, 0.037, 0.038], IRON);
    }
    service.panel(&mut m, [0., 0.263, -0.166], [0.16, 0.044, 0.065], STONE);
    for x in [0.76, 2.25] {
        slab(&mut m, [x, 0.226, 3.49], [1.063, 0.134, 0.85], "#796149");
        for dz in [-0.279, 0., 0.279] {
            slab(
                &mut m,
                [x, 0.323, 3.49 + dz],
                [1.082, 0.073, 0.244],
                "#a98460",
            );
        }
        slab(&mut m, [x, 0.554, 3.47], [0.79, 0.40, 0.649], "#927457");
        slab(&mut m, [x, 0.752, 3.47], [0.83, 0.072, 0.684], "#ab8a64");
    }
    slab(&mut m, [-1.94, 3.86, 2.41], [1.13, 0.39, 0.96], "#a3a496");
    for x in [-2.15, -1.71] {
        disk(&mut m, [x, 4.071, 2.41], [0.29, 0.043, 0.29], IRON);
    }
    m
}

pub fn models() -> Vec<Prefab> {
    vec![market(), cafe(), grocer()]
}
