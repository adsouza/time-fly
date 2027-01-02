//! People on the beaches of towns on a warm day: on towels and under umbrellas on the sand, and in
//! the sea as deep as each likes.
mod shore;
mod volleyball;

use std::collections::HashMap;
use std::sync::{Arc, Weak};

use bevy::{
    camera::visibility::{RenderLayers, VisibilityRange},
    math::DVec3,
    prelude::*,
    transform::TransformSystems,
};
use timefly_core::{deep_time::CalendarYear, region::grid::RegionGrid};

use crate::render_origin::{RenderOrigin, RenderOriginSystems};
use crate::scene::{PlantView, TERRAIN_LAYER, shade_floor_emissive};
use crate::settlement::SettlementTiles;
use timefly_plant_models::beach::things;
use timefly_shell::bathers::{Bathers, OnOpenWater};

use super::tiles::PlantTiles;
use shore::{CELL_M, Shore};

/// People are there this many squares round the camera's, and no higher under it than this (m).
const REACH_CELLS: i32 = 4;
const ACTIVE_HEIGHT_M: f64 = 200.0;
/// The most squares that are peopled in a frame, and that are looked at.
const NEW_A_FRAME: usize = 3;
const LOOKED_AT_A_FRAME: usize = 16;
const DRAWN_M: std::ops::Range<f32> = 170.0..185.0;
/// When it became usual to bathe in the sea in no more than a swimsuit.
const SINCE: CalendarYear = CalendarYear(1920);

pub(super) fn install(app: &mut App) {
    app.add_systems(Startup, setup).add_systems(
        PostUpdate,
        people
            .after(crate::scene::PlantTileSystems)
            .after(RenderOriginSystems)
            .before(TransformSystems::Propagate),
    );
    volleyball::install(app);
}

#[derive(Resource)]
struct Cloth(Handle<StandardMaterial>);

/// A square of beach with people on it, by where its middle is.
#[derive(Component)]
struct Beach(DVec3);

/// The squares that have been looked at.
#[derive(Default)]
struct Squares {
    grid: Weak<RegionGrid>,
    seen: HashMap<IVec2, Option<Entity>>,
}

fn setup(mut commands: Commands, mut materials: ResMut<Assets<StandardMaterial>>) {
    commands.insert_resource(Cloth(materials.add(StandardMaterial {
        base_color: Color::WHITE,
        emissive: shade_floor_emissive(Color::srgb(0.42, 0.42, 0.42)),
        perceptual_roughness: 0.95,
        alpha_mode: crate::scene::FADES,
        double_sided: true,
        cull_mode: None,
        ..default()
    })));
}

/// The squares within reach of `at`, the nearest first.
fn round(at: IVec2) -> Vec<IVec2> {
    let side = -REACH_CELLS..=REACH_CELLS;
    let mut all: Vec<IVec2> = (side.clone())
        .flat_map(|x| side.clone().map(move |z| IVec2::new(x, z)))
        .collect();
    all.sort_by_key(|d| d.length_squared());
    all.into_iter().map(|d| at + d).collect()
}

impl Squares {
    fn prune(&mut self, commands: &mut Commands, grid: &Arc<RegionGrid>, at: IVec2, here: bool) {
        let same = std::ptr::eq(self.grid.as_ptr(), Arc::as_ptr(grid));
        self.grid = Arc::downgrade(grid);
        let stay_grid = here && same;
        self.seen.retain(|cell, there| {
            let near = (*cell - at).abs().max_element() <= REACH_CELLS + 1;
            let stays = stay_grid && near;
            if let (false, Some(entity)) = (stays, *there) {
                commands.entity(entity).try_despawn();
            }
            stays
        });
    }
}

fn spawn_party(
    commands: &mut Commands,
    grid: &RegionGrid,
    origin: &RenderOrigin,
    cloth: &Cloth,
    look: &volleyball::VolleyballLook,
    meshes: &mut Assets<Mesh>,
    party: &shore::Party,
) -> Option<Entity> {
    if party.bathers.is_empty() && party.volleyball.is_none() {
        return None;
    }
    let mut beach = commands.spawn((
        Beach(party.at),
        OnOpenWater(party.at),
        Transform::from_translation(origin.to_render(party.at)),
        Visibility::Inherited,
    ));
    if !party.bathers.is_empty() {
        beach.insert(Bathers::at(grid, party.at.xz(), &party.bathers));
    }
    if let Some(mesh) = things::mesh(&party.props) {
        beach.insert((
            Mesh3d(meshes.add(mesh)),
            MeshMaterial3d(cloth.0.clone()),
            RenderLayers::layer(TERRAIN_LAYER),
            VisibilityRange {
                start_margin: 0.0..0.0,
                end_margin: DRAWN_M,
                use_aabb: false,
            },
        ));
    }
    let id = beach.id();
    if let Some(court) = &party.volleyball {
        volleyball::spawn_court(commands, id, grid, cloth, look, meshes, court);
    }
    Some(id)
}

#[expect(clippy::too_many_arguments, reason = "a helper for people")]
fn populate_shore(
    commands: &mut Commands,
    squares: &mut Squares,
    shore: &Shore<'_>,
    origin: &RenderOrigin,
    cloth: &Cloth,
    look: &volleyball::VolleyballLook,
    meshes: &mut Assets<Mesh>,
    at: IVec2,
) {
    let mut new = round(at);
    new.retain(|cell| !squares.seen.contains_key(cell));
    let mut peopled = 0;
    for cell in new.into_iter().take(LOOKED_AT_A_FRAME) {
        if peopled == NEW_A_FRAME {
            break;
        }
        let Some(party) = shore.people(cell) else {
            continue;
        };
        let entity = spawn_party(commands, shore.grid, origin, cloth, look, meshes, &party);
        peopled += usize::from(entity.is_some());
        squares.seen.insert(cell, entity);
    }
}

#[expect(clippy::too_many_arguments, reason = "a system's parameters")]
fn people(
    mut commands: Commands,
    view: Option<Res<PlantView>>,
    settlements: Option<Res<SettlementTiles>>,
    plants: Option<Res<PlantTiles>>,
    origin: Res<RenderOrigin>,
    cloth: Res<Cloth>,
    look: Res<volleyball::VolleyballLook>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut squares: Local<Squares>,
    mut beaches: Query<(&Beach, &mut Transform)>,
) {
    for (beach, mut place) in &mut beaches {
        place.set_if_neq(Transform::from_translation(origin.to_render(beach.0)));
    }
    let Some((v, settlements)) = view.zip(settlements) else {
        return;
    };
    let year = v.grid.spec.snapshot.year();
    let at = (v.camera_local_m.xz() / CELL_M).floor().as_ivec2();
    let here = year >= SINCE && v.camera_local_m.y.abs() < ACTIVE_HEIGHT_M;
    squares.prune(&mut commands, &v.grid, at, here);
    if !here {
        return;
    }
    let Some(shore) = Shore::of(&v, &settlements, plants.as_deref()) else {
        return;
    };
    populate_shore(
        &mut commands,
        &mut squares,
        &shore,
        &origin,
        &cloth,
        &look,
        &mut meshes,
        at,
    );
}

#[cfg(test)]
mod tests;
