//! Kinematic stair probe. Work in a flight's local coordinates, measure in metres.
use super::*;
const RADIUS: f32 = 0.30;
const HEIGHT: f32 = 1.85;
const STEP: f32 = 0.22;
const WALK: f32 = 1.03;
struct Solid {
    center: V,
    half: V,
    axes: [V; 3],
    hole: bool,
    step: bool,
    owner: String,
}
fn dot(a: V, b: V) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
impl Solid {
    fn local(&self, x: f32, y: f32, z: f32) -> V {
        let d = [x - self.center[0], y - self.center[1], z - self.center[2]];
        self.axes.map(|axis| dot(d, axis))
    }
    fn support(&self, x: f32, z: f32) -> Option<f32> {
        if self.axes[1][1].abs() < 0.99999 {
            return None;
        }
        let [a, _, b] = self.local(x, self.center[1], z);
        if a.abs() > self.half[0] || b.abs() > self.half[2] || self.hole && a.hypot(b) < 1.45 {
            return None;
        }
        Some(self.center[1] + self.half[1])
    }
    // Inflate an oriented box by the projection of a vertical walker cylinder.
    fn intersects(&self, x: f32, z: f32, low: f32, high: f32, r: f32) -> bool {
        let q = self.local(x, (low + high) * 0.5, z);
        if self.hole && q[0].hypot(q[2]) + r < 1.43 {
            return false;
        }
        (0..3).all(|i| {
            let [a, b, c] = self.axes[i];
            q[i].abs() < self.half[i] + b.abs() * (high - low) * 0.5 + r * a.hypot(c)
        })
    }
}
pub struct Probe {
    pub reason: Option<String>,
    pub samples: usize,
}
pub fn check(core: &Object, nearby: &[&Object]) -> Result<Probe> {
    let scale = core.scale;
    let mut shapes = Vec::new();
    let local = |v: V| rotate_y(v, -core.yaw).map(|a| a / scale);
    for o in nearby {
        let rel = local(std::array::from_fn(|i| o.position[i] - core.position[i]));
        for (j, b) in builder::parts(o)?.iter().enumerate() {
            let half = b.s.map(|v| v * o.scale / scale * 0.5);
            let extent = dot(half, half).sqrt();
            let vertical = rel[1] + b.p[1] * o.scale / scale;
            if vertical + extent < 0. || vertical - extent > loft::H + 0.34 + HEIGHT / scale {
                continue;
            }
            let shift = local(rotate_y(b.p.map(|v| v * o.scale), o.yaw));
            let center: V = std::array::from_fn(|i| rel[i] + shift[i]);
            if center[0].hypot(center[2]) - extent > 2.1 + RADIUS / scale {
                continue;
            }
            let axes = std::array::from_fn(|i| {
                let mut axis = [0.; 3];
                axis[i] = 1.;
                rotate_y(rotate_part(axis, b.r), o.yaw - core.yaw)
            });
            shapes.push(Solid {
                center,
                half,
                axes,
                hole: b.shape.starts_with("deckr"),
                step: o.prefab == core.prefab && j > 0 && j <= 18,
                owner: format!("{}/p{j}", o.id),
            });
        }
    }
    let mut samples = 0;
    let mut last = 0.34f32;
    // Approach, one revolution, depart. Sample about every six centimetres.
    for k in -18i32..=126 {
        let phase = k.clamp(0, 108);
        let radius = WALK + (k - phase).abs() as f32 * (2.05 - WALK) / 18.;
        let angle = phase as f32 * std::f32::consts::TAU / 108.;
        let (sin, cos) = angle.sin_cos();
        let (x, z) = (radius * sin, radius * cos);
        let expected = 0.34 + loft::H * (phase as f32 / 6.).round() / 18.;
        samples += 1;
        let fail = |why: String| {
            Ok(Probe {
                reason: Some(why),
                samples,
            })
        };
        // Require support at three points across the width of the stair.
        for offset in [-0.085, 0., 0.085] {
            let supported = shapes.iter().any(|s| {
                s.support(x + offset * sin, z + offset * cos)
                    .is_some_and(|h| (h - expected).abs() * scale < 0.012)
            });
            if !supported {
                return fail(format!("unsupported at sample {k}"));
            }
        }
        if (expected - last).abs() * scale > STEP {
            return fail(format!("rise exceeds {STEP} m at sample {k}"));
        }
        last = expected;
        for s in &shapes {
            let low = expected
                + if s.step {
                    2. * STEP / scale
                } else {
                    0.015 / scale
                };
            if s.intersects(x, z, low, expected + HEIGHT / scale, RADIUS / scale) {
                return fail(format!("clearance at sample {k} against {}", s.owner));
            }
        }
    }

    Ok(Probe {
        reason: None,
        samples,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn tower() -> Project {
        let mut p = Project::empty();
        let recipe=serde_json::from_value(json!({"id":"probe","density":0.32,"seed":9,"yaw":73,"position":[151,5,-201],"twist":-125})).unwrap();
        loft::build(&mut p, recipe).unwrap();
        builder::hydrate(&mut p).unwrap();
        p
    }
    #[test]
    fn rotated_walk_and_upper_obstacle() {
        let mut p = tower();
        let base = circulation::routes(&p, "probe-0").unwrap();
        assert_eq!(base["rooms"], base["reachable"], "{base}");
        let core = &p.objects["probe-0-2-core"];
        let d = rotate_y([WALK, 3.2, 0.], core.yaw);
        let mut beam = Object::new(
            "low-beam",
            "wall-panel",
            std::array::from_fn(|i| core.position[i] + d[i]),
        );
        beam.yaw = core.yaw;
        insert(&mut p.objects, beam).unwrap();
        let result = circulation::routes(&p, "probe-0").unwrap();
        assert!(result["obstruction"].as_str().unwrap().contains("low-beam"));
        assert_eq!(result["reachable"], 6, "{result}");
    }
    #[test]
    fn oversized_steps_rejected() {
        let mut p = tower();
        for o in p.objects.values_mut() {
            o.scale = 1.5;
            o.position[1] = 5. + (o.position[1] - 5.) * 1.5;
        }
        let r = circulation::routes(&p, "probe-0").unwrap();
        assert!(r["obstruction"].as_str().unwrap().contains("rise"), "{r}");
    }
}
