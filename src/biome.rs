use super::*;
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum Biome {
    #[default]
    Auto,
    Temperate,
    Desert,
    Alpine,
    Snow,
    Volcanic,
}
impl Biome {
    pub fn defaulted(&self) -> bool {
        *self == Self::Auto
    }
}
// Preserve part contrast. No duplicate meshes or additional primitives per biome.
pub fn color(o: &Object, part: &Part) -> String {
    if let Some(c) = &o.color {
        return c.clone();
    }
    let tint = match o.biome {
        Biome::Desert => [188, 110, 66],
        Biome::Snow => [111, 126, 144],
        Biome::Alpine => [117, 119, 115],
        Biome::Volcanic => [66, 61, 62],
        _ => return part.color.clone(),
    };
    let rgb = u32::from_str_radix(&part.color[1..], 16).unwrap_or(0);
    let gain = (((rgb >> 16) + ((rgb >> 8) & 255) + (rgb & 255)) as f32 / 385.).clamp(0.48, 1.56);
    let channel = |v: i32| (v as f32 * gain) as u8;
    format!(
        "#{:02x}{:02x}{:02x}",
        channel(tint[0]),
        channel(tint[1]),
        channel(tint[2])
    )
}
