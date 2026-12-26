// Run the recipes against a counting sink at compile time. No runtime mesh work for searches.
use std::{env, fs, path::PathBuf};
type V = [f32; 3];
#[derive(Default)]
struct Stock {
    cost: [usize; 5],
    groups: std::collections::BTreeSet<String>,
}
impl Stock {
    fn part(&mut self, g: &str, _: &str, _: V, _: V, _: &str, l: u8) {
        self.groups.insert(g.into());
        for n in &mut self.cost[l as usize..] {
            *n += 1
        }
    }
    #[allow(clippy::too_many_arguments)]
    fn rot(&mut self, g: &str, s: &str, p: V, d: V, _: V, c: &str, l: u8) {
        self.part(g, s, p, d, c, l)
    }
}
#[path = "src/stock/recipes.rs"]
mod recipes;
fn main() {
    println!("cargo:rerun-if-changed=src/stock");
    println!("cargo:rerun-if-changed=build.rs");
    let mut out = String::from("&[");
    for i in 0..4 {
        for &(name, tags, make) in recipes::list() {
            let mut s = Stock::default();
            make(&mut s, i);
            let groups = s.groups.into_iter().collect::<Vec<_>>().join(" ");
            out += &format!(
                "({:?},{:?},{:?},{:?}),",
                format!("{name}-{}", i + 1),
                tags,
                groups,
                s.cost
            );
        }
    }
    out.push(']');
    fs::write(
        PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("index.rs"),
        out,
    )
    .unwrap();
}
