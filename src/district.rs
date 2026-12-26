//! Flood district modules. Repetition lives here instead of in model prompts.
use super::*;

const STEEL: &str = "#354854";
const TRIM: &str = "#a4b4b1";
const AMBER: &str = "#ffc478";
const GLASS: &str = "#31576b";
const DARK: &str = "#162735";

fn module(id: &str, name: &str) -> Prefab {
    Prefab {
        id: id.into(),
        name: name.into(),
        category: "Flood district".into(),
        parts: Vec::new(),
    }
}
pub(super) fn panel(model: &mut Prefab, p: V, s: V, color: &str) {
    model.parts.push(Part {
        shape: "box".into(),
        p,
        s,
        r: [0.; 3],
        color: color.into(),
    });
}

fn facade() -> Prefab {
    let mut m = module("lantern-flats", "Lantern flats");
    panel(&mut m, [0., 6., 2.], [8., 12., 4.], "#8f847a");
    for level in 0..4 {
        let y = level as f32 * 3.;
        panel(&mut m, [0., y + 0.08, 1.6], [8.3, 0.16, 5.2], TRIM);
        for bay in 0..3 {
            let x = (bay as f32 - 1.) * 2.58;
            let light = if (level + bay * 2) % 4 == 1 {
                AMBER
            } else {
                GLASS
            };
            panel(&mut m, [x, y + 1.36, -0.04], [2.08, 2.38, 0.08], DARK);
            for side in [-1., 1.] {
                panel(
                    &mut m,
                    [x + side * 0.49, y + 1.36, -0.09],
                    [0.92, 2.23, 0.04],
                    light,
                );
            }
            for i in 0..9 {
                panel(
                    &mut m,
                    [x - 1.12 + i as f32 * 0.28, y + 0.65, -0.92],
                    [0.035, 1., 0.035],
                    STEEL,
                );
            }
            panel(&mut m, [x, y + 1.16, -0.92], [2.42, 0.065, 0.08], TRIM);
            panel(&mut m, [x, y + 2.64, -0.26], [2.24, 0.09, 0.54], STEEL);
        }
    }
    panel(&mut m, [0., 12.1, 1.6], [8.4, 0.2, 5.25], STEEL);
    m
}

fn cooler() -> Prefab {
    let mut m = module("chiller-bank", "District chiller");
    panel(&mut m, [0., 0.83, 0.], [3.6, 1.46, 1.6], TRIM);
    for x in [-1.25, 1.25] {
        panel(&mut m, [x, 0.05, 0.], [0.24, 0.1, 1.55], STEEL);
    }
    for x in [-1.15, 0., 1.15] {
        panel(&mut m, [x, 0.85, -0.82], [1.04, 1.2, 0.06], DARK);
        for i in 0..14 {
            panel(
                &mut m,
                [x, 0.32 + i as f32 * 0.08, -0.87],
                [1., 0.028, 0.1],
                STEEL,
            );
        }
        for (diameter, y, color) in [(1.03, 1.58, DARK), (0.21, 1.66, TRIM)] {
            m.parts.push(Part {
                shape: "cylinder".into(),
                p: [x, y, 0.],
                s: [diameter, 0.09, diameter],
                r: [0.; 3],
                color: color.into(),
            });
        }
        for i in 0..6 {
            panel(&mut m, [x, 1.64, 0.], [0.96, 0.02, 0.035], TRIM);
            m.parts.last_mut().unwrap().r[1] = i as f32 * 30.;
        }
    }
    m
}

fn arcade() -> Prefab {
    let mut m = module("market-arcade", "Canal market arcade");
    for bay in 0..3 {
        let x = (bay as f32 - 1.) * 3.;
        panel(&mut m, [x, 1.55, 0.], [2.96, 3.1, 2.5], STEEL);
        panel(&mut m, [x, 1.6, -1.27], [2.65, 1.55, 0.06], GLASS);
        panel(&mut m, [x, 0.9, -1.51], [2.86, 0.12, 0.66], TRIM);
        panel(&mut m, [x, 2.6, -1.31], [2.63, 0.28, 0.1], AMBER);
        for i in 0..12 {
            let stripe = if i % 2 == 0 {
                ["#ae5545", "#328375", "#c38b4e"][bay]
            } else {
                "#e8d5ae"
            };
            panel(
                &mut m,
                [x - 1.375 + i as f32 * 0.25, 2.93, -1.85],
                [0.25, 0.08, 1.5],
                stripe,
            );
            panel(
                &mut m,
                [x - 1.375 + i as f32 * 0.25, 2.8, -2.56],
                [0.25, 0.23, 0.06],
                stripe,
            );
        }
        for i in 0..5 {
            panel(
                &mut m,
                [x - 1. + i as f32 * 0.5, 1.08, -1.49],
                [0.44, 0.24, 0.4],
                ["#b25741", "#cf934c", "#749456"][i % 3],
            );
        }
    }
    m
}

fn walkway() -> Prefab {
    let mut m = module("tidewalk", "Tidewalk promenade");
    for x in [-1.3, 1.3] {
        for z in [-2.6, 2.6] {
            panel(&mut m, [x, 0.6, z], [0.25, 1.2, 0.25], STEEL);
        }
        panel(&mut m, [x, 1.2, 0.], [0.29, 0.22, 6.], STEEL);
    }
    for i in 0..30 {
        panel(
            &mut m,
            [0., 1.36, -2.9 + i as f32 * 0.2],
            [3.4, 0.1, 0.19],
            if i % 3 == 0 { "#96765a" } else { "#ae9272" },
        );
    }
    for i in 0..9 {
        panel(
            &mut m,
            [-1.56, 1.96, -2.92 + i as f32 * 0.73],
            [0.07, 1.1, 0.07],
            STEEL,
        );
    }
    for y in [1.8, 2.14, 2.51] {
        panel(&mut m, [-1.56, y, 0.], [0.07, 0.06, 6.], TRIM);
    }
    m
}

pub fn models() -> [Prefab; 4] {
    [facade(), cooler(), arcade(), walkway()]
}
