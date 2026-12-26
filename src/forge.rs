//! Compact, deterministic modeling language shared by the editor and virtual MCP.
use super::*;
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Recipe {
    id: String,
    text: String,
    #[serde(default)]
    position: V,
    #[serde(default)]
    yaw: f32,
    #[serde(default)]
    replace: bool,
    scale: Option<f32>,
}
fn number(s: &str) -> Result<f32> {
    s.parse::<f32>()
        .ok()
        .filter(|v| v.is_finite())
        .ok_or_else(|| format!("Expected a finite number, got {s}"))
}
fn vec3(t: &[&str]) -> Result<V> {
    Ok([number(t[0])?, number(t[1])?, number(t[2])?])
}
fn finish(s: &str) -> Result<String> {
    let color = match s {
        "wood" => "#885038",
        "stone" => "#b5a68e",
        "iron" => "#39424b",
        "brass" => "#cc9553",
        "glass" => "#74b7c9",
        "alert" => "#ee5339",
        "ice" => "#a0f4ee",
        "cloth" => "#864538",
        _ => s,
    };
    if !valid_color(color) {
        return Err(format!("Unknown finish {s}"));
    }
    Ok(color.into())
}
fn span(a: V, b: V, t: f32) -> (V, V, V) {
    let [x, y, z]: V = std::array::from_fn(|i| b[i] - a[i]);
    (
        std::array::from_fn(|i| (a[i] + b[i]) * 0.5),
        [t, x.hypot(y).hypot(z), t],
        [
            z.atan2(y).to_degrees(),
            0.,
            (-x).atan2(y.hypot(z)).to_degrees(),
        ],
    )
}
const SHRINE:&str="cylinder 0 .12 0 4 .24 4 stone; cylinder 0 .34 0 3.5 .2 3.5 stone; ring 10 columns 0 1.88 0 .24 2.88 .24 1.48 stone; ring 10 drum 0 .55 0 .39 .22 .39 1.48 stone; ring 10 drum 0 3.2 0 .42 .24 .42 1.48 stone; cylinder 0 3.46 0 3.7 .28 3.7 stone; cone 0 4.03 0 4 .86 4 #915039; cylinder 0 .98 0 1 1.08 1 brass; sphere 0 1.82 0 .65 .65 .65 brass";
const GATE:&str="pair box 1.9 1.85 0 1.35 3.7 1.5 stone; pair cylinder 1.94 2 0 1.8 4 1.8 stone; pair cone 1.94 4.95 0 2.2 1.9 2.2 #534142; box 0 3.35 0 2.8 .7 1.2 stone; row 6 box -1 2.65 0 .11 .7 .11 .4 0 0 iron; row 3 box 0 2.44 .06 2.4 .08 .08 0 .22 0 wood; pair box 1.94 2.42 .9 .17 .78 .05 #25212a; pair box 1.94 1.57 .92 .55 .7 .05 cloth; pair box 1.94 1.57 .952 .09 .7 .02 brass; row 4 box -1.05 3.9 0 .39 .4 1.2 .7 0 0 stone";
const POD:&str="cylinder 0 .2 0 2.2 .4 2.2 iron; cylinder 0 .48 0 1.92 .16 1.92 alert; cylinder 0 1.75 0 1.62 2.4 1.62 #25333b; ring 12 panels 0 1.76 0 .38 2.4 .06 .84 glass; ring 6 posts 0 1.76 0 .11 2.4 .11 .91 iron; ring 6 box 0 1.8 0 .04 1.9 .03 .973 alert; cylinder 0 3.08 0 2.15 .26 2.15 iron; cylinder 0 3.28 0 1.9 .14 1.9 alert; ring 12 box 0 3.5 0 .22 .3 .38 .71 iron; pipe -.48 3.35 0 -.48 4 0 .48 4 0 .48 3.35 0 .13 iron; box 0 1.32 1 .66 .53 .28 iron; box 0 1.34 1.15 .55 .35 .035 #1a222b; row 4 box -.19 1.34 1.18 .06 .09 .025 .125 0 0 alert";
const SHELTER:&str="box 0 .09 0 4.6 .18 1.9 stone; pair posts 2 1.5 -.7 .14 2.8 .14 iron; box 0 2.93 0 4.8 .18 2.2 iron; box 0 2.82 .7 4 .05 .12 ice; pane 0 1.48 -.72 3.85 2.55 .05 glass; pair pane 2 1.48 0 .05 2.56 1.32 glass; row 5 box 0 .67 -.46 3 .08 .1 0 0 .12 wood; pair box 1.24 .405 -.22 .11 .45 .48 iron; row 3 box 0 .89 -.56 3 .11 .075 0 .14 0 wood; box 1.67 1.9 -.65 .48 1.23 .08 iron; box 1.67 1.9 -.6 .4 1.1 .03 ice";
fn shortcut(s: &str) -> Option<&'static str> {
    let s = s.trim().to_ascii_lowercase();
    Some(match s.as_str() {
        "ancient temple" | "ancient shrine" | "rotunda" => SHRINE,
        "medieval gate" | "castle gate" | "medieval gatehouse" => GATE,
        "creepy sci-fi pod" | "sci fi pod" | "containment pod" => POD,
        "modern bus stop" | "bus shelter" => SHELTER,
        _ => return None,
    })
}
impl Recipe {
    fn compile(&self) -> Result<builder::Definition> {
        if !valid_id(&self.id)
            || self.id.len() > 54
            || self.text.len() > 8192
            || !range(self.yaw, -360., 360.)
            || !self.position.iter().all(|&v| range(v, -32768., 32768.))
        {
            return Err("Use a short id, valid pose and up to 8192 bytes".into());
        }
        let mut nodes = Vec::new();
        let scale = self.scale.unwrap_or(1.);
        if !range(scale, 0.1, 20.) {
            return Err("Use scale 0.1..20".into());
        }
        for (row, line) in shortcut(&self.text)
            .unwrap_or(&self.text)
            .split([';', '\n'])
            .enumerate()
        {
            let line = line.to_ascii_lowercase();
            let t: Vec<_> = line
                .split(|c: char| c.is_whitespace() || c == ',')
                .filter(|s| {
                    !matches!(
                        *s,
                        "" | "at"
                            | "size"
                            | "from"
                            | "to"
                            | "by"
                            | "radius"
                            | "step"
                            | "around"
                            | "thick"
                            | "in"
                            | "yaw"
                    )
                })
                .collect();
            if t.is_empty() {
                continue;
            }
            let fail = || {
                format!(
                    "Check phrase {}. Try ring 8 posts at 0 1 0 size 0.1 2 0.1 radius 2 wood",
                    row + 1
                )
            };
            let mut emit = |i, shape: &str, pos: V, size: V, rotation, c: &str| -> Result<()> {
                if nodes.len() >= 128 {
                    return Err("Recipe exceeds 128 parts".into());
                }
                nodes.push(builder::Node::free(
                    format!("g{row}-{i}"),
                    shape.into(),
                    size.map(|n| n * scale),
                    pos.map(|n| n * scale),
                    rotation,
                    finish(c)?,
                    0,
                ));
                Ok(())
            };
            if matches!(t[0], "beam" | "pipe" | "rail") {
                if t.len() < 9 || (t.len() - 3) % 3 != 0 {
                    return Err(fail());
                }
                let mut points = t[1..t.len() - 2].chunks_exact(3).map(vec3);
                let mut a = points.next().unwrap()?;
                for (i, b) in points.enumerate() {
                    let b = b?;
                    let (p, s, r) = span(a, b, number(t[t.len() - 2])?);
                    emit(
                        i,
                        if t[0] == "pipe" { "cylinder" } else { "box" },
                        p,
                        s,
                        r,
                        t[t.len() - 1],
                    )?;
                    a = b
                }
                continue;
            }
            let (mode, count, k) = match t[0] {
                "ring" | "row" if t.len() > 2 => {
                    (t[0], t[1].parse::<usize>().map_err(|_| fail())?, 2)
                }
                "pair" | "mirror" => ("pair", 2, 1),
                _ => ("one", 1, 0),
            };
            let extra = match mode {
                "row" => 3,
                "ring" => 1,
                _ => 0,
            };
            if !(1..=128).contains(&count) || !(k + 8 + extra..=k + 9 + extra).contains(&t.len()) {
                return Err(fail());
            }
            let shape = match t[k] {
                "post" | "posts" | "column" | "columns" | "drum" => "cylinder",
                "block" | "blocks" | "slab" | "slats" | "panel" | "panels" => "box",
                "orb" | "orbs" => "sphere",
                "glass" => "pane",
                v => v,
            };
            let center = vec3(&t[k + 1..])?;
            let size = vec3(&t[k + 4..])?;
            let yaw = if t.len() == k + 9 + extra {
                number(t[k + 8 + extra])?
            } else {
                0.
            };
            for i in 0..count {
                let mut p = center;
                let mut a = yaw;
                match mode {
                    "row" => {
                        let step = vec3(&t[k + 7..])?;
                        if count > 1 && step == [0.; 3] {
                            return Err(fail());
                        }
                        p = std::array::from_fn(|j| center[j] + i as f32 * step[j])
                    }
                    "ring" => {
                        let radius = number(t[k + 7])?;
                        if radius <= 0. {
                            return Err(fail());
                        }
                        let angle = i as f32 * 360. / count as f32;
                        let v = rotate_y([0., 0., radius], angle);
                        p[0] += v[0];
                        p[2] += v[2];
                        a += angle
                    }
                    "pair" => {
                        if center[0] == 0. {
                            return Err(fail());
                        }
                        if i == 1 {
                            p[0] = -p[0];
                            a = -a
                        }
                    }
                    _ => {}
                }
                emit(i, shape, p, size, [0., a % 360., 0.], t[k + 7 + extra])?
            }
        }
        Ok(builder::Definition { version: 1, nodes })
    }
    pub fn preview(&mut self, p: &Project) -> Result<Value> {
        if self.replace {
            let o = p
                .objects
                .get(&self.id)
                .filter(|o| o.prefab == format!("forge-{}", self.id))
                .ok_or("Missing forge target")?;
            let parts = builder::resolve(&self.compile()?, &o.overrides, o.level.unwrap_or(4))?;
            let mut obj = o.clone();
            obj.resolved = Some(std::sync::Arc::new(parts));
            let (lo, hi) = bounds(&obj)?;
            return Ok(
                json!({"bounds":[lo,hi],"parts":builder::parts(&obj)?.len(),"linked":p.objects.values().filter(|v|v.prefab==o.prefab).count()}),
            );
        }
        self.inspect()
    }
    pub fn inspect(&self) -> Result<Value> {
        let def = self.compile()?;
        let mut obj = Object::new(&self.id, &self.id, self.position);
        obj.yaw = self.yaw;
        obj.resolved = Some(std::sync::Arc::new(builder::resolve(
            &def,
            &Default::default(),
            4,
        )?));
        let (lo, hi) = bounds(&obj)?;
        Ok(
            json!({"bounds":[lo,hi],"parts":def.nodes.len(),"first":def.nodes.first().map(|n|n.name()),"last":def.nodes.last().map(|n|n.name())}),
        )
    }
    pub fn build(self, p: &mut Project) -> Result<()> {
        let key = format!("forge-{}", self.id);
        let def = self.compile()?;
        if self.replace {
            if p.objects.get(&self.id).is_none_or(|o| o.prefab != key)
                || !p.models.contains_key(&key)
            {
                return Err("Replace only a matching forged model".into());
            }
            return builder::define(p, key, def);
        }
        if p.models.contains_key(&key) {
            return Err("Choose a new forge ID".into());
        }
        builder::define(p, key.clone(), def)?;
        let mut o = Object::new(&self.id, &key, self.position);
        o.yaw = self.yaw;
        insert(&mut p.objects, o)
    }
}
#[test]
fn forge_limits() {
    let recipe =
        |s: &str| serde_json::from_value::<Recipe>(json!({"id":"sample","text":s})).unwrap();
    for name in [
        "ancient shrine",
        "medieval gate",
        "modern bus stop",
        "creepy sci-fi pod",
    ] {
        recipe(name).inspect().unwrap();
    }
    let r=recipe("ring 8 columns at 0 1 0 size .1 2 .1 radius 2 stone; mirror box 1 2 0 1 1 1 iron; pipe from 0 0 0 to 1 1 1 to 1 2 1 .1 brass");
    assert_eq!(r.inspect().unwrap()["parts"], 12);
    let mut p = Project::empty();
    r.build(&mut p).unwrap();
    builder::hydrate(&mut p).unwrap();
    for s in [
        "",
        "pipe 0 0 0 0 0 0 .2 wood",
        "row 129 box 0 1 0 1 2 1 2 0 0 ice",
        "ring 4",
        "box 0 0 0 1 2 3 shell",
    ] {
        assert!(recipe(s).inspect().is_err())
    }
}

pub(super) fn compile_text(text: String) -> Result<builder::Definition> {
    Recipe {
        id: "kit".into(),
        text,
        position: [0.; 3],
        yaw: 0.,
        replace: false,
        scale: None,
    }
    .compile()
}
