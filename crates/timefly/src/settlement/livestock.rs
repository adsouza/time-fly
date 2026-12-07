//! Livestock in farm stockyards. The pen's building owns the animals, so they
//! stream, hide and unload with it. Which animals a farm keeps follows
//! [`herded`]: no pen is laid out where none were herded yet.
use super::tiles::PlacedBuilding;
use crate::geometry::{Builder, coloured_mesh, oval, taper};
use crate::terrain::TERRAIN_LAYER;
use bevy::{
    camera::visibility::{RenderLayers, VisibilityRange},
    light::NotShadowCaster,
    prelude::*,
};
use timefly_core::{
    geo::{geo_to_latlon, render_to_geo},
    settlement::{
        architecture::Design,
        farms::{Livestock, herded},
    },
    worldgen::generate::RegionGrid,
};

/// Coats per species, mixed by each animal's seed.
const COATS: usize = 3;

#[derive(Resource)]
pub(super) struct LivestockAssets {
    /// `[species][coat]`, in [`Livestock`] order.
    meshes: [[Handle<Mesh>; COATS]; 3],
    hide: Handle<StandardMaterial>,
}

pub(super) fn load(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let cattle = [[118, 74, 44], [38, 34, 32], [222, 212, 190]];
    let sheep = [[226, 219, 199], [214, 205, 182], [92, 84, 76]];
    let llama = [[236, 228, 210], [146, 98, 62], [64, 50, 42]];
    commands.insert_resource(LivestockAssets {
        meshes: [
            cattle.map(|c| meshes.add(cow(c))),
            sheep.map(|c| meshes.add(ewe(c))),
            llama.map(|c| meshes.add(alpaca(c))),
        ],
        hide: materials.add(StandardMaterial {
            perceptual_roughness: 0.9,
            emissive: crate::ships::shade_floor_emissive(Color::srgb(0.45, 0.4, 0.35)),
            ..default()
        }),
    });
}

const DARK: [u8; 3] = [36, 30, 27];

// Each faces +X with its hooves at y = 0, in metres.
fn legs(b: &mut Builder, x: f32, z: f32, top: f32, r: f32) {
    for sx in [-x, x] {
        for sz in [-z, z] {
            taper(b, Vec3::new(sx, top, sz), Vec3::new(sx, 0., sz), r, r * 0.7);
        }
    }
}

fn cow(coat: [u8; 3]) -> Mesh {
    let (mut body, mut dark) = (Builder::default(), Builder::default());
    oval(
        &mut body,
        Vec3::new(0., 1.0, 0.),
        Vec3::new(0.95, 0.4, 0.34),
    );
    taper(
        &mut body,
        Vec3::new(0.7, 1.12, 0.),
        Vec3::new(1.05, 1.08, 0.),
        0.24,
        0.17,
    );
    oval(
        &mut body,
        Vec3::new(1.18, 1.02, 0.),
        Vec3::new(0.27, 0.18, 0.15),
    );
    legs(&mut body, 0.62, 0.2, 0.86, 0.09);
    taper(
        &mut body,
        Vec3::new(-0.92, 1.22, 0.),
        Vec3::new(-1.08, 0.5, 0.),
        0.035,
        0.02,
    );
    oval(
        &mut dark,
        Vec3::new(1.4, 0.98, 0.),
        Vec3::new(0.09, 0.1, 0.12),
    );
    for z in [-1., 1.] {
        taper(
            &mut dark,
            Vec3::new(1.08, 1.17, 0.1 * z),
            Vec3::new(1.12, 1.3, 0.22 * z),
            0.03,
            0.012,
        );
        for x in [-0.62, 0.62] {
            oval(
                &mut dark,
                Vec3::new(x, 0.05, 0.2 * z),
                Vec3::new(0.08, 0.06, 0.08),
            );
        }
    }
    coloured_mesh([(body, coat), (dark, DARK)])
}

fn ewe(fleece: [u8; 3]) -> Mesh {
    let (mut wool, mut dark) = (Builder::default(), Builder::default());
    oval(
        &mut wool,
        Vec3::new(0., 0.64, 0.),
        Vec3::new(0.55, 0.3, 0.28),
    );
    oval(
        &mut dark,
        Vec3::new(0.6, 0.76, 0.),
        Vec3::new(0.17, 0.12, 0.1),
    );
    legs(&mut dark, 0.33, 0.14, 0.48, 0.045);
    coloured_mesh([(wool, fleece), (dark, DARK)])
}

fn alpaca(fleece: [u8; 3]) -> Mesh {
    let (mut wool, mut dark) = (Builder::default(), Builder::default());
    oval(
        &mut wool,
        Vec3::new(0., 0.98, 0.),
        Vec3::new(0.58, 0.28, 0.24),
    );
    taper(
        &mut wool,
        Vec3::new(0.42, 1.06, 0.),
        Vec3::new(0.58, 1.66, 0.),
        0.13,
        0.1,
    );
    oval(
        &mut wool,
        Vec3::new(0.7, 1.72, 0.),
        Vec3::new(0.17, 0.1, 0.09),
    );
    legs(&mut wool, 0.38, 0.15, 0.82, 0.06);
    for z in [-1., 1.] {
        taper(
            &mut dark,
            Vec3::new(0.62, 1.8, 0.05 * z),
            Vec3::new(0.6, 1.93, 0.07 * z),
            0.025,
            0.01,
        );
    }
    coloured_mesh([(wool, fleece), (dark, DARK)])
}

/// The animal each stockyard among `buildings` (region-local) keeps on `grid`,
/// by building index.
pub(super) fn pens(
    grid: &RegionGrid,
    buildings: &[PlacedBuilding],
) -> std::collections::BTreeMap<usize, Livestock> {
    let frame = grid.spec.frame();
    let age = grid.spec.snapshot.0;
    buildings
        .iter()
        .enumerate()
        .filter(|(_, b)| Design::from_form(b.building.form) == Some(Design::Stockyard))
        .filter_map(|(i, b)| {
            let [x, z] = b.building.footprint.centre;
            let (lat, lon) = geo_to_latlon(render_to_geo(frame.local_to_dir(x, z)));
            let kinds = herded(lat, lon, age);
            (!kinds.is_empty()).then(|| (i, kinds[b.seed as usize % kinds.len()]))
        })
        .collect()
}

fn mix(mut n: u32) -> u32 {
    n = (n ^ (n >> 16)).wrapping_mul(0x7feb352d);
    n = (n ^ (n >> 15)).wrapping_mul(0x846ca68b);
    n ^ (n >> 16)
}

/// Spots (x, z in metres from the pen's centre, along its axes) and headings
/// for a pen of half-size `half`, kept off the fence and from each other.
fn spots(kind: Livestock, half: [f32; 2], seed: u32) -> Vec<(Vec2, f32)> {
    let (count, gap, body) = match kind {
        Livestock::Cattle => (3 + mix(seed) % 3, 2.6, 1.3),
        Livestock::Sheep => (6 + mix(seed) % 5, 1.3, 0.7),
        Livestock::Llama => (4 + mix(seed) % 3, 1.6, 0.8),
    };
    let room = Vec2::new(half[0] - body - 0.4, half[1] - body - 0.4);
    let mut out: Vec<(Vec2, f32)> = Vec::new();
    for i in 0..count * 8 {
        if out.len() as u32 >= count || room.min_element() <= 0. {
            break;
        }
        let r = mix(seed.wrapping_add(i * 7919));
        let unit = |shift: u32| ((r >> shift) % 1000) as f32 / 999. * 2. - 1.;
        let p = Vec2::new(unit(0) * room.x, unit(10) * room.y);
        if out.iter().all(|(q, _)| q.distance(p) > gap) {
            out.push((p, (r % 628) as f32 * 0.01));
        }
    }
    out
}

/// Stand the pen's animals inside `building`'s fence, under a pivot that undoes
/// the building's nonuniform scale so they keep their size in metres.
pub(super) fn stock(
    commands: &mut Commands,
    assets: &LivestockAssets,
    building: Entity,
    b: &PlacedBuilding,
    kind: Livestock,
) {
    let scale = super::meshes::building_transform(&b.building, b.ground_m).scale;
    // The building stands embedded; the animals stand on its lowest ground.
    let pivot = commands
        .spawn((
            Transform::from_translation(Vec3::Y * super::tiles::BUILDING_EMBED_M / scale.y)
                .with_scale(scale.recip()),
            Visibility::Inherited,
            ChildOf(building),
        ))
        .id();
    let half = b.building.footprint.half.map(|h| h as f32);
    for (i, (p, yaw)) in spots(kind, half, b.seed).into_iter().enumerate() {
        let coat = mix(b.seed ^ i as u32) as usize % COATS;
        let mut animal = commands.spawn((
            Mesh3d(assets.meshes[kind as usize][coat].clone()),
            MeshMaterial3d(assets.hide.clone()),
            Transform::from_xyz(p.x, 0., p.y).with_rotation(Quat::from_rotation_y(yaw)),
            ChildOf(pivot),
            RenderLayers::layer(TERRAIN_LAYER),
            VisibilityRange {
                start_margin: 0.0..0.0,
                end_margin: 120.0..150.0,
                use_aabb: false,
            },
        ));
        if kind == Livestock::Sheep {
            animal.insert(NotShadowCaster);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn animals_fit_inside_the_fence_and_apart() {
        for kind in [Livestock::Cattle, Livestock::Sheep, Livestock::Llama] {
            for seed in 0..32 {
                let s = spots(kind, [9., 7.], seed);
                assert!(s.len() >= 3, "{kind:?} {seed}");
                for (i, (p, _)) in s.iter().enumerate() {
                    assert!(p.x.abs() < 8. && p.y.abs() < 6.);
                    assert!(s[..i].iter().all(|(q, _)| q.distance(*p) > 1.2));
                }
            }
        }
        for mesh in [cow([1; 3]), ewe([1; 3]), alpaca([1; 3])] {
            assert!(mesh.count_vertices() > 0);
        }
    }
}
