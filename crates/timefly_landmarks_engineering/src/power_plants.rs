//! Generic power plants (`timefly_core::landmarks::power_plants`): each kind of works, each laid
//! out over the rectangle its plant's ground leaves it, and the cooling towers where they stand.
//!
//! In the works' own frame `x` runs along them and `z` across, from the turbine hall at the front
//! (`-z`) to the chimneys and the yard at the back. Every plant is Megawatt Mogul's, and says so.

use std::f32::consts::{FRAC_PI_2, TAU};

use timefly_core::landmarks::params::modern::{PowerPlant, PowerPlantStyle as Style};

use super::EMBED_M;
use super::models::{Finish, Lod, Model};
use super::parts::{block, face, lathe, lathe_sides, resolution, round_colliders, unit, wire};
use super::power::Plume;
use crate::prelude::*;

mod boilers;
mod cooling;
mod nuclear;
mod small;

type Colour = [u8; 3];

const CONCRETE: Colour = [172, 169, 161];
const CONCRETE_DARK: Colour = [118, 117, 112];
const SHELL_INSIDE: Colour = [92, 91, 87];
const ROOF: Colour = [112, 116, 120];
const GLAZING: Colour = [58, 74, 90];
const STEEL: Colour = [134, 140, 146];
const STEEL_DARK: Colour = [72, 78, 84];
const SILVER: Colour = [186, 190, 192];
const BRICK: Colour = [142, 80, 62];
const BRICK_DARK: Colour = [112, 62, 50];
const COAL: Colour = [34, 33, 35];
const RED: Colour = [176, 52, 44];
const WHITE: Colour = [224, 224, 220];
/// What the big halls are clad in, one to a plant.
const CLADDING: [Colour; 5] = [
    [176, 186, 194],
    [196, 194, 182],
    [148, 164, 178],
    [184, 178, 160],
    [158, 172, 162],
];
/// How far below its yard a plant's walls are founded (m): where the ground falls away or the water
/// comes up to them they stand on a quay, not in the air.
const FOOTING_M: f32 = 9.;
/// The level of the yard over the seat (m).
const YARD_M: f32 = EMBED_M as f32;

/// The model of a power plant.
pub fn power_plant(p: &PowerPlant, lod: Lod) -> Model {
    let mut w = Works::new(p, lod);
    w.quay();
    match p.style {
        Style::Brick => small::brick(&mut w),
        Style::Coal | Style::Steam => boilers::steam(&mut w, p.style == Style::Coal),
        Style::CombinedCycle => small::combined_cycle(&mut w),
        Style::GasTurbine => small::gas_turbines(&mut w),
        Style::Nuclear | Style::Boxed => nuclear::nuclear(&mut w, p.style == Style::Boxed),
        Style::Geothermal => small::geothermal(&mut w),
        Style::Biomass => boilers::biomass(&mut w),
        Style::Hydro => small::hydro(&mut w),
    }
    let mut m = Model::default();
    m.extend_placed(w.m, Vec2::from(p.at_m), 0.);
    for (k, tower) in p.towers_m.iter().enumerate() {
        cooling::tower(&mut m, *tower, (p.seed, k), lod);
    }
    m.batch_flat_parts();
    m
}

/// A plant's works while they are built, in their own frame.
struct Works<'a> {
    m: Model,
    p: &'a PowerPlant,
    lod: Lod,
    /// Half their length and width (m).
    half: Vec2,
    /// What its halls are clad in.
    clad: Colour,
}

impl<'a> Works<'a> {
    fn new(p: &'a PowerPlant, lod: Lod) -> Self {
        Works {
            m: Model::default(),
            p,
            lod,
            half: Vec2::from(p.works_m) / 2.,
            clad: CLADDING[p.seed as usize % CLADDING.len()],
        }
    }

    fn units(&self) -> usize {
        usize::from(self.p.units.max(1))
    }

    /// How big each unit is, from 0 to 1 at 600 MW.
    fn big(&self) -> f32 {
        (self.p.mw / f32::from(self.p.units.max(1)) / 600.).min(1.)
    }

    fn near(&self) -> bool {
        self.lod != Lod::Far
    }

    /// A number from 0 to 1 that is this plant's own.
    fn chance(&self, k: u32) -> f32 {
        unit(self.p.seed, k)
    }

    /// What the whole works stand on: a little under the yard on land, and seen where they stand
    /// in the water.
    fn quay(&mut self) {
        let (h, top) = (self.half, YARD_M - 0.15);
        block(
            self.m.part(CONCRETE),
            Vec3::new(-h.x, YARD_M - FOOTING_M, -h.y),
            Vec3::new(h.x, top, h.y),
        );
    }

    /// A box on the yard from `lo` to `hi` (along and across), `height` metres high, on its footing.
    fn hall(&mut self, lo: Vec2, hi: Vec2, height: f32, colour: Colour) {
        let (a, b) = (lo.min(hi), lo.max(hi));
        let top = YARD_M + height;
        block(
            self.m.part(colour),
            Vec3::new(a.x, YARD_M - FOOTING_M, a.y),
            Vec3::new(b.x, top, b.y),
        );
        if self.near() {
            // The roof, dark inside its parapet.
            let inset = (0.03 * (b - a).min_element()).min(1.);
            let (ra, rb) = (a + inset, b - inset);
            block(
                self.m.part(ROOF),
                Vec3::new(ra.x, top - 0.2, ra.y),
                Vec3::new(rb.x, top + 0.25, rb.y),
            );
        }
        let middle = (a + b) / 2.;
        self.m.collide(
            Vec3::new(middle.x, YARD_M + height / 2., middle.y),
            Vec3::new(b.x - a.x, height, b.y - a.y),
        );
    }

    /// A box that hangs or stands on others, from `lo` to `hi`, off the yard.
    fn piece(&mut self, lo: Vec3, hi: Vec3, colour: Colour) {
        let up = Vec3::Y * YARD_M;
        block(self.m.part(colour), lo.min(hi) + up, lo.max(hi) + up);
        self.m.collide((lo + hi) / 2. + up, (hi - lo).abs());
    }

    /// Glass along the front (`-z`) or back of a hall: a band between the heights `y0` and `y1`,
    /// parted into `panes` windows.
    fn windows(&mut self, x: [f32; 2], z: f32, y: [f32; 2], panes: usize) {
        if !self.near() {
            return;
        }
        let panes = if self.lod == Lod::Full { panes } else { 1 };
        let wide = (x[1] - x[0]) / panes as f32;
        let gap = if panes > 1 { 0.12 * wide } else { 0. };
        let b = self.m.part(GLAZING);
        for k in 0..panes {
            let from = x[0] + k as f32 * wide;
            block(
                b,
                Vec3::new(from + gap, YARD_M + y[0], z - 0.15),
                Vec3::new(from + wide - gap, YARD_M + y[1], z + 0.15),
            );
        }
    }

    /// A chimney at `(x, z)`, `height` metres high, in `colour`, banded red and white if `banded`.
    fn chimney(&mut self, at: Vec2, height: f32, foot: f32, colour: Colour, banded: bool) {
        let n = resolution(self.lod, 20, 12, 6);
        let radius = |y: f32| foot * (1. - 0.45 * (y / height).sqrt());
        let band = |w: &mut Self, lo: f32, hi: f32, colour: Colour| {
            let profile = [(radius(lo), YARD_M + lo), (radius(hi), YARD_M + hi)];
            lathe(w.m.round_part(colour), at, &profile, n, 0.);
        };
        let bands = if banded && self.near() { 6 } else { 0 };
        let plain = if bands > 0 { 0.62 * height } else { height };
        block(
            self.m.part(CONCRETE_DARK),
            Vec3::new(at.x - foot * 1.2, YARD_M - FOOTING_M, at.y - foot * 1.2),
            Vec3::new(at.x + foot * 1.2, YARD_M + 1.5, at.y + foot * 1.2),
        );
        let steps = resolution(self.lod, 4, 2, 1);
        for k in 0..steps {
            let of = |k: usize| plain * k as f32 / steps as f32;
            band(self, of(k), of(k + 1), colour);
        }
        for k in 0..bands {
            let of = |k: usize| plain + (height - plain) * k as f32 / bands as f32;
            band(self, of(k), of(k + 1), if k % 2 == 0 { WHITE } else { RED });
        }
        if self.lod == Lod::Full {
            let mouth = [
                (0.8 * radius(height), YARD_M + height + 0.02),
                (0., YARD_M + height + 0.05),
            ];
            lathe_sides(self.m.part(STEEL_DARK), at, &mouth, n, 0.);
        }
        round_colliders(
            &mut self.m,
            at,
            &[
                (foot, YARD_M),
                (radius(0.3 * height), YARD_M + 0.3 * height),
                (radius(height), YARD_M + height),
            ],
        );
    }

    /// A round tank or silo with a low cone on it.
    fn tank(&mut self, at: Vec2, radius: f32, height: f32, colour: Colour) {
        let n = resolution(self.lod, 24, 14, 8);
        let profile = [
            (radius, YARD_M - FOOTING_M),
            (radius, YARD_M + height),
            (0., YARD_M + height + 0.12 * radius),
        ];
        lathe(self.m.round_part(colour), at, &profile, n, 0.);
        round_colliders(
            &mut self.m,
            at,
            &[(radius, YARD_M), (radius, YARD_M + height)],
        );
    }

    /// A covered bridge for a conveyor, from `a` to `b` off the yard, on trestles.
    fn conveyor(&mut self, a: Vec3, b: Vec3, wide: f32) {
        let up = Vec3::Y * YARD_M;
        let (a, b) = (a + up, b + up);
        let along = (b - a).normalize();
        let side = along.cross(Vec3::Y).normalize() * wide / 2.;
        let over = side.cross(along).normalize() * wide * 0.5;
        let part = self.m.part(STEEL);
        let ring = |p: Vec3| {
            [
                p - side - over,
                p + side - over,
                p + side + over,
                p - side + over,
            ]
        };
        let (near, far) = (ring(a), ring(b));
        face(part, &near, -along);
        face(part, &far, along);
        for (k, out) in [-over, side, over, -side].into_iter().enumerate() {
            let j = (k + 1) % 4;
            face(part, &[near[k], near[j], far[j], far[k]], out);
        }
        let steps = ((b - a).length() / 30.).ceil().max(1.) as usize;
        for k in 0..steps {
            let t = (k as f32 + 0.5) / steps as f32;
            let at = a.lerp(b, t);
            self.m.collide(
                at,
                Vec3::new(
                    ((b.x - a.x).abs() / steps as f32).max(wide),
                    wide + (b.y - a.y).abs() / steps as f32,
                    ((b.z - a.z).abs() / steps as f32).max(wide),
                ),
            );
            if self.near() {
                let legs = self.m.part(STEEL_DARK);
                for s in [-side, side] {
                    let foot = Vec3::new(at.x, YARD_M - 1., at.z) + s * 1.3;
                    wire(legs, foot, at + s * 0.9 - over, 0.35);
                }
            }
        }
    }

    /// A row of cooling cells with a fan on each, `n` of them from `from` along `along`.
    fn cells(&mut self, from: Vec2, along: Vec2, n: usize) {
        const CELL_M: f32 = 13.;
        const HIGH_M: f32 = 11.;
        let to = from + along * CELL_M * n as f32 + along.perp().abs() * CELL_M;
        self.hall(from, to, HIGH_M, [150, 142, 124]);
        for k in 0..n {
            let at = from + along * CELL_M * (k as f32 + 0.5) + along.perp().abs() * CELL_M / 2.;
            let top = YARD_M + HIGH_M;
            if self.near() {
                let fan = [(4.9, top), (4.3, top + 2.2), (4.7, top + 3.6)];
                let sides = resolution(self.lod, 16, 8, 6);
                lathe_sides(self.m.round_part(CONCRETE), at, &fan, sides, 0.);
                let dark = [(4.5, top + 3.1), (0., top + 3.2)];
                lathe_sides(self.m.part(STEEL_DARK), at, &dark, sides, 0.);
            }
        }
        let middle = (from + to) / 2.;
        self.m.plumes.push(Plume {
            foot: Vec3::new(middle.x, YARD_M + HIGH_M + 4., middle.y),
            width_m: 14.,
            height_m: 90.,
            thick: 0.6,
        });
    }

    /// The logo on a wall at `(x, z)` that faces `out`, its middle `mid` metres up. A plain hall
    /// takes it straight on its cladding.
    fn logo(&mut self, at: Vec2, out: Vec2, mid: f32, size: f32) {
        self.m.logo(
            Vec3::new(at.x, YARD_M + mid, at.y),
            Vec3::new(out.x, 0., out.y),
            size,
        );
    }

    /// The logos at either end and over the front of a hall from `lo` to `hi`, `height` high.
    fn logos(&mut self, lo: Vec2, hi: Vec2, height: f32) {
        let middle = (lo + hi) / 2.;
        let size = |wide: f32| (0.62 * height).min(0.7 * wide).min(34.);
        let (long, deep) = (size(hi.x - lo.x), size(hi.y - lo.y));
        let mid = |size: f32| height - 0.12 * height - size / 2.;
        self.logo(Vec2::new(middle.x, lo.y), Vec2::NEG_Y, mid(long), long);
        self.logo(Vec2::new(lo.x, middle.y), Vec2::NEG_X, mid(deep), deep);
        self.logo(Vec2::new(hi.x, middle.y), Vec2::X, mid(deep), deep);
    }
}

#[cfg(test)]
#[path = "power_plants_tests.rs"]
mod tests;
