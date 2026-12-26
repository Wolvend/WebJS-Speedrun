//! Deterministic frame evaluation and revision-scoped Cut evidence. No host I/O.
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
pub type Point = [f32; 3];
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Ease {
    #[default]
    Linear,
    Smooth,
    Hold,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Track {
    pub keys: Vec<(u32, Point)>,
    #[serde(default)]
    pub ease: Ease,
}
impl Track {
    pub fn sample(&self, f: u32) -> Option<Point> {
        let i = self.keys.partition_point(|k| k.0 <= f);
        let &(a, x) = self.keys.get(i.saturating_sub(1))?;
        if i == 0 || i == self.keys.len() {
            return Some(x);
        }
        let (b, y) = self.keys[i];
        let t = (f - a) as f64 / (b - a) as f64;
        let u = match self.ease {
            Ease::Linear => t,
            Ease::Smooth => t * t * (3. - 2. * t),
            Ease::Hold => 0.,
        };
        Some(std::array::from_fn(|j| {
            (f64::from(x[j]) + (f64::from(y[j]) - f64::from(x[j])) * u) as f32
        }))
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Timeline {
    pub fps: u8,
    pub frames: u32,
    pub tracks: BTreeMap<String, Track>,
}
impl Default for Timeline {
    fn default() -> Self {
        Self {
            fps: 24,
            frames: 120,
            tracks: BTreeMap::new(),
        }
    }
}
impl Timeline {
    pub fn validate(&self, target: impl Fn(&str) -> bool) -> Result<(), String> {
        if !(1..=120).contains(&self.fps)
            || !(1..=108000).contains(&self.frames)
            || self.tracks.len() > 128
        {
            return Err("Timeline limits: 1..120 fps, 1..108000 frames, 128 tracks".into());
        }
        let mut total = 0;
        for (id, t) in &self.tracks {
            total += t.keys.len();
            if total > 4096
                || t.keys.is_empty()
                || t.keys.len() > 256
                || (!matches!(id.as_str(), "@eye" | "@aim") && !target(id))
                || t.keys.windows(2).any(|k| k[0].0 >= k[1].0)
                || t.keys.iter().any(|(f, p)| {
                    *f >= self.frames || p.iter().any(|v| !(-100000.0..=100000.0).contains(v))
                })
            {
                return Err(format!(
                    "Invalid track {id}: check target, ordered frame range, coordinates and key budget"
                ));
            }
        }
        Ok(())
    }
    pub fn sample(&self, f: u32) -> Result<BTreeMap<&str, Point>, String> {
        if f >= self.frames {
            return Err("Frame outside timeline".into());
        }
        self.tracks
            .iter()
            .map(|(id, t)| Ok((id.as_str(), t.sample(f).ok_or("Empty track")?)))
            .collect()
    }
}
#[derive(Serialize, Debug, Clone, PartialEq, Eq)]
pub struct Reference {
    pub id: String,
    pub revision: u64,
}
#[derive(Serialize, Debug, Clone, PartialEq, Eq)]
pub struct Evidence {
    pub key: Reference,
    pub source: String,
    pub text: String,
    pub dependencies: Vec<Reference>,
}
impl Timeline {
    /// Produce one dependency closure in Cut 0.8 candidate format. Scope to one project.
    pub fn evidence(
        &self,
        revision: u64,
        id: &str,
        object: Option<serde_json::Value>,
    ) -> Result<Vec<Evidence>, String> {
        let track = self.tracks.get(id).ok_or("Unknown track")?;
        let key = |id: String| Reference { id, revision };
        let record = |id: String, text: String, dependencies| Evidence {
            key: key(id),
            source: "speedrun".into(),
            text,
            dependencies,
        };
        let mut deps = vec![record(
            "clock".into(),
            format!("[{},{}]", self.fps, self.frames),
            vec![],
        )];
        if !matches!(id, "@eye" | "@aim") {
            deps.push(record(
                format!("object:{id}"),
                object.ok_or("Missing object")?.to_string(),
                vec![],
            ));
        }
        let root = record(
            format!("track:{id}"),
            serde_json::to_string(track).map_err(|e| e.to_string())?,
            deps.iter().map(|e| e.key.clone()).collect(),
        );
        deps.insert(0, root);
        Ok(deps)
    }
}
