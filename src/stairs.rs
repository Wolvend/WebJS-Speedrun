//! Right-hand stair core. Two flights of nine risers per 3.2 m story.
//! Local -X faces the existing building, +Z is the front landing.
use super::*;

pub fn models() -> Vec<Prefab> {
    ["base", "flight", "landing"]
        .into_iter()
        .map(|name| {
            let mut parts = vec![];
            let mut panel = |p: V, s: V, color: &str| {
                parts.push(Part {
                    shape: "box".into(),
                    p,
                    s,
                    r: [0.; 3],
                    color: color.into(),
                })
            };
            let tread = "#b8b5ab";
            let steel = "#374247";
            let accent = "#bc6a39";
            let top = name == "landing";
            let height = if top { 1.22 } else { 3.2 };
            // Continuous 1.15m side passage from the door to the front landing.
            if name == "base" {
                panel([0., 0.09, 0.], [4., 0.18, 4.], tread);
            } else {
                panel([-1.425, 0.09, 0.], [1.15, 0.18, 4.], tread);
                panel([0.575, 0.09, 1.5], [2.85, 0.18, 1.], tread);
            }
            panel([1.94, height / 2., 0.], [0.12, height, 4.], steel);
            panel([0., height / 2., -1.94], [3.88, height, 0.12], steel);
            panel([0., 0.67, 1.94], [3.88, 0.98, 0.12], steel);
            panel([0., 1.175, 1.94], [3.88, 0.09, 0.12], accent);
            for z in [-1.275, 1.275] {
                panel([-1.94, height / 2., z], [0.12, height, 1.45], steel);
            }
            if !top {
                panel([-1.94, 2.87, 0.], [0.12, 0.66, 1.1], steel);
                panel([0.52, 1.69, -1.45], [2.74, 0.18, 0.90], tread);
                for j in 0..9 {
                    let n = j as f32;
                    let rise = 3.2 / 18.;
                    let step = 2. / 9.;
                    let z = 1. - step * (n + 0.5);
                    for (x, y, depth) in [(-0.205, (n + 1.) * rise, z), (1.2, (n + 10.) * rise, -z)]
                    {
                        panel([x, 0.18 + y - rise / 2., depth], [1.29, rise, step], tread);
                    }
                }
                panel([0.5, 1.6, 0.], [0.11, 3.2, 2.], steel);
                for x in [-1.86, 1.86] {
                    panel([x, 2.2, 1.92], [0.16, 2., 0.16], steel);
                }
            } else {
                panel([-0.83, 0.66, -0.37], [0.08, 0.96, 2.72], steel);
                panel([-0.16, 0.66, 0.96], [1.26, 0.96, 0.08], steel);
            }
            if top {
                panel([0., 3.14, 0.], [4., 0.12, 4.], tread);
                panel([1.94, 2.15, 0.], [0.12, 1.86, 4.], steel);
                panel([0., 2.15, -1.94], [3.88, 1.86, 0.12], steel);
                for z in [-1.275, 1.275] {
                    panel([-1.94, 2.15, z], [0.12, 1.86, 1.45], steel);
                }
                panel([-1.94, 2.79, 0.], [0.12, 0.58, 1.1], steel);
            }
            // Guard the entrance to a dedicated stair corridor.
            if !top {
                for (x, run, start) in [(-0.79, -1., 0.), (1.8, 1., 1.6)] {
                    for t in [0., 0.5, 1.] {
                        panel(
                            [x, 0.74 + start + t * 1.6, run * (2. * t - 1.)],
                            [0.045, 1.0, 0.045],
                            steel,
                        );
                    }
                }
                for (x, direction, start) in [(-0.79, 1., 0.), (1.8, -1., 1.6)] {
                    parts.push(Part {
                        shape: "box".into(),
                        p: [x, 2.01 + start, 0.],
                        s: [0.065, 0.065, 2.56],
                        color: accent.into(),
                        r: [direction * 38.66, 0., 0.],
                    });
                }
            }
            // Preserve the enclosure bounds for circulation probes.
            for part in &mut parts {
                if part.p[0] == 1.94 || part.p[2] == -1.94 {
                    part.shape = "pane".into();
                    part.color = "#749baa".into();
                }
            }
            for (p, s) in [
                ([1.94, 0.12, 0.], [0.16, 0.24, 4.]),
                ([0., 0.12, -1.94], [3.88, 0.24, 0.16]),
                ([1.94, 1.6, -1.94], [0.15, 3.2, 0.15]),
                ([1.94, 1.6, 0.], [0.08, 3.2, 0.16]),
                ([0., 1.6, -1.94], [0.12, 3.2, 0.16]),
            ] {
                parts.push(Part {
                    shape: "box".into(),
                    p,
                    s,
                    r: [0.; 3],
                    color: steel.into(),
                });
            }
            Prefab {
                id: format!("core-{name}"),
                name: format!("Stair core {name}"),
                category: "Structure".into(),
                parts,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stairs_align_with_each_occupied_level() {
        let mut p = Project::empty();
        let build = |plan: &str, room: &str| {
            serde_json::from_value::<blocks::Build>(
                json!({"id":"b","plan":plan,"stairs":true,"yaw":90,"room":room}),
            )
            .unwrap()
        };
        assert!(blocks::build(&mut p, build("EE/RR", "auto")).is_err());
        assert!(blocks::build(&mut p, build("EE/WW", "exterior")).is_err());
        blocks::build(&mut p, build("EE/WW/BB/RR", "auto")).unwrap();
        assert_eq!(p.objects.len(), 11);
        for i in 0..3 {
            let o = &p.objects[&format!("b-stair-{i}")];
            assert!((o.position[2] + 8.).abs() < 0.001);
            assert_eq!(o.position[1], i as f32 * 3.2);
            if i < 2 {
                let tops: Vec<_> = builder::parts(o)
                    .unwrap()
                    .iter()
                    .filter(|p| p.s[0] == 1.29)
                    .map(|p| p.p[1] + p.s[1] / 2.)
                    .collect();
                assert_eq!(tops.len(), 18);
                assert!((tops[17] - 3.38).abs() < 0.001);
            }
        }
        let batches = compile(&p.objects, None).unwrap();
        assert!(batches.keys().any(|k| k.ends_with("/decor")));
        assert_eq!(
            validate_objects(&p.objects).unwrap(),
            batches.values().map(|b| b.instances.len()).sum::<usize>()
        );
    }
}
