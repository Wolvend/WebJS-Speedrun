//! A regular 4 x 3.2 m socket grid. Generate only the requested pieces.
use super::*;
const STYLES: [&str; 12] = [
    "ancient",
    "medieval",
    "gothic",
    "timber",
    "renaissance",
    "victorian",
    "deco",
    "industrial",
    "brutalist",
    "modern",
    "scifi",
    "horror",
];
#[path = "kit_props.rs"]
mod props;
const TYPES: [&str; 36] = [
    "door",
    "window",
    "wall",
    "arch",
    "balcony",
    "shop",
    "corner",
    "arcade",
    "screen",
    "floor",
    "roof",
    "stairs",
    "rail",
    "column",
    "bench",
    "lamp",
    "planter",
    "awning",
    "stall",
    "crate",
    "barrel",
    "fountain",
    "well",
    "bollard",
    "sign",
    "bin",
    "barricade",
    "desk",
    "chair",
    "shelf",
    "locker",
    "counter",
    "terminal",
    "tank",
    "generator",
    "cot",
];
const COLORS: [[&str; 3]; 12] = [
    ["#dcc7a3", "#f2e1bc", "#9b503b"],
    ["#978879", "#584135", "#813528"],
    ["#837e76", "#c2b7a3", "#4e3945"],
    ["#e5cb9c", "#5f3928", "#a14d35"],
    ["#cd956d", "#f1d8ae", "#456357"],
    ["#924e3d", "#e6c498", "#345551"],
    ["#e2ceb5", "#354946", "#cb9758"],
    ["#965f46", "#354148", "#cc9439"],
    ["#8c908c", "#444947", "#b4653c"],
    ["#e0dfd9", "#444c55", "#9b7256"],
    ["#445769", "#1d2a37", "#7ce5ee"],
    ["#45504c", "#252c2e", "#c34a32"],
];
#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Plan {
    id: String,
    text: String,
    #[serde(default)]
    seed: u32,
    #[serde(default)]
    position: V,
    #[serde(default)]
    yaw: f32,
    scale: Option<f32>,
    max_parts: Option<usize>,
}
fn pattern(i: usize, p: &str, seed: u32) -> Result<builder::Definition> {
    let mut lines = Vec::new();
    let mut a = |s: &'static str| lines.push(s);
    let v = loft::mix(seed) % 3;
    let framed = matches!(
        p,
        "door" | "window" | "wall" | "arch" | "balcony" | "shop" | "corner" | "arcade" | "screen"
    );
    if framed {
        a("box 0 .09 0 4 .18 4 A;box 0 3.1 0 4 .2 4 B");
        if p == "wall" || p == "corner" {
            a("box 0 1.59 1.88 4 2.82 .24 A");
            if p == "corner" {
                a("box 1.88 1.59 -.12 .24 2.82 3.76 A")
            }
        } else {
            a("pair box 1.75 1.59 1.87 .5 2.82 .26 A;box 0 2.84 1.87 3 .32 .26 A");
            match p{
 "door"=>a("pair box 1.11 1.43 1.87 .78 2.5 .26 A;pair box .73 1.43 2 .1 2.5 .15 B;box 0 2.62 2 1.56 .12 .15 B"),
 "arch"|"arcade"=>{a("archcap 0 2.08 1.87 3 1.2 .26 A;archrim 0 2.08 2.03 3 1.2 .15 B");if p=="arcade"{a("pair posts 1.64 1.59 -1.65 .32 2.82 .32 B;box 0 2.87 -1.65 3.6 .26 .38 B")}}
 "balcony"=>a("box 0 .26 2.57 3 .16 1.14 B;box 0 1.34 3.07 3 .09 .09 C;pair box 1.45 1.34 2.54 .09 .09 1.06 C;row 9 posts -1.44 .83 3.07 .05 1 .05 .36 0 0 B;pair pane 1.45 .83 2.54 .04 1 1 B"),
 "shop"=>a("pane 0 1.43 1.85 3 2.5 .08 glass;pair box .62 1.43 1.97 .07 2.5 .1 B;box 0 2.83 2.16 3.27 .19 .77 C;box 0 1.18 1.99 .045 .48 .06 B"),
 "screen"=>a("row 9 box -1.36 1.43 1.92 .12 2.5 .32 .34 0 0 B 30"),
 _=>{a("box 0 .55 1.87 3 .74 .26 A;pane 0 1.8 1.87 3 1.76 .07 glass;box 0 .91 2 3.16 .09 .34 B");
 a(match v{0=>"pair box .5 1.8 1.96 .06 1.76 .12 B",1=>"box 0 1.8 1.96 .065 1.76 .12 B",_=>"row 4 box -.9 1.8 1.96 .05 1.76 .12 .6 0 0 B"})}
 }
        }
        a(match i{
 0=>"pair columns 1.74 1.58 2.05 .32 2.8 .32 B;pair drum 1.74 2.89 2.05 .5 .2 .5 B;box 0 3.07 2.1 4 .11 .42 C",
 1=>"row 6 box -1.66 2.94 2.05 .29 .29 .29 .66 0 0 B;pair box 1.74 .58 2 .48 .8 .45 B",
 2=>"beam -1.56 2.55 2.17 0 3.15 2.17 1.56 2.55 2.17 .09 B;pair box 1.76 1.56 2.1 .23 2.77 .44 B;pair cone 1.76 2.99 2.1 .31 .4 .31 C",
 3=>"pair box 1.77 1.59 2.05 .18 2.82 .16 B;box 0 2.73 2.05 4 .15 .15 B;beam -1.78 1.92 2.08 -.9 2.73 2.08 .13 B;beam 1.78 1.92 2.08 .9 2.73 2.08 .13 B",
 4=>"pair box 1.68 1.61 2 .24 2.8 .24 B;box 0 2.82 2.01 3.8 .12 .36 B;box 0 3.05 2.05 4 .11 .52 B",
 5=>"pair box 1.74 1.56 2.02 .18 2.76 .16 B;row 8 box -1.68 2.9 2.05 .18 .18 .24 .48 0 0 B;box 0 3.07 2.06 4 .09 .36 C",
 6=>"pair box 1.6 1.68 2.05 .09 3 .18 C;pair box 1.8 1.57 2.05 .18 2.78 .22 B;row 3 box 0 2.76 2.05 3 .05 .11 0 .115 0 C",
 7=>"pair box 1.66 1.59 2.06 .13 2.82 .2 B;pipe -1.89 .18 2.14 -1.89 2.85 2.14 1.9 2.85 2.14 .09 C",
 8=>"pair box 1.72 1.59 2 .52 2.82 .82 A;box 0 2.98 2.21 4 .36 .75 A",
 9=>"box 0 2.98 2.15 4 .12 .85 A;pair box 1.6 1.59 2.02 .08 2.82 .14 C",
 10=>"pair box 1.68 1.59 2.09 .33 2.82 .32 B;pair box 1.68 1.57 2.26 .058 2.32 .04 C;beam -1.52 2.24 2.13 -1 2.83 2.13 1 2.83 2.13 1.52 2.24 2.13 .19 B;box 0 2.83 2.24 1.63 .042 .06 C",
 _=>"pipe -1.75 .18 2.17 -1.75 2.89 2.17 1.75 2.89 2.17 1.75 .18 2.17 .17 B;row 3 box -.26 2.87 2.29 .17 .1 .08 .26 0 0 C;pair box 1.75 .47 2.16 .35 .57 .35 B"
 });
    } else {
        match p{
 "floor"=>a("box 0 .09 0 4 .18 4 A"),
 "roof"=>{
    a("box 0 .1 0 4 .2 4 B");
    a(match i{
     0=>"box 0 .31 0 4 .22 4 A;row 9 box -1.8 .31 2 .18 .17 .18 .45 0 0 C",
     1=>"pair box 1.89 .53 0 .22 .66 4 A;box 0 .53 1.89 3.56 .66 .22 A;box 0 .53 -1.89 3.56 .66 .22 A;row 5 box -1.76 1.09 1.86 .48 .46 .28 .88 0 0 A;row 5 box -1.76 1.09 -1.86 .48 .46 .28 .88 0 0 A;pair box 1.86 1.09 0 .28 .46 .6 A",
     2=>"pair columns 1.74 .74 1.84 .32 1.08 .32 B;pair cone 1.74 1.78 1.84 .48 1 .48 C;posts 0 2.74 1.86 .07 .8 .07 B;sphere 0 3.14 1.86 .12 .12 .12 brass",
     3=>"box 0 1.07 1.99 .13 1.74 .12 B;beam -1.1 .2 2 0 1.1 2 1.1 .2 2 .1 B;box .97 1.01 -.95 .49 1.62 .53 B;box .97 1.83 -.95 .61 .13 .62 C",
     4=>"drum 0 .43 0 3.42 .46 3.42 A;sphere 0 .67 0 3.41 1.98 3.41 C;ring 8 posts 0 1.84 0 .075 .51 .075 .34 B;cone 0 2.24 0 .99 .32 .99 C;sphere 0 2.43 0 .12 .12 .12 brass",
     5=>"pair box 1.28 1.09 -.77 .53 1.78 .61 A;pair box 1.28 1.98 -.77 .62 .15 .69 B;pair drum 1.28 2.2 -.77 .26 .34 .26 C;oculus 0 .83 2 .85 .85 .05 B;rim 0 .83 2.04 .82 .82 .07 C",
     6=>"box 0 .46 0 4 .52 4 A;box 0 .92 0 3.1 .4 3.12 B;box 0 1.33 0 2.12 .42 2.24 A;box 0 1.72 0 1.1 .36 1.48 B;row 5 box -.44 1.33 1.58 .09 1.44 .17 .22 0 0 C;box 0 .67 1.99 4 .08 .09 C",
     7=>"pair box 1.9 .38 0 .2 .36 4 B;row 3 drum -1.26 1.06 -1.43 .27 1.72 .27 1.26 0 0 B",
     8=>"box -.55 .66 -.2 2.82 .92 3.4 A;box -.55 1.18 -.2 2.9 .12 3.52 B;box .42 .46 1.71 3.15 .52 .42 A;row 5 box -1.12 .81 1.52 .14 .35 .06 .29 0 0 B",
     9=>"box 0 .27 1.89 4 .14 .22 A;box -.58 .91 -.37 2.65 1.42 2.64 B;pane -.58 .97 .97 2.48 1.11 .05 glass;box -.58 1.68 -.17 2.84 .12 3.2 A;row 6 box .99 .86 -1.5 .11 1.32 .14 0 0 .43 C",
     10=>"box 0 .4 0 3.8 .4 3.8 B;box 0 .69 0 3.1 .18 3.1 A;drum 0 1 0 1.93 .48 1.93 B;drum 0 1.27 0 1.97 .07 1.97 C;drum 0 1.43 0 1.58 .25 1.58 A;ring 8 panels 0 1.21 0 .14 .87 .44 1.16 B;posts .52 2.19 0 .08 1.29 .08 C;posts .25 1.95 0 .06 .84 .06 B",
     _=>"box -.58 .61 0 2.55 .82 2.83 A;row 5 box -.58 .68 1.43 2.2 .07 .07 0 .115 0 B;pipe 1.47 .2 -1.66 1.47 1.49 -1.66 1.47 1.49 .55 1.47 .2 .55 .19 B;drum -.91 1.79 -.35 .51 1.54 .51 B;drum -.91 2.49 -.35 .57 .09 .57 C"
    })
 }
 "stairs"=>a("row 16 box 0 .1 1.875 1.8 .2 .25 0 .2 -.25 A;pair posts .86 .65 1.85 .06 .9 .06 B;pair posts .86 3.65 -1.9 .06 .9 .06 B;beam -.86 1.1 1.85 -.86 4.1 -1.9 .07 B;beam .86 1.1 1.85 .86 4.1 -1.9 .07 B"),
 "rail"=>a("row 11 posts -1.92 .53 0 .05 1.06 .05 .384 0 0 B;box 0 1.08 0 4 .08 .1 C;box 0 .12 0 4 .08 .08 A"),
 "column"=>a("cylinder 0 .12 0 .68 .24 .68 A;posts 0 1.6 0 .42 2.72 .42 B;drum 0 3.08 0 .72 .24 .72 A;drum 0 2.91 0 .55 .1 .55 C"),
 "awning"=>a("row 9 box -1.6 2.7 2.5 .4 .1 1.1 .4 0 0 C;pair box 1.72 1.32 2.96 .07 2.64 .07 B"),
 _=>a(props::recipe(i,p,v).ok_or_else(||format!("Unknown piece {p}"))?)
 }
    }
    let [wall, trim, accent] = COLORS[i];
    let text = lines
        .join(";")
        .replace(" A", &format!(" {wall}"))
        .replace(" B", &format!(" {trim}"))
        .replace(" C", &format!(" {accent}"));
    let mut def = super::forge::compile_text(text)?;
    if p == "roof" {
        // Rotate triangular floor prisms into vertical gable ends, then cap the slope.
        let mut part = |shape: &str, pos, size, rotation, color: &str| {
            def.nodes.push(builder::Node::free(
                format!("pitch{}", def.nodes.len()),
                shape.into(),
                size,
                pos,
                rotation,
                color.into(),
                0,
            ))
        };
        if matches!(i, 0 | 2 | 3 | 5) {
            let h: f32 = match i {
                0 => 0.65,
                2 => 2.47,
                3 => 1.77,
                _ => 1.46,
            };
            let base = if i == 0 { 0.42 } else { 0.2 };
            for (sign, shape) in [(-1., "miterln"), (1., "miterrn")] {
                part(
                    shape,
                    [sign, base + h / 2., 0.],
                    [2., 4., h],
                    [-90., 0., 0.],
                    wall,
                );
                part(
                    "box",
                    [sign, base + h / 2. + 0.05, 0.],
                    [h.hypot(2.), 0.1, 4.05],
                    [0., 0., -sign * h.atan2(2.).to_degrees()],
                    if i == 3 { trim } else { accent },
                );
            }
            part(
                "box",
                [0., base + h + 0.08, 0.],
                [0.14, 0.12, 4.06],
                [0.; 3],
                trim,
            );
        } else if i == 7 {
            for x in [-1., 1.] {
                part(
                    "miterln",
                    [x, 0.72, 0.],
                    [2., 4., 1.04],
                    [-90., 0., 0.],
                    wall,
                );
                part(
                    "box",
                    [x, 0.76, 0.],
                    [2.25, 0.08, 4.],
                    [0., 0., 27.47],
                    trim,
                );
                part(
                    "pane",
                    [x + 0.995, 0.72, 0.],
                    [0.025, 0.96, 3.8],
                    [0.; 3],
                    "#829da5",
                );
            }
        }
    }
    Ok(def)
}

fn style(s: &str) -> Option<usize> {
    let key = match s {
        "roman" | "greek" => "ancient",
        "tudor" => "timber",
        "artdeco" => "deco",
        "sci-fi" | "cyberpunk" | "future" => "scifi",
        "creepy" => "horror",
        "factory" => "industrial",
        "castle" => "medieval",
        _ => s,
    };
    STYLES.iter().position(|&v| v == key)
}
fn piece(p: &str) -> &str {
    match p {
        "bookcase" | "shelves" => "shelf",
        "kiosk" => "terminal",
        "stalls" => "stall",
        "barrels" => "barrel",
        "crates" => "crate",
        "chairs" => "chair",
        "desks" => "desk",
        "lamps" => "lamp",
        "benches" => "bench",
        "beds" | "bed" => "cot",
        "lockers" => "locker",
        "bins" => "bin",
        "bollards" => "bollard",
        "barrier" => "barricade",
        "planters" => "planter",
        "roofs" => "roof",
        "doors" | "entrance" | "entry" => "door",
        "windows" => "window",
        "balconies" => "balcony",
        "store" => "shop",
        "steps" => "stairs",
        "pillar" => "column",
        "railing" => "rail",
        _ => p,
    }
}
type Layout = Vec<(usize, String, usize, usize)>;
impl Plan {
    fn layout(&self) -> Result<Layout> {
        if !valid_id(&self.id)
            || self.id.len() > 38
            || self.text.len() > 1024
            || !range(self.scale.unwrap_or(1.), 0.25, 4.)
            || !range(self.yaw, -360., 360.)
            || !self.position.iter().all(|&x| range(x, -32000., 32000.))
        {
            return Err("Check kit ID, text, scale or pose".into());
        }
        let mut jobs = vec![];
        let mut theme = None;
        let text = self
            .text
            .to_lowercase()
            .replace("sci fi", "scifi")
            .replace("art deco", "deco");
        for (floor, row) in text.split('/').enumerate() {
            let mut col = 0;
            let mut count = None;
            for word in row
                .split(|c: char| c.is_whitespace() || c == ',')
                .filter(|v| !v.is_empty())
            {
                if let Some(i) = style(word) {
                    theme = Some(i);
                    continue;
                }
                if matches!(word, "a" | "an" | "and" | "with" | "then") {
                    continue;
                }
                if let Ok(n) = word.parse::<usize>() {
                    if !(1..=32).contains(&n) || count.replace(n).is_some() {
                        return Err("Repeat 1..32".into());
                    }
                    continue;
                }
                let key = piece(word);
                if !TYPES.contains(&key) {
                    return Err(format!(
                        "Unknown piece {key}. Use maker_catalog architecture"
                    ));
                }
                for _ in 0..count.take().unwrap_or(1) {
                    if jobs.len() >= 256 {
                        return Err("Maximum 256 modules".into());
                    }
                    jobs.push((theme.unwrap_or(9), key.to_owned(), col, floor));
                    col += 1;
                }
            }
            if col == 0 || count.is_some() {
                return Err("Every row needs complete pieces".into());
            }
        }
        Ok(jobs)
    }
    fn prepare(&self) -> Result<(Layout, BTreeMap<String, builder::Definition>, usize)> {
        let jobs = self.layout()?;
        let mut defs = BTreeMap::new();
        let mut total = 0;
        for (i, k, _, _) in &jobs {
            let key = format!("{i}-{k}");
            if !defs.contains_key(&key) {
                defs.insert(key.clone(), pattern(*i, k, self.seed)?);
            }
            total += defs[&key].nodes.len();
        }
        if total > self.max_parts.unwrap_or(32768) {
            return Err(format!("Needs {total} parts"));
        }
        Ok((jobs, defs, total))
    }
    pub fn preview(&self) -> Result<Value> {
        let (jobs, defs, total) = self.prepare()?;
        Ok(
            json!({"modules":jobs.len(),"definitions":defs.len(),"parts":total,"pitch_m":[4.*self.scale.unwrap_or(1.),3.2*self.scale.unwrap_or(1.)]}),
        )
    }
    pub fn build(self, p: &mut Project) -> Result<()> {
        let (jobs, defs, _) = self.prepare()?;
        for (key, def) in defs {
            let name = format!("kit-{}-{key}", self.id);
            if p.models.contains_key(&name) {
                return Err("Choose a fresh kit id".into());
            }
            builder::define(p, name, def)?;
        }
        let scale = self.scale.unwrap_or(1.);
        for (i, k, x, y) in jobs {
            let v = rotate_y(
                [4. * x as f32 * scale, 3.2 * y as f32 * scale, 0.],
                self.yaw,
            );
            let mut o = Object::new(
                &format!("{}-{y}-{x}", self.id),
                &format!("kit-{}-{i}-{k}", self.id),
                std::array::from_fn(|j| self.position[j] + v[j]),
            );
            o.yaw = self.yaw;
            o.scale = scale;
            insert(&mut p.objects, o)?;
        }
        Ok(())
    }
}
pub fn catalog(q: &str, limit: usize, offset: usize, budget: usize) -> Result<Value> {
    if q.is_empty() {
        return Ok(json!({"styles":STYLES,"pieces":TYPES.as_slice(),"combinations":STYLES.len()*TYPES.len()}));
    }
    let q = q.to_lowercase();
    let mut rows = vec![];
    for (i, s) in STYLES.iter().enumerate() {
        for k in TYPES {
            if !q
                .split_whitespace()
                .all(|w| w == "*" || style(w) == Some(i) || s.contains(w) || k.contains(piece(w)))
            {
                continue;
            }
            let cost = pattern(i, k, 0)?.nodes.len();
            if cost <= budget {
                rows.push(json!([s, k, cost]));
            }
        }
    }
    Ok(
        json!({"total":rows.len(),"items":rows.into_iter().skip(offset).take(limit).collect::<Vec<_>>()}),
    )
}
pub fn sheet(theme: &str, page: usize) -> Result<Value> {
    let i = style(theme).ok_or("Unknown style")?;
    let mut out = vec![];
    for piece in TYPES.iter().skip(page.saturating_mul(9)).take(9) {
        let parts = builder::resolve(&pattern(i, piece, 0)?, &Default::default(), 4)?;
        out.push(json!({"piece":piece,"parts":parts}))
    }
    Ok(json!(out))
}
#[test]
fn all_modules() {
    for i in 0..STYLES.len() {
        for p in TYPES {
            for seed in [0, 1, 22] {
                let d = pattern(i, p, seed).unwrap_or_else(|e| panic!("{i} {p} {e}"));
                assert!(d.nodes.len() <= 32, "{i} {p} {}", d.nodes.len());
                builder::resolve(&d, &Default::default(), 4).unwrap();
            }
        }
    }
    let plan: Plan = serde_json::from_value(
        json!({"id":"test","text":"medieval window door window / 3 gothic windows / 3 roof"}),
    )
    .unwrap();
    let mut p = Project::empty();
    plan.build(&mut p).unwrap();
    assert_eq!(p.objects.len(), 9);
    assert_eq!(p.models.len(), 4);
}
