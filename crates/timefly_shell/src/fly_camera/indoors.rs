//! Whether the region fly is indoors: the view then tilts far up ([`super::INDOOR_MAX_PITCH_DEG`])
//! and no landing spot is marked ([`super::landing`]).

use bevy::ecs::system::SystemParam;
use bevy::math::DVec3;
use bevy::prelude::*;
use timefly_core::flight::obstacles::under_a_roof;

use crate::application::view::{LandmarkRooms, NearObstacles, Underground};

/// What tells whether a place is indoors: the landmarks' lit rooms, their mines, people's homes, and whatever
/// solid stands overhead ([`under_a_roof`]). None is enough alone: many domes have no boxes, a
/// cave or a station has no lamps, and a mine's hall may be too high for its lamps' rooms.
#[derive(SystemParam)]
pub(super) struct Indoors<'w> {
    rooms: Option<Res<'w, LandmarkRooms>>,
    near: Option<Res<'w, NearObstacles>>,
    underground: Option<Res<'w, Underground>>,
}

impl Indoors<'_> {
    pub(super) fn at(&self, p: DVec3) -> bool {
        let rooms = self.rooms.as_deref().map_or(&[][..], |r| &r.0);
        let near = self.near.as_deref().map_or(&[][..], |n| &n.0);
        rooms.iter().any(|room| room.holds(p, 0.0))
            || Underground::holds(self.underground.as_deref(), p)
            || Underground::at_home(self.underground.as_deref(), p)
            || under_a_roof(p, near)
    }
}
