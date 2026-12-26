//! Circular sector centred at the origin with two open radial joins.
use super::*;
pub(super) const TYPES: [&str; 5] = [
    "round_slab",
    "round_glass",
    "round_balcony",
    "round_wall",
    "round_roof",
];
impl Kit {
    pub(super) fn arc(&self) -> Result<(f32, f32, usize)> {
        let r = self.radius.unwrap_or(3.);
        let sweep = self.sweep.unwrap_or(90.);
        if !range(r, 0.75, 10.)
            || !range(sweep, 15., 180.)
            || self.width.is_some()
            || self.depth.is_some()
            || self.tip.is_some()
        {
            return Err("Round corners use radius 0.75..10 and sweep 15..180 only".into());
        }
        Ok((r, sweep, (sweep / 12.).ceil().clamp(3., 12.) as usize))
    }
    pub(super) fn rounded(
        &self,
        [stone, wood, metal, base]: [&str; 4],
    ) -> Result<builder::Definition> {
        let (r, sweep, n) = self.arc()?;
        let mut nodes = vec![];
        let glass = self.piece == "round_glass";
        let rail = self.piece == "round_balcony";
        let wall = self.piece == "round_wall";
        let step = sweep / n as f32;
        let (sin, cos) = (0.5 * step).to_radians().sin_cos();
        let w = r * sin;
        let d = r * cos;
        for i in 0..n {
            let angle = (i as f32 + 0.5) * step - sweep / 2.;
            let mut add = |shape: &str, p: V, s: V, c: &str| {
                nodes.push(builder::Node::free(
                    format!("p{}", nodes.len()),
                    shape.into(),
                    s,
                    rotate_y(p, angle),
                    [0., angle, 0.],
                    c.into(),
                    0,
                ))
            };
            for (sign, shape) in [(-1., "miterlp"), (1., "miterrp")] {
                add(shape, [sign * w / 2., 0.09, d / 2.], [w, 0.18, d], base);
                if glass || wall {
                    add(shape, [sign * w / 2., 3.14, d / 2.], [w, 0.12, d], stone)
                }
            }
            if glass || rail {
                let (bottom, top) = if rail { (0.28, 1.24) } else { (0.49, 2.93) };
                add(
                    "pane",
                    [0., (bottom + top) / 2., d],
                    [2. * w, top - bottom, 0.04],
                    "#8cb3b9",
                );
                add(
                    "box",
                    [0., (bottom + 0.18) / 2., d],
                    [2. * w + 0.02, bottom - 0.18, 0.13],
                    if rail { metal } else { stone },
                );
                add(
                    "box",
                    [0., top + 0.04, d],
                    [2. * w + 0.02, 0.08, 0.12],
                    if rail { wood } else { metal },
                );
                for x in [-w, w] {
                    if x < 0. || i + 1 == n {
                        add(
                            "box",
                            [x, (top + 0.18) / 2., d],
                            [0.048, top - 0.18, 0.085],
                            metal,
                        )
                    }
                }
            } else if wall || self.piece == "round_roof" {
                let h = if wall { 2.9 } else { 0.36 };
                add(
                    "box",
                    [0., 0.18 + h / 2., d],
                    [2. * w + 0.18 * sin / cos, h, 0.18],
                    stone,
                );
                add(
                    "box",
                    [0., if wall { 0.34 } else { 0.575 }, d],
                    [2. * w + 0.22 * sin / cos, 0.07, 0.22],
                    metal,
                );
            }
        }
        Ok(builder::Definition { version: 1, nodes })
    }
}
#[test]
fn arc_area() {
    for piece in TYPES {
        for sweep in [15., 90., 180.] {
            let k: Kit = serde_json::from_value(
                json!({"piece":piece,"id":"round","radius":3,"sweep":sweep}),
            )
            .unwrap();
            let parts = builder::resolve(&k.definition().unwrap(), &Default::default(), 4).unwrap();
            let area: f32 = parts
                .iter()
                .filter(|p| p.shape.starts_with("miter") && p.p[1] < 0.2)
                .map(|p| p.s[0] * p.s[2] / 2.)
                .sum();
            assert!(
                (area - k.inspect().unwrap()["anchors"]["area_m2"].as_f64().unwrap() as f32).abs()
                    < 0.001
            );
        }
    }
}
