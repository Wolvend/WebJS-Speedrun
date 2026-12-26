//! Open base edge snaps to a straight run. Tip is measured along that edge.
use super::*;
pub(super) const CORNERS: [&str; 5] = [
    "triangle",
    "corner_glass",
    "corner_balcony",
    "corner_wall",
    "corner_roof",
];
impl Kit {
    pub(super) fn triangle(&self) -> Result<(f32, f32, f32)> {
        let w = self.width.unwrap_or(4.8);
        let d = self.depth.unwrap_or(3.);
        let t = self.tip.unwrap_or(0.5);
        if !range(w, 1., 16.) || !range(d, 0.5, 12.) || !range(t, 0., 1.) {
            return Err("Corner width 1..16, depth 0.5..12, tip 0..1".into());
        }
        Ok((w, d, t))
    }
    pub(super) fn wedge(
        &self,
        [stone, wood, metal, base]: [&str; 4],
    ) -> Result<builder::Definition> {
        let (w, d, t) = self.triangle()?;
        let x = w * (t - 0.5);
        let mut nodes = vec![];
        let mut emit = |shape: &str, p: V, s: V, yaw: f32, c: &str| {
            nodes.push(builder::Node::free(
                format!("p{}", nodes.len()),
                shape.into(),
                s,
                p,
                [0., yaw, 0.],
                c.into(),
                0,
            ))
        };
        let glass = self.piece == "corner_glass";
        let balcony = self.piece == "corner_balcony";
        let roof = self.piece == "corner_roof";
        let enclosed = glass || self.piece == "corner_wall";
        for (edge, shape) in [(-w / 2., "miterln"), (w / 2., "miterrn")] {
            let dx = x - edge;
            let len = dx.hypot(d);
            let angle = -d.atan2(dx).to_degrees();
            if dx.abs() > 0. && dx.abs() < 0.001 {
                return Err("Use tip 0 or 1 for a right triangle".into());
            }
            if dx != 0. {
                emit(
                    shape,
                    [(edge + x) / 2., 0.09, d / 2.],
                    [dx.abs(), 0.18, d],
                    0.,
                    base,
                );
                if enclosed {
                    emit(
                        shape,
                        [(edge + x) / 2., 3.14, d / 2.],
                        [dx.abs(), 0.12, d],
                        0.,
                        stone,
                    )
                }
            }
            if !enclosed && !balcony && !roof {
                continue;
            }
            let mut line = |shape: &str, y, h, b, c: &str| {
                emit(shape, [(edge + x) / 2., y, d / 2.], [len, h, b], angle, c)
            };
            if glass {
                line("box", 0.38, 0.4, 0.19, stone);
                line("pane", 1.76, 2.36, 0.055, "#83b4c7");
                line("box", 2.95, 0.26, 0.19, stone);
                line("box", 0.58, 0.075, 0.25, metal);
                line("box", 2.48, 0.055, 0.12, metal);
            } else if balcony {
                line("pane", 0.73, 0.94, 0.04, "#88b3bd");
                line("box", 1.25, 0.085, 0.115, wood);
                line("box", 0.245, 0.13, 0.115, metal);
            } else if roof {
                line("box", 0.35, 0.34, 0.16, stone);
                line("box", 0.55, 0.06, 0.23, metal);
            } else {
                line("box", 1.63, 2.9, 0.16, stone);
                line("box", 0.28, 0.2, 0.19, metal);
            }
            if glass || balcony {
                let n = (len / 1.5).ceil() as usize;
                for j in 0..n {
                    let f = j as f32 / n as f32;
                    emit(
                        "box",
                        [edge + dx * f, if glass { 1.72 } else { 0.72 }, d * f],
                        [0.075, if glass { 2.48 } else { 1.08 }, 0.105],
                        angle,
                        metal,
                    )
                }
            }
        }
        if glass || balcony {
            emit(
                "box",
                [x, if glass { 1.63 } else { 0.72 }, d],
                [0.14, if glass { 2.9 } else { 1.08 }, 0.14],
                0.,
                metal,
            )
        }
        Ok(builder::Definition { version: 1, nodes })
    }
}
#[test]
fn corner_extremes() {
    for piece in CORNERS {
        for t in [0., 0.25, 0.5, 1.] {
            let k: Kit = serde_json::from_value(
                json!({"piece":piece,"id":"test","width":16,"depth":12,"tip":t}),
            )
            .unwrap();
            let parts = builder::resolve(&k.definition().unwrap(), &Default::default(), 4).unwrap();
            let area: f32 = parts
                .iter()
                .filter(|p| p.shape.starts_with("miter") && p.p[1] < 0.2)
                .map(|p| p.s[0] * p.s[2] / 2.)
                .sum();
            assert!((area - 96.).abs() < 0.001);
        }
    }
}
