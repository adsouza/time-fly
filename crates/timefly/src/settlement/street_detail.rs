//! The present-day streets' close detail ([`timefly_settlement::street_detail`]): sidewalks and
//! kerbs, cycle lanes and tracks, crossings, traffic signals and bus stops. The settlement tiles
//! lay the pieces into their survey chunks; this builds a chunk's pieces, one mesh per colour,
//! only while the camera is within [`SPAWN_M`] of it, and drops them past [`KEEP_M`].

use std::collections::{HashMap, HashSet};

use bevy::camera::visibility::{RenderLayers, VisibilityRange};
use bevy::light::NotShadowCaster;
use bevy::math::DVec2;
use bevy::prelude::*;

use super::SettlementTiles;
use crate::scene::PlantView;
use crate::scene::TERRAIN_LAYER;
use timefly_settlement::street_detail::{BUILT_PER_FRAME, FADE_M, KEEP_M, SPAWN_M, model};
use timefly_settlement::survey::CHUNK_M;

/// The chunks whose pieces are built: each one's entity, by its tile's entity and chunk cell; the
/// materials, by colour.
#[derive(Default)]
pub(super) struct Drawn {
    built: HashMap<(Entity, i32, i32), Entity>,
    materials: HashMap<[u8; 3], Handle<StandardMaterial>>,
}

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
    for (key, tile) in tiles.shown() {
        if key.distance_m(eye) > KEEP_M + CHUNK_M {
            continue;
        }
        let tile_origin = DVec2::from(key.rect().min_m);
        for (&(cx, cz), chunk) in tile.layout.survey.chunks.iter() {
            if chunk.street.is_empty() {
                continue;
            }
            let origin = DVec2::new(f64::from(cx), f64::from(cz)) * CHUNK_M;
            // The distance to the chunk's square, not its centre: a street at its edge is near.
            let near = eye.clamp(origin, origin + CHUNK_M);
            let dist = eye.distance(near);
            let id = (tile.entity, cx, cz);
            if drawn.built.contains_key(&id) {
                if dist <= KEEP_M {
                    wanted.insert(id);
                }
            } else if dist <= SPAWN_M {
                queue.push((dist, id, origin, tile_origin, &chunk.street));
            }
        }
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
        for (colour, builder) in model(pieces, centre) {
            if builder.is_empty() {
                continue;
            }
            let material = drawn
                .materials
                .entry(colour)
                .or_insert_with(|| materials.add(crate::landmarks::material(colour)))
                .clone();
            commands.spawn((
                Mesh3d(meshes.add(builder.mesh())),
                MeshMaterial3d(material),
                Transform::default(),
                RenderLayers::layer(TERRAIN_LAYER),
                // Kerbs, paint and street furniture are too low or thin for their shadows to
                // show at the sun's cascade resolution, and would add a draw per cascade.
                NotShadowCaster,
                VisibilityRange {
                    start_margin: 0.0..0.0,
                    end_margin: FADE_M,
                    // The culling from the mesh's middle too, as the fade measures.
                    use_aabb: true,
                },
                ChildOf(parent),
            ));
        }
        drawn.built.insert(id, parent);
    }
}
