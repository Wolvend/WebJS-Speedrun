//! Fixed prop anchors keep repeated bays clear of the center aisle and door returns.
use super::*;
pub(super) fn props(
    seed: u32,
    density: f32,
    width: f32,
    end: i8,
    lobby: bool,
    add: &mut impl FnMut(&str, V, V, &str),
) {
    if density == 0. {
        return;
    }
    // Seat each fixture against the room wall at z=1.2.
    let metal = "#34444b";
    let brass = "#e1ae6d";
    let wood = "#ad744c";
    let x = width * 0.25 + 0.42;
    let sign = if seed & 1 == 0 { 1. } else { -1. };
    // High contrast door plate and a brass pull on the solid pier.
    add("box", [0.99, 1.46, 1.183], [0.245, 0.18, 0.034], metal);
    add("box", [0.99, 1.46, 1.161], [0.15, 0.027, 0.01], brass);
    if end != 0 {
        let sx = -(end as f32) * x;
        add("box", [sx, 2.82, 1.1625], [0.72, 0.29, 0.075], "#256258");
        add("box", [sx, 2.82, 1.111], [0.39, 0.045, 0.028], "#e6ffda");
        add(
            "box",
            [sx + end as f32 * 0.2, 2.82, 1.111],
            [0.055, 0.14, 0.028],
            "#e6ffda",
        );
    }
    if density < 0.23 {
        return;
    }
    if lobby {
        for s in [-1., 1.] {
            add("box", [s * x, 1.04, 1.12], [0.88, 0.94, 0.16], metal);
            for j in 0..4 {
                add(
                    "box",
                    [s * x, 0.71 + 0.22 * j as f32, 1.022],
                    [0.82, 0.197, 0.035],
                    wood,
                );
                add(
                    "box",
                    [s * x, 0.73 + 0.22 * j as f32, 1.0],
                    [0.37, 0.031, 0.012],
                    metal,
                );
            }
        }
        return;
    }
    let sx = sign * x;
    match (seed >> 3) % 3 {
        0 => {
            add("box", [sx, 0.59, 1.045], [0.93, 0.09, 0.305], wood);
            for s in [-1., 1.] {
                add(
                    "box",
                    [sx + s * 0.36, 0.36, 1.055],
                    [0.065, 0.36, 0.27],
                    metal,
                )
            }
            add("box", [sx, 0.85, 1.174], [0.93, 0.24, 0.052], wood);
        }
        1 => {
            add("box", [sx, 0.61, 1.056], [0.83, 0.86, 0.285], metal);
            for s in [-1., 1.] {
                add(
                    "box",
                    [sx + s * 0.197, 0.61, 0.902],
                    [0.38, 0.78, 0.025],
                    wood,
                );
            }
            add("box", [sx, 1.06, 1.045], [0.87, 0.045, 0.31], brass);
        }
        _ => {
            add("box", [sx, 1.03, 1.145], [0.45, 0.79, 0.109], "#a83325");
            add("box", [sx, 1.03, 1.055], [0.33, 0.63, 0.035], metal);
            add("cylinder", [sx, 0.99, 1.01], [0.15, 0.425, 0.15], "#eb4934");
            add("box", [sx, 1.24, 1.01], [0.21, 0.058, 0.092], brass);
        }
    }
    if density >= 0.55 {
        add("cylinder", [-sx, 0.4, 1.045], [0.30, 0.44, 0.30], "#b46247");
        add("fronds", [-sx, 0.99, 1.045], [0.64, 0.84, 0.33], "#537653");
    }
    if density >= 0.8 && end == 0 {
        add("box", [-sx, 2.84, 1.153], [0.51, 0.21, 0.094], metal);
        add("box", [-sx, 2.83, 1.082], [0.42, 0.126, 0.055], "#ffc478");
    }
}
#[test]
fn keeps_door_and_lane_clear() {
    for i in 0..48 {
        for density in [0., 0.2, 0.4, 0.6, 1.] {
            let mut n = 0;
            props(
                i,
                density,
                4.,
                (i % 3) as i8 - 1,
                i % 5 == 0,
                &mut |_, p, s, _| {
                    n += 1;
                    assert!(p[0].abs() - s[0] / 2. >= 0.86 && p[0].abs() + s[0] / 2. < 1.91);
                    assert!(p[2] - s[2] / 2. >= 0.77 && p[2] + s[2] / 2. <= 1.211);
                    assert!(p[1] - s[1] / 2. >= 0.179 && p[1] + s[1] / 2. < 3.04);
                },
            );
            assert_eq!(n == 0, density == 0.);
        }
    }
}
