//! Deterministic, weathered terrain profiles for a 65 × 65 height grid.
use super::world::hash;

const SIDE: usize = 65;
const COUNT: usize = SIDE * SIDE;
const NEIGHBORS: [(isize, isize); 8] = [
    (-1, 0),
    (1, 0),
    (0, -1),
    (0, 1),
    (-1, -1),
    (-1, 1),
    (1, -1),
    (1, 1),
];

fn smooth(start: f32, end: f32, value: f32) -> f32 {
    let t = ((value - start) / (end - start)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}

fn noise(seed: u32, x: f32, z: f32) -> f32 {
    let ix = x.floor() as i32;
    let iz = z.floor() as i32;
    let dx = smooth(0., 1., x - ix as f32);
    let dz = smooth(0., 1., z - iz as f32);
    let value = |i: i32, j: i32| hash(seed, i as u32 as usize, j as u32 as usize);
    let a = value(ix, iz);
    let b = value(ix, iz + 1);
    let near = a + (value(ix + 1, iz) - a) * dx;
    let far = b + (value(ix + 1, iz + 1) - b) * dx;
    2. * (near + (far - near) * dz) - 1.
}

fn base(steep: f32, seed: u32, profile: &str, u: f32, v: f32, roughness: f32) -> f32 {
    let warp = 0.10 + 0.12 * roughness;
    let x = u + warp * noise(seed ^ 81, 1.8 * u, 1.8 * v);
    let z = v + warp * noise(seed ^ 97, 1.8 * u, 1.8 * v);
    let broad = noise(seed ^ 119, 2.2 * x, 2.2 * z);
    let hills = noise(seed ^ 179, 5.4 * x, 5.4 * z);
    let detail = noise(seed ^ 271, 10.3 * x, 10.3 * z);
    let grain = (0.018 + 0.085 * roughness) * hills + 0.044 * roughness * detail;
    let bend = x + 0.19 * (2.25 * z + 0.45).sin() + 0.08 * broad;
    match profile {
        "gorge" => {
            let wall = (bend.abs() - 0.075 - 0.024 * hills).max(0.);
            let wall = smooth(0., 0.39 - 0.32 * steep, wall);
            0.04 * z + 0.025 * grain + wall * (0.71 + 0.14 * broad + grain) + 0.14 * bend.abs()
        }
        "glacial" => {
            let wall = smooth(0.14 + 0.04 * hills, 0.88 - 0.45 * steep, bend.abs());
            0.08 * z + 0.16 * bend.abs() + wall * (0.63 + 0.15 * broad + grain) + 0.12 * grain
        }
        "spires" => {
            let ribs = (1. - noise(seed ^ 418, 2.5 * x, 2.2 * z).abs()).powf(2. + steep * 4.);
            let peaks = (1. - noise(seed ^ 819, 1.85 * x, 2.3 * z).abs()).powi(2);
            (0.22 + 0.6 * peaks) * ribs + 0.29 * peaks + 0.09 * broad + grain
        }
        "caldera" => {
            let rim = (x.hypot(z) - 0.58 + 0.11 * broad + 0.035 * hills).abs();
            let cone = 1. - smooth(0.01, 0.55 - 0.29 * steep, rim);
            cone * (0.75 + 0.18 * hills) + 0.18 * broad + grain
        }
        "canyon" => {
            let wall_width = 0.26 + 0.11 * noise(seed ^ 193, 0.65 * x, 2.7 * z);
            let cut = bend.abs() / wall_width;
            let cliff = smooth(0.31 + 0.25 * steep, 1.42 - 0.62 * steep, cut);
            let bench = smooth(0.32, 0.70, cut) - smooth(0.76, 1.20, cut);
            let gulch = 0.14 * smooth(0.08, 0.42, bend.abs());
            0.15 + 0.05 * z
                + (0.59 + 0.17 * broad) * cliff
                + gulch
                + 0.06 * bench
                + grain * (0.30 + 0.70 * cliff)
        }
        "mesa" => {
            let rim = ((x * 1.19).powi(2) + (z * 0.97 + 0.05).powi(2)).sqrt()
                + 0.14 * broad
                + 0.07 * hills;
            let talus = 1. - smooth(0.75, 1.36, rim);
            let rim_top = 1. - smooth(0.68, 0.86, rim);
            0.08 + 0.22 * talus
                + 0.54 * rim_top
                + 0.09 * broad
                + grain * (1. - 0.56 * rim_top)
                + 0.06 * x
        }
        "alpine" => {
            let summit_shift = 0.22 * noise(seed ^ 149, 0.61, -0.29);
            let mut peak: f32 = 0.;
            for (px, pz, radius, height) in [
                (-0.29, -0.29, 1.07, 0.93),
                (0.35, 0.19, 0.81, 0.78),
                (-0.34, 0.67, 0.66, 0.57),
            ] {
                let d = ((x - px - summit_shift) * 1.14).hypot(z - pz);
                peak = peak.max(height * (1. - d / radius).max(0.).powf(1.30));
            }
            let ridges = (1. - noise(seed ^ 229, 3.2 * x + 0.5 * z, 2.3 * z).abs()).powi(3);
            0.16 + 0.87 * peak + (0.10 + 0.11 * peak) * ridges + 0.12 * broad + grain
        }
        _ => {
            let spine = (1. - smooth(0.03, 0.90, bend.abs())).powf(1.25);
            let shoulder = 1. - smooth(0.02, 0.45, (bend + 0.68 - 0.10 * z).abs());
            0.13 + (0.61 + 0.11 * broad) * spine + 0.18 * shoulder + 0.13 * broad + grain + 0.06 * z
        }
    }
}

fn neighbors(i: usize) -> impl Iterator<Item = (usize, f32)> {
    let x = (i % SIDE) as isize;
    let z = (i / SIDE) as isize;
    NEIGHBORS.into_iter().filter_map(move |(dx, dz)| {
        let a = x + dx;
        let b = z + dz;
        let domain = 0..SIDE as isize;
        if domain.contains(&a) && domain.contains(&b) {
            let distance = if dx == 0 || dz == 0 {
                1.
            } else {
                std::f32::consts::SQRT_2
            };
            Some((b as usize * SIDE + a as usize, distance))
        } else {
            None
        }
    })
}

// Flood inward from open boundaries. Only the routing surface fills up to
// spill level, so a depression can drain without flattening the terrain.
fn drainage(heights: &[f32]) -> ([f32; COUNT], [f32; COUNT]) {
    use std::{cmp::Reverse, collections::BinaryHeap};
    let low = heights.iter().copied().fold(f32::INFINITY, f32::min);
    let mut spill = [f32::INFINITY; COUNT];
    let mut parent = [0; COUNT];
    let mut queue = BinaryHeap::new();
    for i in 0..COUNT {
        if i < SIDE || i >= COUNT - SIDE || i % SIDE == 0 || i % SIDE == SIDE - 1 {
            // Nonnegative floats sort in bit order.
            spill[i] = heights[i] - low;
            parent[i] = i;
            queue.push(Reverse((spill[i].to_bits(), i)));
        }
    }
    let mut order = Vec::with_capacity(COUNT);
    while let Some(Reverse((_, i))) = queue.pop() {
        order.push(i);
        for (j, _) in neighbors(i) {
            if spill[j].is_infinite() {
                spill[j] = (heights[j] - low).max(spill[i]);
                parent[j] = i;
                queue.push(Reverse((spill[j].to_bits(), j)));
            }
        }
    }
    let mut runoff = [1.; COUNT];
    let mut slope = [0.; COUNT];
    for i in order.into_iter().rev() {
        if parent[i] == i {
            continue;
        }
        // Spread runoff on convex faces and concentrate it in hollows.
        // Flat spillways use the flood predecessor to avoid cycles.
        let mut total = 0.;
        for (j, distance) in neighbors(i) {
            let drop = ((spill[i] - spill[j]) / distance).max(0.);
            slope[i] = f32::max(slope[i], drop);
            total += drop.powi(3);
        }
        if total > 0. {
            for (j, distance) in neighbors(i) {
                let drop = ((spill[i] - spill[j]) / distance).max(0.);
                runoff[j] += runoff[i] * (drop.powi(3) / total);
            }
        } else {
            runoff[parent[i]] += runoff[i];
        }
    }
    (runoff, slope)
}

fn settle(heights: &mut [f32], talus: f32) {
    let mut sediment = [0.; COUNT];
    for (i, &height) in heights.iter().enumerate() {
        for (j, distance) in neighbors(i) {
            let excess = (height - heights[j] - talus * distance).max(0.);
            let moved = 0.085 * excess / distance;
            sediment[i] -= moved;
            sediment[j] += moved;
        }
    }
    for (height, moved) in heights.iter_mut().zip(sediment) {
        *height += moved;
    }
}

fn weather(heights: &mut [f32], roughness: f32, steep: f32) {
    let talus = 0.035 + 0.09 * steep + 0.015 * roughness;
    for _ in 0..3 {
        settle(heights, talus);
        let (runoff, slope) = drainage(heights);
        let mut incision = [0.; COUNT];
        for i in 0..COUNT {
            incision[i] = (0.023 + 0.014 * roughness)
                * smooth(1.05, 3.95, runoff[i].ln_1p())
                * (0.28 + 0.72 * smooth(0., 0.058, slope[i]));
        }
        for (i, height) in heights.iter_mut().enumerate() {
            let (sum, weight) = neighbors(i).fold((0., 0.), |(sum, weight), (j, distance)| {
                (sum + incision[j] / distance, weight + 1. / distance)
            });
            *height -= 0.46 * incision[i] + 0.54 * sum / weight;
        }
    }
    settle(heights, talus);
}
/// Returns a row-major grid in meters, with X advancing first.
/// Azimuth 0 aligns the longitudinal axis with Z; 90 aligns it with X.
pub fn field(seed: u32, profile: &str, relief: f32, roughness: f32, azimuth: f32) -> Vec<f32> {
    let h = mountain(seed, profile, relief, roughness, azimuth, 0.5);
    coarse(&h)
}
pub fn coarse(h: &[f32]) -> Vec<f32> {
    (0..1089)
        .map(|i| h[(i / 33) * 2 * SIDE + i % 33 * 2])
        .collect()
}
pub fn mountain(
    seed: u32,
    profile: &str,
    relief: f32,
    roughness: f32,
    azimuth: f32,
    steep: f32,
) -> Vec<f32> {
    if !relief.is_finite() || relief <= 0. {
        return vec![0.; COUNT];
    }
    let roughness = if roughness.is_finite() {
        roughness.clamp(0., 1.)
    } else {
        0.
    };
    let angle = if azimuth.is_finite() {
        azimuth.rem_euclid(360.)
    } else {
        0.
    };
    let (sin, cos) = angle.to_radians().sin_cos();
    let mut heights: Vec<_> = (0..COUNT)
        .map(|i| {
            let x = (i % SIDE) as f32 / 32. - 1.;
            let z = (i / SIDE) as f32 / 32. - 1.;
            base(
                steep,
                seed,
                profile,
                x * cos - z * sin,
                x * sin + z * cos,
                roughness,
            )
        })
        .collect();
    weather(&mut heights, roughness, steep);
    let (low, high) = heights
        .iter()
        .fold((f32::INFINITY, f32::NEG_INFINITY), |(low, high), &h| {
            (low.min(h), high.max(h))
        });
    let span = (high - low).max(f32::EPSILON);
    for height in &mut heights {
        *height = {
            let h = ((*height - low) / span).clamp(0., 1.);
            (h + (steep - 0.5) * 1.55 * h * (1. - h) * (2. * h - 1.)) * relief
        };
    }
    heights
}

#[cfg(test)]
mod tests {
    use super::*;
    fn fine(seed: u32, profile: &str, relief: f32, roughness: f32, azimuth: f32) -> Vec<f32> {
        mountain(seed, profile, relief, roughness, azimuth, 0.5)
    }

    #[test]
    fn runoff_escapes_a_closed_basin() {
        let mut heights = vec![1.; COUNT];
        heights[COUNT / 2] = -1.;
        heights[16] = 0.;
        let (flow, _) = drainage(&heights);
        let out: f32 = flow
            .iter()
            .enumerate()
            .filter(|(i, _)| {
                *i < SIDE || *i >= COUNT - SIDE || i % SIDE == 0 || i % SIDE == SIDE - 1
            })
            .map(|(_, &f)| f)
            .sum();
        assert!((out - COUNT as f32).abs() < 0.01);
    }

    #[test]
    fn scree_spreads_without_losing_mass() {
        let mut heights = vec![0.; COUNT];
        heights[COUNT / 2] = 1.;
        settle(&mut heights, 0.06);
        assert!(neighbors(COUNT / 2).all(|(j, _)| heights[j] > 0.));
        assert!((heights.iter().sum::<f32>() - 1.).abs() < 1e-5);
    }

    #[test]
    fn profiles_use_full_relief_with_varied_boundaries() {
        for profile in [
            "ridge", "canyon", "mesa", "alpine", "glacial", "caldera", "spires", "gorge",
        ] {
            let heights = fine(418, profile, 120., 0.63, 26.);
            assert_eq!(heights.len(), COUNT);
            assert!(heights.iter().all(|&h| (0.0..=120.0).contains(&h)));
            assert!(heights.contains(&0.) && heights.contains(&120.));
            assert!(
                heights[..SIDE]
                    .windows(2)
                    .any(|pair| (pair[0] - pair[1]).abs() > 0.25)
            );
        }
    }

    #[test]
    fn inputs_control_deterministic_relief() {
        let reference = fine(418, "ridge", 80., 0.58, 0.);
        assert_eq!(reference, fine(418, "ridge", 80., 0.58, 360.));
        assert_ne!(reference, fine(419, "ridge", 80., 0.58, 0.));
        assert_ne!(reference, fine(418, "ridge", 80., 0.58, 45.));
        assert_ne!(reference, fine(418, "ridge", 80., 0.10, 0.));
        for profile in ["canyon", "mesa", "alpine"] {
            assert_ne!(reference, fine(418, profile, 80., 0.58, 0.));
        }
        assert_eq!(fine(418, "alpine", 0., 0.58, 0.), vec![0.; COUNT]);
    }

    #[test]
    fn canyon_retains_a_continuous_floor_below_the_flanks() {
        let heights = fine(123, "canyon", 100., 0.32, 0.);
        for row in heights.chunks_exact(SIDE) {
            let floor = row[22..44].iter().copied().fold(f32::INFINITY, f32::min);
            assert!(floor + 28. < row[6].min(row[58]));
        }
    }
}
