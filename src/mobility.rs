//! Street vehicles, with their front ends facing negative Z.
use super::district::panel as box_at;
use super::*;

const TIRE: &str = "#292b2b";
const HUB: &str = "#8e9492";
const FRAME: &str = "#333d3f";
const GLASS: &str = "#40565c";
const HEADLAMP: &str = "#dddcc7";
const TAILLAMP: &str = "#a64540";

fn vehicle(id: &str, name: &str) -> Prefab {
    Prefab {
        id: id.into(),
        name: name.into(),
        category: "Street vehicles".into(),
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

fn wheels(m: &mut Prefab, axle_x: f32, axles: [f32; 2], radius: f32, tire_width: f32) {
    for side in [-1., 1.] {
        for z in axles {
            let x = side * axle_x;
            part(
                m,
                "cylinder",
                [x, radius, z],
                [2. * radius, tire_width, 2. * radius],
                [0., 0., 90.],
                TIRE,
            );
            part(
                m,
                "cylinder",
                [x + side * tire_width * 0.5, radius, z],
                [radius * 1.30, 0.025, radius * 1.30],
                [0., 0., 90.],
                HUB,
            );
        }
    }
}

fn city_bus() -> Prefab {
    let mut m = vehicle("city-bus", "Boulevard city bus");
    let white = "#d4d3c4";
    let teal = "#467873";
    let band = "#ccc293";
    wheels(&mut m, 1.05, [-2.98, 3.17], 0.50, 0.39);
    box_at(&mut m, [0., 0.77, 0.], [1.84, 0.52, 10.95], FRAME);
    box_at(&mut m, [0., 1.96, 0.], [2.51, 2.12, 11.18], white);
    box_at(&mut m, [0., 3.075, 0.], [2.42, 0.15, 10.98], white);
    box_at(&mut m, [0., 3.22, 1.25], [1.46, 0.19, 2.70], "#b7bcad");
    for (z, length) in [(-4.53, 2.06), (0.085, 4.96), (4.61, 1.92)] {
        box_at(&mut m, [0., 0.713, z], [2.46, 0.53, length], teal);
    }
    for side in [-1., 1.] {
        let x = side * 1.257;
        box_at(&mut m, [x, 2.225, 0.], [0.028, 0.99, 10.95], FRAME);
        box_at(&mut m, [x, 1.377, 0.], [0.030, 0.54, 11.04], teal);
        box_at(
            &mut m,
            [side * 1.278, 1.518, 0.],
            [0.018, 0.072, 11.00],
            band,
        );
        for (i, z) in [-4.28, -2.72, -1.08, 0.58, 2.20, 3.84, 5.02]
            .into_iter()
            .enumerate()
        {
            if side > 0. && i == 0 {
                continue;
            }
            let width = if i == 6 { 0.81 } else { 1.48 };
            box_at(
                &mut m,
                [side * 1.279, 2.227, z],
                [0.022, 0.817, width],
                GLASS,
            );
        }
        box_at(
            &mut m,
            [side * 1.302, 2.482, -5.22],
            [0.18, 0.055, 0.12],
            FRAME,
        );
        box_at(
            &mut m,
            [side * 1.399, 2.423, -5.25],
            [0.085, 0.208, 0.119],
            FRAME,
        );
    }
    box_at(&mut m, [1.283, 1.72, -4.29], [0.035, 1.97, 1.36], FRAME);
    for z in [-4.60, -3.98] {
        box_at(&mut m, [1.306, 1.91, z], [0.024, 1.42, 0.55], GLASS);
    }
    box_at(&mut m, [0., 2.20, -5.594], [2.25, 1.08, 0.055], FRAME);
    for x in [-0.552, 0.552] {
        box_at(&mut m, [x, 2.19, -5.629], [1.063, 0.91, 0.021], GLASS);
    }
    box_at(&mut m, [0., 2.885, -5.604], [1.54, 0.19, 0.058], FRAME);
    for x in [-0.60, 0.015, 0.37] {
        box_at(&mut m, [x, 2.885, -5.638], [0.24, 0.044, 0.013], "#c5ad72");
    }
    box_at(&mut m, [0., 2.21, 5.604], [2.17, 0.84, 0.055], GLASS);
    box_at(&mut m, [0., 0.59, -5.59], [2.40, 0.23, 0.14], FRAME);
    box_at(&mut m, [0., 0.59, 5.59], [2.40, 0.23, 0.14], FRAME);
    for x in [-0.94, 0.94] {
        box_at(&mut m, [x, 0.96, -5.607], [0.43, 0.155, 0.051], HEADLAMP);
        box_at(&mut m, [x, 1.05, 5.617], [0.19, 0.31, 0.049], TAILLAMP);
    }
    m
}

fn delivery_van() -> Prefab {
    let mut m = vehicle("delivery-van", "Local delivery van");
    let paint = "#b8b4a5";
    let color = "#99724c";
    let cream = "#d7c6a0";
    wheels(&mut m, 0.80, [-1.72, 1.60], 0.325, 0.237);
    box_at(&mut m, [0., 0.46, 0.], [1.39, 0.41, 5.15], FRAME);
    box_at(&mut m, [0., 0.88, 0.035], [1.98, 0.61, 5.23], paint);
    box_at(&mut m, [0., 1.69, 0.78], [1.99, 1.15, 3.77], paint);
    box_at(&mut m, [0., 2.29, 0.44], [1.91, 0.13, 4.37], paint);
    box_at(&mut m, [0., 1.66, -1.40], [1.83, 1.02, 0.38], paint);
    box_at(&mut m, [0., 1.137, -2.08], [1.96, 0.14, 1.02], paint);
    part(
        &mut m,
        "box",
        [0., 1.68, -1.723],
        [1.86, 0.99, 0.075],
        [29., 0., 0.],
        FRAME,
    );
    part(
        &mut m,
        "box",
        [0., 1.695, -1.762],
        [1.71, 0.84, 0.032],
        [29., 0., 0.],
        GLASS,
    );
    for side in [-1., 1.] {
        let x = side * 0.998;
        box_at(&mut m, [x, 1.66, -1.19], [0.032, 0.73, 0.92], FRAME);
        box_at(
            &mut m,
            [side * 1.02, 1.668, -1.193],
            [0.02, 0.63, 0.81],
            GLASS,
        );
        box_at(&mut m, [x, 0.76, 0.045], [0.039, 0.217, 5.10], color);
        box_at(&mut m, [x, 1.56, 0.851], [0.028, 0.51, 2.14], color);
        box_at(
            &mut m,
            [side * 1.019, 1.59, 0.85],
            [0.016, 0.063, 1.61],
            cream,
        );
        box_at(
            &mut m,
            [side * 1.019, 1.472, 1.13],
            [0.016, 0.038, 1.05],
            cream,
        );
        box_at(
            &mut m,
            [side * 1.01, 1.19, -0.91],
            [0.041, 0.045, 0.18],
            FRAME,
        );
        box_at(
            &mut m,
            [side * 1.105, 1.50, -1.68],
            [0.26, 0.12, 0.19],
            FRAME,
        );
    }
    box_at(&mut m, [0., 0.53, -2.60], [1.94, 0.23, 0.16], FRAME);
    box_at(&mut m, [0., 0.49, 2.68], [1.96, 0.20, 0.20], FRAME);
    box_at(&mut m, [0., 0.86, -2.61], [1.04, 0.15, 0.075], FRAME);
    box_at(&mut m, [0., 0.89, -2.652], [0.96, 0.024, 0.012], HUB);
    box_at(&mut m, [0., 1.34, 2.672], [0.023, 1.67, 0.018], "#85877d");
    box_at(&mut m, [0.095, 1.02, 2.69], [0.13, 0.046, 0.029], FRAME);
    for x in [-0.78, 0.78] {
        box_at(&mut m, [x, 0.91, -2.616], [0.34, 0.166, 0.065], HEADLAMP);
        box_at(
            &mut m,
            [x * 1.12, 1.02, 2.684],
            [0.144, 0.395, 0.045],
            TAILLAMP,
        );
    }
    m
}

fn compact_car() -> Prefab {
    let mut m = vehicle("compact-car", "Compact city hatchback");
    let paint = "#81928a";
    let roof = "#adb5a5";
    wheels(&mut m, 0.766, [-1.21, 1.30], 0.293, 0.188);
    box_at(&mut m, [0., 0.361, 0.], [1.32, 0.29, 3.94], FRAME);
    box_at(&mut m, [0., 0.663, 0.026], [1.77, 0.371, 4.06], paint);
    box_at(&mut m, [0., 0.864, -1.292], [1.72, 0.12, 1.22], paint);
    box_at(&mut m, [0., 0.896, 1.55], [1.71, 0.21, 0.92], paint);
    box_at(&mut m, [0., 1.365, 0.362], [1.49, 0.13, 1.59], roof);
    box_at(&mut m, [0., 1.117, 0.34], [1.46, 0.44, 1.53], FRAME);
    for (y, z, tilt) in [(1.122, -0.686, 49.), (1.161, 1.271, -38.)] {
        part(
            &mut m,
            "box",
            [0., y, z],
            [1.57, 0.70, 0.056],
            [tilt, 0., 0.],
            FRAME,
        );
        part(
            &mut m,
            "box",
            [0., y + 0.016, z - tilt * 0.00055],
            [1.44, 0.60, 0.036],
            [tilt, 0., 0.],
            GLASS,
        );
    }
    for side in [-1., 1.] {
        let x = side * 0.804;
        box_at(&mut m, [x, 1.104, 0.275], [0.043, 0.449, 1.69], FRAME);
        box_at(
            &mut m,
            [side * 0.827, 1.12, -0.166],
            [0.024, 0.351, 0.72],
            GLASS,
        );
        box_at(
            &mut m,
            [side * 0.827, 1.12, 0.691],
            [0.024, 0.351, 0.75],
            GLASS,
        );
        box_at(
            &mut m,
            [side * 0.89, 0.688, 0.24],
            [0.025, 0.035, 1.95],
            "#647670",
        );
        box_at(
            &mut m,
            [side * 0.895, 0.82, 0.15],
            [0.029, 0.032, 0.126],
            HUB,
        );
        box_at(
            &mut m,
            [side * 0.959, 1.000, -0.64],
            [0.183, 0.094, 0.143],
            paint,
        );
    }
    box_at(&mut m, [0., 0.465, -1.988], [1.68, 0.139, 0.16], FRAME);
    box_at(&mut m, [0., 0.467, 2.021], [1.69, 0.144, 0.13], FRAME);
    box_at(&mut m, [0., 0.641, -2.009], [0.91, 0.11, 0.042], FRAME);
    box_at(&mut m, [0., 0.725, 2.063], [0.29, 0.096, 0.026], "#cecbb8");
    for side in [-1., 1.] {
        part(
            &mut m,
            "box",
            [side * 0.656, 0.773, -2.006],
            [0.36, 0.109, 0.044],
            [0., side * 10., side * 4.],
            HEADLAMP,
        );
        part(
            &mut m,
            "box",
            [side * 0.70, 0.885, 2.054],
            [0.297, 0.143, 0.049],
            [0., -side * 11., -side * 6.],
            TAILLAMP,
        );
    }
    m
}

pub fn models() -> Vec<Prefab> {
    vec![city_bus(), delivery_van(), compact_car()]
}
