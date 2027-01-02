//! A fixed pool on the same water surface, clock and snapshot as ships.
//! Wildlife is decorative. No route, vessel or moving obstacle is created.
use super::{marks, monitor, roaming, scales, voices, walkers};
use crate::audio::{Footfall, SoundAt, Tread};
use crate::hydro::{HydroCache, HydroStatus};
use crate::plants::PlantTiles;
use crate::render_origin::RenderOrigin;
use crate::scene::PlantView;
use crate::scene::TERRAIN_LAYER;
use crate::scene::shade_floor_emissive;
use crate::ships::{ShipAssets, ShipSystems, Ships, dropped, load_ship_assets, wake_placement};
use crate::spotting::Spottable;
use crate::textures::PaintImages;
use bevy::camera::visibility::{RenderLayers, VisibilityRange};
use bevy::color::Mix;
use bevy::light::NotShadowCaster;
use bevy::math::{DVec2, DVec3};
use bevy::prelude::*;
use bevy::transform::TransformSystems;
use std::collections::HashMap;
use std::sync::{Arc, Weak};
use timefly_core::discoveries::Find;
use timefly_core::maritime::wildlife::{
    Animal, CAP, Encounter, Pose, RANGE, SIGHT_REACH_M, nearby, sighted,
};
use timefly_core::region::grid::RegionGrid;
use timefly_core::shore_walk::{ShoreWalk, WalkPose, drawn_spot};
use timefly_core::spatial::TileRect;
use timefly_core::terrain::blended_water;
use timefly_landmarks::geometry::{Builder, oval, profile, textured};
use timefly_texgen::DETAIL_SCALE;
use timefly_texgen::scales::scale_texture;

pub(crate) fn install(app: &mut App) {
    app.add_message::<Footfall>()
        .add_message::<SoundAt>()
        .init_resource::<SeaSightings>()
        .init_resource::<crate::scene::RegionAssetTurn>()
        .add_systems(
            Startup,
            setup
                .after(load_ship_assets)
                .run_if(not(resource_exists::<crate::scene::GlobeRenderStatus>)),
        )
        .add_systems(
            Update,
            setup
                .run_if(resource_exists::<crate::scene::GlobeRenderStatus>)
                .run_if(resource_exists::<ShipAssets>)
                .run_if(crate::scene::region_assets_due),
        )
        .add_systems(
            PostUpdate,
            (
                animate
                    .after(ShipSystems)
                    .before(TransformSystems::Propagate),
                seek,
            ),
        );
}

#[derive(Component, Copy, Clone)]
struct Slot {
    index: usize,
    part: Part,
}

#[derive(Copy, Clone)]
enum Part {
    Body(Animal),
    /// The tail behind its joint, swinging ([`tail`]).
    Tail(Animal),
    /// One of a plesiosaur's four flippers, beating ([`flipper_turn`]).
    Flipper(usize),
    /// The next joints of a monitor's long tail ([`monitor::link_turn`]).
    Link(Animal, usize),
    /// A monitor's tongue, flicking out ([`monitor::flick`]).
    Tongue(Animal),
    /// One of a crocodilian's or a monitor's four legs, stepping ([`leg_turn`]).
    Leg(Animal, usize),
    Spray,
    Foam,
}

/// How a sea animal's tail swings: up and down (a whale's or dolphin's flukes) or side to
/// side (a shark's or crocodile's), about a joint across the body at `x`.
#[derive(Copy, Clone, Debug, PartialEq)]
enum Swing {
    Flukes,
    Sweep,
}

/// Where an animal's tail bends (x, m from the body's centre, forward +X), how it swings, its
/// swing either way (radians) and one beat's period (s): a dolphin beats its flukes about
/// once a second, a great whale every few seconds (Fish 1993; Videler 1993), a shark sweeps
/// its tail twice as slowly as a dolphin beats, a crocodile only idles.
fn tail(animal: Animal) -> (f32, Swing, f32, f32) {
    match animal {
        Animal::Alligator | Animal::Crocodile => (-0.7, Swing::Sweep, 0.12, 3.2),
        Animal::WaterMonitor | Animal::NileMonitor => (monitor::JOINTS[0], Swing::Sweep, 0.2, 1.6),
        Animal::Shark | Animal::Megalodon => (-0.75, Swing::Sweep, 0.2, 1.7),
        Animal::Basilosaurus => (-3.0, Swing::Flukes, 0.1, 3.4),
        Animal::Plesiosaur => (-1.5, Swing::Sweep, 0.07, 3.6),
        Animal::Mosasaur => (-2.2, Swing::Sweep, 0.24, 2.6),
        Animal::Whale => (-3.0, Swing::Flukes, 0.13, 4.0),
        Animal::Dolphin | Animal::Boto | Animal::SouthAsianDolphin => {
            (-0.5, Swing::Flukes, 0.2, 1.1)
        }
    }
}

/// The tail's turn at time `t` (s) for the animal in pool slot `index` (so a school beats out
/// of step), about its joint.
fn tail_turn(animal: Animal, index: usize, t: f64) -> Quat {
    let (_, swing, amplitude, period) = tail(animal);
    let phase = std::f64::consts::TAU * t / f64::from(period) + 1.7 * index as f64;
    let angle = amplitude * phase.sin() as f32;
    match swing {
        Swing::Flukes => Quat::from_rotation_z(angle),
        Swing::Sweep => Quat::from_rotation_y(angle),
    }
}

/// Where a plesiosaur's flippers join it: the front pair, then the back, right (+z) then left.
const FLIPPER_ROOTS: [Vec3; 4] = [
    Vec3::new(1.05, -0.22, 0.52),
    Vec3::new(1.05, -0.22, -0.52),
    Vec3::new(-1.0, -0.20, 0.46),
    Vec3::new(-1.0, -0.20, -0.46),
];
/// One beat of its flippers (s), how far it takes them up and down (radians), and how much
/// their blades tilt with it.
const FLIPPER_BEAT: (f64, f32, f32) = (2.4, 0.55, 0.35);

/// Flipper `k`'s turn about its root at time `t` (s): the front pair and the back beat in turn,
/// the way they flew through the water.
fn flipper_turn(k: usize, index: usize, t: f64) -> Quat {
    let (period, reach, tilt) = FLIPPER_BEAT;
    let pair = k / 2;
    let side = if k.is_multiple_of(2) { 1. } else { -1. };
    let phase = std::f64::consts::TAU * t / period + 1.7 * index as f64 - 1.9 * pair as f64;
    let (s, c) = phase.sin_cos();
    Quat::from_rotation_x(-side * reach * s as f32) * Quat::from_rotation_z(tilt * c as f32)
}

/// A plesiosaur's flipper `k` about its root: a long tapering blade swept back.
fn flipper(k: usize) -> Builder {
    let side = if k.is_multiple_of(2) { 1. } else { -1. };
    let long = if k < 2 { 1.75 } else { 1.5 };
    let mut b = Builder::default();
    // Rings of a flattened blade from the root out.
    let rings = [
        [0., 0.22, 0.10],
        [0.3, 0.27, 0.08],
        [0.65, 0.19, 0.05],
        [0.92, 0.09, 0.025],
        [1.0, 0.02, 0.01],
    ];
    let at = |[out, half, thick]: [f32; 3], turn: f32| {
        let (s, c) = turn.sin_cos();
        let back = -0.75 * out * out * long;
        Vec3::new(back + half * c, thick * s, side * out * long)
    };
    let last = rings.len() - 1;
    b.sheet(last, 8, |around, along| {
        let turn = -side * std::f32::consts::TAU * around;
        at(rings[(along * last as f32).round() as usize], turn)
    });
    b
}

/// Where a crocodilian's legs join it: the front pair, then the back, right (+z) then left.
const LEG_ROOTS: [Vec3; 4] = [
    Vec3::new(0.36, 0., 0.12),
    Vec3::new(0.36, 0., -0.12),
    Vec3::new(-0.34, 0., 0.12),
    Vec3::new(-0.34, 0., -0.12),
];
fn leg_roots(animal: Animal) -> [Vec3; 4] {
    if monitor(animal) {
        monitor::LEG_ROOTS
    } else {
        LEG_ROOTS
    }
}
/// How far (radians) a leg swings to the front and to the back, and lifts as it comes forward.
const LEG_SWING: f32 = 0.42;
const LEG_LIFT: f32 = 0.3;
/// How far (m) its foot is out from its root, and how far the leg reaches down as it lifts the
/// body to walk (radians).
pub(super) const FOOT_OUT_M: f32 = 0.26;
const LEG_DOWN: f32 = 0.19;

/// A crocodilian's leg `k` about its root: bent and splayed, the foot flat on the bank.
pub(super) fn leg(k: usize) -> Builder {
    let side = if k.is_multiple_of(2) { 1. } else { -1. };
    let reach = if k < 2 { 0.11 } else { -0.13 };
    let at = |x, y, z: f32| Vec3::new(x, y, z * side);
    let elbow = at(reach, -0.075, 0.18);
    let foot = at(reach - 0.13, -0.126, FOOT_OUT_M);
    let mut b = Builder::default();
    b.prism(Vec3::ZERO, elbow, 0.065);
    b.prism(elbow, foot, 0.043);
    b.cuboid(foot, Vec3::new(0.15, 0.05, 0.075), Quat::IDENTITY);
    b
}

#[cfg(test)]
fn leg_of(animal: Animal, k: usize) -> Builder {
    if monitor(animal) {
        monitor::leg(k)
    } else {
        leg(k)
    }
}

/// How many steps leg `k` has taken as its animal walks `w`: a front leg steps with the back leg of
/// the other side.
fn steps(k: usize, w: &WalkPose) -> f64 {
    // One step to and fro takes the body on as far as its feet reach on the ground.
    let step_m = std::f64::consts::TAU * f64::from(FOOT_OUT_M * LEG_SWING);
    let lag = if matches!(k, 0 | 3) { 0. } else { 0.5 };
    w.walked_m / step_m - lag
}

/// Leg `k`'s turn about its root as its animal walks `w`: a front leg steps with the back leg of
/// the other side, on the ground as it goes back and lifted as it comes forward. In the water the
/// legs trail, and paddle a little.
fn leg_turn(k: usize, w: &WalkPose) -> Quat {
    let side = if k.is_multiple_of(2) { 1. } else { -1. };
    let turn = steps(k, w).rem_euclid(1.) as f32 * std::f32::consts::TAU;
    let (s, c) = turn.sin_cos();
    let (moving, wet) = (w.moving as f32, w.afloat as f32);
    let sweep = moving * LEG_SWING * s * (1. - 0.6 * wet) - 0.55 * wet;
    let down = moving * (1. - wet) * (LEG_DOWN - LEG_LIFT * c.max(0.)) + 0.25 * wet;
    Quat::from_rotation_x(side * down) * Quat::from_rotation_y(side * sweep)
}

/// Whether leg `k`'s foot comes down between two moments of its animal's walk: it is on the ground
/// from where [`leg_turn`] has it farthest forward. Not while the animal swims.
fn comes_down(k: usize, before: &WalkPose, now: &WalkPose) -> bool {
    let steps = |w: &WalkPose| (steps(k, w) - 0.25).floor();
    now.afloat < 0.5 && now.moving > 0. && steps(now) > steps(before)
}

/// What a crocodile or an alligator of [`length_m`] weighs (kg). A monitor is too light to be heard.
const CROCODILIAN_KG: f32 = 80.;

/// The steps a crocodilian takes between two moments of its walk, as they are heard, in water as
/// deep (m) as `depth_m` tells.
fn footfalls(
    animal: Animal,
    before: &Pose,
    now: &Pose,
    depth_m: impl Fn(DVec2) -> f64,
) -> Vec<Footfall> {
    let (Animal::Alligator | Animal::Crocodile) = animal else {
        return Vec::new();
    };
    let (Some(was), Some(walk)) = (&before.walk, &now.walk) else {
        return Vec::new();
    };
    let fall = |k: usize| {
        let root = LEG_ROOTS[k].as_dvec3();
        let side = root.z + root.z.signum() * f64::from(FOOT_OUT_M);
        let at = now.position + now.heading * root.x + now.heading.perp() * side;
        Footfall {
            at_m: DVec3::new(at.x, walk.feet_m, at.y),
            tread: Tread::Pad,
            load_kg: 0.5 * CROCODILIAN_KG,
            brisk: walk.moving as f32,
            wet: depth_m(at) > roaming::SPLASHES_M,
        }
    };
    let down = (0..4).filter(|&k| comes_down(k, was, walk));
    down.map(fall).collect()
}

/// The phrase of song that `e`, posed `p` now, starts between two moments (s), if it does.
fn song(e: &Encounter, p: &Pose, before: f64, now: f64) -> Option<SoundAt> {
    e.sings(before, now).then(|| SoundAt {
        voice: voices::of_whale(e.seed),
        at_m: DVec3::new(p.position.x, p.surface + p.height, p.position.y),
    })
}

/// A body being built in two pieces split at the tail's joint: what lies ahead of it and the
/// tail behind, which overlap a little so the joint stays closed as the tail swings.
struct Split {
    joint: f32,
    front: Builder,
    tail: Builder,
}

impl Split {
    /// The piece a part at `x` belongs to.
    fn at(&mut self, x: f32) -> &mut Builder {
        if x < self.joint {
            &mut self.tail
        } else {
            &mut self.front
        }
    }

    /// A tetrahedral fin, in the piece its centre lies in.
    fn fin(&mut self, p: [[f32; 3]; 4]) {
        let x = p.iter().map(|q| q[0]).sum::<f32>() / 4.;
        self.at(x).add(
            &p.map(Vec3::from),
            &[[0, 1, 2], [0, 2, 3], [0, 3, 1], [1, 3, 2]],
        );
    }
}

/// About how long (m) the drawn animal is.
fn length_m(animal: Animal) -> f32 {
    match animal {
        Animal::Alligator | Animal::Crocodile => 2.7,
        Animal::WaterMonitor | Animal::NileMonitor => 2.0,
        Animal::Shark => 3.7,
        Animal::Megalodon => 15.0,
        Animal::Basilosaurus => 17.0,
        Animal::Plesiosaur => 8.5,
        Animal::Mosasaur => 13.0,
        Animal::Whale => 13.0,
        Animal::Dolphin | Animal::Boto | Animal::SouthAsianDolphin => 2.8,
    }
}

/// The section of a profile at `x`, between its neighbours.
pub(super) fn section_at(sections: &[[f32; 4]], x: f32) -> [f32; 4] {
    let k = sections
        .windows(2)
        .position(|w| x <= w[1][0])
        .unwrap_or(sections.len() - 2);
    let (a, b) = (sections[k], sections[k + 1]);
    let t = ((x - a[0]) / (b[0] - a[0])).clamp(0., 1.);
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t)
}

/// The whole body in one piece (both of [`body_parts`], and its legs).
#[cfg(test)]
fn body(animal: Animal) -> Builder {
    let [mut front, tail] = body_parts(animal);
    front.append_shifted(&tail, Vec3::ZERO);
    if scaly(animal) {
        for (k, root) in leg_roots(animal).into_iter().enumerate() {
            front.append_shifted(&leg_of(animal, k), root);
        }
    }
    front
}

/// An animal's profile from tail to nose, in metres. The forward axis is +X. Each section gives
/// x, vertical centre, vertical radius and half beam.
pub(super) fn sections(animal: Animal) -> Vec<[f32; 4]> {
    let sections: &[[f32; 4]] = match animal {
        Animal::Alligator | Animal::Crocodile => &[
            [-1.55, -0.125, 0.012, 0.012],
            [-1.12, -0.075, 0.078, 0.06],
            [-0.64, -0.025, 0.12, 0.135],
            [-0.33, 0., 0.15, 0.21],
            [0.15, 0., 0.155, 0.22],
            [0.49, 0., 0.125, 0.14],
            [0.64, 0.04, 0.11, 0.16],
            [0.83, 0.035, 0.062, 0.136],
            [1.08, 0.04, 0.05, 0.113],
            [1.14, 0.045, 0.043, 0.078],
        ],
        Animal::WaterMonitor | Animal::NileMonitor => &monitor::SECTIONS,
        Animal::Basilosaurus => &[
            [-8.6, 0., 0.06, 0.11],
            [-6., 0.13, 0.31, 0.34],
            [-2., 0., 0.54, 0.55],
            [2.8, 0., 0.84, 0.73],
            [5.5, 0., 0.74, 0.66],
            [6.4, 0.03, 0.64, 0.58],
            [7., -0.13, 0.33, 0.35],
            [8.5, -0.16, 0.13, 0.165],
        ],
        // A barrel of a body, a small head on a neck longer than it, a short tail.
        Animal::Plesiosaur => &[
            [-3.0, -0.02, 0.04, 0.04],
            [-2.2, -0.02, 0.17, 0.16],
            [-1.4, -0.03, 0.42, 0.50],
            [-0.3, -0.03, 0.62, 0.82],
            [0.8, -0.02, 0.55, 0.72],
            [1.5, 0.03, 0.30, 0.34],
            [2.1, 0.10, 0.18, 0.18],
            [3.4, 0.24, 0.125, 0.12],
            [4.6, 0.30, 0.10, 0.095],
            [4.85, 0.31, 0.125, 0.13],
            [5.15, 0.29, 0.10, 0.115],
            [5.5, 0.27, 0.035, 0.05],
        ],
        // Thirteen metres of sea lizard: a long flat-sided tail and a great pair of jaws.
        Animal::Mosasaur => &[
            [-6.9, -0.95, 0.07, 0.04],
            [-6.0, -0.48, 0.19, 0.09],
            [-5.1, -0.18, 0.27, 0.12],
            [-3.6, -0.06, 0.38, 0.20],
            [-1.8, -0.02, 0.55, 0.42],
            [0.2, -0.04, 0.70, 0.62],
            [1.8, -0.04, 0.70, 0.64],
            [3.0, 0.0, 0.47, 0.43],
            [3.7, 0.05, 0.34, 0.33],
            [4.4, 0.07, 0.38, 0.43],
            [5.0, 0.04, 0.32, 0.35],
            [5.8, -0.02, 0.20, 0.21],
            [6.4, -0.05, 0.13, 0.14],
            [6.7, -0.06, 0.06, 0.07],
        ],
        Animal::Shark | Animal::Megalodon => &[
            [-1.7, -0.45, 0.06, 0.04],
            [-0.3, -0.31, 0.27, 0.29],
            [0.7, -0.32, 0.25, 0.26],
            [1.7, -0.34, 0.03, 0.04],
        ],
        Animal::Whale => &[
            [-6., -0.9, 0.19, 0.21],
            [-3.3, -0.45, 0.85, 0.91],
            [0., -0.18, 1.27, 1.38],
            [3.6, -0.25, 1.13, 1.18],
            [5.5, -0.51, 0.65, 0.84],
            [6.3, -0.6, 0.16, 0.2],
        ],
        Animal::Dolphin | Animal::Boto | Animal::SouthAsianDolphin => &[
            [-1.38, 0., 0.04, 0.055],
            [-0.86, -0.04, 0.12, 0.12],
            [-0.15, 0., 0.285, 0.25],
            [0.48, 0.01, 0.27, 0.23],
            [0.86, 0.02, 0.2, 0.17],
            [0.98, -0.04, 0.08, 0.1],
            [1.28, -0.055, 0.035, 0.048],
        ],
    };
    // Adjust the shared body sections for the narrower snout or longer beak.
    let mut sections = sections.to_vec();
    for [x, _, _, width] in &mut sections {
        match animal {
            Animal::Crocodile => *width *= 1. - (*x - 0.64).clamp(0., 0.5) * 0.96,
            Animal::Boto | Animal::SouthAsianDolphin => *x += (*x - 0.95).max(0.),
            _ => {}
        }
    }
    sections
}

/// An animal's body ahead of its tail's joint, and its tail ([`tail`]).
pub(super) fn body_parts(animal: Animal) -> [Builder; 2] {
    if monitor(animal) {
        return monitor::body_parts();
    }
    let sections = sections(animal);
    let joint = tail(animal).0;
    let at = section_at(&sections, joint);
    let overlap = 0.6 * at[2].max(at[3]);
    let mut b = Split {
        joint,
        front: Builder::default(),
        tail: Builder::default(),
    };
    let ahead: Vec<_> = std::iter::once(section_at(&sections, joint - overlap))
        .chain(sections.iter().copied().filter(|q| q[0] > joint - overlap))
        .collect();
    let behind: Vec<_> = sections
        .iter()
        .copied()
        .filter(|q| q[0] < joint + overlap)
        .chain(std::iter::once(section_at(&sections, joint + overlap)))
        .collect();
    profile(&mut b.front, &ahead, 0.);
    profile(&mut b.tail, &behind, 0.);
    match animal {
        Animal::Alligator | Animal::Crocodile => crocodilian_details(&mut b, animal),
        // Its own ([`monitor`]).
        Animal::WaterMonitor | Animal::NileMonitor => {}
        Animal::Basilosaurus => {
            for side in [-1., 1.] {
                b.fin([
                    [-7.5, 0., 0.],
                    [-8.7, 0.14, 0.],
                    [-8.98, 0., 1.32 * side],
                    [-8.7, -0.14, 0.],
                ]);
                b.fin([
                    [4.7, -0.21, 0.4 * side],
                    [3.75, -0.1, 0.52 * side],
                    [3., -0.52, 1.56 * side],
                    [4., -0.43, 0.54 * side],
                ]);
            }
        }
        // Its flippers are parts of their own ([`flipper`]).
        Animal::Plesiosaur => {}
        Animal::Mosasaur => {
            // The tail bends down into the lower lobe of its fluke, a softer lobe over it.
            b.fin([
                [-4.9, 0.05, 0.],
                [-5.8, -0.2, 0.06],
                [-6.35, 0.75, 0.],
                [-5.8, -0.2, -0.06],
            ]);
            b.fin([
                [-5.2, -0.35, 0.],
                [-6.2, -0.45, 0.06],
                [-7.3, -1.55, 0.],
                [-6.2, -0.45, -0.06],
            ]);
            for side in [-1., 1.] {
                b.fin([
                    [2.7, -0.3, 0.4 * side],
                    [1.5, -0.25, 0.55 * side],
                    [0.6, -1.0, 2.2 * side],
                    [2.0, -0.45, 0.45 * side],
                ]);
                b.fin([
                    [-0.9, -0.3, 0.35 * side],
                    [-1.8, -0.25, 0.32 * side],
                    [-2.5, -0.85, 1.5 * side],
                    [-1.4, -0.4, 0.3 * side],
                ]);
            }
        }
        Animal::Shark | Animal::Megalodon => {
            b.fin([
                [0.31, -0.16, 0.],
                [-0.44, -0.16, 0.105],
                [-0.34, 0.62, 0.],
                [-0.44, -0.16, -0.105],
            ]);
            b.fin([
                [-1.32, -0.36, 0.],
                [-1.68, -0.45, 0.05],
                [-2., 0.18, 0.],
                [-1.68, -0.45, -0.05],
            ]);
        }
        Animal::Whale => {
            b.fin([
                [-2., 0.5, 0.],
                [-3.3, 0.25, 0.16],
                [-3.05, 0.94, 0.],
                [-3.3, 0.25, -0.16],
            ]);
            // The flukes, spread flat either side of the tail stock.
            for z in [-1., 1.] {
                b.fin([
                    [-5.3, -0.82, 0.],
                    [-6.1, -0.78, 0.],
                    [-6.7, -0.92, 1.75 * z],
                    [-6.1, -1.0, 0.],
                ]);
            }
        }
        Animal::Dolphin | Animal::Boto | Animal::SouthAsianDolphin => {
            b.fin([
                [0.03, 0.21, 0.],
                [-0.4, 0.2, 0.065],
                [
                    -0.41,
                    if animal == Animal::Dolphin {
                        0.56
                    } else {
                        0.33
                    },
                    0.,
                ],
                [-0.4, 0.2, -0.065],
            ]);
            for z in [-1., 1.] {
                b.fin([
                    [-1.12, 0., 0.],
                    [-1.41, 0.04, 0.],
                    [-1.56, 0., 0.42 * z],
                    [-1.41, -0.04, 0.],
                ]);
                b.fin([
                    [0.51, -0.1, 0.12 * z],
                    [0.22, -0.07, 0.16 * z],
                    [-0.04, -0.33, 0.47 * z],
                    [0.22, -0.16, 0.15 * z],
                ]);
            }
        }
    }
    [b.front, b.tail]
}

fn crocodilian_details(split: &mut Split, animal: Animal) {
    let b = &mut split.front;
    for side in [-1f32, 1.] {
        let at = |x, y, z| Vec3::new(x, y, z * side);
        // Paired eye ridges and nostrils just above the waterline.
        oval(b, at(0.67, 0.12, 0.085), Vec3::new(0.075, 0.045, 0.042));
        let nostril = if animal == Animal::Crocodile {
            0.029
        } else {
            0.056
        };
        b.prism(at(1.02, 0.088, nostril), at(1.08, 0.092, nostril), 0.018);
    }
    // Two rows of scutes down the back and tail.
    for side in [-1., 1.] {
        let at = |x, y, z| Vec3::new(x, y, z * side);
        for i in 0..15 {
            let x = 0.42 - i as f32 * 0.094;
            let taper = (-x - 0.3).max(0.);
            let y = 0.14 - 0.18 * taper - 0.2 * x.max(0.).powi(2);
            keel(split.at(x), at(x, y, 0.069 - 0.059 * taper));
        }
    }
}

/// The keel of a scute on the back at `at`: a ridge that rises to the rear, its foot in the skin.
fn keel(b: &mut Builder, at: Vec3) {
    let foot = |x, z| at + Vec3::new(x, -0.035, z);
    let points = [
        foot(0.045, 0.03),
        foot(0.045, -0.03),
        foot(-0.045, -0.03),
        foot(-0.045, 0.03),
        at + Vec3::new(0.015, 0.006, 0.),
        at + Vec3::new(-0.03, 0.022, 0.),
    ];
    b.add(
        &points,
        &[
            [0, 1, 4],
            [2, 3, 5],
            [3, 0, 4],
            [3, 4, 5],
            [1, 2, 5],
            [1, 5, 4],
        ],
    );
}

/// A loose expanding plume of droplets, with a narrower stem.
fn plume() -> Mesh {
    let mut b = Builder::default();
    for i in 0..56 {
        let t = (i as f32 + 0.5) / 56.;
        let (s, c) = (i as f32 * 2.4).sin_cos();
        let r = t * t * (0.17 + 0.13 * (i % 3) as f32);
        let p = Vec3::new(c * r, t, s * r);
        let w = 0.022 + 0.055 * t;
        b.add(
            &[
                p + Vec3::Y * w * 1.9,
                p - Vec3::Y * w,
                p + Vec3::X * w,
                p + Vec3::Z * w,
            ],
            &[[0, 1, 2], [0, 2, 3], [0, 3, 1], [1, 3, 2]],
        );
    }
    b.mesh()
}

/// How pale an animal's belly is: 0 keeps the back's colour, 1 turns it fully pale.
fn belly(animal: Animal) -> f32 {
    match animal {
        Animal::Crocodile | Animal::Alligator => 0.5,
        Animal::Boto => 0.3,
        Animal::SouthAsianDolphin => 0.45,
        _ => 0.7,
    }
}

/// The body smooth shaded and countershaded, as sea animals are: a darker back fading to a
/// pale belly (`belly` of the way to cream), with the colour in the vertices.
fn countershaded(b: &Builder, colour: Color, belly: f32) -> Mesh {
    let mut mesh = b.smooth_mesh();
    let base = colour.to_linear();
    let pale = Color::srgb(0.86, 0.85, 0.8).to_linear();
    let colours: Vec<[f32; 4]> = match mesh.attribute(Mesh::ATTRIBUTE_NORMAL) {
        Some(bevy::mesh::VertexAttributeValues::Float32x3(normals)) => normals
            .iter()
            .map(|n| {
                let up = n[1];
                let under = ((0.1 - up) / 0.8).clamp(0., 1.);
                let under = under * under * (3. - 2. * under) * belly;
                let back = 1. - 0.18 * ((up - 0.3) / 0.6).clamp(0., 1.);
                let c = base.mix(&pale, under) * back;
                [c.red, c.green, c.blue, 1.]
            })
            .collect(),
        _ => Vec::new(),
    };
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colours);
    mesh
}

/// Whether an animal is one of the monitors that live by water ([`monitor`]).
fn monitor(animal: Animal) -> bool {
    matches!(animal, Animal::WaterMonitor | Animal::NileMonitor)
}

/// Whether an animal is a reptile that walks, with scales ([`scales`]).
fn scaly(animal: Animal) -> bool {
    matches!(
        animal,
        Animal::Alligator | Animal::Crocodile | Animal::WaterMonitor | Animal::NileMonitor
    )
}

/// An animal's wet skin, with a crocodilian's `scales`. The colour rides in the vertices
/// ([`countershaded`]); the material keeps the shade floor.
fn skin_material(animal: Animal, scales: &PaintImages) -> StandardMaterial {
    let scales = scaly(animal).then_some(scales);
    // The scales' shades are halved in their texture.
    let scale = scales.map_or(1., |_| DETAIL_SCALE);
    let shade = scales.map(|s| s.shade.clone());
    StandardMaterial {
        base_color: Color::from(LinearRgba::WHITE * scale),
        base_color_texture: shade.clone(),
        emissive: shade_floor_emissive(colour(animal).into()) * scale,
        emissive_texture: shade,
        normal_map_texture: scales.map(|s| s.relief.clone()),
        // Every scale glints its own way, so together they shine less than smooth skin.
        perceptual_roughness: if scales.is_some() { 0.5 } else { 0.31 },
        alpha_mode: crate::scene::FADES,
        double_sided: true,
        cull_mode: None,
        ..default()
    }
}

/// The meshes of an animal's body, its tail, and what else of it moves by itself.
fn meshes_of(animal: Animal) -> Vec<(Part, Mesh)> {
    if monitor(animal) {
        let mut parts = vec![(Part::Body(animal), monitor::body(animal))];
        parts.extend((0..monitor::JOINTS.len()).map(|k| {
            let part = if k == 0 {
                Part::Tail(animal)
            } else {
                Part::Link(animal, k)
            };
            (part, monitor::link(animal, k))
        }));
        parts.push((Part::Tongue(animal), monitor::tongue()));
        parts.extend((0..4).map(|k| (Part::Leg(animal, k), monitor::leg_mesh(animal, k))));
        return parts;
    }
    let [front, rear] = body_parts(animal);
    let mut parts = vec![(Part::Body(animal), front), (Part::Tail(animal), rear)];
    if animal == Animal::Plesiosaur {
        parts.extend((0..4).map(|k| (Part::Flipper(k), flipper(k))));
    }
    if scaly(animal) {
        parts.extend((0..4).map(|k| (Part::Leg(animal, k), leg(k))));
    }
    let hull = sections(animal);
    let drawn = |(part, model): (Part, Builder)| {
        let mesh = countershaded(&model, colour(animal).into(), belly(animal));
        let mesh = match part {
            _ if !scaly(animal) => mesh,
            Part::Leg(..) => textured(mesh, &scales::leg(&model)),
            _ => textured(mesh, &scales::body(&model, &hull)),
        };
        (part, mesh)
    };
    parts.into_iter().map(drawn).collect()
}

/// Every sea animal by name with its parts' meshes and materials, at rest (the `animal_sheet`
/// example).
pub fn sheet(images: &mut Assets<Image>) -> Vec<(String, Vec<(Mesh, StandardMaterial)>)> {
    let skin = PaintImages::new(&scale_texture(), images);
    let model = |animal| {
        let placed = |(part, mesh): (Part, Mesh)| {
            let root = match part {
                Part::Leg(_, k) => leg_roots(animal)[k],
                Part::Tongue(_) => monitor::TONGUE_ROOT,
                Part::Flipper(k) => FLIPPER_ROOTS[k],
                _ => Vec3::ZERO,
            };
            (mesh.translated_by(root), skin_material(animal, &skin))
        };
        let parts = meshes_of(animal).into_iter().map(placed).collect();
        (format!("sea_{animal:?}"), parts)
    };
    ANIMALS.into_iter().map(model).collect()
}

const ANIMALS: [Animal; 13] = [
    Animal::Crocodile,
    Animal::Alligator,
    Animal::WaterMonitor,
    Animal::NileMonitor,
    Animal::Megalodon,
    Animal::Basilosaurus,
    Animal::Plesiosaur,
    Animal::Mosasaur,
    Animal::Shark,
    Animal::Whale,
    Animal::Boto,
    Animal::SouthAsianDolphin,
    Animal::Dolphin,
];

/// An animal's colour: its back's, countershaded lighter toward the belly ([`countershaded`]).
fn colour(animal: Animal) -> Srgba {
    match animal {
        Animal::Crocodile => Srgba::rgb(0.33, 0.30, 0.18),
        Animal::Alligator => Srgba::rgb(0.20, 0.25, 0.14),
        Animal::WaterMonitor => Srgba::rgb(0.23, 0.20, 0.13),
        Animal::NileMonitor => Srgba::rgb(0.31, 0.31, 0.19),
        Animal::Megalodon => Srgba::rgb(0.19, 0.26, 0.31),
        Animal::Basilosaurus => Srgba::rgb(0.32, 0.37, 0.38),
        Animal::Plesiosaur => Srgba::rgb(0.30, 0.31, 0.24),
        // Its skin was dark all over (Lindgren et al. 2014).
        Animal::Mosasaur => Srgba::rgb(0.15, 0.17, 0.20),
        Animal::Shark => Srgba::rgb(0.17, 0.21, 0.24),
        Animal::Whale => Srgba::rgb(0.17, 0.23, 0.28),
        Animal::Boto => Srgba::rgb(0.76, 0.50, 0.49),
        Animal::SouthAsianDolphin => Srgba::rgb(0.42, 0.40, 0.36),
        Animal::Dolphin => Srgba::rgb(0.34, 0.48, 0.56),
    }
}

/// How a sea animal's mark looks from the air ([`super::marks`]): a dash along its heading the
/// length and width of its body, in its own colour a third of the way to white so a dark back
/// reads against dark water, fading out over the last 200 m as the animal fades in.
pub fn look(animal: Animal) -> marks::Look {
    let (half_len_m, half_width_m) = match animal {
        Animal::Alligator | Animal::Crocodile => (1.35, 0.22),
        Animal::WaterMonitor | Animal::NileMonitor => (1.0, 0.11),
        Animal::Shark => (1.7, 0.29),
        Animal::Megalodon => (1.7 * 4.2, 0.29 * 4.2),
        Animal::Basilosaurus => (8.5, 0.73),
        Animal::Plesiosaur => (4.2, 0.82),
        Animal::Mosasaur => (6.8, 0.74),
        Animal::Whale => (6.1, 1.38),
        Animal::Dolphin | Animal::Boto | Animal::SouthAsianDolphin => (1.33, 0.25),
    };
    marks::Look {
        dots: 1,
        floor_m: 0.0,
        color: colour(animal).mix(&Srgba::WHITE, 0.33).with_alpha(0.95),
        body: marks::Body {
            half_len_m,
            half_width_m,
        },
        near_m: RANGE - 200.,
        fade_m: RANGE,
    }
}

/// A diving animal's shape under the water, for where its dash has faded but the animal is down
/// out of sight ([`super::marks`]): its body's full size at any distance, dark and see-through.
/// None for crocodiles, alligators and monitors, which never dive.
pub fn under(animal: Animal) -> Option<marks::Look> {
    if scaly(animal) {
        return None;
    }
    Some(marks::Look {
        color: UNDER_WATER,
        near_m: 0.0,
        fade_m: marks::FAR_M,
        ..look(animal)
    })
}

/// The colour of a shape under the water: the deep water's, darker, half see-through.
pub const UNDER_WATER: Srgba = Srgba::new(0.03, 0.08, 0.11, 0.45);

/// How far under the water an animal `height` metres above its swimming line is, from 0 (its
/// back breaks the surface) to 1 (a hand's breadth or more down): its back's height above its
/// centre is the highest of its body's sections.
pub fn submerged(animal: Animal, height: f64) -> f64 {
    let back = match animal {
        Animal::Alligator | Animal::Crocodile => 0.155,
        Animal::WaterMonitor | Animal::NileMonitor => 0.085,
        Animal::Shark => -0.04,
        Animal::Megalodon => -0.04 * 4.2,
        Animal::Basilosaurus => 0.84,
        Animal::Plesiosaur => 0.59,
        Animal::Mosasaur => 0.66,
        Animal::Whale => 1.09,
        Animal::Dolphin | Animal::Boto | Animal::SouthAsianDolphin => 0.285,
    };
    ((-0.1 - (height + back)) / 0.2).clamp(0.0, 1.0)
}

/// Sea animals sought ahead of the camera, out to [`SIGHT_REACH_M`], so they can be marked from
/// the air: each [`SEA_TILE_M`] tile's animals ([`sighted`]) with the water's level at their
/// centres. They are the same animals the pool draws when the camera comes near ([`nearby`]).
#[derive(Resource, Default)]
pub(crate) struct SeaSightings {
    grid: Option<Weak<RegionGrid>>,
    tiles: HashMap<IVec2, Vec<(Encounter, f64)>>,
}

impl SeaSightings {
    /// Every animal sought so far on `grid`, with the water's level at its centre (m).
    pub fn on(&self, grid: &Arc<RegionGrid>) -> impl Iterator<Item = &(Encounter, f64)> {
        let shown = self
            .grid
            .as_ref()
            .is_some_and(|g| g.ptr_eq(&Arc::downgrade(grid)));
        self.tiles.values().filter(move |_| shown).flatten()
    }
}

/// The tiles sea animals are sought in (m), and how many are looked at each frame: the 12 km
/// reach is about 150 tiles, filled nearest first within half a second (a tile takes tens of µs).
pub const SEA_TILE_M: f64 = 2_000.;
const SEA_TILES_PER_FRAME: usize = 6;

/// The tiles of `side_m` within `reach_m` of `eye` that aren't in `seen`, nearest first; forgets
/// those left behind.
pub(super) fn unseen_tiles<T>(
    seen: &mut HashMap<IVec2, T>,
    eye: DVec2,
    reach_m: f64,
    side_m: f64,
) -> Vec<IVec2> {
    let reach = (reach_m / side_m).ceil() as i32;
    let here = (eye / side_m).floor().as_ivec2();
    seen.retain(|t, _| (*t - here).abs().max_element() <= reach + 1);
    let mut todo: Vec<(f64, IVec2)> = (-reach..=reach)
        .flat_map(|j| (-reach..=reach).map(move |i| here + IVec2::new(i, j)))
        .filter(|t| !seen.contains_key(t))
        .filter_map(|t| {
            let d = ((t.as_dvec2() + 0.5) * side_m).distance(eye);
            (d <= reach_m + side_m).then_some((d, t))
        })
        .collect();
    todo.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
    todo.into_iter().map(|(_, t)| t).collect()
}

/// Seeks the sea animals of the tiles near the camera not yet looked at, nearest first, once the
/// shown region's era has its continental pass; forgets tiles left behind.
fn seek(
    ships: Res<Ships>,
    hydro: Option<Res<HydroCache>>,
    view: Option<Res<PlantView>>,
    mut seen: ResMut<SeaSightings>,
) {
    let Some((view, grid)) = view
        .as_deref()
        .zip(ships.grid())
        .filter(|(v, g)| Arc::ptr_eq(g, &v.grid))
    else {
        if seen.grid.is_some() {
            *seen = default();
        }
        return;
    };
    if seen
        .grid
        .as_ref()
        .is_none_or(|g| !g.ptr_eq(&Arc::downgrade(grid)))
    {
        seen.tiles.clear();
        seen.grid = Some(Arc::downgrade(grid));
    }
    let Some(HydroStatus::Ready(era)) = hydro.as_deref().map(|h| h.status(grid.spec.snapshot))
    else {
        return;
    };
    let eye = view.camera_local_m.xz();
    let todo = unseen_tiles(&mut seen.tiles, eye, SIGHT_REACH_M, SEA_TILE_M);
    for t in todo.into_iter().take(SEA_TILES_PER_FRAME) {
        let tile = TileRect {
            min_m: (t.as_dvec2() * SEA_TILE_M).to_array(),
            size_m: SEA_TILE_M,
        };
        let found = sighted(grid, &era, tile)
            .into_iter()
            .map(|e| {
                let level = blended_water(grid, e.centre.x, e.centre.y).level_m;
                (e, f64::from(level))
            })
            .collect();
        seen.tiles.insert(t, found);
    }
}

fn setup(
    mut commands: Commands,
    ships: Option<Res<ShipAssets>>,
    mut meshes: ResMut<Assets<Mesh>>,
    (mut materials, mut images): (ResMut<Assets<StandardMaterial>>, ResMut<Assets<Image>>),
    mut turn: Option<ResMut<crate::scene::RegionAssetTurn>>,
    frame: Option<Res<bevy::diagnostic::FrameCount>>,
    mut done: Local<bool>,
) {
    if *done {
        return;
    }
    let Some(ships) = ships else { return };
    if !crate::scene::claim_region_asset_turn(turn.as_deref_mut(), frame.map(|f| f.0)) {
        return;
    }
    let timer = crate::scene::AssetLoadTimer::start();
    *done = true;
    let mut spawn = |part,
                     mesh: Handle<Mesh>,
                     material: Handle<StandardMaterial>,
                     body: Option<super::Body>| {
        for index in 0..CAP {
            let mut entity = commands.spawn((
                Slot { index, part },
                Mesh3d(mesh.clone()),
                MeshMaterial3d(material.clone()),
                Transform::default(),
                Visibility::Hidden,
                RenderLayers::layer(TERRAIN_LAYER),
                NotShadowCaster,
                VisibilityRange {
                    start_margin: 0.0..0.0,
                    end_margin: (RANGE - 200.) as f32..RANGE as f32,
                    use_aabb: false,
                },
            ));
            if let Some(body) = &body {
                entity.insert(body.clone());
            }
            if let Part::Body(animal) = part {
                entity.insert((
                    Name::new(format!("{animal:?}")),
                    Spottable::new(Find::at_sea(animal), length_m(animal)),
                ));
            }
        }
    };
    let skin = PaintImages::new(&scale_texture(), &mut images);
    for animal in ANIMALS {
        let material = materials.add(skin_material(animal, &skin));
        for (part, mesh) in meshes_of(animal) {
            let body = crate::scene::obstacles::mobile::animal_body(&mesh);
            spawn(part, meshes.add(mesh), material.clone(), Some(body));
        }
    }
    let mist = materials.add(StandardMaterial {
        base_color: Color::srgba(0.88, 0.96, 1., 0.52),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        cull_mode: None,
        ..default()
    });
    spawn(Part::Spray, meshes.add(plume()), mist, None);
    spawn(Part::Foam, ships.wake.clone(), ships.foam.clone(), None);
    timer.finish("aquatic_models");
}

#[derive(Default)]
struct School {
    grid: Weak<RegionGrid>,
    centre: DVec2,
    encounters: Vec<Encounter>,
    /// The walks laid so far on the grid, by their animals' seeds, and when each set out (s).
    walks: HashMap<u32, Option<(ShoreWalk, f64)>>,
}

/// How near (m) an alligator, a crocodile or a monitor is before its walk is laid.
const WALK_LAID_M: f64 = 300.;

impl School {
    fn lay_walks_with(
        &mut self,
        view: &PlantView,
        now: f64,
        trees_known: impl Fn(DVec2) -> bool,
        solids: impl Fn(DVec2, f64) -> Vec<(DVec2, f64)>,
    ) {
        let eye = view.camera_local_m.xz();
        let due = self.encounters.iter().find_map(|e| {
            let gait = e.gait()?;
            (!self.walks.contains_key(&e.seed)
                && e.centre.distance(eye) < WALK_LAID_M
                && trees_known(e.centre))
            .then_some((e, gait))
        });
        if let Some((e, gait)) = due {
            let near = solids(e.centre, gait.reach_m);
            let clear = |p: DVec2| near.iter().all(|(at, r)| p.distance(*at) > r + 0.45);
            let walk = e.walk(&view.grid, &view.settings, clear);
            self.walks.insert(e.seed, walk.map(|w| (w, now)));
        }
    }

    /// Lays the walk of the nearest animal that is due one, once the trees round it have been
    /// placed. It sets out from where it has been lying.
    fn lay_walks(&mut self, view: &PlantView, tiles: &PlantTiles, now: f64) {
        self.lay_walks_with(
            view,
            now,
            |p| walkers::trees_known(tiles, &view.grid, p),
            |p, r| walkers::solids(tiles, p, r),
        );
    }

    /// Where the encounter `e` is on `grid` at `now` (s).
    fn pose(&self, e: &Encounter, grid: Option<&RegionGrid>, now: f64) -> Pose {
        if let Some(Some((walk, since))) = self.walks.get(&e.seed) {
            return e.walking_pose(walk, now - since);
        }
        grid.map_or_else(|| e.pose(now), |g| e.placed_pose(g, now))
    }

    fn refresh(
        &mut self,
        active: Option<(&PlantView, &Arc<RegionGrid>)>,
        hydro: Option<&HydroCache>,
        origin: RenderOrigin,
    ) -> Vec3 {
        let Some((v, g)) = active else {
            if self.grid.strong_count() != 0 || !self.encounters.is_empty() {
                *self = School::default();
            }
            return Vec3::ZERO;
        };
        let centre = v.camera_local_m.xz();
        let same = self.grid.ptr_eq(&Arc::downgrade(g));
        if !same {
            self.walks.clear();
        }
        if !same || centre.distance_squared(self.centre) > 150. * 150. {
            self.encounters.clear();
            self.grid = Weak::new();
            if let Some(HydroStatus::Ready(era)) = hydro.map(|h| h.status(g.spec.snapshot)) {
                self.encounters = nearby(g, &era, centre);
                self.grid = Arc::downgrade(g);
                self.centre = centre;
            }
        }
        origin.to_render(v.camera_local_m)
    }
}

/// Where slot `index`'s `part` stands for an `animal` posed `p` at time `t` (s), if it shows.
fn transform(
    part: Part,
    animal: Animal,
    p: Pose,
    origin: &RenderOrigin,
    camera: Vec3,
    (index, t): (usize, f64),
) -> Option<Transform> {
    let at = |pos: DVec2, y| {
        dropped(
            origin.to_render(DVec3::new(pos.x, p.surface + y, pos.y)),
            camera,
        )
    };
    let yaw = Quat::from_rotation_y((-p.heading.y).atan2(p.heading.x) as f32);
    match part {
        Part::Tongue(_) if monitor::flick(index, t) <= 0. => None,
        Part::Body(kind)
        | Part::Tail(kind)
        | Part::Leg(kind, _)
        | Part::Link(kind, _)
        | Part::Tongue(kind)
            if kind == animal =>
        {
            let placing = (&at as _, camera, yaw);
            Some(body_transform(part, animal, &p, placing, (index, t)))
        }
        Part::Flipper(_) if animal == Animal::Plesiosaur => Some(body_transform(
            part,
            animal,
            &p,
            (&at, camera, yaw),
            (index, t),
        )),
        Part::Foam if p.foam > 0.01 => foam_transform(animal, &p, (&at, camera, yaw)),
        Part::Spray => spray_transform(animal, &p, &at, camera),
        _ => None,
    }
}

/// Where an animal's surface point at a horizontal position and a height above the water lands
/// in render space, the camera and the heading's turn: what the parts place themselves by.
type Placing<'a> = (&'a dyn Fn(DVec2, f64) -> Vec3, Vec3, Quat);

/// The body, or the tail, a flipper, a leg or the tongue turned about its joint in the body's own frame.
fn body_transform(
    part: Part,
    animal: Animal,
    p: &Pose,
    (at, camera, yaw): Placing,
    (index, t): (usize, f64),
) -> Transform {
    let (point, k) = wake_placement(at(p.position, p.height), camera, 0.2);
    let scale = if animal == Animal::Megalodon {
        4.2 * k
    } else {
        k
    };
    let body = Transform::from_translation(point)
        .with_rotation(yaw * Quat::from_rotation_z(p.pitch as f32))
        .with_scale(Vec3::splat(scale));
    match part {
        Part::Tail(kind) if monitor(kind) => body * monitor::link_transform(0, index, t, &p.walk),
        Part::Link(_, k) => body * monitor::link_transform(k, index, t, &p.walk),
        Part::Tongue(_) => body * monitor::tongue_transform(index, t),
        Part::Tail(_) => {
            let joint = Vec3::X * tail(animal).0;
            let swing = Transform::from_translation(joint)
                * Transform::from_rotation(tail_turn(animal, index, t))
                * Transform::from_translation(-joint);
            body * swing
        }
        Part::Flipper(k) => {
            body * Transform::from_translation(FLIPPER_ROOTS[k])
                .with_rotation(flipper_turn(k, index, t))
        }
        Part::Leg(_, k) => {
            let turn = p.walk.as_ref().map_or(Quat::IDENTITY, |w| leg_turn(k, w));
            body * Transform::from_translation(leg_roots(animal)[k]).with_rotation(turn)
        }
        _ => body,
    }
}

/// The foam an animal breaking the surface stirs, by its size; none round one that walks in.
fn foam_transform(animal: Animal, p: &Pose, (at, camera, yaw): Placing) -> Option<Transform> {
    let size = match animal {
        Animal::Alligator | Animal::Crocodile | Animal::WaterMonitor | Animal::NileMonitor => {
            return None;
        }
        Animal::Whale | Animal::Basilosaurus | Animal::Megalodon | Animal::Mosasaur => 0.5,
        Animal::Plesiosaur => 0.3,
        Animal::Shark => 0.23,
        Animal::Dolphin | Animal::Boto | Animal::SouthAsianDolphin => 0.14,
    } * p.foam as f32;
    let (point, k) = wake_placement(at(p.position, 0.035), camera, size);
    Some(
        Transform::from_translation(point)
            .with_rotation(yaw)
            .with_scale(Vec3::splat(size * k)),
    )
}

/// A breath or splash's plume as it rises and falls, if it shows.
fn spray_transform(
    animal: Animal,
    p: &Pose,
    at: &dyn Fn(DVec2, f64) -> Vec3,
    camera: Vec3,
) -> Option<Transform> {
    let t = p.spray? as f32;
    let (length, offset, base) = spray_shape(animal == Animal::Whale, t);
    let (point, k) = wake_placement(at(p.position + p.heading * offset, base), camera, 0.15);
    let rise = (1. - (1. - t).powi(5)) * (1. - t * t);
    if rise < 0.01 {
        return None;
    }
    let width = length * rise * (0.3 + t);
    Some(Transform::from_translation(point).with_scale(Vec3::new(width, length * rise, width) * k))
}

/// A plume's length (m), how far ahead of the animal it stands (m) and how high its base rises
/// (m) at time `t` (0..1) of its life: a whale's blow tall from its blowhole, another animal's
/// splash low behind it.
fn spray_shape(whale: bool, t: f32) -> (f32, f64, f64) {
    if whale {
        (5.5, 3. - 2. * f64::from(t), 0.62 + 2.3 * f64::from(t * t))
    } else {
        (1.25, -6.5 * 0.45 * f64::from(t), 0.)
    }
}

fn animate(
    time: Res<Time<Virtual>>,
    ships: Res<Ships>,
    hydro: Option<Res<HydroCache>>,
    (view, tiles): (Option<Res<PlantView>>, Option<Res<PlantTiles>>),
    origin: Option<Res<RenderOrigin>>,
    (mut school, mut steps, mut calls): (
        Local<School>,
        MessageWriter<Footfall>,
        MessageWriter<SoundAt>,
    ),
    mut slots: Query<(
        &Slot,
        &mut Transform,
        &mut Visibility,
        Option<&mut super::Body>,
    )>,
) {
    let origin = origin.as_deref().copied().unwrap_or_default();
    let active = view
        .as_deref()
        .zip(ships.grid())
        .filter(|(v, g)| Arc::ptr_eq(g, &v.grid) && v.camera_local_m.y.abs() < RANGE);
    let camera = school.refresh(active, hydro.as_deref(), origin);
    let elapsed = time.elapsed_secs_f64();
    if let Some(((v, _), tiles)) = active.zip(tiles.as_deref()) {
        school.lay_walks(v, tiles, elapsed);
    }
    let poses: [Option<_>; CAP] = std::array::from_fn(|i| {
        let e = school.encounters.get(i)?;
        let grid = active.map(|(_, grid)| grid.as_ref());
        Some((e.animal, school.pose(e, grid, elapsed)))
    });
    if let Some((v, grid)) = active {
        let depth_m = |p: DVec2| drawn_spot(grid, &v.settings, p).depth_m();
        let before_s = elapsed - time.delta_secs_f64();
        for (e, pose) in school.encounters.iter().zip(poses.iter().flatten()) {
            calls.write_batch(song(e, &pose.1, before_s, elapsed));
            if pose.1.walk.is_none() {
                continue;
            }
            let before = school.pose(e, Some(grid.as_ref()), before_s);
            steps.write_batch(footfalls(e.animal, &before, &pose.1, depth_m));
        }
    }
    for (slot, mut pose, mut visibility, body) in &mut slots {
        let target = poses[slot.index].and_then(|(animal, p)| {
            transform(slot.part, animal, p, &origin, camera, (slot.index, elapsed))
        });
        if let Some(t) = target {
            if let Some(mut body) = body {
                let e = &school.encounters[slot.index];
                body.assign(DVec3::new(e.centre.x, f64::from(e.member), e.centre.y));
            }
            *pose = t;
            visibility.set_if_neq(Visibility::Inherited);
        } else {
            visibility.set_if_neq(Visibility::Hidden);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn wildlife_pool_is_hidden_outside_flight() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Mesh>()
            .init_asset::<Image>()
            .init_asset::<StandardMaterial>()
            .add_plugins(crate::ships::ShipsPlugin);
        install(&mut app);
        app.update();
        let world = app.world_mut();
        let mut q = world.query_filtered::<&Visibility, With<Slot>>();
        // Thirteen bodies with their tails, a plesiosaur's flippers, two crocodilians' legs, two
        // monitors' legs, tongues and the rest of their tails, the spray and the foam.
        assert_eq!(q.iter(world).count(), 54 * CAP);
        assert!(q.iter(world).all(|v| *v == Visibility::Hidden));
        let mut parts = world.query::<(&Slot, Option<&super::super::Body>)>();
        for (slot, body) in parts.iter(world) {
            assert_eq!(
                body.is_some(),
                !matches!(slot.part, Part::Spray | Part::Foam)
            );
        }
    }
    #[test]
    fn diving_animals_show_their_shape_under_the_water_up_close() {
        assert!(under(Animal::Crocodile).is_none() && under(Animal::Alligator).is_none());
        // A dolphin is out of sight at the bottom of its dive and in plain sight mid-leap.
        assert_eq!(submerged(Animal::Dolphin, -3.), 1.);
        assert_eq!(submerged(Animal::Dolphin, 1.55), 0.);
        assert_eq!(submerged(Animal::Whale, -2.57), 1.);
        assert_eq!(submerged(Animal::Whale, -0.33), 0.);
        // Its shape is the body's full size near and far, dark and see-through.
        let shape = under(Animal::Whale).unwrap();
        assert_eq!(shape.color, UNDER_WATER);
        for d in [40., 600., RANGE - 200.] {
            let (strokes, _) =
                marks::strokes(DVec3::ZERO, DVec3::new(0., d, 0.), shape, 0., |_, _| 0.);
            let longest = strokes
                .iter()
                .map(|s| match *s {
                    marks::Stroke::Line { a, b } => a.distance(b),
                    marks::Stroke::Ring { .. } => 0.,
                })
                .fold(0., f64::max);
            let length = 2. * shape.body.half_len_m;
            assert!(
                longest > 0.85 * length && longest <= length + 1e-6,
                "{d}: {longest}"
            );
        }
    }

    /// A crocodilian's feet are still on the ground as they carry it on, two at a time, and clear
    /// of it as they come forward.
    #[test]
    fn a_crocodilians_feet_dont_slide() {
        let pose = |walked_m: f64, moving, afloat| WalkPose {
            at: DVec2::ZERO,
            feet_m: 0.,
            heading: DVec2::X,
            up: DVec3::Y,
            afloat,
            walked_m,
            moving,
        };
        let foot = |k: usize, walked_m: f64| {
            let side = if k.is_multiple_of(2) { 1. } else { -1. };
            leg_turn(k, &pose(walked_m, 1., 0.)) * Vec3::new(0., -0.126, FOOT_OUT_M * side)
        };
        const STEP: f64 = 0.002;
        for i in 0..60 {
            let walked = 0.02 * f64::from(i);
            let mut planted = 0;
            for k in 0..4 {
                let (a, b) = (foot(k, walked), foot(k, walked + STEP));
                let back = f64::from(a.x - b.x) / STEP;
                if back > 0.9 {
                    planted += 1;
                    assert!(back < 1.1, "{k} {back}");
                }
                // Ahead, it is lifted.
                assert!(back > -0.7 || a.y > -0.15, "{k} {back} {a}");
            }
            assert!(planted <= 2);
        }
        for k in 0..4 {
            assert_eq!(
                leg_turn(k, &pose(1.3, 0., 0.)),
                leg_turn(k, &pose(0., 0., 0.))
            );
            assert!(leg_turn(k, &pose(0., 0., 1.)).angle_between(Quat::IDENTITY) > 0.4);
        }
    }

    /// Each foot of a crocodile is heard once a step as it comes down, splashing in the shallows, and
    /// not when it swims; a monitor is too light.
    #[test]
    fn a_crocodile_is_heard_as_its_feet_come_down() {
        const STEPS: f64 = 5.;
        let step_m = std::f64::consts::TAU * f64::from(FOOT_OUT_M * LEG_SWING);
        let pose = |walked_m: f64, afloat| Pose {
            position: DVec2::X * walked_m,
            heading: DVec2::X,
            surface: 0.,
            height: 0.,
            pitch: 0.,
            spray: None,
            foam: 0.,
            walk: Some(WalkPose {
                at: DVec2::X * walked_m,
                feet_m: 2.,
                heading: DVec2::X,
                up: DVec3::Y,
                afloat,
                walked_m,
                moving: 1.,
            }),
        };
        let walk = |animal, afloat, depth: f64| -> Vec<Footfall> {
            let at = |i: usize| 0.01 * i as f64;
            (0..(STEPS * step_m / 0.01) as usize)
                .flat_map(|i| {
                    let (was, now) = (pose(at(i), afloat), pose(at(i + 1), afloat));
                    footfalls(animal, &was, &now, |_| depth)
                })
                .collect()
        };
        let ashore = walk(Animal::Crocodile, 0., 0.);
        assert!((18..=20).contains(&ashore.len()), "{}", ashore.len());
        assert!(ashore.iter().all(|f| !f.wet && f.at_m.y == 2.));
        assert!(walk(Animal::Alligator, 0., 0.1).iter().all(|f| f.wet));
        assert!(walk(Animal::Crocodile, 1., 1.).is_empty());
        assert!(walk(Animal::WaterMonitor, 0., 0.).is_empty());
        // At rest nothing comes down.
        let still = pose(1., 0.);
        assert!(footfalls(Animal::Crocodile, &still, &still, |_| 0.).is_empty());
    }

    #[test]
    fn sea_animals_are_dashes_in_their_own_colours_till_they_draw() {
        let looks: Vec<_> = ANIMALS.iter().map(|&a| (a, look(a))).collect();
        for &(animal, l) in &looks {
            assert!(l.body.dash(), "{animal:?}");
            assert_eq!(l.dots, 1);
            assert_eq!((l.near_m, l.fade_m), (RANGE - 200., RANGE));
            // Lighter than the animal, so a dark back reads on dark water.
            let c = colour(animal);
            assert!(l.color.red > c.red && l.color.blue > c.blue, "{animal:?}");
        }
        // Each a little apart from the rest, but for the shark and its giant kin.
        for (i, &(a, x)) in looks.iter().enumerate() {
            for &(b, y) in &looks[i + 1..] {
                assert!(x.color != y.color, "{a:?} and {b:?}");
            }
        }
        let len = |a| look(a).body.half_len_m;
        assert!(len(Animal::Whale) > 3. * len(Animal::Dolphin));
        assert!(len(Animal::Megalodon) > 3. * len(Animal::Shark));
    }

    /// Every animal's tail is its own piece behind the joint, overlapping the body so the
    /// joint stays closed, and it beats: flukes up and down, a shark's or crocodile's tail side
    /// to side, each school member out of step.
    #[test]
    fn tails_bend_at_their_joint() {
        for animal in [
            Animal::Alligator,
            Animal::Crocodile,
            Animal::WaterMonitor,
            Animal::Shark,
            Animal::Megalodon,
            Animal::Basilosaurus,
            Animal::Plesiosaur,
            Animal::Mosasaur,
            Animal::Whale,
            Animal::Dolphin,
            Animal::Boto,
            Animal::SouthAsianDolphin,
        ] {
            let [front, rear] = body_parts(animal);
            let (joint, swing, amplitude, period) = tail(animal);
            let front_back = front
                .positions()
                .iter()
                .map(|v| v.x)
                .fold(f32::MAX, f32::min);
            let rear_front = rear
                .positions()
                .iter()
                .map(|v| v.x)
                .fold(f32::MIN, f32::max);
            assert!(front_back < joint && rear_front > joint, "{animal:?}");
            assert!(
                rear.positions().iter().all(|v| v.x < joint + 1.),
                "{animal:?}"
            );
            let quarter = f64::from(period) / 4.;
            let turn = tail_turn(animal, 0, quarter);
            let axis = match swing {
                Swing::Flukes => Vec3::Z,
                Swing::Sweep => Vec3::Y,
            };
            let (a, angle) = turn.to_axis_angle();
            assert!(
                a.abs().abs_diff_eq(axis, 1e-4) || angle.abs() < 1e-6,
                "{animal:?}"
            );
            assert!(angle.abs() <= amplitude + 1e-5);
            let beat: Vec<f32> = (0..8)
                .map(|k| {
                    tail_turn(animal, 0, f64::from(period) * k as f64 / 8.)
                        .to_axis_angle()
                        .1
                })
                .collect();
            assert!(beat.iter().any(|&a| a > 0.5 * amplitude), "{animal:?}");
            assert_ne!(tail_turn(animal, 0, 0.3), tail_turn(animal, 1, 0.3));
        }
    }

    #[test]
    fn wildlife_crocodilian_waterline_and_bank_contact() {
        for animal in [Animal::Alligator, Animal::Crocodile] {
            let mesh = body(animal);
            let vertices = mesh.positions();
            let bottom = vertices.iter().map(|v| v.y).fold(f32::INFINITY, f32::min);
            assert!((bottom + 0.155).abs() < 0.01);
            let e = Encounter {
                member: 0,
                animal,
                seed: 1,
                centre: DVec2::ZERO,
                raised_m: 0.,
            };
            for i in 0..60 {
                let p = e.pose(f64::from(i) / 10.);
                let above = |v: &Vec3| v.y + p.height as f32 > 0.;
                assert!(vertices.iter().any(|v| v.x > 1. && above(v)));
                assert!(vertices.iter().any(|v| v.x < 0. && above(v)));
                assert!(vertices.iter().all(|v| v.z.abs() < 0.32 || !above(v)));
            }
        }
    }
    #[test]
    fn wildlife_surfaces_and_dives() {
        for (animal, member) in [
            (Animal::Shark, 0),
            (Animal::Megalodon, 0),
            (Animal::Basilosaurus, 0),
            (Animal::Plesiosaur, 0),
            (Animal::Mosasaur, 0),
            (Animal::Whale, 0),
            (Animal::Dolphin, 0),
            (Animal::Dolphin, 7),
            (Animal::Boto, 0),
            (Animal::Boto, 1),
            (Animal::SouthAsianDolphin, 0),
            (Animal::SouthAsianDolphin, 2),
        ] {
            let mesh = body(animal);
            let e = Encounter {
                member,
                animal,
                seed: 1,
                centre: DVec2::ZERO,
                raised_m: 0.,
            };
            let mut visible = false;
            let mut submerged = false;
            for i in 0..500 {
                let p = e.pose(i as f64 / 10.);
                let t = transform(
                    Part::Body(animal),
                    animal,
                    p,
                    &RenderOrigin::default(),
                    Vec3::Y * 5.,
                    (0, 0.),
                )
                .unwrap();
                let high = mesh
                    .positions()
                    .iter()
                    .map(|v| t.transform_point(*v).y)
                    .fold(f32::NEG_INFINITY, f32::max);
                visible |= high > 0.35;
                submerged |= high < 0.;
                if p.spray.is_none() {
                    assert!(
                        transform(
                            Part::Spray,
                            animal,
                            p,
                            &RenderOrigin::default(),
                            Vec3::Y * 5.,
                            (0, 0.),
                        )
                        .is_none()
                    );
                }
            }
            assert!(visible && submerged, "{animal:?}");
        }
    }

    #[test]
    fn a_bigger_animal_stirs_more_foam_and_a_crocodilian_none() {
        let at = |p: DVec2, y: f64| DVec3::new(p.x, y, p.y).as_vec3();
        let yaw = Quat::from_rotation_y(0.7);
        let pose = Pose {
            position: DVec2::new(3., -40.),
            heading: DVec2::Y,
            surface: 0.,
            height: 0.,
            pitch: 0.,
            spray: None,
            foam: 0.5,
            walk: None,
        };
        let foam = |animal| foam_transform(animal, &pose, (&at, Vec3::new(0., 5., 0.), yaw));
        for animal in [Animal::Alligator, Animal::Crocodile] {
            assert!(foam(animal).is_none(), "{animal:?}");
        }
        let widths = [
            Animal::Dolphin,
            Animal::Shark,
            Animal::Plesiosaur,
            Animal::Whale,
        ]
        .map(|animal| {
            let foam = foam(animal).unwrap();
            assert_eq!(foam.rotation, yaw, "{animal:?} lies along its heading");
            foam.scale.x
        });
        assert!(widths.is_sorted_by(|a, b| a < b), "{widths:?}");
    }

    /// A whale's song comes from the whale, down in its dive, and no other sea animal sings.
    #[test]
    fn a_whale_sings_from_where_it_swims() {
        let sung = |animal| -> Vec<SoundAt> {
            let e = Encounter {
                member: 0,
                animal,
                centre: DVec2::new(40., -70.),
                seed: 11,
                raised_m: 0.,
            };
            let at = |i: u32| f64::from(i) / 30.;
            (1..30 * 48)
                .filter_map(|i| {
                    let call = song(&e, &e.pose(at(i)), at(i - 1), at(i))?;
                    let away = call.at_m.xz().distance(e.centre);
                    assert!(away < 32. && call.at_m.y < -2., "{call:?}");
                    Some(call)
                })
                .collect()
        };
        assert_eq!(sung(Animal::Whale).len(), 2);
        assert!(sung(Animal::Dolphin).is_empty());
        assert!(sung(Animal::Basilosaurus).is_empty());
    }

    #[test]
    fn animate_refreshes_school_and_resets_when_out_of_range() {
        use timefly_core::deep_time::YearsBp;
        use timefly_core::geo::RenderDir;
        use timefly_core::region::grid::{Field, RegionSpec};
        use timefly_core::terrain::LodSettings;
        let field = Field::dry(4, 1000.0, vec![-5.0; 16], vec![[0; 4]; 16]);
        let grid = Arc::new(RegionGrid {
            spec: RegionSpec::new(RenderDir(DVec3::Y), YearsBp(0.0), 0),
            inner: field.clone(),
            apron: field,
            boulders: Vec::new(),
        });
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Mesh>()
            .init_asset::<Image>()
            .init_asset::<StandardMaterial>()
            .add_plugins(crate::ships::ShipsPlugin);
        install(&mut app);
        app.world_mut()
            .resource_mut::<Ships>()
            .set_grid_for_test(grid.clone());
        app.insert_resource(PlantView {
            grid: grid.clone(),
            settings: LodSettings::region(),
            camera_local_m: DVec3::new(0.0, 20.0, 0.0),
            heading: DVec2::Y,
        });
        app.update();
        app.insert_resource(PlantView {
            grid,
            settings: LodSettings::region(),
            camera_local_m: DVec3::new(0.0, RANGE + 100.0, 0.0),
            heading: DVec2::Y,
        });
        app.update();
        let world = app.world_mut();
        let mut q = world.query_filtered::<&Visibility, With<Slot>>();
        assert!(q.iter(world).all(|v| *v == Visibility::Hidden));
    }

    #[test]
    fn lay_walks_skips_ineligible_and_lays_for_near_walker() {
        use timefly_core::maritime::wildlife::Encounter;
        let view = super::super::bank(0.0, 0.08, false);
        let mut school = School {
            encounters: vec![
                Encounter {
                    animal: Animal::Dolphin,
                    member: 0,
                    centre: DVec2::ZERO,
                    seed: 1,
                    raised_m: 0.0,
                },
                Encounter {
                    animal: Animal::Crocodile,
                    member: 0,
                    centre: DVec2::new(WALK_LAID_M + 50.0, 0.0),
                    seed: 2,
                    raised_m: 0.0,
                },
                Encounter {
                    animal: Animal::Crocodile,
                    member: 0,
                    centre: DVec2::new(20.0, 0.0),
                    seed: 3,
                    raised_m: 0.0,
                },
            ],
            ..Default::default()
        };
        // Calling lay_walks with empty PlantTiles hits the real delegate safely.
        school.lay_walks(&view, &PlantTiles::default(), 0.0);
        // With trees_known = false, nothing is laid.
        school.lay_walks_with(&view, 1.0, |_| false, |_, _| Vec::new());
        assert!(school.walks.is_empty());
        // With trees_known = true and a solid obstacle, lays a walk for seed 3.
        school.lay_walks_with(
            &view,
            2.0,
            |_| true,
            |p, _| vec![(p + DVec2::new(5.0, 0.0), 1.0)],
        );
        assert!(school.walks.contains_key(&3));
        assert!(!school.walks.contains_key(&1));
        assert!(!school.walks.contains_key(&2));
        // Second call skips the already-laid seed.
        school.lay_walks_with(&view, 9.0, |_| true, |_, _| Vec::new());
        assert_eq!(school.walks.len(), 1);
    }
}
