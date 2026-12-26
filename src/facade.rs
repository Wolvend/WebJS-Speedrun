//! Stable housing variations shared by renderer, bounds and virtual MCP.
use super::district::panel;
use super::*;

pub fn model(o: &Object) -> Result<&'static Prefab> {
    let base = prefab(&o.prefab)?;
    if let Some(i) = o.variant {
        return variants::selected(base, i, &o.id);
    }
    if o.prefab != "apartment-stack" {
        return Ok(base);
    }
    static SET: OnceLock<[Prefab; 12]> = OnceLock::new();
    let seed =
        o.id.bytes()
            .fold(0u32, |h, b| h.wrapping_mul(31).wrapping_add(b as u32));
    Ok(&SET.get_or_init(|| std::array::from_fn(|i| build(base, i)))[seed as usize % 12])
}

pub(super) fn build(base: &Prefab, seed: usize) -> Prefab {
    let mut m = base.clone();
    // Trade subpixel fan grilles for larger shapes that survive video compression.
    m.parts.retain(|p| p.s[1] > 0.014);
    let paint = ["#ad866c", "#81938e", "#c5b699", "#adada1"][seed % 4];
    let cloth = ["#ad5033", "#307477", "#ae8139", "#455566"][seed / 3];
    for p in &mut m.parts {
        if p.s == [2.6, 3., 0.4] {
            p.color = paint.into();
        }
    }
    let steel = "#36474a";
    let side = if seed % 2 == 0 { 1. } else { -1. };
    let pipe = 3.69 * side;
    panel(&mut m, [pipe, 6., -0.14], [0.14, 12., 0.17], "#735744");
    for floor in 0..4 {
        let y = floor as f32 * 3.;
        panel(&mut m, [pipe, y + 1.9, -0.16], [0.21, 0.13, 0.23], steel);
        let x = (((seed + floor / 2) % 3) as f32 - 1.) * 2.6;
        panel(&mut m, [x, y + 0.13, -0.61], [2.38, 0.18, 1.26], "#9a9688");
        for d in [-1., 1.] {
            panel(
                &mut m,
                [x + d * 1.11, y + 0.72, -1.17],
                [0.08, 1., 0.08],
                steel,
            );
            panel(
                &mut m,
                [x + d * 1.11, y + 1.22, -0.62],
                [0.08, 0.08, 1.18],
                steel,
            );
        }
        for h in [0.52, 0.85, 1.22] {
            panel(&mut m, [x, y + h, -1.17], [2.32, 0.075, 0.08], steel);
        }
        if (seed + floor) % 2 == 0 {
            panel(
                &mut m,
                [x - 0.46, y + 0.81, -1.24],
                [0.73, 0.91, 0.085],
                cloth,
            );
            panel(
                &mut m,
                [x + 0.21, y + 0.94, -1.25],
                [0.45, 0.65, 0.09],
                "#d8d1b9",
            );
        } else {
            panel(&mut m, [x, y + 0.42, -0.91], [1.74, 0.39, 0.38], "#985939");
            for j in 0..3 {
                panel(
                    &mut m,
                    [x + (j as f32 - 1.) * 0.54, y + 0.69, -0.94],
                    [0.52, 0.34 + 0.15 * j as f32, 0.45],
                    ["#485832", "#62713f", "#364d38"][j],
                );
            }
        }
        let bay = (((seed + floor / 2 + 1) % 3) as f32 - 1.) * 2.6;
        if (floor + seed) % 3 != 0 {
            panel(&mut m, [bay, y + 2.56, -0.47], [1.94, 0.09, 1.03], cloth);
            m.parts.last_mut().unwrap().r[0] = -15.;
            panel(&mut m, [bay, y + 2.36, -0.95], [1.94, 0.18, 0.08], cloth);
        }
        let other = -x - bay;
        let blind = 0.27 + 0.21 * ((seed * 3 + floor) % 5) as f32;
        panel(
            &mut m,
            [other, y + 2.46 - blind / 2., -0.14],
            [1.29, blind, 0.045],
            "#b7ac8e",
        );
    }
    panel(&mut m, [0., 12.39, -0.06], [7.9, 0.4, 0.24], paint);
    panel(&mut m, [side * 1.86, 12.95, 2.31], [2.8, 1.5, 2.5], paint);
    panel(&mut m, [side * 1.86, 13.77, 2.31], [3.1, 0.14, 2.8], steel);
    m
}

#[test]
fn variants_are_stable_and_bounded() {
    let mut o = Object::new("homes-east", "apartment-stack", [0.; 3]);
    let first = model(&o).unwrap();
    o.position = [4.; 3];
    o.yaw = 90.;
    assert_eq!(first.parts, model(&o).unwrap().parts);
    o.id = "homes-west".into();
    assert_ne!(first.parts, model(&o).unwrap().parts);
    for seed in 0..12 {
        let v = build(prefab("apartment-stack").unwrap(), seed);
        assert!(v.parts.len() < 220);
        assert!(
            v.parts
                .iter()
                .all(|p| valid_color(&p.color) && p.s.iter().all(|s| *s > 0.))
        );
    }
}
