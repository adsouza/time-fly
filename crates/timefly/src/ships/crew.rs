//! Draws the people who row and pole the boats of the boating places ([`timefly_ships::crew`]). Their
//! heads turn to the fly ([`crate::people`]).

use std::collections::HashMap;

use bevy::camera::visibility::{RenderLayers, VisibilityRange};
use bevy::prelude::*;
use timefly_people::Head;
use timefly_ships::craft::{Motion, What};
use timefly_ships::crew::FOLK;

use super::{ShipAssets, ShipStroke};
use crate::people::{daylit, head_on};

/// A part of someone aboard a boat of this vessel, the `limb`th of its crew's: it is modelled once
/// it is there ([`draw_crews`]).
#[derive(Component, Clone, Copy, Debug)]
pub(super) struct Aboard {
    pub vessel: usize,
    pub limb: usize,
    pub who: u64,
}

/// Someone's part that has yet to be modelled.
type New = (
    Entity,
    &'static Aboard,
    &'static VisibilityRange,
    &'static RenderLayers,
    &'static mut ShipStroke,
);

type Shapes = HashMap<(usize, usize, u64), (Handle<Mesh>, Option<Head>)>;

/// Draws those who have come aboard since, each like all who look the same in the same boats.
pub(super) fn draw_crews(
    mut commands: Commands,
    mut new: Query<New, Without<Mesh3d>>,
    assets: Option<Res<ShipAssets>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut shapes: Local<Shapes>,
) {
    let Some(assets) = assets else {
        return;
    };
    for (entity, aboard, range, layers, mut stroke) in &mut new {
        let who = aboard.who % FOLK;
        let Some(what) = assets.crewman(aboard.vessel, aboard.limb) else {
            continue;
        };
        // Their shoulders are where they are on this body.
        if let (What::Body(hand, _), ShipStroke::Crew(Motion::Arm(arm))) = (what, &mut *stroke) {
            arm.shoulder = hand.shoulder(who, arm.side);
        }
        let shape = shapes.entry((aboard.vessel, aboard.limb, who));
        let (mesh, head) = shape.or_insert_with(|| {
            let (mesh, head) = what.mesh(who);
            (meshes.add(mesh), head)
        });
        commands.entity(entity).try_insert(Mesh3d(mesh.clone()));
        if let Some(head) = *head {
            commands.spawn((
                head_on(entity, head),
                daylit(),
                range.clone(),
                layers.clone(),
            ));
        }
    }
}
