use super::*;

const STEEL: &str = "#424a50";
const DARK: &str = "#262b2e";
const WOOD: &str = "#8b6240";
const RUBBER: &str = "#222225";
const CONCRETE: &str = "#b3aaa0";

pub(super) const RECIPES: &[Recipe] = &[
    (
        "prop-bench",
        "bench park seating outdoor furniture seat",
        |m, i| {
            let w = [1.35, 1.8, 2.2, 2.45][i];
            m.part("seat", "box", [0., 0.46, 0.], [w, 0.08, 0.44], WOOD, 0);
            if i != 1 {
                m.rot(
                    "backrest",
                    "box",
                    [0., 0.76, -0.23],
                    [w, 0.23, 0.06],
                    [-7.45, 0., 0.],
                    WOOD,
                    0,
                );
            }
            for x in [-w * 0.36, w * 0.36] {
                let span = if i == 2 { 0.26 } else { 0.10 };
                m.part("legs", "box", [x, 0.21, 0.], [span, 0.42, 0.37], STEEL, 0);
                m.part(
                    "feet",
                    "box",
                    [x, 0.025, 0.],
                    [span + 0.06, 0.05, 0.40],
                    DARK,
                    1,
                );
                if i != 1 {
                    m.rot(
                        "back-supports",
                        "box",
                        [x, 0.59, -0.205],
                        [0.05, 0.40, 0.05],
                        [-7.45, 0., 0.],
                        STEEL,
                        0,
                    );
                }
                if i == 3 {
                    m.part("arms", "box", [x, 0.68, 0.01], [0.07, 0.05, 0.37], STEEL, 1);
                    m.part("arms", "box", [x, 0.57, 0.14], [0.05, 0.20, 0.05], STEEL, 1);
                }
            }
            for z in [-0.15, -0.05, 0.05, 0.15] {
                m.part(
                    "slats",
                    "box",
                    [0., 0.501, z],
                    [w, 0.013, 0.086],
                    "#a17650",
                    2,
                );
            }
        },
    ),
    (
        "prop-table",
        "table dining work desk counter furniture",
        |m, i| {
            let (w, h, d) = [
                (0.76, 0.74, 0.72),
                (1.45, 0.75, 0.84),
                (1.20, 0.55, 0.65),
                (1.80, 1.00, 0.71),
            ][i];
            m.part("top", "box", [0., h, 0.], [w, 0.06, d], WOOD, 0);
            for z in [-d * 0.39, d * 0.39] {
                for x in [-w * 0.42, w * 0.42] {
                    m.part(
                        "legs",
                        "box",
                        [x, h * 0.49, z],
                        [0.075, h * 0.98, 0.075],
                        STEEL,
                        0,
                    );
                    m.part("feet", "box", [x, 0.02, z], [0.089, 0.04, 0.089], RUBBER, 1);
                }
                m.part(
                    "apron",
                    "box",
                    [0., h - 0.085, z],
                    [w * 0.84, 0.10, 0.05],
                    WOOD,
                    1,
                );
            }
            if i >= 2 {
                m.part(
                    "shelf",
                    "box",
                    [0., h * 0.29, 0.],
                    [w * 0.87, 0.04, d * 0.78],
                    WOOD,
                    1,
                );
            }
        },
    ),
    (
        "prop-chair",
        "chair stool seat dining bar furniture",
        |m, i| {
            let (w, h, d) = [
                (0.46, 0.45, 0.44),
                (0.52, 0.46, 0.49),
                (0.40, 0.76, 0.40),
                (0.60, 0.43, 0.54),
            ][i];
            m.part(
                "seat",
                if i == 2 { "cylinder" } else { "box" },
                [0., h, 0.],
                [w, 0.08, d],
                WOOD,
                0,
            );
            if i != 2 {
                m.rot(
                    "backrest",
                    "box",
                    [0., h + if i == 1 { 0.24 } else { 0.16 }, -d * 0.45],
                    [w, if i == 1 { 0.46 } else { 0.29 }, 0.045],
                    [-6.88, 0., 0.],
                    WOOD,
                    0,
                );
            }
            for x in [-w * 0.36, w * 0.36] {
                for z in [-d * 0.36, d * 0.36] {
                    m.part(
                        "legs",
                        "box",
                        [x, h * 0.49, z],
                        [0.045, h * 0.98, 0.045],
                        STEEL,
                        0,
                    );
                    m.part("feet", "box", [x, 0.015, z], [0.056, 0.03, 0.056], DARK, 1);
                }
                m.part(
                    "braces",
                    "box",
                    [x, h * 0.45, 0.],
                    [0.035, 0.032, d * 0.74],
                    STEEL,
                    2,
                );
                if i == 3 {
                    m.part(
                        "arms",
                        "box",
                        [x * 1.18, h + 0.20, 0.],
                        [0.08, 0.06, d * 0.93],
                        WOOD,
                        1,
                    );
                    m.part(
                        "arms",
                        "box",
                        [x * 1.18, h + 0.10, d * 0.28],
                        [0.04, 0.22, 0.04],
                        STEEL,
                        1,
                    );
                }
            }
        },
    ),
    (
        "prop-shelving",
        "shelving shelf bookcase rack storage furniture",
        |m, i| {
            let (w, h, d, shelves) = [
                (0.72, 0.88, 0.34, 2),
                (0.85, 1.90, 0.36, 5),
                (1.62, 1.28, 0.42, 3),
                (1.18, 2.24, 0.54, 5),
            ][i];
            for x in [-w * 0.48, w * 0.48] {
                m.part("sides", "box", [x, h / 2., 0.], [0.045, h, d], STEEL, 0);
                m.part(
                    "feet",
                    "box",
                    [x, 0.023, 0.],
                    [0.085, 0.046, d + 0.03],
                    DARK,
                    1,
                );
            }
            for level in 0..shelves {
                let y = 0.11 + (h - 0.18) * level as f32 / (shelves - 1) as f32;
                m.part(
                    "shelves",
                    "box",
                    [0., y, 0.],
                    [w, 0.045, d],
                    WOOD,
                    if level < 3 { 0 } else { 1 },
                );
                for z in [-d * 0.46, d * 0.46] {
                    m.part(
                        "rails",
                        "box",
                        [0., y - 0.033, z],
                        [w, 0.045, 0.028],
                        STEEL,
                        2,
                    );
                }
            }
            if i == 1 {
                m.part(
                    "back",
                    "box",
                    [0., h / 2., -d * 0.48],
                    [w, h, 0.026],
                    DARK,
                    1,
                );
            } else if i == 2 {
                m.part(
                    "divider",
                    "box",
                    [0., h * 0.50, 0.],
                    [0.035, h * 0.86, d],
                    WOOD,
                    1,
                );
            }
        },
    ),
    (
        "prop-street-lamp",
        "street lamp light pole lantern streetlight fixture sidewalk",
        |m, i| {
            let h = [2.65, 3.45, 3.95, 2.98][i];
            let heads = if i == 2 { 2 } else { 1 };
            m.part(
                "plinth",
                "cylinder",
                [0., 0.10, 0.],
                [0.32, 0.20, 0.32],
                CONCRETE,
                0,
            );
            m.part(
                "pole",
                "cylinder",
                [0., h * 0.51, 0.],
                [0.105, h * 0.98, 0.105],
                STEEL,
                0,
            );
            m.part(
                "base",
                "cylinder",
                [0., 0.37, 0.],
                [0.16, 0.38, 0.16],
                DARK,
                1,
            );
            for head in 0..heads {
                let sign = if head == 0 { 1. } else { -1. };
                let arm = [0., 0.46, 0.68, 0.29][i];
                let x = sign * arm;
                let width = if i == 0 { 0.28 } else { 0.39 };
                if i != 0 {
                    m.part(
                        "arms",
                        "box",
                        [x / 2., h - 0.08, 0.],
                        [arm + 0.08, 0.055, 0.065],
                        STEEL,
                        0,
                    );
                }
                m.part(
                    "housing",
                    if i == 0 { "cone" } else { "box" },
                    [x, h + 0.12, 0.],
                    [width, 0.14, 0.24],
                    DARK,
                    if head == 0 { 0 } else { 1 },
                );
                m.part(
                    "glass",
                    if i == 0 { "cylinder" } else { "box" },
                    [x, h, 0.],
                    [width * 0.85, if i == 0 { 0.19 } else { 0.085 }, 0.20],
                    "#eadcb2",
                    if head == 0 { 0 } else { 1 },
                );
                m.part(
                    "trim",
                    "box",
                    [x, h - 0.06, 0.],
                    [width * 0.88, 0.026, 0.21],
                    STEEL,
                    2,
                );
            }
            for y in [0.24, 0.54, h - 0.12] {
                m.part(
                    "collars",
                    "cylinder",
                    [0., y, 0.],
                    [0.18, 0.025, 0.18],
                    STEEL,
                    2,
                );
            }
        },
    ),
    (
        "prop-hydrant",
        "hydrant fire water valve street fixture standpipe",
        |m, i| {
            let h = [0.68, 0.86, 1.04, 0.77][i];
            let r = [0.21, 0.25, 0.20, 0.29][i];
            let paint = ["#a22d27", "#d29931", "#a33d2f", "#526844"][i];
            m.part(
                "flange",
                "cylinder",
                [0., 0.055, 0.],
                [r * 1.58, 0.11, r * 1.58],
                STEEL,
                0,
            );
            m.part(
                "barrel",
                "cylinder",
                [0., h * 0.48, 0.],
                [r, h * 0.87, r],
                paint,
                0,
            );
            m.part(
                "bonnet",
                if i == 3 { "box" } else { "sphere" },
                [0., h * 0.90, 0.],
                [r * 1.25, 0.17, r * 1.25],
                paint,
                0,
            );
            m.part("stem", "box", [0., h, 0.], [0.07, 0.06, 0.07], DARK, 1);
            for k in 0..[2, 3, 2, 1][i] {
                let angle = k as f32 * std::f32::consts::FRAC_PI_2;
                let (x, z) = angle.sin_cos();
                let rotation = [90., 0., -angle.to_degrees()];
                m.rot(
                    "outlets",
                    "cylinder",
                    [x * r * 0.59, h * 0.59, z * r * 0.59],
                    [0.125, 0.15, 0.125],
                    rotation,
                    paint,
                    if k == 0 { 0 } else { 1 },
                );
                m.rot(
                    "caps",
                    "cylinder",
                    [x * r * 0.92, h * 0.59, z * r * 0.92],
                    [0.15, 0.055, 0.15],
                    rotation,
                    DARK,
                    1,
                );
            }
            for y in [0.15, h * 0.78] {
                m.part(
                    "bands",
                    "cylinder",
                    [0., y, 0.],
                    [r * 1.14, 0.033, r * 1.14],
                    paint,
                    2,
                );
            }
        },
    ),
    (
        "prop-bollard",
        "bollard barrier parking post sidewalk street fixture",
        |m, i| {
            let (h, w) = [(0.74, 0.13), (0.95, 0.18), (0.54, 0.35), (1.10, 0.12)][i];
            let body = if i == 3 { "box" } else { "cylinder" };
            let paint = ["#b49236", "#4c555d", CONCRETE, "#808582"][i];
            m.part("body", body, [0., h * 0.50, 0.], [w, h, w], paint, 0);
            m.part(
                "foot",
                "cylinder",
                [0., 0.035, 0.],
                [w * 1.47, 0.07, w * 1.47],
                STEEL,
                0,
            );
            m.part(
                "cap",
                if i == 1 { "sphere" } else { body },
                [0., h, 0.],
                [w * 1.02, 0.085, w * 1.02],
                DARK,
                1,
            );
            for j in 0..if i == 0 { 2 } else { 1 } {
                m.part(
                    "reflectors",
                    body,
                    [0., h * 0.78 - j as f32 * 0.16, 0.],
                    [w + 0.01, 0.054, w + 0.01],
                    "#d6cdb2",
                    1,
                );
            }
            for x in [-0.39, 0.39] {
                for z in [-0.39, 0.39] {
                    m.part(
                        "anchors",
                        "cylinder",
                        [w * x, 0.073, w * z],
                        [0.023, 0.019, 0.023],
                        DARK,
                        2,
                    );
                }
            }
        },
    ),
    (
        "prop-pallet",
        "pallet skid wooden shipping warehouse cargo platform",
        |m, i| {
            let (w, d, rows) = [
                (1.20, 0.80, 5),
                (1.22, 1.02, 6),
                (0.80, 0.58, 4),
                (1.44, 1.12, 7),
            ][i];
            let h = 0.115 + i as f32 * 0.013;
            for x in [-w * 0.41, 0., w * 0.41] {
                m.part(
                    "runners",
                    "box",
                    [x, h / 2., 0.],
                    [w * 0.115, h, d],
                    WOOD,
                    0,
                );
            }
            m.part("deck", "box", [0., h + 0.009, 0.], [w, 0.018, d], WOOD, 0);
            for row in 0..rows {
                let z = d * ((row as f32 + 0.5) / rows as f32 - 0.5);
                m.part(
                    "deck-boards",
                    "box",
                    [0., h + 0.022, z],
                    [w, 0.026, d / rows as f32 - 0.023],
                    "#a17650",
                    1,
                );
            }
            for z in [-d * 0.38, d * 0.38] {
                m.part(
                    "bottom-boards",
                    "box",
                    [0., 0.016, z],
                    [w, 0.032, 0.113],
                    WOOD,
                    1,
                );
            }
        },
    ),
    (
        "prop-compressor",
        "air compressor tank motor pump workshop industrial machinery",
        |m, i| {
            let (w, r) = [(0.63, 0.25), (0.88, 0.34), (1.20, 0.46), (1.46, 0.51)][i];
            let h = r * 0.68;
            let paint = ["#a63d2b", "#426884", "#a99b54", "#657474"][i];
            m.rot(
                "tank",
                "cylinder",
                [0., h, 0.],
                [r, w, r],
                [0., 0., 90.],
                paint,
                0,
            );
            for x in [-w / 2., w / 2.] {
                m.part("end-caps", "sphere", [x, h, 0.], [r * 0.42, r, r], paint, 0);
            }
            for z in [-r * 0.42, r * 0.42] {
                if i < 2 {
                    m.rot(
                        "wheels",
                        "cylinder",
                        [-w * 0.31, 0.096, z],
                        [0.19, 0.065, 0.19],
                        [90., 0., 0.],
                        RUBBER,
                        1,
                    );
                }
                m.part(
                    "feet",
                    "box",
                    [w * 0.30, h * 0.21, z * 0.70],
                    [0.13, h * 0.42, 0.075],
                    DARK,
                    1,
                );
            }
            let top = h + r * 0.56;
            m.part(
                "motor",
                "box",
                [-w * 0.12, top + 0.081, 0.],
                [w * 0.42, 0.16, r * 0.69],
                STEEL,
                0,
            );
            m.part(
                "pump",
                "box",
                [w * 0.24, top + 0.039, 0.],
                [w * 0.24, 0.11, r * 0.5],
                DARK,
                0,
            );
            for j in 0..4 {
                m.part(
                    "cooling-fins",
                    "box",
                    [-w * 0.12, top + 0.113 + j as f32 * 0.019, 0.],
                    [w * 0.43, 0.012, r * 0.75],
                    DARK,
                    2,
                );
            }
            m.rot(
                "gauge",
                "cylinder",
                [w * 0.28, top + 0.13, r * 0.19],
                [0.09, 0.033, 0.09],
                [90., 0., 0.],
                "#d5d1bd",
                1,
            );
        },
    ),
    (
        "prop-dumpster",
        "dumpster skip waste bin rubbish container industrial street fixture",
        |m, i| {
            let (w, h, d) = [
                (1.34, 0.93, 0.87),
                (1.75, 1.13, 1.03),
                (2.38, 1.08, 1.42),
                (1.94, 1.43, 1.17),
            ][i];
            let paint = ["#4d634b", "#506475", "#a47743", "#586653"][i];
            let base = if i == 2 { 0. } else { 0.16 };
            m.part(
                "floor",
                "box",
                [0., base + 0.025, 0.],
                [w, 0.05, d],
                paint,
                0,
            );
            for z in [-d * 0.48, d * 0.48] {
                m.part(
                    "walls",
                    "box",
                    [0., base + h / 2., z],
                    [w, h, 0.068],
                    paint,
                    0,
                );
                m.part(
                    "rim",
                    "box",
                    [0., base + h, z],
                    [w + 0.08, 0.08, 0.092],
                    STEEL,
                    1,
                );
            }
            for x in [-w * 0.48, w * 0.48] {
                m.part(
                    "walls",
                    "box",
                    [x, base + h / 2., 0.],
                    [0.061, h, d],
                    paint,
                    0,
                );
                m.part("rim", "box", [x, base + h, 0.], [0.095, 0.08, d], STEEL, 1);
                m.part(
                    "fork-pockets",
                    "box",
                    [x, base + h * 0.55, 0.],
                    [0.12, 0.12, d * 0.76],
                    STEEL,
                    1,
                );
                for z in [-d * 0.37, d * 0.37] {
                    if i != 2 {
                        m.part(
                            "casters",
                            "sphere",
                            [x * 0.86, 0.085, z],
                            [0.14, 0.17, 0.17],
                            RUBBER,
                            1,
                        );
                    }
                }
            }
            if i != 2 {
                m.part(
                    "lid",
                    "box",
                    [0., base + h + 0.071, 0.],
                    [w, 0.075, d],
                    DARK,
                    0,
                );
                for j in 1..6 {
                    let x = w * (j as f32 / 6. - 0.5);
                    m.part(
                        "lid-ribs",
                        "box",
                        [x, base + h + 0.114, 0.],
                        [0.035, 0.024, d * 0.90],
                        STEEL,
                        2,
                    );
                }
            }
        },
    ),
];
