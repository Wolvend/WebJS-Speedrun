use super::*;
pub const HELP: &str = "timeline {fps?,frames?,tracks?:{ID:{keys:[[frame,[x,y,z]],...],ease?:linear|smooth|hold} or null to delete}}. IDs @eye and @aim absolute camera, object IDs world offsets. Frames 0..frames-1. key {id,frame,value:[x,y,z]} upserts one key. inspect track=* lists, track=ID reads, add cut=true for Cut 0.8 evidence, frame=N samples. Pin revision.";
pub fn validate(p: &Project) -> Result<()> {
    p.timeline
        .validate(|id| p.objects.get(id).is_some_and(|o| o.heights.is_empty()))
}
pub fn key(p: &mut Project, id: String, frame: u32, value: V) -> Result<()> {
    let t = p
        .timeline
        .tracks
        .entry(id)
        .or_insert_with(|| speedrun_timeline::Track {
            keys: vec![],
            ease: Default::default(),
        });
    match t.keys.binary_search_by_key(&frame, |x| x.0) {
        Ok(i) => t.keys[i].1 = value,
        Err(i) => t.keys.insert(i, (frame, value)),
    }
    Ok(())
}
pub fn inspect(p: &Project, track: Option<&str>, frame: Option<u32>, cut: bool) -> Result<Value> {
    let t = &p.timeline;
    let mut out = json!({"revision":p.revision,"fps":t.fps,"frames":t.frames});
    if cut {
        let id = track.ok_or("Choose one track")?;
        if frame.is_some() {
            return Err("Cut returns exact keys, omit frame".into());
        }
        let object=p.objects.get(id).map(|o|json!({"id":id,"prefab":o.prefab,"position":o.position,"yaw":o.yaw,"scale":o.scale}));
        out["evidence"] = json!(t.evidence(p.revision, id, object)?);
    } else if let Some(f) = frame {
        let poses = t.sample(f)?;
        out["frame"] = json!(f);
        out["pose"] = match track {
            None | Some("*") => json!(poses),
            Some(id) => json!(poses.get(id).ok_or("Unknown track")?),
        };
    } else if let Some(id) = track {
        out["track"] = json!(id);
        out["data"] = if id == "*" {
            json!(t.tracks.keys().collect::<Vec<_>>())
        } else {
            json!(t.tracks.get(id).ok_or("Unknown track")?)
        };
    }
    Ok(out)
}
#[test]
fn atomic_motion() {
    let path = std::env::temp_dir().join(format!(
        "motion-{}-{}.json",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let mut s = State::open(path.clone(), true).unwrap();
    let edit = |rev: u64, ops: Value| {
        serde_json::from_value(json!({"base_revision":rev,"ops":ops})).unwrap()
    };
    s.edit(edit(0,json!([{"op":"add","object":{"id":"a","prefab":"bridge-span","position":[1,0,0]}},{"op":"timeline","tracks":{"a":{"keys":[[0,[0,0,0]],[20,[2,0,0]]],"ease":"smooth"}}}]))).unwrap();
    assert_eq!(
        inspect(&s.project, Some("a"), Some(10), false).unwrap()["pose"][0],
        1.
    );
    assert_eq!(
        inspect(&s.project, Some("a"), None, true).unwrap()["evidence"]
            .as_array()
            .unwrap()
            .len(),
        3
    );
    for op in [
        json!({"op":"timeline","frames":20}),
        json!({"op":"timeline","tracks":{"a":{"keys":[[1,[0,0,0]],[1,[1,0,0]]]}}}),
        json!({"op":"key","id":"gone","frame":1,"value":[1,2,3]}),
    ] {
        assert!(s.edit(edit(1, json!([op]))).is_err());
    }
    s.edit(edit(
        1,
        json!([{"op":"key","id":"a","frame":10,"value":[4,0,0]}]),
    ))
    .unwrap();
    assert_eq!(
        State::open(path.clone(), true)
            .unwrap()
            .project
            .timeline
            .sample(10)
            .unwrap()["a"][0],
        4.
    );
    s.history(AtRevision { base_revision: 2 }, -1).unwrap();
    assert_eq!(s.project.timeline.sample(10).unwrap()["a"][0], 1.);
    fs::remove_file(path).unwrap();
}
