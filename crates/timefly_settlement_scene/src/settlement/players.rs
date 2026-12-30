//! Drawing people who are at a game ([`super::courts::players`], [`super::baseball`]): each is an
//! entity whose children are what moves of them ([`Posed`]).

use bevy::camera::visibility::{RenderLayers, VisibilityRange};
use bevy::math::DVec2;
use bevy::prelude::*;
use timefly_core::geo::render_to_geo;
use timefly_core::region::grid::RegionGrid;
use timefly_core::settlement::skins::peoples_at;
use timefly_geom::people::figure::BONES;
use timefly_geom::people::motion::Posed;
use timefly_geom::people::{Head, Skins};
use timefly_shell::people::{daylit, head_on};

use crate::scene::TERRAIN_LAYER;

/// Within how far (m) of the camera players are there, past how far they are gone, and how far off
/// they draw: a player is a dozen pixels tall there.
pub(super) const COME_M: f64 = 170.0;
pub(super) const GO_M: f64 = 190.0;
const DRAWN_M: f32 = 165.0;
/// From this far (m) on a ball is drawn larger, as large at most as this many times itself: a real
/// one is under a pixel wide across a court.
const BALL_FROM_M: f32 = 14.0;
pub(super) const BALL_MOST: f32 = 3.0;

/// How light and dark the people about `at` (region-local m) are, at the date of its region.
pub(super) fn skins_at(at: DVec2, grid: &RegionGrid) -> Skins {
    let geo = render_to_geo(grid.spec.frame().local_to_dir(at.x, at.y));
    Skins(peoples_at(geo, grid.spec.snapshot))
}

/// How many times its size a ball is drawn that is `far` (m) off.
pub(super) fn ball_size(far: f32) -> f32 {
    (far / BALL_FROM_M).clamp(1.0, BALL_MOST)
}

/// How players, and what they play with, are drawn.
pub(super) fn drawn() -> impl Bundle + Clone {
    (
        daylit(),
        RenderLayers::layer(TERRAIN_LAYER),
        VisibilityRange::abrupt(0.0, DRAWN_M),
    )
}

/// The meshes of someone's body.
pub(super) struct Body<'a> {
    pub trunk: &'a Handle<Mesh>,
    pub arms: &'a [Handle<Mesh>; 2],
    pub legs: &'a [Handle<Mesh>; 2],
    pub shoe: &'a Handle<Mesh>,
    pub head: Head,
}

/// What moves of a body.
#[derive(Clone, Copy, Debug)]
enum Part {
    Trunk,
    /// The foot of the neck, on the trunk: the head is its child.
    Neck(Vec3),
    /// Half an arm or half a leg on a side.
    Arm(usize, usize),
    Leg(usize, usize),
    Shoe(usize),
}

/// Someone's body on its field.
pub(super) struct Drawn(Vec<(Entity, Part)>);

impl Part {
    fn place(self, p: &Posed) -> Transform {
        let limb = |(at, long): (Isometry3d, f32)| {
            Transform::from_isometry(at).with_scale(Vec3::new(long, 1.0, 1.0))
        };
        match self {
            Part::Trunk => Transform::from_isometry(p.trunk),
            Part::Neck(at) => Transform::from_translation(at).with_rotation(p.neck),
            Part::Arm(side, half) => limb(p.arms[side][half]),
            Part::Leg(side, half) => limb(p.legs[side][half]),
            Part::Shoe(side) => Transform::from_isometry(p.shoes[side]),
        }
    }
}

impl Body<'_> {
    /// Puts someone `posed` in the space of the entity `on`.
    pub fn put_on(&self, commands: &mut Commands, on: Entity, posed: &Posed) -> Drawn {
        let mut parts = Vec::new();
        let mut add = |on: Entity, part: Part, mesh: Option<&Handle<Mesh>>| {
            let mut one = commands.spawn((part.place(posed), Visibility::Inherited, ChildOf(on)));
            if let Some(mesh) = mesh {
                one.insert((Mesh3d(mesh.clone()), drawn()));
            }
            parts.push((one.id(), part));
            one.id()
        };
        let trunk = add(on, Part::Trunk, Some(self.trunk));
        let neck = add(trunk, Part::Neck(self.head.neck), None);
        for side in [0, 1] {
            for half in 0..BONES.len() {
                add(on, Part::Arm(side, half), Some(&self.arms[half]));
                add(on, Part::Leg(side, half), Some(&self.legs[half]));
            }
            add(on, Part::Shoe(side), Some(self.shoe));
        }
        let head = Head {
            neck: Vec3::ZERO,
            ..self.head
        };
        commands.spawn((head_on(neck, head), drawn()));
        Drawn(parts)
    }
}

impl Drawn {
    pub fn pose(&self, posed: &Posed, places: &mut Query<&mut Transform>) {
        for (entity, part) in &self.0 {
            if let Ok(mut place) = places.get_mut(*entity) {
                *place = part.place(posed);
            }
        }
    }

    /// The trunk's entity.
    #[cfg(test)]
    pub fn trunk(&self) -> Entity {
        self.0[0].0
    }
}
