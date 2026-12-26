//! Low sample count diffuse sky paths over the shared regional height field.
//! Compute once on generation. No runtime ray work or external assets.
use super::V;
fn unit(v: V) -> V {
    let d = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    v.map(|x| x / d)
}
fn cross(a: V, b: V) -> V {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn direction(n: V, s: V) -> V {
    let u = unit([n[1], -n[0], 0.]);
    let v = cross(n, u);
    std::array::from_fn(|i| u[i] * s[0] + v[i] * s[2] + n[i] * s[1])
}
fn trace(g: &[f32], w: usize, i: usize, d: V) -> Option<usize> {
    let x = (i % w) as f32;
    let z = (i / w) as f32;
    // Grid spacing is 20 m. Increasing strides approximate distant visibility.
    for step in [
        1., 2., 3., 4., 5., 7., 10., 14., 19., 25., 33., 44., 58., 76.,
    ] {
        let a = (x + step * d[0]).round() as i32;
        let b = (z + step * d[2]).round() as i32;
        if a < 0 || b < 0 || a >= w as i32 || b >= (g.len() / w) as i32 {
            return None;
        }
        let k = b as usize * w + a as usize;
        if g[k] > g[i] + 3. + step * d[1] * 20. {
            return Some(k);
        }
    }
    None
}
pub(super) fn bake(g: &[f32], w: usize, rays: u8) -> Vec<u8> {
    if rays == 0 {
        return Vec::new();
    }
    let normals: Vec<_> = (0..g.len())
        .map(|i| {
            if i < w || i >= g.len() - w || i % w == 0 || i % w == w - 1 {
                return [0., 1., 0.];
            }
            unit([g[i - 1] - g[i + 1], 40., g[i - w] - g[i + w]])
        })
        .collect();
    let dirs: Vec<_> = (0..rays)
        .map(|k| {
            let t = (k as f32 + 0.5) / rays as f32;
            let (s, c) = (k as f32 * 2.399963).sin_cos();
            [c * t.sqrt(), (1. - t).sqrt(), s * t.sqrt()]
        })
        .collect();
    let mut raw = vec![1f32; g.len()];
    for (i, &n) in normals.iter().enumerate() {
        if g[i] <= 0. {
            continue;
        }
        let mut flux = 0.;
        for (j, &s) in dirs.iter().enumerate() {
            let ray = direction(n, s);
            if let Some(k) = trace(g, w, i, ray) {
                let bounce = direction(normals[k], dirs[(j * 5 + i) % dirs.len()]);
                if bounce[1] > 0. && trace(g, w, k, bounce).is_none() {
                    flux += 0.26;
                }
            } else if ray[1] > 0. {
                flux += 1.;
            }
        }
        raw[i] = flux / rays as f32;
    }
    (0..g.len())
        .map(|i| {
            let mut f = raw[i];
            if i > w && i < g.len() - w && i % w != 0 && i % w != w - 1 {
                f = 0.5 * f + 0.125 * (raw[i - 1] + raw[i + 1] + raw[i - w] + raw[i + w]);
            }
            (f * 255.).round() as u8
        })
        .collect()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cliffs_block_sky() {
        let mut g = vec![1.; 81];
        assert!(bake(&g, 9, 0).is_empty());
        assert!(bake(&g, 9, 12).iter().all(|&s| s == 255));
        for i in 0..9 {
            g[i * 9 + 2] = 180.;
            g[i * 9 + 6] = 180.;
        }
        assert!(bake(&g, 9, 12)[40] < 220);
    }
}
