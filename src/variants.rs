//! Lazily cache only the variants that occur. Preserve emissive and glazing tags.
use super::*;
type Bank = BTreeMap<&'static str, [OnceLock<Prefab>; 24]>;
const PAINT: [[&str; 3]; 12] = [
    ["#c9b997", "#865543", "#51665c"],
    ["#a05241", "#414c59", "#e2d6bb"],
    ["#8faba2", "#744734", "#2a5253"],
    ["#d8c9aa", "#514844", "#883f34"],
    ["#bb8c55", "#4a5657", "#304a50"],
    ["#7893a4", "#46505e", "#e5cf9b"],
    ["#ad796d", "#79574b", "#523e3d"],
    ["#b0ab94", "#395254", "#47625c"],
    ["#d8b789", "#934e32", "#754637"],
    ["#71857d", "#3a3c42", "#c4b285"],
    ["#928784", "#59646a", "#283c46"],
    ["#e1d9bf", "#606456", "#426879"],
];
pub fn selected(base: &'static Prefab, index: u8, id: &str) -> Result<&'static Prefab> {
    static CACHE: OnceLock<Bank> = OnceLock::new();
    static FLATS: [[OnceLock<Prefab>; 24]; 12] = [const { [const { OnceLock::new() }; 24] }; 12];
    if index >= 24 {
        return Err("Variant must be 0..23".into());
    }
    let bank = CACHE.get_or_init(|| {
        catalog()
            .iter()
            .map(|f| (f.id.as_str(), std::array::from_fn(|_| OnceLock::new())))
            .collect()
    });
    let layout = id
        .bytes()
        .fold(0u32, |h, b| h.wrapping_mul(31).wrapping_add(b as u32)) as usize
        % 12;
    let slots = if base.id == "apartment-stack" {
        &FLATS[layout]
    } else {
        &bank[base.id.as_str()]
    };
    Ok(slots[index as usize].get_or_init(|| {
        if blocks::habitable(&base.id){return interiors::fit(base,index)}
        let mut m = if base.id == "apartment-stack" {
            facade::build(base, layout)
        } else {
            base.clone()
        };
        let [wall, roof, trim] = PAINT[index as usize % 12];
        let building = matches!(
            base.id.as_str(),
            "village-cottage"
                | "row-house"
                | "courtyard-house"
                | "corner-shop"
                | "arcology"
                | "market-hall"
                | "terrace-cafe"
                | "corner-grocer"
                | "fire-station"
                | "town-library"
                | "village-chapel"
                | "twin-tower"
                | "apartment-stack"
                | "lantern-flats"
        );
        for p in &mut m.parts {
            if index >= 12 {
                p.p[0] = -p.p[0];
                p.r[1] = -p.r[1];
                p.r[2] = -p.r[2];
            }
            let original = p.color.as_str();
            if matches!(
                original,
                "#ffc478" | "#5e8a9a" | "#54767d" | "#567783" | "#31576b"
            ) {
                continue;
            }
            if base.id == "cargo-container"
                && matches!(original, "#914b3d" | "#a35745" | "#a15745" | "#a15040")
            {
                p.color = [
                    "#8f4736", "#305968", "#667067", "#a68b4a", "#394c61", "#aaaa9a",
                ][index as usize % 6]
                    .into();
            } else if building {
                if matches!(original, "#9a5746" | "#485b60" | "#536367" | "#6e5148") {
                    p.color = roof.into();
                } else if matches!(
                    original,
                    "#506b65" | "#3f5f57" | "#4f655c" | "#667b73" | "#68564a"
                ) {
                    p.color = trim.into();
                } else if p.shape == "box"
                    && p.s[1] > 1.9
                    && p.s[0].max(p.s[2]) > 1.9
                    && p.s[0].min(p.s[2]) > 0.25
                {
                    p.color = wall.into();
                }
            } else {
                let rgb = u32::from_str_radix(&original[1..], 16).unwrap();
                let gain = [0.87, 0.96, 1.06, 1.12][index as usize % 4];
                let warmth = [-9., 0., 12.][index as usize % 3];
                let c = |v: u32, d: f32| (((v & 255) as f32 * gain + d).clamp(0., 255.)) as u8;
                p.color = format!(
                    "#{:02x}{:02x}{:02x}",
                    c(rgb >> 16, warmth),
                    c(rgb >> 8, 0.),
                    c(rgb, -warmth)
                );
            }
        }
        m
    }))
}
