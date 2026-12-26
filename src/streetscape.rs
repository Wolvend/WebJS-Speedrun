//! Pedestrian-scale fixtures for the boulevards.
use super::*;

const FRAME: &str = "#394847";
const TRIM: &str = "#697b76";
const TIMBER: &str = "#a47a53";
const STONE: &str = "#a7a098";
const IVORY: &str = "#e0d9bf";
const BLUE: &str = "#597d83";

fn model(id: &str, name: &str) -> Prefab {
    Prefab {
        id: id.into(),
        name: name.into(),
        category: "Boulevard".into(),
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

fn box_at(m: &mut Prefab, p: V, s: V, color: &str) {
    district::panel(m, p, s, color);
}

fn member(m: &mut Prefab, kind: &str, from: V, to: V, width: f32, color: &str) {
    let [x, y, z] = std::array::from_fn(|i| to[i] - from[i]);
    let run = x.hypot(z);
    part(
        m,
        kind,
        std::array::from_fn(|i| (from[i] + to[i]) * 0.5),
        [width, run.hypot(y), width],
        [0., -z.atan2(x).to_degrees(), -run.atan2(y).to_degrees()],
        color,
    );
}

fn transit_shelter() -> Prefab {
    let mut m = model("transit-shelter", "Boulevard transit shelter");
    box_at(&mut m, [0., 2.53, 0.], [3.70, 0.15, 1.28], FRAME);
    box_at(&mut m, [0., 2.62, 0.025], [3.58, 0.065, 1.21], TRIM);
    box_at(&mut m, [0., 2.46, -0.47], [3.41, 0.024, 0.038], IVORY);
    box_at(&mut m, [-1.38, 2.51, -0.623], [0.56, 0.105, 0.024], BLUE);
    box_at(&mut m, [-1.38, 2.51, -0.637], [0.28, 0.028, 0.006], IVORY);
    for x in [-1.69, 0., 1.69] {
        box_at(&mut m, [x, 1.23, 0.49], [0.09, 2.46, 0.09], FRAME);
    }
    for x in [-1.69, 1.69] {
        box_at(&mut m, [x, 1.23, -0.47], [0.07, 2.46, 0.08], FRAME);
        box_at(&mut m, [x, 0.025, -0.47], [0.15, 0.05, 0.15], TRIM);
        box_at(&mut m, [x, 1.38, 0.36], [0.041, 1.56, 0.22], "#789996");
    }
    box_at(&mut m, [0., 0.75, 0.49], [3.36, 0.048, 0.07], TRIM);
    box_at(&mut m, [0., 2.23, 0.49], [3.36, 0.044, 0.07], TRIM);
    box_at(&mut m, [-0.88, 1.50, 0.505], [1.56, 1.42, 0.041], "#7d9693");
    box_at(&mut m, [0.87, 1.49, 0.51], [1.58, 1.44, 0.041], "#668985");
    box_at(&mut m, [0.87, 1.11, 0.483], [1.53, 0.10, 0.014], "#a1b1a4");
    for x in [-1.34, -0.26] {
        box_at(&mut m, [x, 0.23, 0.19], [0.13, 0.46, 0.28], FRAME);
    }
    for z in [0.038, 0.12, 0.202, 0.284] {
        box_at(&mut m, [-0.80, 0.49, z], [1.55, 0.065, 0.069], TIMBER);
    }
    box_at(&mut m, [-0.80, 0.79, 0.35], [1.55, 0.14, 0.053], TIMBER);
    box_at(&mut m, [0.89, 1.54, 0.461], [1.05, 1.01, 0.066], FRAME);
    box_at(&mut m, [0.89, 1.54, 0.423], [0.98, 0.94, 0.012], IVORY);
    box_at(&mut m, [0.89, 1.91, 0.414], [0.91, 0.13, 0.007], BLUE);
    for (a, b) in [
        ([0.53, 1.34, 0.411], [0.78, 1.50, 0.411]),
        ([0.78, 1.50, 0.411], [1.10, 1.50, 0.411]),
        ([1.10, 1.50, 0.411], [1.25, 1.66, 0.411]),
    ] {
        member(&mut m, "box", a, b, 0.018, BLUE);
    }
    for (x, y) in [(0.53, 1.34), (0.78, 1.50), (1.07, 1.50), (1.25, 1.66)] {
        part(
            &mut m,
            "sphere",
            [x, y, 0.398],
            [0.041, 0.041, 0.017],
            [0.; 3],
            "#637562",
        );
    }
    m
}

fn avenue_light() -> Prefab {
    let mut m = model("avenue-light", "Swept-arm avenue light");
    for (y, width, height, color) in [
        (0.047, 0.47, 0.094, FRAME),
        (0.28, 0.29, 0.45, FRAME),
        (0.52, 0.31, 0.047, TRIM),
        (1.15, 0.23, 1.27, FRAME),
        (2.72, 0.183, 2.03, FRAME),
        (3.75, 0.197, 0.044, TRIM),
        (4.56, 0.144, 1.63, FRAME),
    ] {
        part(
            &mut m,
            "cylinder",
            [0., y, 0.],
            [width, height, width],
            [0.; 3],
            color,
        );
    }
    let sweep = [
        ([0., 5.36, 0.], [0., 5.63, -0.13], 0.141),
        ([0., 5.63, -0.13], [0., 5.83, -0.43], 0.124),
        ([0., 5.83, -0.43], [0., 5.93, -0.87], 0.112),
        ([0., 5.93, -0.87], [0., 5.95, -1.32], 0.101),
    ];
    for (from, to, width) in sweep {
        member(&mut m, "cylinder", from, to, width, FRAME);
        part(&mut m, "sphere", to, [width; 3], [0.; 3], FRAME);
    }
    part(
        &mut m,
        "sphere",
        [0., 5.953, -1.44],
        [0.40, 0.18, 0.88],
        [0.; 3],
        FRAME,
    );
    part(
        &mut m,
        "sphere",
        [0., 5.887, -1.45],
        [0.35, 0.066, 0.69],
        [0.; 3],
        IVORY,
    );
    box_at(&mut m, [0., 0.90, -0.112], [0.094, 0.165, 0.019], TRIM);
    m
}

fn planter_bench() -> Prefab {
    let mut m = model("planter-bench", "Boulevard tree seat");
    box_at(&mut m, [0., 0.09, 0.09], [2.52, 0.18, 1.37], "#8c887e");
    for x in [-1.18, 1.18] {
        box_at(&mut m, [x, 0.34, 0.09], [0.16, 0.50, 1.33], STONE);
    }
    box_at(&mut m, [0., 0.34, 0.688], [2.36, 0.50, 0.13], STONE);
    box_at(&mut m, [0., 0.34, -0.48], [2.36, 0.50, 0.14], STONE);
    box_at(&mut m, [0., 0.48, 0.092], [2.33, 0.09, 1.10], "#575443");
    for (z, color) in [
        (-0.71, TIMBER),
        (-0.59, "#b0875c"),
        (-0.47, TIMBER),
        (-0.35, "#b0875c"),
    ] {
        box_at(&mut m, [0., 0.52, z], [2.42, 0.082, 0.104], color);
    }
    for x in [-0.91, 0.91] {
        box_at(&mut m, [x, 0.45, -0.64], [0.091, 0.08, 0.31], FRAME);
    }
    for x in [-0.83, 0.86] {
        part(
            &mut m,
            "sphere",
            [x, 0.56, 0.13],
            [0.42, 0.19, 0.53],
            [0.; 3],
            "#66754d",
        );
        part(
            &mut m,
            "sphere",
            [x * 0.90, 0.57, 0.33],
            [0.44, 0.25, 0.40],
            [0.; 3],
            "#536849",
        );
    }
    let bark = "#665644";
    member(
        &mut m,
        "cylinder",
        [0., 0.49, 0.13],
        [0.04, 2.45, 0.10],
        0.19,
        bark,
    );
    for tip in [[-0.66, 2.65, 0.13], [0.56, 2.65, -0.17], [0.23, 2.81, 0.51]] {
        member(&mut m, "cylinder", [0.025, 1.89, 0.11], tip, 0.106, bark);
    }
    for (p, s, color) in [
        ([-0.60, 2.71, 0.14], [1.05, 1.09, 0.93], "#5b744c"),
        ([0.60, 2.68, -0.14], [1.04, 1.02, 0.87], "#6e804f"),
        ([-0.20, 2.78, -0.34], [1.02, 1.13, 0.87], "#687e50"),
        ([0.19, 2.96, 0.47], [1.01, 1.18, 0.95], "#61794a"),
        ([0.01, 3.22, 0.02], [1.09, 1.11, 1.01], "#758651"),
    ] {
        part(&mut m, "sphere", p, s, [0.; 3], color);
    }
    m
}

fn crossing_signal() -> Prefab {
    let mut m = model("crossing-signal", "Pedestrian crossing signal");
    for (y, width, height, color) in [
        (0.047, 0.34, 0.094, FRAME),
        (0.24, 0.235, 0.40, FRAME),
        (1.40, 0.151, 2.57, TRIM),
    ] {
        part(
            &mut m,
            "cylinder",
            [0., y, 0.],
            [width, height, width],
            [0.; 3],
            color,
        );
    }
    box_at(&mut m, [0., 2.44, -0.11], [0.15, 0.15, 0.25], FRAME);
    box_at(&mut m, [0., 2.47, -0.25], [0.40, 0.65, 0.24], FRAME);
    for y in [2.30, 2.62] {
        box_at(&mut m, [0., y, -0.377], [0.33, 0.28, 0.035], "#252e30");
        box_at(&mut m, [0., y + 0.13, -0.42], [0.36, 0.043, 0.14], FRAME);
        for x in [-0.164, 0.164] {
            box_at(&mut m, [x, y + 0.043, -0.422], [0.032, 0.177, 0.12], FRAME);
        }
    }
    let active = "#cfdfae";
    part(
        &mut m,
        "sphere",
        [0.014, 2.392, -0.403],
        [0.045, 0.046, 0.024],
        [0.; 3],
        active,
    );
    for (from, to) in [
        ([0.012, 2.362, -0.405], [-0.023, 2.302, -0.405]),
        ([-0.023, 2.302, -0.405], [-0.068, 2.235, -0.405]),
        ([-0.023, 2.302, -0.405], [0.060, 2.235, -0.405]),
        ([0.002, 2.348, -0.405], [0.058, 2.317, -0.405]),
        ([-0.004, 2.342, -0.405], [-0.066, 2.319, -0.405]),
    ] {
        member(&mut m, "box", from, to, 0.019, active);
    }
    box_at(
        &mut m,
        [0., 2.597, -0.403],
        [0.068, 0.061, 0.015],
        "#77534a",
    );
    for (x, h) in [
        (-0.026, 0.044),
        (-0.008, 0.054),
        (0.01, 0.052),
        (0.028, 0.036),
    ] {
        box_at(
            &mut m,
            [x, 2.62 + h * 0.5, -0.403],
            [0.013, h, 0.015],
            "#77534a",
        );
    }
    box_at(&mut m, [0., 1.10, -0.085], [0.154, 0.221, 0.10], "#a68b55");
    part(
        &mut m,
        "cylinder",
        [0., 1.081, -0.144],
        [0.070, 0.025, 0.070],
        [90., 0., 0.],
        FRAME,
    );
    box_at(&mut m, [0., 1.167, -0.139], [0.08, 0.025, 0.014], IVORY);
    m
}

fn guardrail_section() -> Prefab {
    let mut m = model("guardrail-section", "Galvanized W-beam guardrail");
    let steel = "#a0a7a4";
    let shadow = "#7d8886";
    // The two raised ribs face traffic on the -X side of the beam.
    box_at(&mut m, [0., 0.65, 0.], [0.037, 0.08, 3.], shadow);
    for side in [-1., 1.] {
        box_at(
            &mut m,
            [-0.064, 0.65 + side * 0.105, 0.],
            [0.043, 0.063, 3.],
            steel,
        );
        part(
            &mut m,
            "box",
            [-0.031, 0.65 + side * 0.060, 0.],
            [0.028, 0.073, 3.],
            [0., 0., side * 49.],
            steel,
        );
        part(
            &mut m,
            "box",
            [-0.039, 0.65 + side * 0.149, 0.],
            [0.026, 0.065, 3.],
            [0., 0., -side * 49.],
            shadow,
        );
    }
    for z in [-0.76, 0.76] {
        box_at(&mut m, [0.115, 0.392, z], [0.095, 0.784, 0.12], "#737d7c");
        box_at(&mut m, [0.059, 0.65, z], [0.098, 0.18, 0.16], shadow);
        box_at(&mut m, [-0.080, 0.755, z], [0.031, 0.057, 0.104], "#586360");
        box_at(&mut m, [-0.099, 0.755, z], [0.014, 0.039, 0.075], "#d7a355");
    }
    m
}

fn roadside_bollard() -> Prefab {
    let mut m = model("roadside-bollard", "Roadside reflector bollard");
    let enamel = "#deddd0";
    let charcoal = "#3a4140";
    box_at(&mut m, [0., 0.026, 0.], [0.155, 0.052, 0.12], "#777b71");
    box_at(&mut m, [0., 0.476, 0.], [0.117, 0.91, 0.080], enamel);
    box_at(&mut m, [0., 0.799, 0.], [0.12, 0.235, 0.084], charcoal);
    part(
        &mut m,
        "sphere",
        [0., 0.928, 0.],
        [0.117, 0.135, 0.079],
        [0.; 3],
        enamel,
    );
    for (side, color) in [(-1., "#d7c89a"), (1., "#b45343")] {
        box_at(
            &mut m,
            [0., 0.823, side * 0.048],
            [0.071, 0.105, 0.016],
            "#292f30",
        );
        box_at(
            &mut m,
            [0., 0.823, side * 0.059],
            [0.052, 0.081, 0.012],
            color,
        );
    }
    m
}

pub fn models() -> Vec<Prefab> {
    vec![
        transit_shelter(),
        avenue_light(),
        planter_bench(),
        crossing_signal(),
        guardrail_section(),
        roadside_bollard(),
    ]
}
