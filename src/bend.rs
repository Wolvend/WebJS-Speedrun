//! Piecewise linear centreline. Both neighbours meet on the half-angle bisector.
use super::*;
#[derive(Default, Clone, Copy)]
pub(super) struct Cut {
    pub left: f32,
    pub right: f32,
}
impl Cut {
    pub fn rear(self) -> Self {
        Self {
            left: -self.right,
            right: -self.left,
        }
    }
    pub fn span(self, w: f32, z: f32) -> f32 {
        w + (self.left + self.right) * z
    }
    pub fn offset(self, z: f32) -> f32 {
        (self.right - self.left) * z * 0.5
    }
    pub fn slab(
        self,
        w: f32,
        z: f32,
        d: f32,
        y: f32,
        h: f32,
        c: &str,
        add: &mut impl FnMut(&str, V, V, &str),
    ) {
        let a = z - d * 0.5;
        let b = z + d * 0.5;
        let l = self.left * a.min(b);
        let r = self.right * a;
        let lo = l.min(self.left * b);
        let hi = r.min(self.right * b);
        add("box", [(hi - lo) * 0.5, y, 0.], [w + lo + hi, h, d], c);
        for (s, k, inset) in [(-1., self.left, lo), (1., self.right, hi)] {
            let dx = k.abs() * d;
            if dx >= 0.001 {
                let shape = match (s > 0., k > 0.) {
                    (true, true) => "miterrp",
                    (true, false) => "miterrn",
                    (false, true) => "miterlp",
                    _ => "miterln",
                };
                add(
                    shape,
                    [s * (w / 2. + inset + dx / 2.), y, 0.],
                    [dx, h, d],
                    c,
                )
            }
        }
    }
}
impl Scheme {
    pub(super) fn cut(&self, c: usize) -> Cut {
        let k = (self.bend * 0.5).to_radians().tan();
        let slope = |j| {
            if j > 0 && j < self.bays && self.corner.is_none_or(|i| i == j) {
                k
            } else {
                0.
            }
        };
        Cut {
            left: slope(c),
            right: slope(c + 1),
        }
    }
}
#[test]
fn matching_seams() {
    for deg in [-30f32, -12., 12., 30.] {
        let k = (deg * 0.5).to_radians().tan();
        for z in [-8., -1.2, 0., 1.2, 8.] {
            let q = rotate_y([-k * z, 0., z], deg);
            assert!((q[0] - k * z).abs() < 0.00001 && (q[2] - z).abs() < 0.00001);
        }
    }
}
#[test]
fn bends_build() {
    for corner in [None, Some(2)] {
        for bend in [-12, 12] {
            let s:Scheme=serde_json::from_value(json!({"id":"b","kind":"apartment","bays":6,"floors":4,"bend":bend,"corner":corner,"window":"wildcard"})).unwrap();
            let mut p = Project::empty();
            s.build(&mut p).unwrap();
            builder::hydrate(&mut p).unwrap();
            assert_eq!(
                p.objects["b-stair-0"].yaw,
                if corner.is_some() {
                    bend as f32
                } else {
                    5. * bend as f32
                }
            );
        }
    }
}
