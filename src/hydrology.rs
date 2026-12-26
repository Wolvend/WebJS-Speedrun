//! Signed shore profiles over weathered ridges. Water is always at zero meters.
use super::{massif, world::hash};

const SIDE: usize = 33;

fn ramp(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}

// Lowest-cost crossing, with one cell of lateral travel per row. Cost
// includes both banks so a narrow notch cannot attract a wide river.
fn river_course(terrain: &[f32], radius: f32) -> [f32; SIDE] {
    let half = radius * 32.;
    let margin = half.floor() as usize + 2;
    let mut previous = [0.; SIDE];
    let mut parent = [[0; SIDE]; SIDE];
    for (z, row) in terrain.chunks_exact(SIDE).enumerate() {
        let mut next = [f32::INFINITY; SIDE];
        for x in margin..SIDE - margin {
            let reach = half.round() as usize;
            let valley = row[x - reach..=x + reach].iter().sum::<f32>() / (2 * reach + 1) as f32;
            let cost = 0.45 * row[x] + 0.55 * valley + 0.00085 * (x as f32 - 16.).powi(2);
            for from in x - 1..=x + 1 {
                let score = previous[from] + cost + if from == x { 0. } else { 0.035 };
                if score < next[x] {
                    next[x] = score;
                    parent[z][x] = from;
                }
            }
        }
        previous = next;
    }
    let mut x = (margin..SIDE - margin)
        .min_by(|&a, &b| previous[a].total_cmp(&previous[b]))
        .unwrap();
    let mut path = [0.; SIDE];
    for z in (0..SIDE).rev() {
        path[z] = x as f32 / 32.;
        x = parent[z][x];
    }
    // A convex filter rounds turns while retaining the displacement bound.
    std::array::from_fn(|z| {
        0.25 * path[z.saturating_sub(1)] + 0.5 * path[z] + 0.25 * path[(z + 1).min(SIDE - 1)]
    })
}

/// X advances first. River width is measured across X in meters.
pub fn field(
    seed: u32,
    kind: &str,
    span: f32,
    relief: f32,
    roughness: f32,
    width: f32,
) -> Vec<f32> {
    let span = span.max(1.);
    let relief = relief.max(0.1);
    let river = kind == "river";
    let port = kind == "port";
    let phase = |i| std::f32::consts::TAU * hash(seed, i, 17);
    let (a, b, c) = (phase(1), phase(2), phase(3));
    let mut heights = massif::field(seed, "ridge", 1., roughness, 32. * (phase(4).sin()));
    if river {
        // Give the drainage a low corridor between uneven mountain flanks.
        let valley = massif::field(seed ^ 613, "canyon", 1., roughness, 17. * phase(5).sin());
        for (h, floor) in heights.iter_mut().zip(valley) {
            *h = 0.43 * *h + 0.57 * floor;
        }
    }
    // Centerline slope <= 1 cell per row. A three-cell minimum
    // diameter keeps adjacent rows wet at a common X on either mesh diagonal.
    let radius = (0.5 * width.max(0.) / span).clamp(1.5 / 32., 0.32);
    let course = river.then(|| river_course(&heights, radius));
    for (j, row) in heights.chunks_exact_mut(SIDE).enumerate() {
        let z = j as f32 / 32.;
        let end = (z - 0.5).abs();
        let quay = if port {
            1. - ramp(9. / 32., 0.48, end)
        } else {
            0.
        };
        let center = if let Some(path) = &course {
            path[j]
        } else {
            let bays = 0.13 * (8. * z + a).sin()
                + 0.055 * (17. * z + b).sin()
                + 0.022 * (34. * z + c).sin();
            0.5 + bays * (1. - quay)
        };
        for (i, h) in row.iter_mut().enumerate() {
            let x = i as f32 / 32.;
            let d = if river {
                (x - center).abs() - radius
            } else {
                x - center
            };
            let ridge = *h;
            let natural = if d < 0. {
                if river {
                    let t = 1. + d / radius;
                    -(span * radius * 0.28).min(12.) * (1. - t * t) * (1. - 0.2 * ridge)
                } else {
                    let shelf =
                        0.12 * ramp(0., 0.09, -d) + 0.88 * ramp(0.09 + 0.08 * ridge, 0.46, -d);
                    -(0.085 * span).min(90.) * shelf * (1. - 0.25 * ridge)
                }
            } else {
                let plain = if river { 0.09 } else { 0.035 };
                let bank = 0.045 * ramp(0., plain, d);
                let hills = ramp(plain * (1. - ridge), 0.38 - 0.12 * ridge, d);
                relief * (bank + hills * (0.12 + 0.835 * ridge))
            };
            // Extend the pad to the surrounding vertices for flat interpolation.
            let weight = quay * (1. - ramp(9. / 32., 0.47, x - 0.5));
            let engineered = if x > 0.5 { 1. } else { natural.min(-4.) };
            *h = natural * (1. - weight) + engineered * weight;
        }
    }
    heights
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn course_tracks_a_bending_low_corridor() {
        let mut terrain = vec![1.; SIDE * SIDE];
        for (z, row) in terrain.chunks_exact_mut(SIDE).enumerate() {
            let x = 11 + z / 3;
            row[x - 2..=x + 2].fill(0.);
        }
        let path = river_course(&terrain, 1.5 / 32.);
        for (z, center) in path.into_iter().enumerate() {
            assert!((center * 32. - (11 + z / 3) as f32).abs() <= 1.);
        }
    }

    #[test]
    fn wet_channel_connects_even_at_minimum_width() {
        for seed in 0..32 {
            for width in [1., 48., 500.] {
                let h = field(seed, "river", 320., 55., 0.9, width);
                assert_eq!(h.len(), SIDE * SIDE);
                for rows in h.windows(2 * SIDE).step_by(SIDE) {
                    assert!(rows[0] > 0. && rows[SIDE - 1] > 0.);
                    assert!((0..SIDE).any(|i| rows[i] < 0. && rows[i + SIDE] < 0.));
                }
            }
        }
    }

    #[test]
    fn coast_opens_west_and_port_has_deep_berth_and_level_deck() {
        for kind in ["coast", "port"] {
            let h = field(17, kind, 256., 65., 0.6, 0.);
            for (j, row) in h.chunks_exact(SIDE).enumerate() {
                assert!(row[0] < 0. && row[32] > 0.);
                if kind == "port" && (7..=25).contains(&j) {
                    assert!(row[..17].iter().all(|&v| v <= -4.));
                    assert_eq!(&row[17..=25], &[1.; 9]);
                }
            }
        }
    }
}
