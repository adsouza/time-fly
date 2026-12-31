//! Draws those whom the boats of the boating places and the ferries carry
//! ([`timefly_ships::company`]).

use std::collections::HashMap;

use bevy::camera::visibility::{RenderLayers, VisibilityRange};
use bevy::prelude::*;
use timefly_core::deep_time::CalendarYear;
use timefly_core::geo::render_to_geo;
use timefly_core::settlement::skins::peoples_at;
use timefly_people::{Figure, Head, Skins};

use super::{ShipAssets, Ships};
use crate::people::{daylit, spawn_person};

/// How far off (m) they are drawn.
pub(super) const COMPANY_RANGE_M: f32 = 220.0;

/// A seat aboard a boat of this vessel that `who` has taken: they are modelled once it is there
/// ([`draw_company`]).
#[derive(Component, Clone, Copy, Debug)]
pub(super) struct Taken {
    pub vessel: usize,
    pub berth: usize,
    pub who: u64,
}

/// A seat whose taker is there.
#[derive(Component)]
pub(super) struct Seated;

type New = (
    Entity,
    &'static Taken,
    &'static VisibilityRange,
    &'static RenderLayers,
);

/// Those modelled so far, by how far their ankles are under the seat (mm), who and when.
type Shapes = HashMap<(i32, u64, (CalendarYear, Skins)), (Handle<Mesh>, Head)>;

/// Draws those who have come aboard since, each like all who look the same in the same boats.
pub(super) fn draw_company(
    mut commands: Commands,
    new: Query<New, Without<Seated>>,
    assets: Option<Res<ShipAssets>>,
    ships: Res<Ships>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut shapes: Local<Shapes>,
) {
    let (Some(assets), Some(grid)) = (assets, ships.grid()) else {
        return;
    };
    if new.is_empty() {
        return;
    }
    let spec = &grid.spec;
    let skins = Skins(peoples_at(render_to_geo(spec.center), spec.snapshot));
    let when = (spec.snapshot.year(), skins);
    for (entity, taken, range, layers) in &new {
        let Some(company) = assets.company(taken.vessel) else {
            continue;
        };
        let drop_mm = (company.berths[taken.berth].drop_m * 1000.0).round() as i32;
        let key = (drop_mm, taken.who, when);
        let (mesh, head) = shapes.entry(key).or_insert_with(|| {
            let Figure { body, head } = company.figure(taken.berth, taken.who, when);
            (meshes.add(body), head)
        });
        commands.entity(entity).try_insert(Seated);
        let shared = (range.clone(), layers.clone());
        spawn_person(
            &mut commands,
            entity,
            (mesh.clone(), *head),
            daylit(),
            shared,
        );
    }
}
