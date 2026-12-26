use super::V;
pub(super) fn tabletop(seed: u32, density: f32, add: &mut impl FnMut(&str, V, V, &str)) {
    if density == 0. {
        return;
    }
    let paper = "#e6d8b8";
    let dark = "#384447";
    match seed % 3 {
        0 => {
            add("cylinder", [-0.07, 0.009, 0.], [0.24, 0.018, 0.24], paper);
            for i in 0..2 {
                add(
                    "box",
                    [-0.07, 0.031 + i as f32 * 0.026, 0.],
                    [0.12, 0.026, 0.115],
                    ["#ad6639", "#d29a53"][i],
                )
            }
        }
        1 => {
            for s in [-1., 1.] {
                let x = -0.06 + s * 0.085;
                add("box", [x, 0.005, 0.], [0.17, 0.01, 0.22], "#794936");
                add("box", [x, 0.021, 0.], [0.16, 0.022, 0.21], paper);
            }
        }
        _ => {
            add("box", [-0.065, 0.008, 0.], [0.32, 0.016, 0.212], dark);
            add(
                "box",
                [-0.065, 0.018, 0.014],
                [0.29, 0.004, 0.11],
                "#838785",
            );
            add("box", [-0.065, 0.118, 0.098], [0.32, 0.204, 0.016], dark);
            add(
                "box",
                [-0.065, 0.118, 0.088],
                [0.30, 0.18, 0.004],
                "#849fac",
            );
        }
    }
    if density >= 0.4 {
        add(
            "cylinder",
            [0.184, 0.054, 0.106],
            [0.09, 0.108, 0.09],
            "#467978",
        );
        add(
            "cylinder",
            [0.184, 0.109, 0.106],
            [0.078, 0.002, 0.078],
            "#452e23",
        );
        add(
            "box",
            [0.238, 0.055, 0.106],
            [0.022, 0.06, 0.018],
            "#467978",
        );
    }
    if density >= 0.75 {
        add("box", [0.173, 0.006, -0.11], [0.082, 0.012, 0.155], dark);
        add(
            "box",
            [0.173, 0.013, -0.11],
            [0.074, 0.002, 0.137],
            "#617886",
        );
    }
}
#[test]
fn stays_on_table() {
    for seed in 0..3 {
        let mut prev = 0;
        for d in [0., 0.2, 0.5, 1.] {
            let mut n = 0;
            tabletop(seed, d, &mut |_, p, s, _| {
                n += 1;
                assert!(
                    p[1] >= s[1] / 2.
                        && (p[0].abs() + s[0] / 2.).hypot(p[2].abs() + s[2] / 2.) < 0.43
                )
            });
            assert!(n <= 9 && if d == 0. { n == 0 } else { n > prev });
            prev = n;
        }
    }
}
