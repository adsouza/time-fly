//! The present-day streets' close detail ([`timefly_settlement::street_detail`]): sidewalks and
//! kerbs, cycle lanes and tracks, crossings, traffic signals and bus stops. The settlement tiles
//! lay the pieces into their survey chunks; this builds a chunk's pieces, one mesh per colour,
//! only while the camera is within [`SPAWN_M`] of it, and drops them past [`KEEP_M`].

use std::collections::{HashMap, HashSet};

use bevy::camera::visibility::{RenderLayers, VisibilityRange};
use bevy::light::NotShadowCaster;
use bevy::math::DVec2;
use bevy::prelude::*;

use super::tiles::{SettlementTileKey, SettlementTiles, ShownTile};
use crate::scene::PlantView;
use crate::scene::TERRAIN_LAYER;
use timefly_settlement::street_detail::{BUILT_PER_FRAME, FADE_M, KEEP_M, Piece, SPAWN_M, model};
use timefly_settlement::survey::CHUNK_M;

type ChunkId = (Entity, i32, i32);
type Queued<'a> = (f64, ChunkId, DVec2, DVec2, &'a [Piece]);

/// The chunks whose pieces are built: each one's entity, by its tile's entity and chunk cell; the
/// materials, by colour.
#[derive(Default)]
pub(super) struct Drawn {
    built: HashMap<ChunkId, Entity>,
    materials: HashMap<[u8; 3], Handle<StandardMaterial>>,
    slab_materials: HashMap<[u8; 3], Handle<StandardMaterial>>,
    paint_materials: HashMap<[u8; 3], Handle<StandardMaterial>>,
}

const SLAB_DEPTH_BIAS: f32 = super::survey::GROUND_ROAD_DEPTH_BIAS + 100.0;
const PAINT_DEPTH_BIAS: f32 = super::survey::GROUND_ROAD_DEPTH_BIAS + 200.0;

/// Builds the street detail of the survey chunks within [`SPAWN_M`] of the camera (at most
/// [`BUILT_PER_FRAME`] a frame, nearest first) and drops it past [`KEEP_M`].
pub(super) fn draw(
    mut commands: Commands,
    tiles: Res<SettlementTiles>,
    view: Option<Res<PlantView>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut drawn: Local<Drawn>,
) {
    let Some(view) = view else {
        return;
    };
    let eye = DVec2::new(view.camera_local_m.x, view.camera_local_m.z);
    let mut wanted = HashSet::new();
    let mut queue = Vec::new();
    for tile in tiles.shown() {
        sort_tile(tile, eye, &drawn.built, &mut wanted, &mut queue);
    }
    drawn.built.retain(|id, entity| {
        let keep = wanted.contains(id);
        if !keep {
            commands.entity(*entity).try_despawn();
        }
        keep
    });
    queue.sort_by(|a, b| a.0.total_cmp(&b.0));
    for (_, id, origin, tile_origin, pieces) in queue.into_iter().take(BUILT_PER_FRAME) {
        let parent = build(
            &mut commands,
            (&mut meshes, &mut materials),
            &mut drawn,
            (id, origin, tile_origin, eye, pieces),
        );
        drawn.built.insert(id, parent);
    }
}

/// Sorts one shown tile's non-empty street chunks against `eye`.
fn sort_tile<'a>(
    (key, tile): (&SettlementTileKey, &'a ShownTile),
    eye: DVec2,
    built: &HashMap<ChunkId, Entity>,
    wanted: &mut HashSet<ChunkId>,
    queue: &mut Vec<Queued<'a>>,
) {
    if key.distance_m(eye) > KEEP_M + CHUNK_M {
        return;
    }
    let tile_origin = DVec2::from(key.rect().min_m);
    for (&(cx, cz), chunk) in tile
        .layout
        .survey
        .chunks
        .iter()
        .filter(|(_, c)| !c.street.is_empty())
    {
        sort_chunk(
            (tile.entity, cx, cz),
            tile_origin,
            &chunk.street,
            eye,
            built,
            wanted,
            queue,
        );
    }
}

/// Keeps a built chunk within [`KEEP_M`] of `eye`, or queues an unbuilt one within [`SPAWN_M`].
fn sort_chunk<'a>(
    id: ChunkId,
    tile_origin: DVec2,
    pieces: &'a [Piece],
    eye: DVec2,
    built: &HashMap<ChunkId, Entity>,
    wanted: &mut HashSet<ChunkId>,
    queue: &mut Vec<Queued<'a>>,
) {
    let origin = DVec2::new(f64::from(id.1), f64::from(id.2)) * CHUNK_M;
    // The distance to the chunk's square, not its centre: a street at its edge is near.
    let near = eye.clamp(origin, origin + CHUNK_M);
    let dist = eye.distance(near);
    if built.contains_key(&id) {
        if dist <= KEEP_M {
            wanted.insert(id);
        }
    } else if dist <= SPAWN_M {
        queue.push((dist, id, origin, tile_origin, pieces));
    }
}

/// Builds one chunk's street detail meshes under its tile's entity, one mesh per colour.
fn build(
    commands: &mut Commands,
    (meshes, materials): (&mut Assets<Mesh>, &mut Assets<StandardMaterial>),
    drawn: &mut Drawn,
    (id, origin, tile_origin, eye, pieces): (ChunkId, DVec2, DVec2, DVec2, &[Piece]),
) -> Entity {
    // The meshes stand at the chunk's middle: the shader fades a mesh by the camera's
    // distance to its origin, whatever its bounds (Lyon and London 1929, 2026-12-18: from
    // the chunk's corner, pavements by the camera faded out as sky-blue strips).
    let centre = origin + CHUNK_M / 2.;
    let offset = centre - tile_origin;
    let drop = timefly_core::terrain::curvature_drop_m(eye.distance(centre)) as f32;
    let parent = commands
        .spawn((
            Transform::from_xyz(offset.x as f32, -drop, offset.y as f32),
            Visibility::Inherited,
            ChildOf(id.0),
        ))
        .id();
    let mut paint = Vec::new();
    let mut slabs = Vec::new();
    let mut other = Vec::new();
    for piece in pieces {
        match piece {
            Piece::Paint { .. } => paint.push(piece.clone()),
            Piece::Slab { .. } => slabs.push(piece.clone()),
            _ => other.push(piece.clone()),
        }
    }
    let layers = [
        (&paint, &mut drawn.paint_materials, PAINT_DEPTH_BIAS),
        (&slabs, &mut drawn.slab_materials, SLAB_DEPTH_BIAS),
        (&other, &mut drawn.materials, 0.0),
    ];
    for (slice, shared, depth_bias) in layers {
        if slice.is_empty() {
            continue;
        }
        for (colour, builder) in model(slice, centre)
            .into_iter()
            .filter(|(_, b)| !b.is_empty())
        {
            let material = shared
                .entry(colour)
                .or_insert_with(|| {
                    materials.add(StandardMaterial {
                        depth_bias,
                        ..crate::landmarks::material(colour)
                    })
                })
                .clone();
            commands.spawn((
                Mesh3d(meshes.add(builder.mesh())),
                MeshMaterial3d(material),
                Transform::default(),
                RenderLayers::layer(TERRAIN_LAYER),
                // Kerbs, paint and street furniture are too low or thin for their shadows to
                // show at the sun's cascade resolution, and would add a draw per cascade.
                NotShadowCaster,
                // Abrupt range avoids VISIBILITY_RANGE_DITHER: under DepthPrepass with a
                // sky-blue clear color, dithered discards let solid prepass depth punch
                // sky-blue strips through the road and terrain underneath.
                VisibilityRange::abrupt(0.0, FADE_M.end),
                ChildOf(parent),
            ));
        }
    }
    parent
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::asset::AssetPlugin;
    use timefly_settlement::street_detail::Piece;

    #[test]
    fn street_detail_uses_abrupt_visibility_range() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()));
        app.init_asset::<Mesh>();
        app.init_asset::<StandardMaterial>();
        let tile = app.world_mut().spawn_empty().id();
        let pieces = vec![Piece::Paint {
            corners: [
                Vec3::new(0.0, 0.1, 0.0),
                Vec3::new(4.0, 0.1, 0.0),
                Vec3::new(4.0, 0.1, 1.0),
                Vec3::new(0.0, 0.1, 1.0),
            ],
            colour: [230, 230, 224],
        }];
        let mut drawn = Drawn::default();
        let parent = {
            let mut meshes = app.world_mut().remove_resource::<Assets<Mesh>>().unwrap();
            let mut materials = app
                .world_mut()
                .remove_resource::<Assets<StandardMaterial>>()
                .unwrap();
            let mut queue = bevy::ecs::world::CommandQueue::default();
            let mut commands = Commands::new(&mut queue, app.world());
            let entity = build(
                &mut commands,
                (&mut meshes, &mut materials),
                &mut drawn,
                ((tile, 0, 0), DVec2::ZERO, DVec2::ZERO, DVec2::ZERO, &pieces),
            );
            queue.apply(app.world_mut());
            app.world_mut().insert_resource(meshes);
            app.world_mut().insert_resource(materials);
            entity
        };
        app.world_mut().flush();
        let mut ranges = app
            .world_mut()
            .query_filtered::<&VisibilityRange, With<ChildOf>>();
        let found: Vec<_> = ranges
            .iter(app.world())
            .filter(|_| true)
            .collect();
        assert!(!found.is_empty(), "expected street detail child entity");
        assert!(app.world().get::<ChildOf>(parent).is_some());
        for range in found {
            assert!(
                range.is_abrupt(),
                "street detail must use abrupt VisibilityRange to match DepthPrepass"
            );
            assert_eq!(range.end_margin.end, FADE_M.end);
        }
    }
}
