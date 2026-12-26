//! A small relation grammar with a typed entry point for external language models.
use super::*;
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    id: String,
    seed: u32,
    text: Option<String>,
    between: Option<[String; 3]>,
    #[serde(default)]
    origin: V,
    axis: Option<String>,
    cells: Option<usize>,
    density: Option<f32>,
    radius: Option<f32>,
    shoreline: Option<f32>,
    uplift: Option<f32>,
    #[serde(default)]
    biome: biome::Biome,
}
fn place(s: &str) -> Result<&'static str> {
    Ok(match s {
        "city" | "cities" | "metropolis" => "city",
        "megacity" | "megacities" => "megacity",
        "town" | "towns" | "village" | "villages" => "village",
        "woods" | "woodland" | "forest" | "forests" => "forest",
        "lake" | "reservoir" | "pond" => "lake",
        "mountain" | "mountains" | "ridge" => "mountain",
        _ => return Err(format!("Unknown place {s}. Use a typed between plan.")),
    })
}
fn parse(text: &str) -> Result<[String; 3]> {
    if text.len() > 512 {
        return Err("Map phrase exceeds 512 bytes".into());
    }
    let text = text.to_lowercase();
    let words: Vec<_> = text
        .split(|c: char| !c.is_alphanumeric())
        .filter(|s| {
            !matches!(
                *s,
                "" | "a"
                    | "the"
                    | "an"
                    | "make"
                    | "create"
                    | "generate"
                    | "please"
                    | "me"
                    | "in"
                    | "of"
                    | "middle"
            )
        })
        .collect();
    let (l, m, r) = match words.as_slice() {
        [m, "between", "two" | "2", l]
        | ["two" | "2", l, "with", m, "between", "them"]
        | ["two" | "2", l, "separated", "by", m]
        | ["two" | "2", l, "across", m] => (l, m, l),
        [m, "between", l, "and", r]
        | [l, "and", r, "separated", "by", m]
        | [l, "and", r, "with", m, "between", "them"] => (l, m, r),
        _ => return Err("Try a lake between two cities, or use between:[west,center,east]".into()),
    };
    Ok([l.to_string(), m.to_string(), r.to_string()])
}
impl Request {
    fn plan(&self) -> Result<[&'static str; 3]> {
        let [a, b, c] = match (&self.text, &self.between) {
            (Some(t), None) => parse(t)?,
            (None, Some(v)) => v.clone(),
            _ => return Err("Supply text or between alone".into()),
        };
        let slots = [place(&a)?, place(&b)?, place(&c)?];
        if !matches!(slots[1], "lake" | "forest" | "mountain")
            || [slots[0], slots[2]]
                .iter()
                .any(|s| matches!(*s, "lake" | "mountain"))
        {
            return Err("Put lake, forest or mountain between two settlements or forests".into());
        }
        if !valid_id(&self.id)
            || self.id.len() > 38
            || !matches!(self.axis.as_deref(), None | Some("x" | "z"))
            || !(5..=12).contains(&self.cells.unwrap_or(8))
            || !range(self.shoreline.unwrap_or(0.23), 0., 0.65)
            || !range(self.uplift.unwrap_or(0.19), 0., 0.5)
            || !range(self.radius.unwrap_or(0.38), 0.18, 0.43)
            || !range(self.density.unwrap_or(0.78), 0.15, 1.)
        {
            return Err(
                "Use short ID, axis x/z, cells 5..12, lake radius 0.18..0.43, density .15..1"
                    .into(),
            );
        }
        Ok(slots)
    }
}
pub fn inspect(r: Request) -> Result<Value> {
    let slots = r.plan()?;
    Ok(
        json!({"op":"compose","id":r.id,"origin":r.origin,"seed":r.seed,"between":slots,"cells":r.cells.unwrap_or(8),"axis":r.axis.as_deref().unwrap_or("x"),"radius":r.radius.unwrap_or(0.38),"density":r.density.unwrap_or(0.78),"biome":r.biome,"uplift":r.uplift.unwrap_or(0.19),"shoreline":r.shoreline.unwrap_or(0.23)}),
    )
}
pub fn build(objects: &mut Objects, r: Request) -> Result<()> {
    let slots = r.plan()?;
    let cells = r.cells.unwrap_or(8);
    let w = cells as f32 * 16.;
    let vertical = r.axis.as_deref() == Some("z");
    let mut region = Objects::new();
    let shore = 1.5;
    for j in -1i32..=1 {
        for i in -1i32..=1 {
            let (x, z) = if vertical { (j, i) } else { (i, j) };
            let seed = r.seed.wrapping_add(((j + 1) * 3 + i + 1) as u32 * 971);
            let id = format!("{}-{}{}", r.id, i + 1, j + 1);
            let origin = [
                r.origin[0] + x as f32 * w,
                r.origin[1] + shore,
                r.origin[2] + z as f32 * w,
            ];
            let slot = if j == 0 {
                slots[(i + 1) as usize]
            } else {
                "hills"
            };
            let mut recipe:world::Recipe=serde_json::from_value(json!({"id":id,"seed":seed,"layout":if matches!(slot,"lake"|"hills"|"mountain"){"river"}else{slot},"origin":origin,"cells":cells,"density":r.density.unwrap_or(0.78),"biome":r.biome,"spacing":16,"detailed":false})).map_err(|e|e.to_string())?;
            if !matches!(slot, "lake" | "hills" | "mountain") {
                world::generate(&mut region, recipe)?;
                continue;
            }
            recipe.origin[1] -= shore;
            let mut land = Object::new(&format!("{id}-ground"), "terrain-patch", recipe.origin);
            land.scale = w / 100.;
            land.woodland = Some(1.);
            land.mountain = true;
            land.biome = r.biome;
            let mut map = Vec::with_capacity(4225);
            for row in 0..=64 {
                for col in 0..=64 {
                    let u = col as f32 / 64.;
                    let v = row as f32 / 64.;
                    let (a, b) = (u - 0.5, v - 0.5);
                    let edge = ((0.5 - a.abs().max(b.abs())) * 15.).clamp(0., 1.);
                    let noise = ecology::relief(seed, u, v);
                    if slot == "hills" {
                        // Sample one continuous field across neighboring tiles, fading only
                        // at the settlement edge. Domain warping breaks up straight ridges.
                        let along = if vertical { v } else { u } + (i + 1) as f32;
                        let across = if vertical { u } else { v };
                        let distance = if j < 0 { 1. - across } else { across };
                        let band = r.seed ^ if j < 0 { 7919 } else { 4051 };
                        let warp = ecology::relief(band, along * 0.66, across * 0.9);
                        let ridge = ecology::relief(
                            band ^ 391,
                            along + 1. + warp * 0.21,
                            across + 1. + warp * 0.32,
                        );
                        let detail = ecology::relief(band ^ 973, along * 3., across * 3.);
                        let rise = (distance * 2.2).min(1.);
                        let amp = rise * rise * (3. - 2. * rise);
                        map.push(
                            shore
                                + w * r.uplift.unwrap_or(0.19)
                                    * amp
                                    * (0.64 + warp * 0.72 - ridge.abs() * 0.53 + detail * 0.13)
                                        .max(0.01),
                        );
                        continue;
                    }
                    let h = if slot == "lake" {
                        let radius = r.radius.unwrap_or(0.38);
                        let d =
                            a.hypot(b * 1.14) - radius * (1. + noise * r.shoreline.unwrap_or(0.23));
                        (d * w * 0.45).clamp(-6., 2.4) + d.max(0.) * noise.abs() * w * 0.43
                    } else {
                        let height = if slot == "mountain" {
                            0.49
                        } else {
                            r.uplift.unwrap_or(0.19)
                        };
                        shore
                            + height
                                * w
                                * (1. - 2. * a.hypot(b)).max(0.).sqrt()
                                * (0.77 + noise).max(0.04)
                    };
                    map.push(shore + edge * (h - shore));
                }
            }
            land.heights = map.iter().map(|y| y / land.scale).collect();
            if slot == "lake" {
                shore::populate(&mut region, &recipe, w, false)?;
            }
            alpine::populate(&mut region, &recipe, &map, w, 0.15)?;
            insert(&mut region, land)?;
        }
    }
    for (_, o) in region {
        insert(objects, o)?;
    }
    Ok(())
}

#[test]
fn between_two_cities() {
    let a = parse("a lake between 2 cities").unwrap();
    assert_eq!(a, parse("two cities separated by a lake").unwrap());
    assert!(parse("a lake near several cities").is_err());
    let op: Request = serde_json::from_value(
        json!({"id":"test","seed":42,"text":"a lake between two cities","axis":"z"}),
    )
    .unwrap();
    let mut o = Objects::new();
    build(&mut o, op).unwrap();
    validate_objects(&o).unwrap();
    let c = &o["test-11-ground"];
    assert!(c.heights[32 * 65 + 32] < 0.);
    for i in 0..65 {
        assert!(
            c.heights[i] > 0.
                && c.heights[64 * 65 + i] > 0.
                && c.heights[i * 65] > 0.
                && c.heights[i * 65 + 64] > 0.
        );
    }
    assert_eq!(o["test-01-ground"].position[2], -128.);
    assert_eq!(o["test-21-ground"].position[2], 128.);
}

#[test]
fn shared_ridges() {
    for axis in ["x", "z"] {
        let op: Request = serde_json::from_value(
            json!({"id":"land","seed":95,"cells":5,"text":"a lake between two towns","axis":axis}),
        )
        .unwrap();
        let mut objects = Objects::new();
        build(&mut objects, op).unwrap();
        let left = &objects["land-00-ground"].heights;
        let right = &objects["land-10-ground"].heights;
        for i in 0..65 {
            let (a, b) = if axis == "x" {
                (65 * i + 64, 65 * i)
            } else {
                (65 * 64 + i, i)
            };
            assert!((left[a] - right[b]).abs() < 0.00001);
        }
    }
}
