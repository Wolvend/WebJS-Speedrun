use super::*;
fn fixture() -> Value {
    json!({"op":"define_model","id":"rig","definition":{"version":1,"nodes":[
    {"id":"base","shape":"box","size":[2,2,2],"color":"#443322"},
    {"id":"arm","parent":"base","socket":[0,1,0],"pivot":[-1,0,0],"shape":"box","size":[1,0.2,0.2],"color":"#998877","limits":[[0,0,-90],[0,0,90]]},
    {"id":"tip","parent":"arm","socket":[1,0,0],"shape":"sphere","size":[0.3,0.3,0.3],"color":"#ffaa44","detail":2}
    ]}})
}
fn edit(rev: u64, ops: Value) -> Edit {
    serde_json::from_value(json!({"base_revision":rev,"ops":ops})).unwrap()
}
#[test]
fn linked_models() {
    let path = std::env::temp_dir().join(format!(
        "builder-{}-{}.json",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let mut s = State::open(path.clone(), true).unwrap();
    s.edit(edit(0,json!([fixture(),{"op":"pattern","object":{"id":"m","prefab":"rig","position":[0,0,0]},"count":[10,10],"spacing":[5,5]}]))).unwrap();
    assert_eq!(s.project.objects.len(), 100);
    assert!(std::sync::Arc::ptr_eq(
        s.project.objects["m-0-0"].resolved.as_ref().unwrap(),
        s.project.objects["m-9-9"].resolved.as_ref().unwrap()
    ));
    let change = json!([{"op":"edit_part","model":"rig","part":"arm","patch":{"size":[2.5,0.2,0.2]}},
 {"op":"edit_part","model":"rig","part":"arm","instance":"m-0-0","patch":{"size":[0.7,0.2,0.2]}},
 {"op":"edit_part","model":"rig","part":"arm","instance":"m-5-5","patch":{"color":"#ffffff"}},
 {"op":"edit_part","model":"rig","part":"arm","instance":"m-9-9","patch":{"rotation":[0,0,90]}}]);
    assert!(s.edit(edit(0, change.clone())).is_err());
    let draft = s.prepare(edit(1, change.clone())).unwrap();
    assert_eq!(
        builder::parts(&s.project.objects["m-0-0"]).unwrap()[1].s[0],
        1.
    );
    s.edit(edit(1, change)).unwrap();
    assert_eq!(draft.objects, s.project.objects);
    let parts = |id: &str| builder::parts(&s.project.objects[id]).unwrap();
    assert_eq!(parts("m-0-0")[2].p, [0.7, 1., 0.]);
    assert_eq!(parts("m-5-5")[1].color, "#ffffff");
    assert_eq!(parts("m-5-5")[2].p, [2.5, 1., 0.]);
    assert!(parts("m-9-9")[2].p[0].abs() < 1e-5);
    assert_eq!(parts("m-9-9")[2].p[1], 3.5);
    let saved = State::open(path.clone(), true).unwrap();
    assert_eq!(
        serde_json::to_vec(&s.batches).unwrap(),
        serde_json::to_vec(&saved.batches).unwrap()
    );
    let mut missing = fixture();
    missing["definition"]["nodes"]
        .as_array_mut()
        .unwrap()
        .truncate(1);
    assert!(s.edit(edit(2, json!([missing]))).is_err());
    assert!(
        s.edit(edit(
            2,
            json!([{"op":"edit_part","model":"rig","part":"arm","patch":{"rotation":[0,0,120]}}])
        ))
        .is_err()
    );
    s.history(AtRevision { base_revision: 2 }, -1).unwrap();
    assert_eq!(
        builder::parts(&s.project.objects["m-5-5"]).unwrap()[2].p,
        [1., 1., 0.]
    );
    s.history(AtRevision { base_revision: 3 }, 1).unwrap();
    assert_eq!(s.project.objects, saved.project.objects);
    let diff=s.edit(edit(4,json!([{"op":"model_level","id":"m-0-0","level":0},{"op":"edit_part","model":"rig","part":"arm","instance":"m-0-0","reset":true}]))).unwrap();
    assert_eq!(diff["diff"]["objects"].as_object().unwrap().len(), 1);
    let local = builder::parts(&s.project.objects["m-0-0"]).unwrap();
    assert_eq!(local.len(), 2);
    assert_eq!(local[1].s[0], 2.5);
    assert_eq!(
        serde_json::to_vec(&s.batches).unwrap(),
        serde_json::to_vec(&compile(&s.project.objects, None).unwrap()).unwrap()
    );
    fs::remove_file(path).unwrap();
}
#[test]
fn pivot_axes() {
    for angle in [[30., 20., 40.], [25., 90., -20.], [10., -90., 56.]] {
        let basis = ID.map(|v| rotate_part(v, angle));
        let rebuilt = ID.map(|v| rotate_part(v, angles(basis)));
        for (a, b) in basis.iter().flatten().zip(rebuilt.iter().flatten()) {
            assert!((a - b).abs() < 1e-5);
        }
    }
}

#[test]
fn span_tracks_both_sockets() {
    let mut f = fixture();
    f["definition"]["nodes"].as_array_mut().unwrap().push(json!({
 "id":"actuator","shape":"cylinder","parent":"base","socket":[1,0,0],"to":"tip","size":[0.1,1,0.1],"color":"#aaaabb"
 }));
    for angle in [-18., 0., 60., 90.] {
        f["definition"]["nodes"][1]["rotation"] = json!([0, 0, angle]);
        let d = serde_json::from_value(f["definition"].clone()).unwrap();
        let p = resolve(&d, &Overrides::new(), 4).unwrap();
        let rod = &p[3];
        let delta = rotate_part([0., rod.s[1] * 0.5, 0.], rod.r);
        for k in 0..3 {
            assert!((rod.p[k] - delta[k] - [1., 0., 0.][k]).abs() < 1e-5);
            assert!((rod.p[k] + delta[k] - p[2].p[k]).abs() < 1e-5);
        }
    }
}

#[test]
fn repeat_group() {
    let path = std::env::temp_dir().join(format!("repeat-{}.json", std::process::id()));
    let s = State::open(path, true).unwrap();
    let mut f = fixture();
    let nodes = f["definition"]["nodes"]
        .as_array_mut()
        .unwrap()
        .split_off(1);
    let mut a = json!({"op":"add_parts","model":"rig","nodes":nodes,"count":60,"step":[0,0,1]});
    let p = s.prepare(edit(0, json!([f, a]))).unwrap();
    let d = &p.models["rig"];
    assert_eq!(d.nodes[120].parent.as_deref(), Some("arm-59"));
    let parts = resolve(d, &Overrides::new(), 4).unwrap();
    for i in 0..60 {
        for j in [1, 2] {
            let mut expected = parts[j].p;
            expected[2] += i as f32;
            assert_eq!(parts[i * 2 + j].p, expected);
        }
    }
    for count in [0, 64, 255] {
        a["count"] = json!(count);
        assert!(s.prepare(edit(0, json!([f, a]))).is_err());
    }
    assert!(s.project.models.is_empty());
}
