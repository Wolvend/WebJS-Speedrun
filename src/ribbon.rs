//! Reuse two planted facade variants and a roof across a twisting pair of towers.
use super::*;
pub fn build(
    p: &mut Project,
    id: &str,
    origin: V,
    yaw: f32,
    density: f32,
    seed: u32,
) -> Result<()> {
    let trim = ["#bd8050", "#a66539", "#d3b775", "#896048"][seed as usize % 4];
    let ivory = "#e7ddc8";
    let levels = 2 + (density * 14.).round() as usize;
    let twist = if seed & 4 == 0 { 1. } else { -1. } * (4. + ((seed >> 4) % 7) as f32);
    for variant in 0..3 {
        let key = format!("{id}-r{variant}");
        if p.models.contains_key(&key) {
            return Err("Choose a new building ID".into());
        }
        let mut nodes = vec![];
        let mut part = |shape: &str, pos: V, size: V, rot: f32, color: &str| {
            nodes.push(builder::Node::free(
                format!("p{}", nodes.len()),
                shape.into(),
                size,
                pos,
                [0., rot, 0.],
                color.into(),
                0,
            ))
        };
        part("cylinder", [0., 0.09, 0.], [16., 0.18, 10.8], 0., "#403f36");
        part("cylinder", [0., 0.32, 0.], [16.2, 0.34, 11.], 0., ivory);
        let roof = variant == 2;
        if roof {
            part("cylinder", [0., 0.52, 0.], [14.9, 0.13, 9.8], 0., "#72834c");
            part("cylinder", [0., 1.34, 0.], [6., 1.7, 4.8], 0., "#354850");
            part("cylinder", [0., 2.23, 0.], [7., 0.18, 5.6], 0., ivory);
        } else {
            part("cylinder", [0., 1.82, 0.], [12.4, 2.7, 7.4], 0., "#243f48");
        }
        for i in 0..12 {
            let angle = |k: f32| k * std::f32::consts::TAU / 12.;
            let (x, z) = angle(i as f32).sin_cos();
            let (u, v) = angle(i as f32 + 1.).sin_cos();
            let edge = |a: f32, b: f32| {
                let dx = (u - x) * a;
                let dz = (v - z) * b;
                (dx.hypot(dz), (-dz).atan2(dx).to_degrees())
            };
            let (len, rot) = edge(8., 5.4);
            let cx = 4. * (x + u);
            let cz = 2.7 * (z + v);
            part(
                "box",
                [cx, 1.26, cz],
                [len + 0.045, 0.08, 0.085],
                rot,
                "#383732",
            );
            part(
                "box",
                [x * 8., 0.88, z * 5.4],
                [0.07, 0.8, 0.07],
                rot,
                "#494843",
            );
            if !roof {
                let (w, r) = edge(6.24, 3.74);
                let panel = (i + variant * 3 + seed as usize) % 5;
                part(
                    "box",
                    [(x + u) * 3.12, 1.83, (z + v) * 1.87],
                    [w, 2.55, 0.052],
                    r,
                    ["#966442", "#4d727b", "#334e57", "#719094", "#344e59"][panel],
                );
                for j in 0..3 {
                    let t = j as f32 / 3.;
                    part(
                        "box",
                        [(x + (u - x) * t) * 6.3, 1.83, (z + (v - z) * t) * 3.82],
                        [0.095, 2.68, 0.19],
                        r,
                        if panel == 0 { trim } else { "#202e32" },
                    );
                }
            }
            if (i + variant * 2) % 4 == 0 {
                part(
                    "box",
                    [cx * 0.91, 0.75, cz * 0.91],
                    [len * 0.8, 0.52, 0.72],
                    rot,
                    trim,
                );
                for k in 0..5 {
                    let t = 0.18 + k as f32 * 0.16;
                    let h = 0.62 + ((k * 17 + i * 3 + variant) % 7) as f32 * 0.14;
                    part(
                        "sphere",
                        [
                            (x + (u - x) * t) * 7.36,
                            1. + h * 0.23,
                            (z + (v - z) * t) * 4.95,
                        ],
                        [0.86, h, 0.78],
                        rot,
                        ["#344f35", "#648146", "#4b6937"][k % 3],
                    );
                }
            }
        }
        builder::define(p, key, builder::Definition { version: 1, nodes })?;
    }
    for tower in 0..if density >= 0.45 { 2 } else { 1 } {
        let count = if tower == 0 { levels } else { levels * 3 / 5 };
        for y in 0..=count {
            let v = if y == count { 2 } else { y % 2 };
            let d = rotate_y(
                [17. * tower as f32, y as f32 * 3.14, 4. * tower as f32],
                yaw,
            );
            let mut o = Object::new(
                &format!("{id}-{tower}-{y}"),
                &format!("{id}-r{v}"),
                std::array::from_fn(|i| origin[i] + d[i]),
            );
            o.yaw = yaw + twist * y as f32 * if tower == 0 { 1. } else { -1. };
            insert(&mut p.objects, o)?;
        }
    }
    Ok(())
}
