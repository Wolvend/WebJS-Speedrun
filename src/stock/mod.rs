//! Compile-time cost index. Materialize only the requested variant and detail.
use super::*;
use rusqlite::{Connection, params};
mod recipes;
type Entry = (&'static str, &'static str, &'static str, [usize; 5]);
const INDEX: &[Entry] = include!(concat!(env!("OUT_DIR"), "/index.rs"));
struct Stock<'a> {
    nodes: Vec<builder::Node>,
    detail: u8,
    scale: f32,
    paint: &'a BTreeMap<String, String>,
    number: usize,
}
impl Stock<'_> {
    fn part(&mut self, g: &str, shape: &str, pos: V, size: V, color: &str, level: u8) {
        self.rot(g, shape, pos, size, [0.; 3], color, level)
    }
    #[allow(clippy::too_many_arguments)]
    fn rot(&mut self, g: &str, shape: &str, pos: V, size: V, rotation: V, color: &str, level: u8) {
        let i = self.number;
        self.number += 1;
        if level > self.detail {
            return;
        }
        self.nodes.push(builder::Node::free(
            format!("{g}-{i}"),
            shape.into(),
            size.map(|x| x * self.scale),
            pos.map(|x| x * self.scale),
            rotation,
            self.paint.get(g).cloned().unwrap_or_else(|| color.into()),
            level,
        ));
    }
}
pub fn load(
    name: &str,
    detail: u8,
    paint: &BTreeMap<String, String>,
    scale: f32,
) -> Result<builder::Definition> {
    if detail > 4 || !range(scale, 0.05, 20.) {
        return Err("Use detail 0..4 and uniform scale 0.05..20".into());
    }
    let index = INDEX
        .iter()
        .position(|m| m.0 == name)
        .ok_or("Unknown procedural model")?;
    let entry = &INDEX[index];
    for (group, color) in paint {
        if !valid_color(color) || !entry.2.split_whitespace().any(|g| g == group) {
            return Err(format!("Check paint color and group '{group}'"));
        }
    }
    let mut m = Stock {
        nodes: Vec::with_capacity(entry.3[detail as usize]),
        detail,
        scale,
        paint,
        number: 0,
    };
    let families = INDEX.len() / 4;
    let make = recipes::list()
        .nth(index % families)
        .ok_or("Missing recipe")?
        .2;
    make(&mut m, index / families);
    Ok(builder::Definition {
        version: 1,
        nodes: m.nodes,
    })
}
fn error(_: rusqlite::Error) -> String {
    "Procedural catalog unavailable".into()
}
pub fn index(c: &Connection) -> Result<()> {
    c.execute_batch("CREATE VIRTUAL TABLE temp.stock USING fts5(name,tags,groups);")
        .map_err(error)?;
    let mut insert = c
        .prepare("INSERT INTO temp.stock(rowid,name,tags,groups) VALUES(?,?,?,?)")
        .map_err(error)?;
    for (i, m) in INDEX.iter().enumerate() {
        insert
            .execute(params![i + 1, m.0, m.1, m.2])
            .map_err(error)?;
    }
    Ok(())
}
pub fn search(c: &Connection, q: &str, limit: usize, offset: usize, info: bool) -> Result<Value> {
    let words = q
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .take(8)
        .map(|w| format!("\"{w}\"*"))
        .collect::<Vec<_>>()
        .join(" AND ");
    let sql = if words.is_empty() {
        "SELECT rowid FROM temp.stock WHERE rowid>?3 ORDER BY rowid LIMIT ?2"
    } else {
        "SELECT rowid FROM temp.stock WHERE stock MATCH ?1 ORDER BY name=?4 DESC,rank,rowid LIMIT ?2 OFFSET ?3"
    };
    let mut stmt = c.prepare_cached(sql).map_err(error)?;
    let limit = limit.clamp(1, 24);
    let start = offset.min(INDEX.len());
    let mut rows = if words.is_empty() {
        stmt.query(params![words, limit + 1, start])
    } else {
        stmt.query(params![words, limit + 1, start, q])
    }
    .map_err(error)?;
    let mut matches = Vec::new();
    let mut more = false;
    while let Some(r) = rows.next().map_err(error)? {
        if matches.len() == limit {
            more = true;
            break;
        }
        let i: usize = r.get(0).map_err(error)?;
        let (name, tags, groups, cost) = INDEX[i - 1];
        let key = format!("stock:{name}");
        matches.push(if info {
            json!({"key":key,"name":name,"tags":tags,"count":cost[4],"cost":cost,"groups":groups})
        } else {
            json!([key, cost[0], cost[4]])
        });
    }
    Ok(json!({"matches":matches,"more":more}))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stock_costs() {
        let mut seen = BTreeSet::new();
        let mut counts = [0usize; 5];
        for &(name, _, _, cost) in INDEX {
            assert!(seen.insert(name) && valid_id(name));
            for detail in 0..=4 {
                let d = load(name, detail, &BTreeMap::new(), 1.).unwrap();
                let parts = builder::resolve(&d, &Default::default(), 4)
                    .unwrap_or_else(|e| panic!("{name}: {e}"));
                assert_eq!(parts.len(), cost[detail as usize], "{name}");
                counts[detail as usize] += parts.len();
            }
        }
        println!("{} recipes, totals {:?}", seen.len(), counts);
    }
    #[test]
    fn stock_search() {
        let db = assets::Store::open(Path::new(":memory:")).unwrap();
        let first = db.stock("", 5, 0, false).unwrap();
        assert_eq!(first["matches"].as_array().unwrap().len(), 5);
        assert_ne!(first, db.stock("", 5, 5, false).unwrap());
        let one = db.stock("arch-market-arcade-1", 1, 0, true).unwrap();
        assert_eq!(one["matches"][0]["name"], "arch-market-arcade-1");
        let paint = BTreeMap::from([("wall".into(), "#223344".into())]);
        let a = load("arch-market-arcade-1", 0, &paint, 2.).unwrap();
        let p = builder::resolve(&a, &Default::default(), 4).unwrap();
        assert!(p.iter().any(|part| part.color == "#223344"));
        assert!(load("arch-market-arcade-1", 5, &paint, 2.).is_err());
    }
}
