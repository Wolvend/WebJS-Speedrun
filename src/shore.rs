use super::*;
pub fn populate(objects: &mut Objects, r: &world::Recipe, span: f32, port: bool) -> Result<()> {
    let mut add = |name: &str, id: &str, x: f32, y: f32, z: f32, scale: f32| -> Result<()> {
        let mut o = Object::new(
            &format!("{}-{id}", r.id),
            name,
            [r.origin[0] + x, r.origin[1] + y, r.origin[2] + z],
        );
        o.scale = scale;
        insert(objects, o)
    };
    add("water-plane", "water", 0., -span * 0.0125, 0., span / 4.)?;
    if port {
        let pitch = span * 0.28;
        let scale = pitch / 30.;
        let deck = 1.12;
        add(
            "quay-apron",
            "apron",
            pitch * 0.5,
            deck - 3. * scale,
            0.,
            scale,
        )?;
        if r.detailed.unwrap_or(true) {
            for side in [-1.,1.] {
                add("finger-dock",if side<0. {"dock-n"}else{"dock-s"},0.,0.,side*span*0.232,1.)?;
            }
        }
        add("harbor-tug", "tug", -8., 0., 0., 1.)?;
        for j in 0..if span >= 84. { 2 } else { 1 } {
            add(
                "quay-crane",
                &format!("lift{j}"),
                3.5,
                deck,
                if span >= 84. {
                    (j as f32 - 0.5) * span * 0.32
                } else {
                    0.
                },
                1.,
            )?;
        }
        let rows = ((span * 0.48 / 7.).floor() as usize).min(6);
        let cols = (((span * 0.27 - 9.) / 3.).floor() as usize).min(4);
        for i in 0..cols {
            for j in 0..rows {
                let x = 10.5 + i as f32 * 3.;
                let z = (j as f32 - (rows - 1) as f32 * 0.5) * 7.;
                let f = world::hash(r.seed ^ 423, i, j);
                if f > r.density {
                    continue;
                }
                for k in 0..if f < 0.42 && r.detailed.unwrap_or(true) {
                    2
                } else {
                    1
                } {
                    add(
                        "cargo-container",
                        &format!("box{i}-{j}-{k}"),
                        x,
                        deck + k as f32 * 2.59,
                        z,
                        1.,
                    )?;
                }
            }
        }
    }
    Ok(())
}

// Local X=−15 is the deep-water edge. All supporting surfaces end at Y=3.
pub fn apron() -> Prefab {
    let mut p = Prefab {
        id: "quay-apron".into(),
        name: "Concrete freight quay".into(),
        category: "Waterfront".into(),
        parts: vec![],
    };
    let mut panel = |pos, size, c| district::panel(&mut p, pos, size, c);
    panel([0., 1.42, 0.], [30., 2.84, 60.], "#626367");
    for i in 0..5 {
        for j in 0..10 {
            panel(
                [-12. + 6. * i as f32, 2.92, -27. + 6. * j as f32],
                [5.96, 0.16, 5.96],
                ["#99988f", "#96968f", "#9c9b92"][(i * 3 + j * 7 + i * j) % 3],
            );
        }
    }
    for k in 0..12 {
        let z = k as f32 * 5. - 27.5;
        panel([-15.12, 1.62, z], [0.32, 2.58, 0.69], "#252c2d");
        panel(
            [-14.61, 3.025, z],
            [0.46, 0.05, 4.89],
            if k % 2 == 0 { "#ebb341" } else { "#343638" },
        );
        panel([-7., 3.014, z], [0.14, 0.028, 2.8], "#efe7cd");
    }
    // Steel edge angle, battered rubbing strake and mooring cleats.
    panel([-15.03,2.87,0.],[0.14,0.18,60.],"#454844");
    panel([-15.04,2.37,0.],[0.16,0.14,60.],"#775747");
    for j in 0..10 {
        let z=-27.+6.*j as f32;
        panel([-15.025,1.42,z],[0.08,2.73,0.13],"#424346");
        if j%2==1 {
            panel([-14.68,3.17,z],[0.22,0.34,0.26],"#333634");
            panel([-14.68,3.36,z],[0.29,0.08,0.62],"#bea052");
        }
    }
    for x in [-8.55, -5.45] {
        panel([x, 3.012, 0.], [0.11, 0.024, 59.5], "#e1b552");
    }
    p
}

#[test]
fn quay_freeboard_and_stack_contacts(){
 let mut objs=Objects::new();
 let r=serde_json::from_value(json!({"id":"port","layout":"port","cells":8,"spacing":15,"origin":[2,7,3],"seed":41,"density":1.})).unwrap();
 world::generate(&mut objs,r).unwrap();
 let water=bounds(&objs["port-water"]).unwrap().1[1];
 let base=objs["port-apron"].position[1]+objs["port-apron"].scale*3.;
 assert!((base-water-1.12).abs()<0.001);
 for o in objs.values().filter(|o|o.prefab=="quay-crane" || (o.prefab=="cargo-container"&&o.id.ends_with("-0"))){
 assert!((bounds(o).unwrap().0[1]-base).abs()<0.015,"{}",o.id);
 }
}
