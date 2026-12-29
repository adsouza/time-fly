//! Fruit made round, for the eye close by ([`PlantBuilder::close_up`]). Each lies over the coarser
//! one of the full mesh and hides it, so that the two can be drawn together.

use std::f32::consts::{PI, TAU};

use bevy::prelude::*;

use super::build::{PlantBuilder, Tube};
use crate::plants::material::PlantPart;

const SIDES: usize = 12;
const BANDS: usize = 8;

/// A fruit's place: its middle, the way from its one end to the other (a unit vector), and half
/// its length and width.
#[derive(Copy, Clone, Debug)]
pub(super) struct Round {
    pub middle: Vec3,
    pub axis: Vec3,
    pub long: f32,
    pub half: f32,
}

impl Round {
    /// An oval, slightly larger, so that the coarse fruit's corners stay inside.
    pub fn oval(self, b: &mut PlantBuilder, sway: impl Fn(Vec3) -> f32) {
        let ring = |k: usize| {
            let (sin, cos) = (PI * k as f32 / BANDS as f32).sin_cos();
            (-cos, if k.is_multiple_of(BANDS) { 0.0 } else { sin })
        };
        self.lathe(b, &std::array::from_fn::<_, { BANDS + 1 }, _>(ring), sway);
    }

    /// The solid with these rings: each one's way along the axis (-1 to 1) and its share of the
    /// half width.
    pub fn lathe(self, b: &mut PlantBuilder, rings: &[(f32, f32)], sway: impl Fn(Vec3) -> f32) {
        let along = |r: &(f32, f32)| self.middle + self.axis * (self.long * r.0);
        let tube = Tube::along(
            rings.iter().map(along).collect(),
            rings.iter().map(|r| self.half * r.1).collect(),
            SIDES,
            sway,
        );
        b.tube(PlantPart::Painted, &tube, |_, _| 1.0);
    }

    /// `count` four-sided spikes spread over an oval, each `wide` and `tall` in half widths.
    pub fn spikes(
        self,
        b: &mut PlantBuilder,
        (count, wide, tall): (usize, f32, f32),
        sway: impl Fn(Vec3) -> f32,
    ) {
        let turn = Quat::from_rotation_arc(Vec3::Y, self.axis);
        for i in 0..count {
            let y = 1.0 - (2 * i + 1) as f32 / count as f32;
            let (sin, cos) = (TAU * 0.618_034 * i as f32).sin_cos();
            let r = (1.0 - y * y).sqrt();
            let on = Vec3::new(r * cos, y, r * sin);
            // Out of the oval's face, not out of its middle.
            let out = Vec3::new(on.x / self.half, on.y / self.long, on.z / self.half);
            let out = turn * out.normalize();
            let on = self.middle + turn * (on * Vec3::new(self.half, self.long, self.half));
            let spine = vec![on - out * (0.05 * self.half), on + out * (tall * self.half)];
            let spike = Tube::along(spine, vec![wide * self.half, 0.0], 4, &sway);
            b.tube(PlantPart::Painted, &spike, |_, _| 1.0);
        }
    }
}
