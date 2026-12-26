//! Small service clusters tucked against occupied buildings along alleys.
use super::*;
use ecology::{Kind, Street};
use world::{Recipe, hash, sample};

type Footprint = (V, V);
type Cell = (isize, isize);

struct Segment {
    start: [f32; 2],
    end: [f32; 2],
    half_width: f32,
    kind: Kind,
}

impl Segment {
    fn nearest(&self, [x, z]: [f32; 2]) -> [f32; 2] {
        let dx = self.end[0] - self.start[0];
        let dz = self.end[1] - self.start[1];
        let t = (((x - self.start[0]) * dx + (z - self.start[1]) * dz)
            / (dx * dx + dz * dz).max(f32::EPSILON))
        .clamp(0., 1.);
        [self.start[0] + t * dx, self.start[1] + t * dz]
    }

    fn distance(&self, [x, z]: [f32; 2]) -> f32 {
        let q = self.nearest([x, z]);
        (q[0] - x).hypot(q[1] - z)
    }
}

fn overlaps((a, b): Footprint, (c, d): Footprint) -> bool {
    [0, 2]
        .into_iter()
        .all(|i| a[i] < d[i] + 0.10 && c[i] < b[i] + 0.10)
}

fn eligible(kind: &str) -> Result<bool> {
    Ok(matches!(
        prefab(kind)?.category.as_str(),
        "Neighborhood" | "Main street" | "World assemblies" | "Flood district"
    ) && !matches!(
        kind,
        "chiller-bank" | "bridge-span" | "railway-pier" | "canal-wall"
    ))
}

pub fn populate(
    objects: &mut Objects,
    r: &Recipe,
    map: &[f32],
    roads: &[Street],
    span: f32,
) -> Result<()> {
    if !roads.iter().any(|road| road.kind == Kind::Alley) {
        return Ok(());
    }
    let spacing = span / r.cells as f32;
    let west = r.origin[0] - span * 0.5;
    let north = r.origin[2] - span * 0.5;
    let world = |[x, z]: [f32; 2]| [west + span * x, north + span * z];
    let segments: Vec<_> = roads
        .iter()
        .flat_map(|road| {
            road.points.windows(2).map(move |p| Segment {
                start: world(p[0]),
                end: world(p[1]),
                half_width: road.width * 0.5,
                kind: road.kind,
            })
        })
        .collect();

    // Generated buildings fit inside their lots. Index nearby scene furniture too,
    // then compute its actual footprint only when a candidate can reach it.
    let cell = |x: f32, z: f32| {
        (
            ((x - west) / spacing).floor() as isize,
            ((z - north) / spacing).floor() as isize,
        )
    };
    let mut occupancy: BTreeMap<Cell, Vec<&str>> = BTreeMap::new();
    for o in objects.values().filter(|o| o.prefab != "terrain-patch") {
        occupancy
            .entry(cell(o.position[0], o.position[2]))
            .or_default()
            .push(&o.id);
    }
    let mut cached: BTreeMap<&str, Footprint> = BTreeMap::new();
    let mut additions = Vec::<(Object, Footprint)>::new();
    let limit = 56.min(MAX_OBJECTS.saturating_sub(objects.len()).saturating_sub(1));
    let clusters = [
        ["barrel", "tool-crate"],
        ["utility-cart", "tool-crate"],
        ["barrel", "barrel"],
    ];

    'sites: for j in 0..r.cells {
        for i in 0..r.cells {
            if additions.len() >= limit {
                break 'sites;
            }
            let rand = |salt| hash(r.seed ^ salt, i, j);
            if rand(121) > 0.57 * r.density {
                continue;
            }
            let host_id = format!("{}-{i}-{j}", r.id);
            let Some(host) = objects.get(&host_id) else {
                continue;
            };
            if !eligible(&host.prefab)? {
                continue;
            }
            let [nx, _, nz] = rotate_y([0., 0., 1.], host.yaw);
            let (tx, tz) = (nz, -nx);
            let lot_center = [
                west + (i as f32 + 0.5) * spacing,
                north + (j as f32 + 0.5) * spacing,
            ];
            let (lo, hi) = bounds(host)?;
            let [hx, hz] = [(lo[0] + hi[0]) * 0.5, (lo[2] + hi[2]) * 0.5];
            let (rx, rz) = ((hi[0] - lo[0]) * 0.5, (hi[2] - lo[2]) * 0.5);
            let reach = rx * nx.abs() + rz * nz.abs();
            let flank = rx * tx.abs() + rz * tz.abs();
            let beside_alley = segments.iter().filter(|s| s.kind == Kind::Alley).any(|s| {
                let [x, z] = s.nearest([hx, hz]);
                let (dx, dz) = (x - hx, z - hz);
                let distance = dx.hypot(dz);
                distance < reach + spacing * 0.44 && dx * nx + dz * nz > distance * 0.72
            });
            if !beside_alley {
                continue;
            }
            cached.insert(&host.id, (lo, hi));
            let group = clusters[(rand(125) * clusters.len() as f32) as usize];
            let sign = if rand(126) < 0.5 { -1. } else { 1. };
            let (u, v) = (i as isize, j as isize);

            'props: for (k, kind) in group.into_iter().enumerate().take(limit - additions.len()) {
                let id = format!("{}-s{i}-{j}-{k}", r.id);
                let mut item = Object::new(&id, kind, [0.; 3]);
                item.yaw = host.yaw + 180. + (rand(128 + k as u32) - 0.5) * 18.;
                item.scale = 0.88 + rand(132 + k as u32) * 0.22;
                let (a, b) = bounds(&item)?;
                let (sx, sz) = ((b[0] - a[0]) * 0.5, (b[2] - a[2]) * 0.5);
                let clearance = reach + sx * nx.abs() + sz * nz.abs() + 0.16;
                let offset = sign * (flank * 0.59 - k as f32 * 0.93);
                let x = hx + nx * clearance + tx * offset;
                let z = hz + nz * clearance + tz * offset;
                if (x - lot_center[0]).abs() + sx + 0.12 > spacing * 0.5
                    || (z - lot_center[1]).abs() + sz + 0.12 > spacing * 0.5
                    || segments
                        .iter()
                        .any(|s| s.distance([x, z]) < s.half_width + sx.hypot(sz) + 0.25)
                {
                    continue;
                }
                let surface = sample(map, 33, (x - west) / span, (z - north) / span);
                item.position = [
                    x - (a[0] + b[0]) * 0.5,
                    r.origin[1] + surface - a[1],
                    z - (a[2] + b[2]) * 0.5,
                ];
                let footprint = (
                    [x - sx, item.position[1] + a[1], z - sz],
                    [x + sx, item.position[1] + b[1], z + sz],
                );
                if additions
                    .iter()
                    .any(|(_, other)| overlaps(footprint, *other))
                {
                    continue;
                }
                for row in v - 1..=v + 1 {
                    for col in u - 1..=u + 1 {
                        for &id in occupancy.get(&(col, row)).into_iter().flatten() {
                            let other = if let Some(&saved) = cached.get(id) {
                                saved
                            } else {
                                let measured = bounds(&objects[id])?;
                                cached.insert(id, measured);
                                measured
                            };
                            if overlaps(footprint, other) {
                                continue 'props;
                            }
                        }
                    }
                }
                additions.push((item, footprint));
            }
        }
    }
    drop(occupancy);
    drop(cached);
    for (item, _) in additions {
        insert(objects, item)?;
    }
    Ok(())
}
