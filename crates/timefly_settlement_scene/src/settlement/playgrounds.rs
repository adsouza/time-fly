//! The playgrounds' equipment ([`timefly_core::settlement::city::playgrounds`]): the core lays each
//! park, the paint its lawn and play area, and this stands the swings, slides, climbing frames,
//! seesaws and the rest on the play area, by its era:
//!
//! - **Timber** (1929): A-frame swings of posts and a beam, plank seats on ropes; a slide of
//!   planks off a platform with a ladder; a jungle gym of poles; a seesaw on a trestle; a sand
//!   pit boxed in boards; a picket fence; benches.
//! - **Painted** (1991, the Present): swings of steel tube painted in a primary colour, rubber
//!   seats on chains; a play tower with a deck, a peaked plastic roof, railing panels, a moulded
//!   slide and a ladder; a roundabout; spring riders; a climbing dome of bars; a seesaw; a
//!   painted railing; benches.
//!
//! The pieces stand in the play area's cells (its quarters at the generated sizes; a mapped play
//! area holds one to eight, by its size), which the seed deals out and turns, each on the ground
//! under it (sampled when the tile is placed, [`PlacedPlayground`]); their posts reach [`SINK_M`]
//! under it. Benches stand on the lawn and trees in its corners where it is wide enough. The seats
//! of the swings move, with children on most of them ([`crate::swings`]).
//!
//! A playground's parts are built only while the camera is within [`SPAWN_M`] of it, one
//! mesh per colour under one entity, and dropped past [`KEEP_M`]: a city of today holds
//! thousands of them, and they are a few metres tall. New York City's animals to climb on share
//! one mesh to a kind.
//!
//! A city core's plaza ([`Era::Plaza`](timefly_core::settlement::city::playgrounds::Era)) is
//! furnished the same way: trees in planters, benches and, on a large one, a fountain. Within
//! [`SPRAY_M`] its fountain sprays ([`spray`]), as a playground's sprinkler does
//! ([`sprinklers::drops`]): like a geyser's eruption, one translucent mesh of drops each, rebuilt
//! each frame, for the [`MAX_SPRAYS`] nearest ([`spray_water`]).

use std::collections::{HashMap, HashSet};

use bevy::asset::RenderAssetUsages;
use bevy::camera::visibility::{NoFrustumCulling, RenderLayers, VisibilityRange};
use bevy::light::NotShadowCaster;
use bevy::math::DVec2;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;

use super::tiles::{SettlementTileKey, SettlementTiles, ShownTile};
use crate::scene::PlantView;
use crate::scene::TERRAIN_LAYER;
use timefly_core::geo::render_to_geo;
use timefly_core::region::grid::RegionGrid;
use timefly_core::settlement::city::play_statues::Animal;
use timefly_core::settlement::skins::peoples_at;
use timefly_geom::people::Skins;
pub use timefly_settlement::playgrounds::*;

/// The playgrounds built near the camera: each one's entity, by its tile's entity and its index
/// in the tile, and the materials, by colour.
#[derive(Default)]
pub(super) struct Drawn {
    built: HashMap<(Entity, usize), Entity>,
    materials: HashMap<Colour, Handle<StandardMaterial>>,
    /// The animals' meshes, each kind's shared by all that stand.
    animals: HashMap<Animal, Handle<Mesh>>,
}

/// Builds the playgrounds within [`SPAWN_M`] of the camera (at most [`BUILT_PER_FRAME`] a
/// frame, nearest first) and drops those past [`KEEP_M`] (module docs).
pub(super) fn draw(
    mut commands: Commands,
    tiles: Res<SettlementTiles>,
    view: Option<Res<PlantView>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut drawn: Local<Drawn>,
) {
    let (Some(view), Some(source)) = (view, tiles.source()) else {
        return;
    };
    let camera = DVec2::new(view.camera_local_m.x, view.camera_local_m.z);
    let mut wanted = HashSet::new();
    let mut queue = Vec::new();
    for tile in tiles.shown.iter() {
        sort_tile(tile, camera, &drawn.built, &mut wanted, &mut queue);
    }
    drawn.built.retain(|id, entity| {
        let keep = wanted.contains(id);
        if !keep {
            commands.entity(*entity).try_despawn();
        }
        keep
    });
    queue.sort_by(|a, b| a.0.total_cmp(&b.0));
    for (_, id, anchor, p) in queue.into_iter().take(BUILT_PER_FRAME) {
        let parent = build(
            &mut commands,
            (&mut meshes, &mut materials),
            &mut drawn,
            (id.0, anchor, p),
            skins_at(p, &source.grid),
        );
        drawn.built.insert(id, parent);
    }
}

/// A playground waiting to be built: its distance from the camera (m), its id (its tile's entity
/// and its index there), its tile's anchor and the playground.
type Queued<'a> = (f64, (Entity, usize), DVec2, &'a PlacedPlayground);

/// Sorts one shown tile's playgrounds: built ones within [`KEEP_M`] of the `camera` are
/// `wanted`; unbuilt ones within [`SPAWN_M`] join the `queue`.
fn sort_tile<'a>(
    (key, tile): (&SettlementTileKey, &'a ShownTile),
    camera: DVec2,
    built: &HashMap<(Entity, usize), Entity>,
    wanted: &mut HashSet<(Entity, usize)>,
    queue: &mut Vec<Queued<'a>>,
) {
    let r = key.rect();
    let anchor = DVec2::new(r.min_m[0], r.min_m[1]);
    for (i, p) in tile.layout.playgrounds.iter().enumerate() {
        let d = DVec2::from(p.play.park.centre).distance(camera);
        let id = (tile.entity, i);
        if built.contains_key(&id) {
            if d <= KEEP_M {
                wanted.insert(id);
            }
        } else if d <= SPAWN_M {
            queue.push((d, id, anchor, p));
        }
    }
}

/// How light and dark the children about `p` are, at the date of its region.
fn skins_at(p: &PlacedPlayground, grid: &RegionGrid) -> Skins {
    let [x, z] = p.play.park.centre;
    let geo = render_to_geo(grid.spec.frame().local_to_dir(x, z));
    Skins(peoples_at(geo, grid.spec.snapshot))
}

/// Builds playground `p` of the tile at `anchor` under the tile's entity: one mesh per colour,
/// its materials shared by colour, and its animals.
fn build(
    commands: &mut Commands,
    (meshes, materials): (&mut Assets<Mesh>, &mut Assets<StandardMaterial>),
    shared: &mut Drawn,
    (tile, anchor, p): (Entity, DVec2, &PlacedPlayground),
    skins: Skins,
) -> Entity {
    let parent = commands
        .spawn((p.transform(anchor), Visibility::Inherited, ChildOf(tile)))
        .id();
    let seats = seats(p, skins);
    if !seats.is_empty() {
        commands.entity(parent).insert(crate::swings::Swings(seats));
    }
    let mut paint = |colour| {
        shared
            .materials
            .entry(colour)
            .or_insert_with(|| materials.add(crate::landmarks::material(colour)))
            .clone()
    };
    let mut spawn = |mesh, material, transform: Transform| {
        commands.spawn((
            Mesh3d(mesh),
            MeshMaterial3d(material),
            transform,
            RenderLayers::layer(TERRAIN_LAYER),
            drawn_range(),
            ChildOf(parent),
        ));
    };
    let parts = model(p);
    for one in animals(p, &parts) {
        let mesh = shared
            .animals
            .entry(one.animal)
            .or_insert_with(|| meshes.add(animal_mesh(one.animal)))
            .clone();
        spawn(mesh, paint(one.paint), one.transform);
    }
    for (colour, builder) in parts {
        spawn(
            meshes.add(builder.mesh()),
            paint(colour),
            Transform::default(),
        );
    }
    parent
}

/// How far off a playground's parts draw: to a sharp end, as the street detail's do. Bevy's
/// dithered fade leaves pixels out of the picture but not out of the depth prepass, so a plaza's
/// far trees showed the sky's clear colour through them (pale blue, over Kitchener's lots).
fn drawn_range() -> VisibilityRange {
    VisibilityRange::abrupt(0.0, FADE_M.end)
}

/// A fountain or a sprinkler sprays within this distance (m) of the camera, fading out over the last
/// [`SPRAY_FADE_M`].
pub const SPRAY_M: f64 = 160.0;
pub const SPRAY_FADE_M: f64 = 40.0;
/// The most spraying at once (the nearest).
pub const MAX_SPRAYS: usize = 4;

/// What is spraying: each one's mesh entity and mesh, by its playground's id, and their
/// shared material.
#[derive(Default)]
pub(super) struct Sprays {
    drawn: HashMap<(Entity, usize), (Entity, Handle<Mesh>)>,
    material: Option<Handle<StandardMaterial>>,
}

/// Sprays the nearest fountains and sprinklers (module docs), dropping those that fall out of
/// range.
pub(super) fn spray_water(
    mut commands: Commands,
    tiles: Res<SettlementTiles>,
    view: Option<Res<PlantView>>,
    time: Res<Time>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut sprays: Local<Sprays>,
) {
    let near = nearest_water(&tiles, view.as_deref());
    let keep: HashSet<_> = near.iter().map(|n| n.1).collect();
    sprays.drawn.retain(|id, (entity, _)| {
        let kept = keep.contains(id);
        if !kept {
            commands.entity(*entity).try_despawn();
        }
        kept
    });
    let t = time.elapsed_secs();
    for entry in near {
        update_spray(
            &mut commands,
            (&mut meshes, &mut materials),
            &mut sprays,
            t,
            entry,
        );
    }
}

/// The [`MAX_SPRAYS`] nearest plazas and playgrounds with water to spray within [`SPRAY_M`] of the camera.
fn nearest_water<'a>(tiles: &'a SettlementTiles, view: Option<&PlantView>) -> Vec<Queued<'a>> {
    let Some(view) = view else {
        return Vec::new();
    };
    let camera = DVec2::new(view.camera_local_m.x, view.camera_local_m.z);
    let mut near = Vec::new();
    for (key, tile) in tiles.shown.iter() {
        let anchor = DVec2::from(key.rect().min_m);
        for (i, p) in tile
            .layout
            .playgrounds
            .iter()
            .enumerate()
            .filter(|(_, p)| p.sprinkler.is_some() || has_fountain(&p.play))
        {
            let d = DVec2::from(p.play.park.centre).distance(camera);
            if d <= SPRAY_M {
                near.push((d, (tile.entity, i), anchor, p));
            }
        }
    }
    near.sort_by(|a, b| a.0.total_cmp(&b.0));
    near.truncate(MAX_SPRAYS);
    near
}

/// Rebuilds one fountain's or sprinkler's spray mesh, spawning its entity on first sight.
fn update_spray(
    commands: &mut Commands,
    (meshes, materials): (&mut Assets<Mesh>, &mut Assets<StandardMaterial>),
    sprays: &mut Sprays,
    t: f32,
    (d, id, anchor, p): Queued<'_>,
) {
    let fade = ((SPRAY_M - d) / SPRAY_FADE_M).clamp(0.0, 1.0) as f32;
    let t = t + (p.play.seed % 997) as f32 * 0.01;
    let drops = if p.sprinkler.is_some() {
        sprinklers::drops(p, t)
    } else {
        spray(t)
    };
    let mesh = spray_mesh(&drops, fade);
    if let Some((_, handle)) = sprays.drawn.get(&id) {
        if let Some(mut current) = meshes.get_mut(handle) {
            *current = mesh;
        }
        return;
    }
    let material = sprays
        .material
        .get_or_insert_with(|| {
            materials.add(StandardMaterial {
                unlit: true,
                alpha_mode: AlphaMode::Blend,
                cull_mode: None,
                ..default()
            })
        })
        .clone();
    let handle = meshes.add(mesh);
    let entity = commands
        .spawn((
            Mesh3d(handle.clone()),
            MeshMaterial3d(material),
            p.transform(anchor),
            NoFrustumCulling,
            NotShadowCaster,
            RenderLayers::layer(TERRAIN_LAYER),
            ChildOf(id.0),
        ))
        .id();
    sprays.drawn.insert(id, (entity, handle));
}

/// A spray's drops as a mesh: each a small cross of three quads, so it
/// reads from any side without facing the camera, its alpha scaled by `fade`.
fn spray_mesh(drops: &[(Vec3, f32, [f32; 4])], fade: f32) -> Mesh {
    let mut positions = Vec::with_capacity(12 * drops.len());
    let mut colors = Vec::with_capacity(12 * drops.len());
    let mut indices = Vec::with_capacity(18 * drops.len());
    for &(p, size, [r, g, b, a]) in drops {
        for (u, v) in [(Vec3::X, Vec3::Y), (Vec3::Z, Vec3::Y), (Vec3::X, Vec3::Z)] {
            let base = positions.len() as u32;
            // Drawn out along the fall a little: drops in flight read as streaks.
            let (u, v) = (u * size, v * size * if v == Vec3::Y { 2.5 } else { 1.0 });
            for corner in [-u - v, u - v, u + v, -u + v] {
                positions.push((p + corner).to_array());
                colors.push([r, g, b, a * fade]);
            }
            indices.extend([base, base + 1, base + 2, base, base + 2, base + 3]);
        }
    }
    let normals = vec![[0.0, 1.0, 0.0]; positions.len()];
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
    .with_inserted_indices(Indices::U32(indices))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The parts end sharply, before their playground is dropped: no dithered fade, which shows
    /// the sky through them.
    #[test]
    fn a_playgrounds_parts_do_not_fade_by_dither() {
        let range = drawn_range();
        assert!(range.is_abrupt());
        assert_eq!(range.end_margin.end, FADE_M.end);
        assert!(f64::from(FADE_M.end) <= KEEP_M);
    }

    /// The spray's mesh has a cross of three quads per drop, faded as asked.
    #[test]
    fn the_spray_mesh_holds_every_drop() {
        let drops = spray(1.0);
        let mesh = spray_mesh(&drops, 0.5);
        assert_eq!(mesh.count_vertices(), 12 * drops.len());
        let Some(bevy::mesh::VertexAttributeValues::Float32x4(colors)) =
            mesh.attribute(Mesh::ATTRIBUTE_COLOR)
        else {
            panic!("vertex colours");
        };
        assert!(colors.iter().all(|c| c[3] <= 0.5 * 0.75 + 1e-6));
    }
}
