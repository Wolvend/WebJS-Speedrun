//! Drain a triangulated range from the open coast. A cell represents 20 x 20 m.
use std::cmp::Reverse;
use std::collections::BinaryHeap;
pub(super) const W: usize = 161;
const H: usize = 129;
const N: usize = W * H;
fn protected(i: usize) -> bool {
    i / W <= 32 && (64..=96).contains(&(i % W))
}
fn neighbours(i: usize) -> impl Iterator<Item = (usize, f32)> {
    // Use actual mesh edges, including only the diagonal shared by the two triangles.
    let x = i % W;
    let z = i / W;
    [(-1, 0), (1, 0), (0, -1), (0, 1), (-1, 1), (1, -1)]
        .into_iter()
        .filter_map(move |(dx, dz)| {
            let a = x.checked_add_signed(dx)?;
            let b = z.checked_add_signed(dz)?;
            (a < W && b < H).then_some((a + b * W, if dx * dz == 0 { 20. } else { 28.28427 }))
        })
}
pub(super) struct Network {
    pub width: Vec<f32>,
    pub mouths: usize,
    pub sediment: [f64; 3],
    pub metres: f32,
    pub confluences: usize,
}
pub(super) fn drain(land: &mut [f32], threshold: u32, rain: f32, erodibility: f32) -> Network {
    assert_eq!(land.len(), N);
    if rain == 0. {
        return Network {
            width: vec![0.; N],
            mouths: 0,
            metres: 0.,
            confluences: 0,
            sediment: [0.; 3],
        };
    }
    let mut queue = BinaryHeap::new();
    let mut level = vec![f32::INFINITY; N];
    let mut parent = vec![usize::MAX; N];
    let mut order = Vec::with_capacity(N);
    // Nonnegative finite heights have the same order as their bit representations.
    for i in 0..W {
        if !protected(i) && land[i] <= 0. {
            level[i] = 0.;
            queue.push(Reverse((0u32, i)));
        }
    }
    // Minimax flood. Every inland depression drains over its lowest reachable saddle.
    while let Some(Reverse((bits, i))) = queue.pop() {
        if level[i].to_bits() != bits {
            continue;
        }
        order.push(i);
        for (k, d) in neighbours(i) {
            if protected(k) {
                continue;
            }
            let h = if land[k] <= 0. && level[i] == 0. {
                0.
            } else {
                land[k].max(level[i] + 0.002 * d)
            };
            if h < level[k] {
                level[k] = h;
                parent[k] = i;
                queue.push(Reverse((h.to_bits(), k)));
            }
        }
    }
    let mut area = vec![1u32; N];
    let mut length = vec![0f32; N];
    for &i in order.iter().rev() {
        if level[i] == 0. {
            continue;
        }
        let mut slope = 0.;
        for (k, d) in neighbours(i) {
            let s = (level[i] - level[k]) / d;
            if s > slope {
                slope = s;
                parent[i] = k;
                length[i] = d;
            }
        }
        let k = parent[i];
        assert!(level[k] < level[i]);
        area[k] += area[i];
    }
    // Fixed drainage graph for a short landscape evolution interval. Solve the
    // n=1 stream-power step downstream first: h'=(h+alpha*h_out')/(1+alpha).
    // Discharge is contributing area times relative effective runoff. K*dt
    // is a dimensionless art control, not a calibrated geological age.
    let mut bed = level.clone();
    let mut removed = vec![0f32; N];
    let mut sediment = [0f64; 3];
    let mut load = vec![0f64; N];
    let mut room = vec![f32::INFINITY; N];
    for _ in 0..4 {
        room.fill(f32::INFINITY);
        load.fill(0.);
        for &i in &order {
            if level[i] == 0. {
                continue;
            }
            let k = parent[i];
            let discharge = area[i] as f32 * 400. * rain;
            let alpha = 0.092 * erodibility * discharge.sqrt() / length[i];
            let gradient = (bed[i] - bed[k] - 0.0015 * length[i]).max(0.);
            let cut = gradient * alpha / (1. + alpha);
            // Undercut flanks shed material when the receiver drops. Limit failure
            // to excess relief above the local rock slope and preserve drainage.
            let mut excess = 0f32;
            for (j, d) in neighbours(i) {
                if level[j] < level[i] && level[j] > 0. {
                    let stable = (level[i] - level[j]).max(d * 0.82);
                    excess = excess.max(bed[i] - cut - bed[j] - stable);
                }
            }
            let cut = cut + (0.56 * excess).min((gradient - cut).max(0.));
            removed[i] = cut;
            bed[i] -= cut;
            room[k] = room[k].min((bed[i] - bed[k] - length[i] * 0.0015).max(0.));
        }
        // Route the detached load downstream. Deposition is limited by both
        // settling and upstream headroom, so no deposit dams an existing reach.
        for &i in order.iter().rev() {
            if level[i] == 0. {
                sediment[2] += load[i];
                continue;
            }
            let k = parent[i];
            let slope = (bed[i] - bed[k]) / length[i];
            let detached = removed[i] as f64 * 400.;
            sediment[0] += detached;
            let available = load[i] + detached;
            let settling = 0.48 / (1. + 18. * slope + (area[i] as f32 * rain).sqrt() * 0.045);
            let deposit = (available * settling as f64)
                .min(room[i] as f64 * 200.)
                .min(detached + load[i] * 0.5);
            bed[i] += (deposit / 400.) as f32;
            sediment[1] += deposit;
            load[k] += available - deposit;
        }
    }
    let mut width = vec![0.; N];
    let mut incoming = vec![0u8; N];
    let mut mouths = 0;
    let mut metres = 0.;
    for &i in &order {
        if level[i] == 0. {
            continue;
        }
        let k = parent[i];
        // Enforce downhill water surfaces after channel and bank incision.
        let floor = if level[k] == 0. { 0. } else { land[k] };
        land[i] = bed[i].max(floor + length[i] * 0.0015);
        if area[i] >= threshold {
            width[i] = (0.38 * (area[i] as f32 * rain).sqrt()).clamp(3., 15.);
            metres += length[i];
            incoming[k] += 1;
            if level[k] == 0. {
                mouths += 1;
                width[k] = width[k].max(width[i]);
            }
        }
    }
    // Store bed elevations. The renderer reconstructs the surface and clips
    // each triangle at the bank. Keep the ocean bed submerged.
    for i in 0..N {
        if width[i] > 0. && level[i] > 0. {
            land[i] -= depth(width[i]);
        } else if width[i] > 0. {
            land[i] = land[i].min(-depth(width[i]));
        }
    }
    Network {
        width,
        mouths,
        sediment,
        metres,
        confluences: incoming.iter().filter(|&&v| v > 1).count(),
    }
}
pub(super) fn depth(width: f32) -> f32 {
    0.24 + 0.08 * width
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn generated_reaches_have_a_downhill_path_to_sea() {
        for seed in 1..=6 {
            let mut land: Vec<_> = (0..N)
                .map(|i| {
                    let z = (i / W) as f32;
                    (z - 10.)
                        * (3.
                            + 1.7 * ((i % W) as f32 / 7. + seed as f32).cos()
                            + 0.7 * (z * 0.21).sin())
                })
                .collect();
            let n = drain(&mut land, 180, 1., 1.);
            let surface = |i: usize| (land[i] + depth(n.width[i])).max(0.);
            assert!(n.mouths > 0);
            for i in 0..N {
                if n.width[i] > 0. && surface(i) > 0. {
                    assert!(neighbours(i)
                        .any(|(j, _)| n.width[j] >= n.width[i] && surface(j) < surface(i)));
                }
            }
            let [cut, stored, export] = n.sediment;
            assert!((cut - stored - export).abs() < cut * 1e-8);
        }
    }
    #[test]
    fn zero_rain_preserves_land_without_channels() {
        let mut g: Vec<_> = (0..N).map(|i| (i / W) as f32 - 3.).collect();
        let old = g.clone();
        let result = drain(&mut g, 40, 0., 1.);
        assert_eq!(old, g);
        assert_eq!(result.sediment, [0.; 3]);
        assert!(result.width.iter().all(|&v| v == 0.));
        assert_eq!(result.mouths, 0);
    }
    #[test]
    fn spills_over_a_rim() {
        let mut map: Vec<f32> = (0..N).map(|i| (i / W) as f32 - 3.).collect();
        for z in 35..44 {
            for x in 18..26 {
                map[z * W + x] = 2.;
            }
        }
        let n = drain(&mut map, 40, 1., 1.);
        let [cut, stored, export] = n.sediment;
        assert!(cut > stored && stored > 0. && (cut - stored - export).abs() < cut * 1e-8);
        assert!(n.mouths > 0 && n.metres > 0.);
        assert!(map[40 * W + 21] > 2.);
        assert_eq!(map[12 * W + 80], 9.);
        for i in 0..N {
            let h = |j: usize| map[j] + depth(n.width[j]);
            if n.width[i] > 0. && map[i] > 0. {
                assert!(neighbours(i)
                    .any(|(k, _)| n.width[k] >= n.width[i] && (map[k] <= 0. || h(k) < h(i))));
            }
        }
    }
}
