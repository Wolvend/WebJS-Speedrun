//! Reusable fitted shells. All dimensions in meters, front along +Z.
use super::*;
#[derive(Debug, Clone, Copy, Default, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Room {
    #[default]
    Auto,
    Exterior,
    Living,
    Bedroom,
    Office,
    Shop,
    Lobby,
    Utility,
}
pub fn assign(o: &mut Object, room: Room, seed: u32) -> Result<()> {
    let mix =
        o.id.bytes()
            .fold(seed, |a, b| a.wrapping_mul(31).wrapping_add(b as u32));
    let pick = match room {
        Room::Auto => match o.prefab.as_str() {
            "bay-entry" => 4,
            "bay-store" => 3,
            "bay-glass" => 2,
            "bay-louver" => 5,
            "bay-window" | "bay-balcony" => (mix % 2) as u8,
            _ => return Ok(()),
        },
        Room::Exterior => {
            o.variant = None;
            return Ok(());
        }
        Room::Living => 0,
        Room::Bedroom => 1,
        Room::Office => 2,
        Room::Shop => 3,
        Room::Lobby => 4,
        Room::Utility => 5,
    };
    o.variant = Some(4 * pick + (((mix ^ (mix >> 8)).wrapping_mul(2654435761) >> 30) as u8));
    Ok(())
}
pub fn shell_len(id: &str) -> Option<usize> {
    static CACHE: OnceLock<BTreeMap<String, usize>> = OnceLock::new();
    if !blocks::habitable(id) {
        return None;
    }
    CACHE
        .get_or_init(|| {
            catalog()
                .iter()
                .filter(|m| blocks::habitable(&m.id))
                .map(|m| (m.id.clone(), layout(m, 0, false).parts.len()))
                .collect()
        })
        .get(id)
        .copied()
}
pub fn fit(base: &Prefab, index: u8) -> Prefab {
    layout(base, index, true)
}
fn layout(base: &Prefab, index: u8, furnished: bool) -> Prefab {
    let mut model = base.clone();
    let balcony = base.id == "bay-balcony";
    let front = if balcony { 0.96 } else { 1.78 };
    // Remove the solid core and opaque glazing. Retain sill, frames and floor plates.
    model.parts.retain(|p| {
        let core = p.s[0] == 4. && p.s[1] == 2.9;
        let pane = p.color == "#426273" && p.s[2] <= 0.09;
        let door = base.id == "bay-entry" && p.s[1] == 2.34;
        let handle = base.id == "bay-entry" && p.s[1] == 0.48;
        !(core || pane || door || handle)
    });
    let flip = if index % 2 == 0 { 1. } else { -1. };
    let wood = ["#a36444", "#8b6747", "#644b3f", "#b8815b"][index as usize % 4];
    let cloth = ["#527977", "#a05542", "#6c7756", "#4b5a70"][index as usize % 4];
    let ink = "#34373a";
    let ivory = "#e2d9c6";
    let mut block = |x: f32, y: f32, z: f32, w: f32, h: f32, d: f32, c: &str| {
        model.parts.push(Part {
            p: [x * flip, y, z],
            s: [w, h, d],
            shape: "box".into(),
            r: [0.; 3],
            color: c.into(),
        })
    };
    block(0., 1.63, -1.94, 4., 2.9, 0.12, "#b9a992");
    // Opposing side doors share a 1.1 m clear opening across adjacent rooms.
    for side in [-1.94, 1.94] {
        block(side, 1.63, -1.21, 0.12, 2.9, 1.34, ivory);
        block(
            side,
            1.63,
            (front + 0.56) / 2.,
            0.12,
            2.9,
            front - 0.56,
            ivory,
        );
        block(side, 2.79, 0.01, 0.12, 0.58, 1.1, wood);
    }
    block(0., 2.92, front, 3.62, 0.32, 0.12, wood);
    if base.id == "bay-window" {
        block(0., 0.56, front, 3.62, 0.76, 0.12, wood)
    }
    if base.id == "bay-entry" {
        for x in [-1.42, 1.42] {
            block(x, 1.48, front, 0.78, 2.6, 0.12, wood)
        }
    }
    if !furnished {
        return model;
    }
    block(0., 3.035, -0.4, 1.45, 0.07, 0.33, "#ffe3a5");
    let shift = if index % 4 < 2 { -0.27 } else { 0.27 };
    // Reserve the front cross-aisle. Keep furniture against the back elevation.
    let alternate = index % 4 >= 2;
    if index / 4 != 3 && index / 4 != 5 {
        block(
            0.,
            0.185,
            0.,
            3.74,
            0.009,
            if balcony { 1.68 } else { 2.96 },
            "#9a8065",
        );
    }
    match index / 4 {
        0 => {
            block(shift, 0.4, -1.34, 2.42, 0.44, 0.85, cloth);
            block(shift, 0.87, -1.69, 2.42, 0.65, 0.21, cloth);
            for x in [-1.1, 1.1] {
                block(shift + x, 0.7, -1.27, 0.21, 0.32, 0.71, cloth)
            }
            block(shift, 0.195, -0.31, 2.62, 0.025, 1.42, "#af8559");
            block(shift, 0.4, -0.43, 0.88, 0.38, 0.43, wood);
            block(shift, 0.62, -0.43, 1.15, 0.07, 0.55, ivory);
            block(shift, 1.87, -1.84, 1.31, 0.78, 0.06, ink);
            block(shift, 1.87, -1.8, 1.18, 0.65, 0.035, cloth);
            for x in [-0.62, 0., 0.62] {
                block(x + shift, 0.79, -1.5, 0.55, 0.36, 0.18, ivory)
            }
            if alternate {
                block(-1.5, 0.68, -1.12, 0.32, 1., 0.32, wood);
                block(-1.5, 1.34, -1.12, 0.44, 0.37, 0.44, ivory);
            }
        }
        1 => {
            block(0., 0.37, -1.07, 2.18, 0.38, 1.48, wood);
            block(0., 0.68, -1.07, 2.11, 0.24, 1.44, ivory);
            block(-0.26, 0.83, -1.07, 1.6, 0.1, 1.45, cloth);
            for z in [-1.42, -0.73] {
                block(0.8, 0.88, z, 0.38, 0.15, 0.58, "#fff3dc")
            }
            block(1.44, 0.5, -1.48, 0.49, 0.64, 0.51, wood);
            block(1.44, 1., -1.48, 0.09, 0.37, 0.09, ink);
            block(1.44, 1.23, -1.48, 0.37, 0.34, 0.37, "#ffda91");
        }
        2 => {
            for x in [-0.86, 0.86] {
                if alternate && x < 0. {
                    block(x, 1.12, -1.57, 1.48, 1.88, 0.5, wood);
                    for shelf in 0..3 {
                        let y = 0.72 + shelf as f32 * 0.54;
                        block(x, y, -1.28, 1.38, 0.44, 0.12, ink);
                        for j in 0..3 {
                            block(
                                x - 0.45 + j as f32 * 0.37,
                                y,
                                -1.2,
                                0.31,
                                0.36,
                                0.16,
                                [cloth, ivory, wood][j],
                            );
                        }
                    }
                    continue;
                }
                block(x, 0.52, -1.39, 1.38, 0.68, 0.56, wood);
                block(x, 0.92, -1.39, 1.58, 0.09, 0.75, ivory);
                block(x, 1.1, -1.49, 0.1, 0.29, 0.09, ink);
                block(x, 1.39, -1.49, 0.74, 0.43, 0.085, ink);
                block(x, 1.39, -1.44, 0.67, 0.36, 0.02, "#62969c");
                block(x, 0.984, -1.17, 0.52, 0.035, 0.17, ink);
                block(x + 0.51, 1.06, -1.24, 0.12, 0.19, 0.12, cloth);
                block(x, 2.06, -1.8, 1.31, 0.09, 0.16, wood);
                for j in 0..3 {
                    block(
                        x - 0.52 + j as f32 * 0.12,
                        2.26,
                        -1.81,
                        0.10,
                        0.32,
                        0.12,
                        [cloth, wood, ivory][j],
                    );
                }
                block(x, 0.45, -0.72, 0.19, 0.54, 0.19, ink);
                block(x, 0.73, -0.72, 0.53, 0.14, 0.48, cloth);
                block(x, 1., -0.51, 0.53, 0.57, 0.09, cloth);
            }
        }
        3 => {
            block(0., 1.47, -1.8, 3.41, 2.58, 0.14, wood);
            for row in 0..4 {
                let y = 0.56 + row as f32 * 0.56;
                block(0., y, -1.59, 3.45, 0.07, 0.45, ivory);
                for col in 0..5 {
                    if (col + 2 * row + index as usize) % 7 == 0 {
                        continue;
                    }
                    block(
                        -1.26 + col as f32 * 0.63,
                        y + 0.2,
                        -1.57,
                        0.5,
                        0.32,
                        0.29,
                        [cloth, "#b48148", ink][(row + col + index as usize) % 3],
                    )
                }
            }
            block(shift, 0.66, -0.38, 2.16, 0.96, 0.55, wood);
            block(shift, 1.18, -0.38, 2.31, 0.08, 0.65, ivory);
            block(shift + 0.62, 1.34, -0.38, 0.36, 0.25, 0.28, ink);
        }
        4 => {
            for x in [-0.43, 0.43] {
                block(x, 1.37, -1.82, 0.84, 2.38, 0.08, "#777e80")
            }
            block(0., 2.68, -1.81, 0.5, 0.16, 0.08, ink);
            block(1.34, 0.7, -1.14, 0.8, 1.04, 0.65, wood);
            block(1.34, 1.25, -1.14, 0.92, 0.09, 0.74, ivory);
            block(-1.42, 0.47, -1.27, 0.55, 0.58, 0.55, wood);
            block(-1.42, 1., -1.27, 0.64, 0.72, 0.64, "#60744b");
        }
        _ => {
            for x in [-1.08, 0., 1.08] {
                block(x, 1.31, -1.37, 0.92, 2.26, 0.78, ink);
                for y in [0.77, 1.28, 1.79] {
                    block(x, y, -0.96, 0.78, 0.41, 0.07, "#798486");
                    block(x + 0.22, y, -0.91, 0.16, 0.06, 0.04, "#85d7ab")
                }
            }
        }
    }
    model
}
