//! Small orthographic construction previews. Each primitive uses its oriented box.
use super::*;
use base64::{Engine, engine::general_purpose::STANDARD};

#[derive(Deserialize, Default, Clone, Copy)]
#[serde(rename_all = "snake_case")]
pub enum View {
    #[default]
    Iso,
    Front,
    Top,
}

impl View {
    fn project(self, [x, y, z]: V) -> V {
        match self {
            Self::Front => [-x, -y, -z],
            Self::Top => [x, z, y],
            Self::Iso => [
                (-x - z) * std::f32::consts::FRAC_1_SQRT_2,
                (x - z - 2. * y) * 0.408248,
                (x + y - z) * 0.57735,
            ],
        }
    }
}

struct Block {
    center: V,
    axes: [V; 3],
    rgb: [u8; 3],
    owner: usize,
}

fn draw_face(
    image: &mut [u8],
    depth: &mut [f32],
    owners: &mut [u16],
    width: usize,
    block: &Block,
    axis: usize,
) {
    let height = depth.len() / width;
    let a = block.axes[axis];
    let b = block.axes[(axis + 1) % 3];
    let c = block.axes[(axis + 2) % 3];
    let det = b[0] * c[1] - b[1] * c[0];
    if det.abs() < 0.001 {
        return;
    }
    let center: V = std::array::from_fn(|i| block.center[i] + a[i] * a[2].signum());
    let extent = |i: usize| b[i].abs() + c[i].abs();
    let shade = [0.72, 1.12, 0.91][axis];
    let color = block.rgb.map(|channel| (channel as f32 * shade) as u8);
    for y in (center[1] - extent(1)) as usize..height.min((center[1] + extent(1)).ceil() as usize) {
        for x in
            (center[0] - extent(0)) as usize..width.min((center[0] + extent(0)).ceil() as usize)
        {
            let dx = x as f32 + 0.5 - center[0];
            let dy = y as f32 + 0.5 - center[1];
            let u = (dx * c[1] - dy * c[0]) / det;
            let v = (dy * b[0] - dx * b[1]) / det;
            if u.abs() > 1. || v.abs() > 1. {
                continue;
            }
            let index = y * width + x;
            let z = center[2] + u * b[2] + v * c[2];
            if z > depth[index] {
                depth[index] = z;
                owners[index] = block.owner as u16;
                image[index * 3..index * 3 + 3].copy_from_slice(&color);
            }
        }
    }
}

// Approximate soft contact shading in screen space. No second scene or shadow map.
fn light_pixels(image: &mut [u8], depth: &[f32], width: usize, scale: f32) {
    let height = depth.len() / width;
    for (index, pixel) in image.chunks_exact_mut(3).enumerate() {
        let z = depth[index];
        if !z.is_finite() {
            continue;
        }
        let x = index % width;
        let y = index / width;
        let mut occlusion = 0.;
        for radius in [1usize, 3, 6] {
            if x < radius || x + radius >= width || y < radius || y + radius >= height {
                continue;
            }
            let vertical = width * radius;
            for (neighbor, weight) in [
                (index - vertical, 1.5),
                (index - radius, 1.25),
                (index + radius, 0.75),
                (index + vertical, 0.5),
            ] {
                let dz = (depth[neighbor] - z) * scale;
                if dz > radius as f32 * 0.85 && dz < 32. {
                    occlusion += weight * (1. - dz / 32.);
                }
            }
        }
        let sky = 1. - y as f32 / height as f32;
        let gain = (1.06 + 0.13 * sky) * (1. - 0.045 * occlusion);
        for (channel, tint) in pixel.iter_mut().zip([1.04, 1., 0.98]) {
            *channel = (*channel as f32 * gain * tint) as u8;
        }
    }
}

fn render(
    objects: &[&Object],
    lighting: bool,
    view: View,
    width: usize,
    height: usize,
) -> Result<(Vec<u8>, Vec<String>)> {
    // Stream both passes. Scratch pixels depend on preview resolution, not part count.
    let mut lo = [f32::INFINITY; 2];
    let mut hi = [f32::NEG_INFINITY; 2];
    let mut sources = Vec::with_capacity(objects.len());
    for o in objects {
        let parts = if o.heights.is_empty() {
            std::borrow::Cow::Borrowed(facade::model(o)?.parts.as_slice())
        } else {
            // Compact CPU preview of the terrain. The GPU uses the full triangular grid.
            let mut tiles = Vec::with_capacity(256);
            for z in 0..16 {
                for x in 0..16 {
                    let side=o.heights.len().isqrt();let y=o.heights[((z*2+1)*side+x*2+1)*((side-1)/32)];
                    tiles.push(Part {
                        shape: "box".into(),
                        p: [(x as f32 - 7.5) * 6.25, y, (z as f32 - 7.5) * 6.25],
                        s: [6.25, 0.05, 6.25],
                        r: [0.; 3],
                        color: "#69794e".into(),
                    });
                }
            }
            std::borrow::Cow::Owned(tiles)
        };
        sources.push((*o, parts));
    }
    let blocks = || {
        sources.iter().enumerate().flat_map(|(owner, (o, model))| {
            model.iter().map(move |part| {
                let center = view.project(world_center(o, part));
                let axes = std::array::from_fn(|axis| {
                    let mut v = [0.; 3];
                    v[axis] = part.s[axis] * o.scale * 0.5;
                    view.project(rotate_y(rotate_part(v, part.r), o.yaw))
                });
                (
                    Block {
                        center,
                        axes,
                        rgb: [0; 3],
                        owner,
                    },
                    biome::color(o,part),
                )
            })
        })
    };
    for (block, _) in blocks() {
        for i in 0..2 {
            let extent = block.axes.iter().map(|a| a[i].abs()).sum::<f32>();
            lo[i] = lo[i].min(block.center[i] - extent);
            hi[i] = hi[i].max(block.center[i] + extent);
        }
    }
    let mut image = [31, 39, 44].repeat(width * height);
    let mut depth = vec![f32::NEG_INFINITY; width * height];
    let mut owners = vec![u16::MAX; width * height];
    let scale = 0.91 * (width as f32 / (hi[0] - lo[0])).min(height as f32 / (hi[1] - lo[1]));
    for (mut block, hex) in blocks() {
        block.rgb = std::array::from_fn(|i| {
            u8::from_str_radix(&hex[1 + i * 2..3 + i * 2], 16).unwrap_or(128)
        });
        for (i, dimension) in [width, height].into_iter().enumerate() {
            block.center[i] =
                (block.center[i] - (lo[i] + hi[i]) * 0.5) * scale + dimension as f32 * 0.5;
            for axis in &mut block.axes {
                axis[i] *= scale;
            }
        }
        for axis in 0..3 {
            draw_face(&mut image, &mut depth, &mut owners, width, &block, axis);
        }
    }
    if lighting {
        light_pixels(&mut image, &depth, width, scale);
    }
    let mut counts = vec![0usize; objects.len()];
    for owner in owners {
        if owner != u16::MAX {
            counts[owner as usize] += 1;
        }
    }
    let mut visible: Vec<_> = counts
        .into_iter()
        .enumerate()
        .filter(|(_, n)| *n > 0)
        .collect();
    visible.sort_unstable_by_key(|&(id, n)| (std::cmp::Reverse(n), id));
    Ok((
        image,
        visible
            .iter()
            .take(6)
            .map(|(id, _)| objects[*id].id.clone())
            .collect(),
    ))
}

fn encode(mut data: Value, image: &[u8], width: u16, height: u16) -> Result<Value> {
    let mut bytes = Vec::new();
    jpeg_encoder::Encoder::new(&mut bytes, 76)
        .encode(image, width, height, jpeg_encoder::ColorType::Rgb)
        .map_err(|_| "Preview encoding failed")?;
    data["pixels"] = json!([width, height]);
    data["jpeg_bytes"] = json!(bytes.len());
    data["geometry"] = json!("oriented boxes");
    data["_jpeg"] = json!(STANDARD.encode(bytes));
    Ok(data)
}

pub fn scene(
    project: &Project,
    id: Option<&str>,
    view: View,
    lighting: bool,
    data: Value,
) -> Result<Value> {
    let objects: Vec<_> = match id {
        Some(id) => vec![
            project
                .objects
                .get(id)
                .ok_or("Unknown object in this scene.")?,
        ],
        None => project.objects.values().collect(),
    };
    render_objects(&objects, view, lighting, data)
}

pub fn selection(
    project: &Project,
    ids: &[String],
    view: View,
    lighting: bool,
    mut data: Value,
) -> Result<Value> {
    if ids.is_empty() || ids.len() > 256 || ids.iter().collect::<BTreeSet<_>>().len() != ids.len() {
        return Err("Preview 1 to 256 distinct objects".into());
    }
    let objects = ids
        .iter()
        .map(|id| {
            project
                .objects
                .get(id)
                .ok_or("Unknown selection member".to_string())
        })
        .collect::<Result<Vec<_>>>()?;
    data["selected_count"] = json!(objects.len());
    render_objects(&objects, view, lighting, data)
}

fn render_objects(
    objects: &[&Object],
    view: View,
    lighting: bool,
    mut data: Value,
) -> Result<Value> {
    let (image, visible) = render(objects, lighting, view, 320, 208)?;
    data["view"] = json!(match view {
        View::Iso => "iso",
        View::Front => "front",
        View::Top => "top",
    });
    data["lighting"] = json!(lighting);
    data["visible_ids"] = json!(visible);
    encode(data, &image, 320, 208)
}

pub fn sheet(project: &Project, data: Value) -> Result<Value> {
    let entries = data["matches"].as_array().ok_or("Missing matches")?;
    if entries.is_empty() {
        return Ok(data);
    }
    let width = entries.len() * 112;
    let mut image = vec![0; width * 112 * 3];
    for (index, entry) in entries.iter().enumerate() {
        let id = entry["id"].as_str().ok_or("Missing asset ID")?;
        let single = Object::new("preview", id, [0.; 3]);
        let objects = if entry["kind"] == "kit" {
            library::kits()[id].members.iter().collect()
        } else if entry["kind"] == "assembly" {
            project.assemblies[id].members.iter().collect()
        } else {
            vec![&single]
        };
        let (tile, _) = render(&objects, false, View::Iso, 112, 112)?;
        for (row, pixels) in tile.chunks_exact(336).enumerate() {
            let start = (row * width + index * 112) * 3;
            image[start..start + 336].copy_from_slice(pixels);
        }
    }
    encode(data, &image, width as u16, 112)
}

pub fn thumbnail(id: &str) -> Result<Vec<u8>> {
    let object = Object::new("thumbnail", id, [0.; 3]);
    let (image, _) = render(&[&object], true, View::Iso, 112, 112)?;
    let mut bytes = Vec::new();
    jpeg_encoder::Encoder::new(&mut bytes, 80)
        .encode(&image, 112, 112, jpeg_encoder::ColorType::Rgb)
        .map_err(|_| "Thumbnail encoding failed")?;
    Ok(bytes)
}
