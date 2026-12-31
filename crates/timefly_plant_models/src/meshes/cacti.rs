//! The cacti grown for their fruit: a prickly pear's pads, and a dragon fruit's stems over a post.
//! Their fruit is a little larger than life, as the fruit trees' is.

use std::f32::consts::{PI, TAU};

use crate::prelude::*;
use timefly_core::vegetation::kinds::PlantKind;

use super::PlantVariantMeshes;
use super::build::{Normals, PlantBuilder, Rng, Tube, heading};
use super::round::Round;
use super::{fruit_leaves, low};
use crate::look::{LEAF_CANOPY, PlantPart};
use timefly_core::vegetation::kinds::PlantLod;

/// Colours (linear): the pads' blue green and the new ones', and both plants' fruit.
const PAD: [f32; 3] = [0.105, 0.2, 0.085];
const NEW_PAD: [f32; 3] = [0.16, 0.3, 0.09];
const TUNA: [f32; 3] = [0.62, 0.02, 0.13];
const DRAGON: [f32; 3] = [0.85, 0.02, 0.2];
/// A dragon fruit's green-tipped scales.
const SCALES: [f32; 3] = [0.5, 0.5, 0.12];

fn sway(top: f32) -> impl Fn(Vec3) -> f32 + Copy {
    move |p: Vec3| top * p.y.clamp(0.0, 1.0)
}

/// A flat pad: its foot, the way it grows, its face's normal, its length and half its width.
struct Pad {
    foot: Vec3,
    up: Vec3,
    face: Vec3,
    long: f32,
    half: f32,
}

impl Pad {
    /// A pad from `foot` along `up`, about `long` and half `half` as wide, turned anyhow.
    fn new(rng: &mut Rng, foot: Vec3, up: Vec3, long: f32, half: f32) -> Pad {
        Pad {
            foot,
            up,
            face: up.cross(heading(rng.range(0.0, PI))).normalize_or(Vec3::Z),
            long: long * rng.range(0.9, 1.1),
            half,
        }
    }

    /// The middle of its edge at `t` (-1 to 1) across its top.
    fn rim(&self, t: f32) -> (Vec3, Vec3) {
        let side = self.up.cross(self.face).normalize();
        let (sin, cos) = (t * 1.25).sin_cos();
        let middle = self.foot + self.up * (0.56 * self.long);
        let out = (side * sin + self.up * cos).normalize();
        let edge = side * (sin * self.half) + self.up * (cos * 0.44 * self.long);
        (middle + edge, out)
    }

    fn build(&self, b: &mut PlantBuilder) {
        let at = |t: f32| self.foot + self.up * (self.long * t);
        // Four corners round: its two edges, and a face between them on either side. The tube
        // turns them about the pad's axis from here ([`PlantBuilder::tube`]).
        let turn = Quat::from_rotation_arc(Vec3::Y, self.up);
        let side = self.up.cross(self.face).normalize();
        let phase = (turn * Vec3::Z).dot(side).atan2((turn * Vec3::X).dot(side));
        let rings = [
            (0.0, 0.42),
            (0.28, 0.88),
            (0.6, 1.0),
            (0.87, 0.68),
            (1.0, 0.0),
        ];
        let tube = Tube::along(
            rings.map(|r| at(r.0)).to_vec(),
            rings.map(|r| self.half * r.1).to_vec(),
            4,
            sway(0.25),
        );
        let thick = |_, side: usize| if side.is_multiple_of(2) { 1.0 } else { 0.26 };
        b.tube(PlantPart::Painted, &tube.phase(phase), thick);
    }
}

/// The most triangles of a prickly pear: more than another shrub's, for its many pads.
pub const PRICKLY_PEAR_TRIANGLES: usize = 500;

/// A thicket of three stems, each pad turned from the one that bears it, two on every second:
/// four pads to a stem, the last two bearing the fruit.
fn pads(v: usize) -> Vec<Pad> {
    let mut rng = Rng::new(PlantKind::PricklyPear, v);
    let turn = rng.range(0.0, TAU);
    let mut out: Vec<Pad> = Vec::new();
    let mut young = Vec::new();
    for stem in 0..3 {
        let lean = heading(turn + TAU * stem as f32 / 3.0);
        let mut up = (Vec3::Y + lean * rng.range(0.25, 0.6)).normalize();
        let mut foot = lean * 0.07;
        for tier in 0..2 {
            let pad = Pad::new(&mut rng, foot, up, [0.4, 0.36][tier], [0.15, 0.15][tier]);
            let (at, grow) = pad.rim(rng.range(-0.5, 0.5));
            foot = at - grow * 0.035;
            up = (grow + Vec3::Y * 0.8 + lean * 0.3).normalize();
            if tier == 1 {
                for t in [-0.62, 0.62] {
                    let (at, grow) = pad.rim(t * rng.range(0.8, 1.2));
                    let up = (grow + Vec3::Y * 0.4).normalize();
                    young.push(Pad::new(&mut rng, at - grow * 0.035, up, 0.3, 0.115));
                }
            }
            out.push(pad);
        }
        out.append(&mut young);
    }
    out
}

/// A fruit as [`fruit`] sets it, round, for the eye close by.
fn round(at: Vec3, out: Vec3, half: f32, long: f32) -> Round {
    Round {
        middle: at + out * (0.65 * half * long),
        axis: out,
        long: 1.1 * half * long,
        half: 1.08 * half,
    }
}

/// A fruit from `at` along `out`.
fn fruit(b: &mut PlantBuilder, at: Vec3, out: Vec3, half: f32, long: f32, top: f32) {
    // The large ones are round, the small ones lozenges.
    let (rings, sides): (&[(f32, f32)], usize) = if half > 0.04 {
        (&[(-0.4, 0.0), (0.1, 0.87), (1.2, 0.87), (1.7, 0.0)], 5)
    } else {
        (&[(-0.4, 0.0), (0.8, 1.0), (1.7, 0.0)], 4)
    };
    let spine = rings.iter().map(|r| at + out * (half * long * r.0));
    let radii = rings.iter().map(|r| half * r.1).collect();
    let tube = Tube::along(spine.collect(), radii, sides, sway(top));
    b.tube(PlantPart::Painted, &tube, |_, _| 1.0);
}

pub(super) fn prickly_pear(v: usize, lod: PlantLod) -> PlantVariantMeshes {
    let pads = pads(v);
    if lod == PlantLod::Low {
        let mut b = PlantBuilder::new(Normals::OutOfAxis);
        b.paint(PAD);
        // The whole thicket's outline, seen from any side.
        let top = pads.iter().map(|p| p.foot.y + p.up.y * p.long);
        let top = top.fold(0.0, f32::max);
        let reach = |p: &Pad| (p.foot + p.up * (0.6 * p.long)).xz().length() + 0.8 * p.half;
        let wide = pads.iter().map(reach).fold(0.0, f32::max);
        for right in [Vec3::X, Vec3::Z] {
            let levels = [(0.0, 0.16), (0.72 * top, wide), (top, 0.0)];
            low::upright(&mut b, PlantPart::Painted, false, right, &levels, |y| {
                0.25 * y
            });
        }
        return b.finish();
    }
    let mut b = PlantBuilder::new(Normals::AsGiven);
    for (i, pad) in pads.iter().enumerate() {
        b.paint(if i % 4 > 1 { NEW_PAD } else { PAD });
        pad.build(&mut b);
    }
    b.paint(TUNA);
    for (_, pad) in pads.iter().enumerate().filter(|(i, _)| i % 4 > 1) {
        for t in [-0.6, 0.15, 0.8] {
            let (at, out) = pad.rim(t);
            fruit(&mut b, at, out, 0.026, 1.4, 0.25);
            b.close_up(|b| round(at, out, 0.026, 1.4).oval(b, sway(0.25)));
        }
    }
    b.finish()
}

/// Where a dragon fruit's post ends, and its half width.
const POST: (f32, f32) = (0.72, 0.045);

/// Its stems: over the post's top and down again.
fn hanging(v: usize) -> Vec<[Vec3; 4]> {
    let mut rng = Rng::new(PlantKind::DragonFruit, v);
    let turn = rng.range(0.0, TAU);
    (0..18)
        .map(|k| {
            let out = heading(turn + TAU * (k as f32 + rng.range(-0.3, 0.3)) / 9.0);
            // Nine that hang close to the post, and nine over them.
            let over = if k < 9 { 0.0 } else { 0.13 };
            let reach = over + rng.range(0.17, 0.27);
            let top = POST.0 + over + rng.range(0.04, 0.12);
            let foot = rng.range(0.14, 0.4) + over;
            [
                Vec3::Y * (POST.0 - 0.04) + out * 0.03,
                out * (reach * 0.5) + Vec3::Y * top,
                out * (reach * 0.9) + Vec3::Y * (top - 0.13),
                out * reach + Vec3::Y * foot,
            ]
        })
        .collect()
}

pub(super) fn dragon_fruit(v: usize, lod: PlantLod) -> PlantVariantMeshes {
    let stems = hanging(v);
    let top = 0.3;
    let leaves = fruit_leaves(PlantKind::DragonFruit).unwrap_or(LEAF_CANOPY);
    let post = |b: &mut PlantBuilder, sides| {
        let spine = vec![Vec3::ZERO, Vec3::Y * POST.0];
        let tube = Tube::along(spine, vec![POST.1; 2], sides, sway(0.05));
        b.tube(PlantPart::Bark, &tube, |_, _| 1.0);
    };
    if lod == PlantLod::Low {
        let mut b = PlantBuilder::new(Normals::OutOfAxis);
        b.leaf_tone(leaves);
        post(&mut b, 3);
        for s in stems.iter().step_by(5).take(4) {
            low::spire(&mut b, PlantPart::Leaf, s[3], s[1], 0.13, sway(top));
        }
        return b.finish();
    }
    let mut b = PlantBuilder::detailed(lod);
    b.leaf_tone(leaves);
    post(&mut b, 5);
    let step = if lod == PlantLod::Mid { 2 } else { 1 };
    for s in stems.iter().step_by(step) {
        // Three wings to a stem.
        let tube = Tube::along(s.to_vec(), vec![0.03, 0.038, 0.036, 0.018], 3, sway(top));
        b.tube(PlantPart::Leaf, &tube, |_, _| 1.0);
    }
    for (k, s) in stems.iter().enumerate().skip(9 + step - 1).step_by(step) {
        let at = s[2].lerp(s[3], 0.25 + 0.5 * (k % 3) as f32 / 2.0);
        let out = (at.with_y(0.0).normalize_or(Vec3::X) + Vec3::Y * 0.35).normalize();
        b.paint(DRAGON);
        fruit(&mut b, at, out, 0.045, 1.2, top);
        if lod == PlantLod::Full {
            b.paint(SCALES);
            fruit(&mut b, at + out * 0.085, out, 0.018, 1.4, top);
            b.close_up(|b| {
                let whole = round(at, out, 0.045, 1.2);
                whole.spikes(b, (16, 0.26, 0.5), sway(top));
                b.paint(DRAGON);
                whole.oval(b, sway(top));
            });
        }
    }
    b.finish()
}
