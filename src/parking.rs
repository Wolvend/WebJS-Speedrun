//! Single-loaded parking courts. Coordinates are normalized to the terrain.
use super::*;
#[derive(Debug, Clone, Copy, Default, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Mode {
    #[default]
    Auto,
    None,
    Retail,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Lot {
    x: f32,
    z: f32,
    front: f32,
    bays: usize,
    bay: f32,
    dir: i8,
}
pub fn valid(o: &Object) -> bool {
    o.parking.is_empty()
        || (!o.roads.is_empty()
            && o.parking.len() <= 144
            && o.parking.iter().all(|l| {
                (3..=8).contains(&l.bays)
                    && range(l.x, 0., 1.)
                    && range(l.z, 0., 1.)
                    && range(l.front, 0., 1.)
                    && range(l.bay, 0., 0.4)
                    && matches!(l.dir, -1 | 1)
            }))
}
pub fn add(
    objects: &mut Objects,
    ground: &mut Object,
    r: &world::Recipe,
    map: &mut [f32],
    i: usize,
    j: usize,
    pitch: f32,
) -> Result<bool> {
    let span = pitch * r.cells as f32;
    let dir = if j % 3 == 0 { 1i8 } else { -1 };
    let x = (i as f32 + 0.5) * pitch;
    let z = (j as f32 + 0.5) * pitch;
    let front = z + pitch * dir as f32;
    let bays = ((pitch * 0.79 / 2.65) as usize).min(8);
    if bays < 3
        || !ground.roads.iter().any(|road| {
            matches!(
                road.kind,
                ecology::Kind::Residential | ecology::Kind::HighStreet
            ) && (road.points[0][1] * span - front).abs() < 0.01
                && road.points[0][0] * span <= x
                && road.points[1][0] * span >= x
        })
    {
        return Ok(false);
    }
    let bay = 2.65;
    let y = world::sample(map, 33, x / span, z / span);
    let half = bays as f32 * bay * 0.5;
    let row = z - 2.65 * dir as f32;
    let lo = |a: f32| ((a / span * 32.).floor() as usize).min(32);
    let hi = |a: f32| ((a / span * 32.).ceil() as usize).min(32);
    for iz in lo(row - 2.25)..=hi(row + 2.25) {
        for ix in lo(x - half)..=hi(x + half) {
            map[iz * 33 + ix] = y;
        }
    }
    ground.parking.push(Lot {
        x: x / span,
        z: z / span,
        front: front / span,
        bays,
        bay: bay / span,
        dir,
    });
    let mut cars = 0;
    for slot in 0..bays {
        let t = world::hash(r.seed ^ 3291, i * 16 + slot, j);
        if t > 0.18 + 0.54 * r.density || cars >= 3 || !r.detailed.unwrap_or(true) {
            continue;
        }
        let px = x - half + (slot as f32 + 0.5) * bay;
        let mut car = Object::new(
            &format!("{}-p{i}-{j}-{slot}", r.id),
            "compact-car",
            [
                r.origin[0] + px - span / 2.,
                r.origin[1] + y,
                r.origin[2] + row - span / 2.,
            ],
        );
        car.yaw = if (dir == 1) == (t < 0.14) { 180. } else { 0. };
        car.position[1] -= bounds(&car)?.0[1] - car.position[1];
        insert(objects, car)?;
        cars += 1;
    }
    Ok(true)
}
