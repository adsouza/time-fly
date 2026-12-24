//! What tells the fly that it may come in: the doors that swing open for it and the lamps that
//! light the hall behind them, for the buildings whose interiors are modelled (issue 821).
//!
//! A building hangs its [`Door`]s in the openings of its walls and hangs its [`Lamp`]s in its
//! rooms as it builds its [`Model`], in its own frame; both turn and move with the model
//! ([`Model::extend_placed`]). They are kept apart from its parts and colliders: the shell draws a
//! door as a moving part ([`super::moving`]), with its boxes at the leaves' pose of the moment,
//! and lights the building's surfaces from its lamps (`landmark_lamps.wesl`) while the fly is near
//! ([`LIGHTS`], [`distance_to_rooms`]).

use crate::prelude::*;

use super::models::{Collider, Lod, Model};
use super::moving::Trigger;
use super::parts::block;

/// A pair of leaves closing one doorway, hinged at its jambs and swinging inward.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Door {
    /// The doorway's middle (`x`, `z`), on the plane its leaves close in.
    pub at: Vec2,
    /// The way in through it: a unit vector across the leaves' plane.
    pub inward: Vec2,
    /// Half the doorway's width (m): each leaf's.
    pub half_m: f32,
    /// The leaves' foot and head (m).
    pub y: [f32; 2],
    /// Its wood or bronze.
    pub colour: [u8; 3],
}

/// Oak, for a church's or a mosque's doors.
pub const OAK: [u8; 3] = [112, 70, 40];
/// Bronze, for St Peter's, the Pantheon and the museums.
pub const BRONZE: [u8; 3] = [104, 82, 48];

/// The door handles' brass.
const BRASS: [u8; 3] = [206, 168, 84];
/// How far (rad) a leaf swings: just short of square to the doorway.
const SWING_RAD: f32 = 1.5;
/// How near (m) the fly comes before the doors open, how far it goes before they close, and how
/// long they take (s). The fly slows toward the ground, so even a wide door stands open well
/// before it arrives.
pub(super) const OPENS_M: f32 = 75.0;
const CLOSES_M: f32 = 95.0;
const SECONDS: f32 = 1.8;

impl Door {
    /// The two leaves, for [`Self::leaf`] and [`Self::pose`].
    pub const LEAVES: usize = 2;

    /// When it opens.
    pub fn trigger(&self) -> Trigger {
        Trigger {
            at: self.at,
            height: Some(0.5 * (self.y[0] + self.y[1])),
            opens_m: OPENS_M,
            closes_m: CLOSES_M,
            seconds: SECONDS,
        }
    }

    /// Along the doorway, from leaf 0's jamb to leaf 1's.
    fn along(&self) -> Vec2 {
        -self.inward.perp()
    }

    fn thick(&self) -> f32 {
        (0.06 * self.half_m).clamp(0.08, 0.3)
    }

    /// Leaf `leaf`'s hinge, the way it lies from there closed, and the sign of its swing (from
    /// `x` toward `z`).
    fn hinge(&self, leaf: usize) -> (Vec2, Vec2, f32) {
        let side = if leaf == 0 { 1.0 } else { -1.0 };
        let way = self.along() * side;
        (self.at - way * self.half_m, way, side)
    }

    /// Leaf `leaf`'s mesh, closed: a panelled slab with a brass ring by the meeting edge.
    /// Nothing far off, where the building is drawn solid.
    pub fn leaf(&self, leaf: usize, lod: Lod) -> Model {
        let mut m = Model::default();
        if lod == Lod::Far {
            return m;
        }
        let (_, way, _) = self.hinge(leaf);
        let [y0, y1] = self.y;
        let t = self.thick();
        // Built with the hinge on the origin and the leaf along +x, then turned into place.
        let slab = |m: &mut Model, colour, x: [f32; 2], y: [f32; 2], out: f32| {
            let z = 0.5 * t + out;
            block(
                m.part(colour),
                Vec3::new(x[0], y[0], -z),
                Vec3::new(x[1], y[1], z),
            );
        };
        let w = self.half_m - 0.01;
        slab(&mut m, self.colour, [0.0, w], [y0, y1 - 0.02], 0.0);
        if lod == Lod::Full {
            let raised = self.colour.map(|c| c.saturating_add(c / 4));
            let border = 0.12 * w;
            let rows = (((y1 - y0) / w).round() as usize).clamp(2, 5);
            let tall = (y1 - y0 - border) / rows as f32;
            for i in 0..rows {
                let foot = y0 + border + tall * i as f32;
                let y = [foot, foot + tall - border];
                slab(&mut m, raised, [border, w - border], y, 0.25 * t);
            }
            let (x, y) = (w - 0.5 * border, y0 + 1.4_f32.max(0.16 * (y1 - y0)));
            let r = 0.35 * border;
            slab(&mut m, BRASS, [x - r, x + r], [y - 3.0 * r, y + 3.0 * r], t);
        }
        let mut placed = Model::default();
        placed.extend_placed(m, self.hinge(leaf).0, way.to_angle());
        placed
    }

    /// How far (rad, from `x` toward `z`) leaf `leaf` has turned with the door `open`: slow to
    /// start and to stop.
    fn turn(&self, leaf: usize, open: f32) -> f32 {
        let (_, _, sign) = self.hinge(leaf);
        let o = open.clamp(0.0, 1.0);
        sign * SWING_RAD * o * o * (3.0 - 2.0 * o)
    }

    /// The transform that carries leaf `leaf` from closed to `open`, about its hinge.
    pub fn pose(&self, leaf: usize, open: f32) -> (Vec3, Quat) {
        let (hinge, ..) = self.hinge(leaf);
        let turn = Quat::from_rotation_y(-self.turn(leaf, open));
        let hinge = Vec3::new(hinge.x, 0.0, hinge.y);
        (hinge - turn * hinge, turn)
    }

    /// The leaves' boxes with the door `open`.
    pub fn colliders(&self, open: f32) -> Vec<Collider> {
        (0..Self::LEAVES)
            .map(|leaf| {
                let (hinge, way, _) = self.hinge(leaf);
                let way = Vec2::from_angle(self.turn(leaf, open)).rotate(way);
                let mid = hinge + way * (0.5 * self.half_m);
                Collider {
                    shell: None,
                    yaw: -way.to_angle(),
                    centre: Vec3::new(mid.x, 0.5 * (self.y[0] + self.y[1]), mid.y),
                    half: Vec3::new(
                        0.5 * self.half_m,
                        0.5 * (self.y[1] - self.y[0]),
                        0.5 * self.thick(),
                    ),
                }
            })
            .collect()
    }

    /// The door carried by a move of the model it hangs in: `place` moves a point of the ground
    /// plane.
    pub(super) fn placed(self, place: impl Fn(Vec2) -> Vec2) -> Self {
        Door {
            at: place(self.at),
            inward: (place(self.at + self.inward) - place(self.at)).normalize(),
            ..self
        }
    }
}

/// A light inside a building: it lights what of its `room` faces it.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Lamp {
    pub at: Vec3,
    /// Where its light has fallen to half (m).
    pub reach_m: f32,
    /// The room it lights, to just inside the walls' faces: nothing outside it is lit.
    pub room: Collider,
    /// The colour of its light (linear), [`WARM`] in most buildings.
    pub colour: Vec3,
}

/// The warm light of a building's lamps (linear).
pub const WARM: Vec3 = Vec3::new(1.0, 0.80, 0.55);

/// The most lamps a landmark has: the lamp shader's array.
pub const MAX_LAMPS: usize = 56;

/// When a building's lamps come on: by the fly's distance to its lit rooms
/// ([`distance_to_rooms`]), before its doors open.
pub const LIGHTS: Trigger = Trigger {
    at: Vec2::ZERO,
    height: None,
    opens_m: 130.0,
    closes_m: 160.0,
    seconds: 1.2,
};

/// How far (m) `p` is from the nearest room `lamps` light: 0 inside one.
pub fn distance_to_rooms(lamps: &[Lamp], p: Vec3) -> f32 {
    lamps
        .iter()
        .map(|l| {
            let d = p - l.room.centre;
            let flat = Vec2::from_angle(l.room.yaw).rotate(Vec2::new(d.x, d.z));
            let off = Vec3::new(flat.x, d.y, flat.y).abs() - l.room.half;
            off.max(Vec3::ZERO).length()
        })
        .fold(f32::INFINITY, f32::min)
}

impl Model {
    /// Hang a door of `colour` in each doorway `[u0, u1, top]` of a wall that runs along `x`
    /// (when `on_x`, else `z`), as [`super::interiors::wall`] takes them: its leaves close in the
    /// plane `plane` across the wall, from `foot` up, and swing toward `inward` (1 or -1).
    pub(super) fn hang_doors(
        &mut self,
        colour: [u8; 3],
        on_x: bool,
        doorways: &[[f32; 3]],
        [plane, inward]: [f32; 2],
        foot: f32,
    ) {
        for &[u0, u1, top] in doorways {
            let mid = 0.5 * (u0 + u1);
            let (at, inward) = if on_x {
                (Vec2::new(mid, plane), Vec2::new(0.0, inward))
            } else {
                (Vec2::new(plane, mid), Vec2::new(inward, 0.0))
            };
            self.hang_door(Door {
                at,
                inward,
                half_m: 0.5 * (u1 - u0),
                y: [foot, top],
                colour,
            });
        }
    }

    /// Hang a lamp just inside `door`, whose light falls out through it over the ground before it.
    pub(super) fn light_doorway(&mut self, door: &Door) {
        let [y0, y1] = door.y;
        let at = |inward_m: f32, y: f32| {
            let p = door.at + door.inward * inward_m;
            Vec3::new(p.x, y, p.y)
        };
        self.lamps.push(Lamp {
            at: at(3.0, y0 + 0.6 * (y1 - y0)),
            reach_m: 9.0,
            room: Collider {
                shell: None,
                yaw: -door.inward.to_angle(),
                centre: at(-3.0, 0.5 * (y0 + y1)),
                half: Vec3::new(10.0, 0.5 * (y1 - y0) + 1.0, door.half_m + 5.0),
            },
            colour: WARM,
        });
    }

    /// Hang a lamp at `at` in the room from `lo` to `hi`.
    pub(super) fn light(&mut self, at: Vec3, reach_m: f32, room: [Vec3; 2]) {
        self.light_in(WARM, at, reach_m, room);
    }

    /// [`Model::light`] with a lamp of `colour` (linear).
    pub(super) fn light_in(&mut self, colour: Vec3, at: Vec3, reach_m: f32, [lo, hi]: [Vec3; 2]) {
        self.lamps.push(Lamp {
            at,
            reach_m,
            room: Collider {
                shell: None,
                yaw: 0.0,
                centre: 0.5 * (lo + hi),
                half: 0.5 * (hi - lo),
            },
            colour,
        });
    }
}

#[cfg(test)]
#[path = "doors_tests.rs"]
pub(super) mod tests;
