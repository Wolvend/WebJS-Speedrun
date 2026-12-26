//! Compact roundabouts on compatible crossings in the generated street grid.
use crate::{
    ecology::{Kind, Street},
    roads, world,
};
use serde::Deserialize;

#[derive(Debug, Clone, Copy, Default, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Mode {
    #[default]
    Off,
    Rare,
    One,
}

struct Site {
    vertical: usize,
    horizontal: usize,
    center: [f32; 2],
    radius: f32,
    vertical_setback: f32,
    score: f32,
}

const CROSSING_SETBACK: f32 = 2.2;
const PAINT_CLEARANCE: f32 = 2.7;
const EXISTING_CROSSING_SETBACK: f32 = 1.7;

/// Returns the normalized center and outer radius and updates the approach markings.
pub fn plan(
    roads: &mut [Street],
    span: f32,
    pitch: f32,
    seed: u32,
    mode: Mode,
) -> Option<[f32; 3]> {
    if matches!(mode, Mode::Off)
        || matches!(mode, Mode::Rare) && world::hash(seed, 233, 19) >= 0.03
        || !span.is_finite()
        || !pitch.is_finite()
        || span <= 0.
        || pitch <= 0.
    {
        return None;
    }

    let two_lanes = |road: &Street| {
        road.lanes == 2 && !matches!(road.kind, Kind::Highway | Kind::Trail | Kind::Alley)
    };
    let mut selected: Option<Site> = None;
    for (vi, v) in roads.iter().enumerate().filter(|(_, v)| two_lanes(v)) {
        if v.points.first().is_none_or(|p| p[1] != 0.) || v.points.last().is_none_or(|p| p[1] != 1.)
        {
            continue;
        }
        // The zebra bars rotate with the tangent on a bent road. Allow for their
        // width projecting toward the circle as well as their longitudinal depth.
        let slope = v
            .points
            .windows(2)
            .map(|p| ((p[1][0] - p[0][0]) / (p[1][1] - p[0][1])).abs())
            .fold(0., f32::max);
        let vertical_setback = CROSSING_SETBACK + v.width * 0.5 * slope.min(1.);
        for (hi, h) in roads.iter().enumerate().filter(|(_, h)| two_lanes(h)) {
            let [[left, z], [right, end_z]] = h.points.as_slice() else {
                continue;
            };
            if z != end_z || left >= right {
                continue;
            }

            let x = roads::axis(v, *z);
            let wide = v.width.max(h.width);
            let radius = (4.4 + wide * 0.48).min(pitch * 0.46).min(9.);
            let x_clearance = radius + CROSSING_SETBACK + PAINT_CLEARANCE;
            let z_clearance = radius + vertical_setback + PAINT_CLEARANCE;
            if radius < 5.2f32.max(wide * 0.5 + 1.15)
                || (x - left).min(right - x) * span <= x_clearance + 0.7
                || z.min(1. - z) * span <= z_clearance + 0.7
            {
                continue;
            }

            let center = [x, *z];
            if roads.iter().enumerate().any(|(i, road)| {
                i != vi
                    && i != hi
                    && road.points.windows(2).any(|p| {
                        let clearance =
                            (z_clearance + road.width * 0.5 + EXISTING_CROSSING_SETBACK) / span;
                        segment_distance(center, p[0], p[1]) <= clearance
                    })
            }) {
                continue;
            }

            let score = world::hash(seed ^ 0x410b_48f1, vi, hi);
            if selected.as_ref().is_none_or(|site| score > site.score) {
                selected = Some(Site {
                    vertical: vi,
                    horizontal: hi,
                    center,
                    radius,
                    vertical_setback,
                    score,
                });
            }
        }
    }

    let site = selected?;
    let [x, z] = site.center;
    let vertical_width = roads[site.vertical].width;
    let horizontal_width = roads[site.horizontal].width;
    mark_approach(
        &mut roads[site.vertical],
        z,
        horizontal_width,
        site.radius + site.vertical_setback,
        span,
    );
    mark_approach(
        &mut roads[site.horizontal],
        x,
        vertical_width,
        site.radius + CROSSING_SETBACK,
        span,
    );
    Some([x, z, site.radius / span])
}

fn segment_distance(point: [f32; 2], start: [f32; 2], end: [f32; 2]) -> f32 {
    let dx = end[0] - start[0];
    let dz = end[1] - start[1];
    let x = point[0] - start[0];
    let z = point[1] - start[1];
    let fraction = ((x * dx + z * dz) / (dx * dx + dz * dz).max(f32::MIN_POSITIVE)).clamp(0., 1.);
    (x - fraction * dx).hypot(z - fraction * dz)
}

fn mark_approach(road: &mut Street, center: f32, cross_width: f32, crossing: f32, span: f32) {
    let clearance = (crossing + PAINT_CLEARANCE) / span;
    let low = center - clearance;
    let high = center + clearance;
    let minimum = 0.7 / span;
    let mut runs = Vec::with_capacity(road.runs.len() + 1);
    for &[start, end] in &road.runs {
        if end <= low || start >= high {
            runs.push([start, end]);
            continue;
        }
        if low - start >= minimum {
            runs.push([start, low]);
        }
        if end - high >= minimum {
            runs.push([high, end]);
        }
    }
    road.runs = runs;

    // roads::plan places existing zebras 1.7 m beyond the side-road pavement.
    // Only move the pair generated for this intersection.
    let old_crossing = cross_width * 0.5 + EXISTING_CROSSING_SETBACK;
    for [station, sign] in &mut road.crossings {
        if ((*station - center) * span - *sign * old_crossing).abs() < 0.01 {
            *station = center + *sign * crossing / span;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ecology::Style;

    const SPAN: f32 = 160.;
    const PITCH: f32 = 16.;

    fn grid() -> Vec<Street> {
        roads::plan(10, 0, 41, PITCH, None, Style::MainRoad, 0.65)
    }

    #[test]
    fn roundabout_updates_only_its_approaches() {
        let original = grid();
        let mut streets = original.clone();
        let [x, z, radius] = plan(&mut streets, SPAN, PITCH, 41, Mode::One).unwrap();
        assert!(radius * SPAN <= PITCH * 0.46 + 0.001);
        assert!(crate::ecology::valid(&streets));
        let mut changed = 0;
        for (before, after) in original.iter().zip(&streets) {
            if before == after {
                continue;
            }
            changed += 1;
            assert_eq!(before.points, after.points);
            assert_eq!(before.crossings.len(), after.crossings.len());
            let center = if after.points[0][1] == 0. { z } else { x };
            assert!(
                after
                    .runs
                    .iter()
                    .all(|[a, b]| *a >= center + radius || *b <= center - radius)
            );
            let moved: Vec<_> = before
                .crossings
                .iter()
                .zip(&after.crossings)
                .filter(|(a, b)| a != b)
                .collect();
            assert_eq!(moved.len(), 2);
            for (_, [station, sign]) in moved {
                assert!((station - center) * sign >= radius + 2.19 / SPAN);
                assert!(after.runs.iter().all(|[a, b]| station < a || station > b));
            }
        }
        assert_eq!(changed, 2);
        assert_eq!(
            plan(&mut grid(), SPAN, PITCH, 41, Mode::One),
            Some([x, z, radius])
        );
    }

    #[test]
    fn rejects_highways_trails_and_dead_ends() {
        let mut roads = vec![
            Street {
                width: 7.,
                lanes: 2,
                runs: vec![],
                crossings: vec![],
                kind: Kind::Highway,
                points: vec![[0.5, 0.], [0.5, 1.]],
            },
            Street {
                width: 6.5,
                lanes: 2,
                runs: vec![],
                crossings: vec![],
                kind: Kind::HighStreet,
                points: vec![[0., 0.5], [1., 0.5]],
            },
        ];
        assert!(plan(&mut roads, SPAN, PITCH, 41, Mode::One).is_none());
        roads[0].kind = Kind::Trail;
        assert!(plan(&mut roads, SPAN, PITCH, 41, Mode::One).is_none());
        roads[0].kind = Kind::MainRoad;
        roads[1].points[1][0] = 0.5;
        assert!(plan(&mut roads, SPAN, PITCH, 41, Mode::One).is_none());
        roads[1].points[1][0] = 1.;
        let mut trail = roads[0].clone();
        trail.kind = Kind::Trail;
        trail.points = vec![[0.53, 0.4], [0.53, 0.6]];
        roads.push(trail);
        assert!(plan(&mut roads, SPAN, PITCH, 41, Mode::One).is_none());
        roads.pop();
        assert!(plan(&mut roads, SPAN, PITCH, 41, Mode::One).is_some());
        assert!(
            roads
                .iter()
                .all(|r| r.crossings.is_empty() && r.runs.is_empty())
        );
    }

    #[test]
    fn off_preserves_grid_and_rare_is_seeded() {
        let original = grid();
        let mut streets = original.clone();
        assert!(plan(&mut streets, SPAN, PITCH, 41, Mode::default()).is_none());
        assert_eq!(streets, original);
        let count = (0..1000)
            .filter(|&seed| plan(&mut original.clone(), SPAN, PITCH, seed, Mode::Rare).is_some())
            .count();
        assert!((12..=50).contains(&count), "rare roundabouts: {count}");
    }
}
