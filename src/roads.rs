//! Road roles, corridors and paint in meters. The browser rasterizes the saved plan.
use super::*;
use Kind::*;
use ecology::{Kind, Street, Style};

pub fn bend(seed: u32, z: f32, intensity: f32) -> f32 {
    let phase = world::hash(seed, 48, 52) * std::f32::consts::TAU;
    intensity * (z * 5.6 + phase).sin() * 0.44
}
pub fn axis(road: &Street, t: f32) -> f32 {
    let a = t.clamp(0., 1.) * (road.points.len() - 1) as f32;
    let i = (a as usize).min(road.points.len() - 2);
    road.points[i][0] + (a - i as f32) * (road.points[i + 1][0] - road.points[i][0])
}
fn vertical(l: &Street) -> bool {
    l.points[0][1] == 0. && l.points.last().unwrap()[1] == 1.
}
pub fn plan(
    n: usize,
    edge: usize,
    seed: u32,
    pitch: f32,
    width: Option<f32>,
    style: Style,
    curve: f32,
) -> Vec<Street> {
    let mut roads = ecology::streets(n, edge, seed, pitch, width, style);
    let w = pitch * n as f32;
    for road in &mut roads {
        if vertical(road) && road.kind != Highway {
            let center = road.points[0][0];
            if matches!(road.kind, MainRoad | Boulevard | HighStreet) {
                road.points = (0..=48)
                    .map(|k| {
                        let z = k as f32 / 48.;
                        [center + bend(seed, z, curve) / n as f32, z]
                    })
                    .collect();
            }
        }
        road.lanes = match road.kind {
            Trail => 0,
            Alley => 1,
            Highway => 4,
            Boulevard if road.width >= 10.5 => 4,
            _ if road.width >= 4.5 => 2,
            _ => 1,
        };
    }
    let mut gaps = vec![Vec::new(); roads.len()];
    for (vi, v) in roads
        .iter()
        .enumerate()
        .filter(|(_, l)| vertical(l) && l.kind != Highway)
    {
        for (hi, h) in roads
            .iter()
            .enumerate()
            .filter(|(_, l)| !vertical(l) && l.kind != Trail)
        {
            let z = h.points[0][1];
            let x = axis(v, z);
            if x < h.points[0][0] || x > h.points[1][0] {
                continue;
            }
            let crossing = h.kind != Alley && h.width >= 3.5 && v.width >= 4.;
            gaps[vi].push((z * w, h.width * 0.5, crossing));
            gaps[hi].push((x * w, v.width * 0.5, crossing));
        }
    }
    for (l, mut cuts) in roads.iter_mut().zip(gaps) {
        if matches!(l.kind, Trail | Alley) {
            continue;
        }
        cuts.sort_by(|a, b| a.0.total_cmp(&b.0));
        let (start, end) = if vertical(l) {
            (0., w)
        } else {
            (l.points[0][0] * w, l.points[1][0] * w)
        };
        let mut cursor = start;
        for (at, r, cross) in cuts {
            let border = r + if cross { 4.1 } else { 0.5 };
            if at - border > cursor + 0.7 {
                l.runs.push([cursor / w, (at - border) / w]);
            }
            cursor = cursor.max(at + border);
            if cross {
                for sign in [-1., 1.] {
                    let station = at + sign * (r + 1.7);
                    if station > start + 2.5 && station < end - 2.5 {
                        l.crossings.push([station / w, sign]);
                    }
                }
            }
        }
        if end > cursor + 0.7 {
            l.runs.push([cursor / w, end / w]);
        }
    }
    roads
}

// Filter short elevation spikes under the pavement while preserving broad slopes.
pub fn grade(map: &mut [f32], roads: &[Street], w: f32) {
    let original = map.to_vec();
    for j in 0..33 {
        for i in 0..33 {
            let x = i as f32 / 32.;
            let z = j as f32 / 32.;
            let mut weight = 0.;
            let mut sum = 0.;
            for l in roads.iter().filter(|l| !matches!(l.kind, Trail | Alley)) {
                let (d, px, pz, dx, dz) = if vertical(l) {
                    let center = axis(l, z);
                    ((center - x).abs() * w, center, z, 0., 0.04)
                } else {
                    if x < l.points[0][0] || x > l.points[1][0] {
                        continue;
                    }
                    let center = l.points[0][1];
                    ((center - z).abs() * w, x, center, 0.04, 0.)
                };
                let k = (1. - (d - l.width / 2.) / 2.5).clamp(0., 1.);
                if k > 0. {
                    sum += k
                        * (world::sample(&original, 33, px - dx, pz - dz)
                            + world::sample(&original, 33, px + dx, pz + dz))
                        * 0.5;
                    weight += k;
                }
            }
            if weight > 0. {
                let idx = j * 33 + i;
                map[idx] += (sum / weight - map[idx]) * weight.min(1.);
            }
        }
    }
}

#[test]
fn markings_follow_road_roles() {
    let roads = plan(10, 2, 41, 16., None, Style::Highway, 1.);
    let bypass = roads.iter().find(|r| r.kind == Highway).unwrap();
    assert_eq!(bypass.lanes, 4);
    assert!(bypass.crossings.is_empty());
    assert!(roads.iter().any(|r| !r.crossings.is_empty()));
    for road in roads {
        if matches!(road.kind, Trail | Alley) {
            assert!(road.runs.is_empty() && road.crossings.is_empty());
        }
        for [t, _] in road.crossings {
            assert!(road.runs.iter().all(|[a, b]| t < *a || t > *b));
        }
    }
    for curve in [0., 1.] {
        let roads = plan(10, 0, 41, 18., Some(11.), Style::Boulevard, curve);
        let avenue = roads.iter().find(|r| r.kind == Boulevard).unwrap();
        assert_eq!(avenue.lanes, 4);
        assert_eq!(axis(avenue, 0.) == axis(avenue, 0.5), curve == 0.);
    }
}
