//! Deterministic alpine planting and outcrop placement over meter elevations.
use super::*;
use crate::biome::Biome;
use world::{hash, sample};

pub fn populate(
    objects: &mut Objects,
    r: &world::Recipe,
    map: &[f32],
    span: f32,
    rockiness: f32,
) -> Result<()> {
    if !matches!(map.len(), 1089 | 4225)
        || map.iter().any(|height| !height.is_finite())
        || !span.is_finite()
        || span <= 0.
        || !(0. ..=1.).contains(&rockiness)
    {
        return Err("Invalid alpine terrain dimensions or rockiness".into());
    }
    let (lo, hi) = map
        .iter()
        .fold((f32::INFINITY, f32::NEG_INFINITY), |(lo, hi), &h| {
            (lo.min(h), hi.max(h))
        });
    let detailed = r.detailed != Some(false);
    let arid = matches!(r.biome, Biome::Desert | Biome::Volcanic);
    let cold = matches!(r.biome, Biome::Alpine | Biome::Snow);
    let exposed = match r.biome {
        Biome::Desert => 0.66,
        Biome::Volcanic => 0.73,
        Biome::Snow => 0.80,
        _ => 1.,
    };
    let target = ((span * span / 82.).clamp(1., 420.)
        * r.density
        * exposed
        * if detailed { 1. } else { 0.63 })
    .ceil() as usize;
    let mut added = Objects::new();
    let mut parts = 0;
    let mut used = BTreeMap::<(i32, i32), Vec<(f32, f32, f32)>>::new();
    let height = |x, z| sample(map, map.len().isqrt(), x, z);
    let step = (1.9 / span).clamp(0.006, 0.09);
    let gradient = |x, z| {
        (
            (height(x + step, z) - height(x - step, z)) / (2. * step * span),
            (height(x, z + step) - height(x, z - step)) / (2. * step * span),
        )
    };

    // Store exposed faces as sources for later gravity-fed debris.
    let mut sources: Vec<(f32, f32, f32, f32)> = Vec::new();
    for layer in 0..3 {
        let limit = match layer {
            0 => (target as f32 * (rockiness * 0.41)).ceil() as usize,
            1 if arid => continue,
            1 if cold => target * 44 / 100,
            1 => target * 68 / 100,
            _ => target,
        };
        for i in 0..target * 20 {
            if added.len() >= limit {
                break;
            }
            let roll = |key| hash(r.seed ^ key, i, layer);
            let (mut x, mut z) = (roll(103), roll(227));
            let linked = !sources.is_empty() && layer != 1 && i % 4 != 0;
            if linked {
                let (sx, sz, gx, gz) = sources[(roll(67) * sources.len() as f32) as usize];
                if layer == 0 {
                    // Follow the strike, with shallow overlap between neighboring ledges.
                    let across =
                        (4.1 + roll(202) * 3.4) * if roll(77) < 0.5 { -1. } else { 1. } / span;
                    x = sx + gz * across;
                    z = sz - gx * across;
                } else {
                    // Walk down the local gradient to the slope break before fanning out.
                    x = sx;
                    z = sz;
                    for step in 0..12 {
                        let (vx, vz) = gradient(x, z);
                        let steep = vx.hypot(vz);
                        if steep < 0.08 || (step > 1 && steep < 0.57) {
                            break;
                        }
                        let stride = 1.55 / span / steep;
                        let next = (x - stride * vx, z - stride * vz);
                        if height(next.0, next.1) >= height(x, z) {
                            break;
                        }
                        (x, z) = next;
                    }
                    let fan = (roll(903) - 0.5) * 7. / span;
                    x += gz * fan;
                    z -= gx * fan;
                }
                if !(0.0..=1.).contains(&x) || !(0.0..=1.).contains(&z) {
                    continue;
                }
            }
            let y = height(x, z);
            if matches!(
                r.layout,
                world::Layout::River | world::Layout::Coast | world::Layout::Port
            ) && (y < 0.22
                || matches!(r.layout, world::Layout::Port) && x < 0.83 && (z - 0.5).abs() < 0.32)
            {
                continue;
            }
            let (dx, dz) = gradient(x, z);
            let slope = dx.hypot(dz);
            let altitude = (y - lo) / (hi - lo).max(1.);
            let band = ecology::relief(r.seed ^ 5643, x, z);
            let cover = (0.50 + band * 0.82).clamp(0.08, 0.95);
            let (upx, upz) = (dx / slope.max(0.001), dz / slope.max(0.001));
            let step_up = (7. / span).min(0.22);
            let ux = (x + upx * step_up).clamp(0., 1.);
            let uz = (z + upz * step_up).clamp(0., 1.);
            let (up_dx, up_dz) = gradient(ux, uz);
            let steeper_above = up_dx.hypot(up_dz) > slope + 0.15 && height(ux, uz) - y > 0.63;
            let dry = upz * 0.5 + 0.5;
            let rock_zone = slope > 0.74 - rockiness * 0.33 - if arid { 0.15 } else { 0. }
                || altitude > 0.70 - 0.12 * rockiness && band > -0.10;
            let foot = slope > 0.12 && slope < 0.74 && steeper_above;
            // Reject isolated high points on smooth plateaus. The budget is a ceiling.
            if layer == 0
                && (rockiness <= 0. || slope < 0.39 || (!linked && band < 0.015 && slope < 1.1))
            {
                continue;
            }
            if layer == 2
                && (arid || cold && altitude > 0.39 || rock_zone || foot || linked)
                && (rockiness <= 0.
                    || !(foot || linked && slope < 0.84 && slope > 0.06 && !rock_zone))
            {
                continue;
            }
            let tree_line = if r.biome == Biome::Snow { 0.40 } else { 0.61 };
            let sheltered = (0.64 - slope) * 0.10 + band * 0.12 - dry * 0.09;
            let below_tree_line = altitude < tree_line + sheltered;
            let (kind, radius, rock) = match layer {
                0 if rock_zone && roll(89) < cover + rockiness * 0.32 => {
                    // Mix shapes at the outcrop scale while keeping adjacent faces geologically coherent.
                    let seam = band + (roll(702) - 0.5) * 0.23;
                    let name = if slope > 0.70 && roll(565) < 0.76 {
                        if r.biome == Biome::Desert {
                            "sandstone-scarp"
                        } else {
                            "granite-buttress"
                        }
                    } else {
                        match r.biome {
                            Biome::Volcanic if seam < 0.18 => "basalt-columns",
                            Biome::Desert if seam > -0.11 => "shale-ledge",
                            _ if seam > 0.14 || slope > 1.10 => "shale-ledge",
                            _ if seam < -0.14 => "basalt-columns",
                            _ => "granite-tor",
                        }
                    };
                    (
                        name,
                        if matches!(name, "sandstone-scarp" | "granite-buttress") {
                            3.8
                        } else {
                            2.65
                        },
                        true,
                    )
                }
                0 => continue,
                1 if cold && below_tree_line && slope < 0.54 && roll(89) < cover * 0.72 => {
                    ("forest-fir", 1.95, false)
                }
                1 if !cold && slope < 0.68 && altitude < 0.78 && roll(89) < cover => {
                    if altitude > 0.51 || slope > 0.38 {
                        (
                            if roll(283) < 0.08 {
                                "snag"
                            } else {
                                "forest-fir"
                            },
                            1.95,
                            false,
                        )
                    } else if altitude < 0.22 && slope < 0.27 && dry < 0.48 {
                        ("river-willow", 2.86, false)
                    } else {
                        ("silver-birch", 1.96, false)
                    }
                }
                1 => continue,
                _ if arid
                    && detailed
                    && !rock_zone
                    && !foot
                    && slope < 0.38
                    && dry < 0.65
                    && roll(413)
                        < if r.biome == Biome::Volcanic {
                            0.13
                        } else {
                            0.26
                        } =>
                {
                    ("verge-grass", 0.54, false)
                }
                _ if linked || arid || cold && !below_tree_line || rock_zone || foot => {
                    if !detailed || roll(981) < if foot { 0.21 } else { 0.61 } {
                        ("split-boulder", 1.07, true)
                    } else {
                        ("scree-fan", 1.08, true)
                    }
                }
                _ if !cold && altitude < 0.23 && slope < 0.3 && dry < 0.56 => (
                    if detailed && roll(319) < 0.6 {
                        "rushes"
                    } else {
                        "moss-rock"
                    },
                    0.64,
                    false,
                ),
                _ if !cold && detailed && slope < 0.29 && roll(153) < 0.37 => {
                    ("wildflower-patch", 0.69, false)
                }
                _ if detailed && roll(73) < 0.54 => (
                    if cold { "verge-grass" } else { "meadow-grass" },
                    0.54,
                    false,
                ),
                _ => ("moss-rock", 0.64, false),
            };
            let size = roll(499);
            let scale = (span / 35.).clamp(0.2, 1.)
                * match layer {
                    0 => (0.54 + size * size * 1.04) * (0.91 + 0.23 * altitude),
                    _ if rock => 0.53 + size * 0.82,
                    1 if cold => 0.58 + size * 0.59,
                    _ => 0.68 + size * 0.67,
                };
            let scale = if layer == 0 && slope > 0.7 {
                scale * 1.22
            } else if layer == 2 && linked {
                scale * (0.58 + 0.37 * roll(722))
            } else {
                scale
            };
            let radius = radius * scale;
            let (a, b) = (x * span, z * span);
            if a.min(b).min(span - a).min(span - b) < radius {
                continue;
            }
            let cell = ((a / 5.) as i32, (b / 5.) as i32);
            let blocked = (-3..=3).any(|dz| {
                (-3..=3).any(|dx| {
                    used.get(&(cell.0 + dx, cell.1 + dz)).is_some_and(|items| {
                        items.iter().any(|&(px, pz, pr)| {
                            (a - px).hypot(b - pz)
                                < (radius + pr) * if layer == 0 { 0.72 } else { 1. }
                        })
                    })
                })
            });
            if blocked {
                continue;
            }
            let length = prefab(kind)?.parts.len();
            if parts + length > 15_000 || objects.len() + added.len() >= MAX_OBJECTS {
                objects.append(&mut added);
                return Ok(());
            }
            let id = format!("{}-alp{}", r.id, added.len());
            if objects.contains_key(&id) {
                return Err(format!("Duplicate id '{id}'"));
            }
            let burial = if rock {
                // Sample below and across slope under the footprint rather than balancing
                // a broad outcrop on its center point.
                let offset = radius / span * (0.51 + 0.14 * roll(820));
                let bx = x - upx * offset;
                let bz = z - upz * offset;
                let flank = offset * 0.53;
                let supporting = height(bx, bz)
                    .min(height(bx - upz * flank, bz + upx * flank))
                    .min(height(bx + upz * flank, bz - upx * flank));
                let minimum = scale * (0.09 + 0.16 * roll(157));
                (y - supporting)
                    .max(minimum)
                    .min(if layer == 0 { 1.46 } else { 0.36 } * scale)
            } else {
                (0.11 * slope * scale).min(0.16)
            };
            let mut o = Object::new(
                &id,
                kind,
                [
                    r.origin[0] + a - span * 0.5,
                    r.origin[1] + y - burial,
                    r.origin[2] + b - span * 0.5,
                ],
            );
            o.scale = scale;
            o.yaw = if rock && slope > 0.1 {
                dx.atan2(dz).to_degrees() + (roll(94) - 0.5) * 34.
            } else {
                roll(94) * 360.
            };
            insert(&mut added, o)?;
            if layer == 0 && slope > 0.4 {
                sources.push((x, z, upx, upz));
            }
            used.entry(cell).or_default().push((a, b, radius));
            parts += length;
        }
    }
    objects.append(&mut added);
    Ok(())
}
