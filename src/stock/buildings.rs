use super::*;

const STONE: &str = "#bdb3a0";
const FRAME: &str = "#343b3c";
const GLASS: &str = "#507078";
const ROOF: &str = "#494b4d";
const WALLS: [&str; 4] = ["#9c6653", "#c1a083", "#a3a598", "#a07260"];

fn shell(m: &mut Stock, x: f32, z: f32, base: f32, size: [f32; 3], color: &str) {
    m.part("wall", "box", [x, base + size[1] * 0.5, z], size, color, 0);
}

// Full-detail elevations. Keep the footprint and distant silhouette unchanged.
fn elevations(m: &mut Stock, x: f32, z: f32, w: f32, h: f32, d: f32, floors: usize) {
    let storey = h / floors as f32;
    for side in [-1., 1.] {
        let edge = x + side * w * 0.5;
        m.part(
            "drain",
            "cylinder",
            [edge + side * 0.048, h * 0.49, z - d * 0.455],
            [0.105, h * 0.98, 0.105],
            FRAME,
            4,
        );
        for floor in 0..floors {
            let y = (floor as f32 + 0.56) * storey;
            let tall = (storey * 0.42).min(1.65);
            for off in [-0.24, 0.24] {
                m.part(
                    "window",
                    "box",
                    [edge + side * 0.022, y, z + off * d],
                    [0.055, tall, (d * 0.23).min(2.1)],
                    GLASS,
                    4,
                );
            }
            m.part(
                "window",
                "box",
                [x + side * w * 0.25, y, z - d * 0.5 - 0.02],
                [(w * 0.25).min(2.5), tall, 0.07],
                GLASS,
                4,
            );
        }
    }
}
fn slab(m: &mut Stock, x: f32, y: f32, z: f32, size: [f32; 3], color: &str) {
    m.part("roof", "box", [x, y, z], size, color, 0);
}

fn pitch(m: &mut Stock, x: f32, eave: f32, z: f32, width: f32, depth: f32) {
    let degrees = 29.0_f32;
    let angle = degrees.to_radians();
    let half = width * 0.5;
    let rise = half * angle.tan();
    let fill_half = half - 0.23;
    let fill_height = rise / angle.cos();
    // Overlapping gable blocks fill the peak while remaining inside the walls below the eaves.
    for side in [-1., 1.] {
        let rotation = [0., 0., -side * degrees];
        m.rot(
            "gable",
            "box",
            [
                x + side * (fill_half - fill_height * angle.sin()) * 0.5,
                eave + rise - (fill_half * angle.tan() + fill_height * angle.cos()) * 0.5,
                z,
            ],
            [fill_half / angle.cos(), fill_height, depth - 0.52],
            rotation,
            FRAME,
            0,
        );
        m.rot(
            "roof",
            "box",
            [x + side * half * 0.5, eave + rise * 0.5, z],
            [half / angle.cos() + 0.10, 0.18, depth],
            rotation,
            ROOF,
            0,
        );
    }
}
fn facade(m: &mut Stock, x: f32, y: f32, z: f32, w: f32, h: f32, door: bool) {
    let group = if door { "door" } else { "window" };
    let color = if door { "#5a493f" } else { GLASS };
    m.part(group, "box", [x, y, z + 0.048], [w, h, 0.10], color, 1);
    m.part(
        "lintel",
        "box",
        [x, y + h * 0.5, z + 0.07],
        [w + 0.14, 0.10, 0.14],
        STONE,
        2,
    );
    if door {
        m.part(
            "handle",
            "box",
            [x + w * 0.27, 1.03, z + 0.13],
            [0.045, 0.13, 0.06],
            STONE,
            3,
        );
    } else {
        m.part(
            "mullion",
            "box",
            [x, y, z + 0.10],
            [0.045, h, 0.04],
            FRAME,
            3,
        );
    }
}

fn bays(m: &mut Stock, count: usize, center: f32, y: f32, z: f32, span: f32, height: f32) {
    let bay = span / count as f32;
    for i in 0..count {
        facade(
            m,
            center - span * 0.5 + bay * (i as f32 + 0.5),
            y,
            z,
            bay * 0.68,
            height,
            false,
        );
    }
}

fn build_arcade(m: &mut Stock, i: usize) {
    let w = 8.0 + i as f32 * 2.2;
    let d = [7.8, 9.5, 8.3, 10.6][i];
    elevations(m, 0., 0., w, 4.1, d, 1);
    shell(m, 0., 0., 0., [w, 4.1, d], WALLS[i]);
    slab(m, 0., 4.13, 0., [w + 0.26, 0.23, d + 0.26], STONE);
    slab(m, 0., 3.02, d * 0.5 + 0.65, [w, 0.16, 1.45], FRAME);
    m.part(
        "fascia",
        "box",
        [0., 3.55, d * 0.5],
        [w - 0.6, 0.48, 0.21],
        "#715246",
        1,
    );
    bays(m, i + 2, 0., 1.67, d * 0.5, w - 1.05, 2.10);
    facade(m, w * 0.5 - 0.66, 1.16, d * 0.5, 0.86, 2.32, true);
    for side in [-1., 1.] {
        m.part(
            "column",
            "box",
            [side * (w * 0.5 - 0.2), 1.48, d * 0.5 + 1.29],
            [0.18, 2.96, 0.18],
            FRAME,
            0,
        );
    }
}

fn build_corner(m: &mut Stock, i: usize) {
    let w = [8.7, 10.8, 12.1, 10.3][i];
    let d = [9.2, 8.5, 10.4, 11.6][i];
    let h = [7.1, 7.8, 8.1, 8.8][i];
    elevations(m, -0.8, 0., w, h, d, 2);
    shell(m, -0.8, 0., 0., [w, h, d], WALLS[i]);
    shell(
        m,
        w * 0.5 + 0.22,
        -d * 0.18,
        0.,
        [2.2, h - 0.9, d * 0.64],
        STONE,
    );
    slab(m, -0.8, h, 0., [w + 0.38, 0.33, d + 0.34], FRAME);
    slab(
        m,
        w * 0.5 + 0.22,
        h - 0.9,
        -d * 0.18,
        [2.37, 0.21, d * 0.65],
        FRAME,
    );
    slab(m, -0.8, 3.23, d * 0.5, [w + 0.20, 0.24, 0.72], STONE);
    bays(m, 2 + i % 2, -0.8, h - 1.7, d * 0.5, w - 0.8, 1.58);
    bays(m, 2 + i / 2, -1.6, 1.62, d * 0.5, w - 2.2, 2.18);
    facade(m, w * 0.5 - 1.43, 1.17, d * 0.5, 0.97, 2.34, true);
    facade(m, w * 0.5 + 0.30, 4.54, d * 0.14, 1.10, 1.42, false);
}

fn build_townhouse(m: &mut Stock, i: usize) {
    let w = 5.3 + 0.53 * i as f32;
    let d = 8.6 + 0.54 * i as f32;
    let h = [6.0, 6.7, 8.6, 9.3][i];
    elevations(m, 0., 0., w, h, d, if i >= 2 { 3 } else { 2 });
    shell(m, 0., 0., 0., [w, h, d], WALLS[i]);
    if i % 2 == 0 {
        pitch(m, 0., h, 0., w + 0.32, d + 0.44);
    } else {
        slab(m, 0., h, 0., [w + 0.25, 0.33, d + 0.32], ROOF);
        slab(m, 0., h + 0.35, d * 0.5, [w, 0.62, 0.28], WALLS[i]);
    }
    let z = d * 0.5;
    let x = if i % 2 == 0 { -w * 0.31 } else { w * 0.31 };
    shell(m, -x * 0.58, z - 0.07, 0.38, [2.06, 2.64, 1.12], STONE);
    slab(m, -x * 0.58, 3.02, z - 0.05, [2.25, 0.17, 1.28], ROOF);
    facade(m, x, 1.31, z, 0.97, 2.24, true);
    facade(m, -x * 0.58, 1.70, z + 0.49, 1.54, 1.33, false);
    bays(m, 2, 0., 4.68, z, w - 0.82, 1.47);
    if i >= 2 {
        bays(m, 2, 0., h - 1.25, z, w - 0.82, 1.40);
    }
    for j in 0..2 {
        let y = 0.06 + j as f32 * 0.12;
        m.part(
            "step",
            "box",
            [x, y, z + 0.42 - j as f32 * 0.13],
            [1.33, 0.12, 0.78 - j as f32 * 0.26],
            STONE,
            1,
        );
    }
}

fn build_cottage(m: &mut Stock, i: usize) {
    let w = 6.9 + i as f32 * 0.92;
    let d = [7.4, 6.6, 8.8, 8.0][i];
    let h = [2.78, 3.15, 3.47, 3.21][i];
    let side = if i % 2 == 0 { 1. } else { -1. };
    elevations(m, 0., 0., w, h, d, 1);
    shell(m, 0., 0., 0., [w, h, d], WALLS[i]);
    pitch(m, 0., h, 0., w + 0.50, d + 0.50);
    let wing_x = side * (w * 0.5 + 0.95);
    let wing_d = 3.6 + i as f32 * 0.65;
    shell(m, wing_x, -0.84, 0., [2.15, 2.55, wing_d], STONE);
    slab(m, wing_x, 2.56, -0.84, [2.37, 0.21, wing_d + 0.25], ROOF);
    facade(m, wing_x, 1.53, wing_d * 0.5 - 0.84, 1.0, 1.0, false);
    facade(m, 0., 1.13, d * 0.5, 0.91, 2.26, true);
    for x in [-w * 0.29, w * 0.29] {
        facade(m, x, 1.66, d * 0.5, 1.45, 1.08, false);
    }
    shell(
        m,
        side * w * 0.26,
        -d * 0.24,
        h - 0.3,
        [0.55, 1.72, 0.70],
        "#79594f",
    );
}

fn build_office(m: &mut Stock, i: usize) {
    let w = [12., 15., 17., 14.][i];
    let d = [10., 12., 11., 14.][i];
    let floors = i + 3;
    let h = floors as f32 * 3.20;
    shell(m, 0., 0., 0., [w, h, d], STONE);
    let core_x = if i % 2 == 0 { -w * 0.26 } else { w * 0.26 };
    shell(
        m,
        core_x,
        -d * 0.20,
        h,
        [2.7 + i as f32, 2.24, d * 0.46],
        WALLS[i],
    );
    slab(m, 0., h, 0., [w + 0.35, 0.30, d + 0.38], FRAME);
    slab(m, 0., 2.95, d * 0.50 + 0.76, [3.85, 0.24, 1.83], FRAME);
    facade(m, 0., 1.20, d * 0.50, 2.3, 2.40, true);
    for floor in 1..floors {
        let y = 3.20 * floor as f32 + 1.46;
        m.part(
            "window",
            "box",
            [-w * 0.5, y, 0.],
            [0.10, 1.54, d * 0.76],
            GLASS,
            4,
        );
        m.part(
            "window",
            "box",
            [0., y, -d * 0.5],
            [w - 1.25, 1.54, 0.10],
            GLASS,
            4,
        );
        if i >= 2 {
            facade(m, 0., y, d * 0.5, w - 1.25, 1.54, false);
        } else {
            bays(m, 2, 0., y, d * 0.5, w - 1.25, 1.54);
        }
        m.part(
            "window",
            "box",
            [w * 0.5, y, 0.],
            [0.10, 1.54, d * 0.76],
            GLASS,
            1,
        );
    }
}

fn build_workshop(m: &mut Stock, i: usize) {
    let w = 9.0 + i as f32 * 2.7;
    let d = [9.1, 11.6, 10.5, 14.2][i];
    let h = [4.6, 4.8, 5.3, 5.8][i];
    elevations(m, 0., 0., w, h, d, 1);
    shell(m, 0., 0., 0., [w, h, d], WALLS[i]);
    for bay in 0..2 {
        pitch(
            m,
            (bay as f32 - 0.5) * w * 0.5,
            h,
            0.,
            w * 0.5 + 0.1,
            d + 0.36,
        );
    }
    let z = d * 0.5;
    let span = w - 1.9;
    let bay_count = 2 + i / 2;
    for bay in 0..bay_count {
        let x = -w * 0.5 + (bay as f32 + 0.5) * span / bay_count as f32;
        facade(m, x, 1.74, z, span / bay_count as f32 - 0.56, 3.48, true);
        for row in 1..4 {
            m.part(
                "door-slat",
                "box",
                [x, row as f32 * 0.86, z + 0.11],
                [span / bay_count as f32 - 0.6, 0.034, 0.025],
                FRAME,
                3,
            );
        }
    }
    facade(m, w * 0.5 - 0.87, 1.16, z, 0.91, 2.32, true);
    m.part(
        "vent",
        "box",
        [0., h - 0.43, z + 0.05],
        [w * 0.38, 0.32, 0.11],
        FRAME,
        2,
    );
}

fn build_station(m: &mut Stock, i: usize) {
    let w = [10.0, 12.3, 14.4, 16.0][i];
    let d = [6.5, 7.8, 8.6, 9.1][i];
    let h = 3.85 + i as f32 * 0.41;
    let z = d * 0.5;
    elevations(m, 0., 0., w, h, d, 1);
    shell(m, 0., 0., 0., [w, h, d], WALLS[i]);
    slab(m, 0., h, 0., [w + 0.30, 0.29, d + 0.37], ROOF);
    let lobby_w = 3.45 + i as f32 * 0.75;
    shell(m, 0., z - 0.36, 0., [lobby_w, h + 1.08, 2.15], STONE);
    pitch(m, 0., h + 1.08, z - 0.36, lobby_w + 0.38, 2.44);
    slab(m, 0., 2.93, z + 1.10, [w + 1.20, 0.19, 2.50], FRAME);
    facade(m, 0., 1.19, z + 0.715, 1.72, 2.38, true);
    facade(m, 0., h + 0.04, z + 0.715, 1.53, 0.82, false);
    for side in [-1., 1.] {
        let x = side * (w + lobby_w) * 0.25;
        bays(m, 1 + i / 2, x, 1.67, z, (w - lobby_w) * 0.5, 1.46);
        m.part(
            "column",
            "box",
            [side * (w * 0.5 - 0.47), 1.42, z + 2.1],
            [0.20, 2.84, 0.20],
            FRAME,
            0,
        );
    }
}

fn build_apartments(m: &mut Stock, i: usize) {
    let w = [11.4, 13.5, 14.8, 16.4][i];
    let d = [9., 10., 10., 12.][i];
    let h = [8.6, 9.2, 11.5, 12.0][i];
    let wing_w = [3.6, 4.3, 5.0, 4.7][i];
    let wing_x = if i % 2 == 0 {
        w * 0.5 + wing_w * 0.5 - 0.17
    } else {
        -w * 0.5 - wing_w * 0.5 + 0.17
    };
    let wing_z = [0.74, 1.15, 1.95, 1.57][i];
    let wing_h = h - 2.65;
    elevations(m, 0., 0., w, h, d, if i < 2 { 3 } else { 4 });
    shell(m, 0., 0., 0., [w, h, d], WALLS[i]);
    shell(m, wing_x, wing_z, 0., [wing_w, wing_h, d * 0.80], STONE);
    slab(m, 0., h, 0., [w + 0.27, 0.25, d + 0.26], ROOF);
    slab(
        m,
        wing_x,
        wing_h,
        wing_z,
        [wing_w + 0.20, 0.25, d * 0.80 + 0.24],
        ROOF,
    );
    let z = d * 0.5;
    facade(m, 0., 1.13, z, 1.20, 2.26, true);
    for level in 0..(2 + i / 2) {
        let y = 4.55 + level as f32 * 2.65;
        bays(m, 2, 0., y, z, w - 1.45, 1.52);
        if y < wing_h - 0.65 {
            facade(m, wing_x, y, wing_z + d * 0.40, 1.05, 1.52, false);
        }
        let balcony_x = if (i + level) % 2 == 0 {
            w * 0.23
        } else {
            -w * 0.23
        };
        m.part(
            "balcony",
            "box",
            [balcony_x, y - 0.89, z + 0.57],
            [2.95, 0.20, 1.24],
            STONE,
            1,
        );
        m.part(
            "balcony-rail",
            "box",
            [balcony_x, y - 0.40, z + 1.16],
            [2.95, 0.75, 0.10],
            FRAME,
            2,
        );
    }
}

pub(super) const RECIPES: &[Recipe] = &[
    (
        "arch-market-arcade",
        "building architecture retail storefront shop arcade market canopy",
        build_arcade,
    ),
    (
        "arch-corner-store",
        "building architecture corner shop storefront retail mixed use masonry",
        build_corner,
    ),
    (
        "arch-townhouse",
        "building architecture townhouse rowhouse residence urban bay stoop",
        build_townhouse,
    ),
    (
        "arch-cottage",
        "building architecture detached cottage house residential pitched roof chimney",
        build_cottage,
    ),
    (
        "arch-office-midrise",
        "building architecture office commercial midrise modern window ribbon",
        build_office,
    ),
    (
        "arch-trade-workshop",
        "building architecture workshop factory garage industrial loading sawtooth",
        build_workshop,
    ),
    (
        "arch-rail-station",
        "building architecture station railroad railway passenger depot canopy transit",
        build_station,
    ),
    (
        "arch-apartment-wing",
        "building architecture apartment flats residential midrise balcony courtyard",
        build_apartments,
    ),
];
