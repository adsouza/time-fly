//! Articulated platform commuters: rigs and pure pose functions for sitting, standing up,
//! walking through train doorways, and holding a stanchion pole inside a car.

use std::f32::consts::PI;

use bevy_math::{Isometry3d, Quat, Vec2, Vec3, Vec3Swizzles};
use bevy_mesh::Mesh;
use timefly_people::figure::{BONES, Clothes, bone, flat_shoe, leg_bone, trunk};
use timefly_people::motion::{self, Foot, Posed, Stance, Steps, TALL_M, TRUNK_M, turned};
use timefly_people::shape::Torso;
use timefly_people::{Gaze, Head, Headgear, Layers, Look, Mind, Rgb, Surface};

use super::trains::riders::{Dress, SEAT_HIGH_M, hex};

const PHONE_BODY: Rgb = [28, 30, 36];
const PHONE_SCREEN: Rgb = [204, 218, 232];
const LAP_M: f32 = 0.075;

/// One seat position on a platform bench in station-local coordinates.
#[derive(Clone, Copy, Debug)]
pub struct BenchSlot {
    /// Floor point directly beneath the seated hips (`y` = platform floor height).
    pub origin: Vec3,
    /// Horizontal unit direction the seated commuter faces.
    pub face: Vec2,
    /// True for island benches where either side faces a track.
    pub island: bool,
}

/// Meshes and proportions for an articulated commuter who can stand, walk, and board trains.
pub struct CommuterRig {
    pub trunk: Mesh,
    pub arms: [Mesh; 2],
    pub legs: [Mesh; 2],
    pub shoe: Mesh,
    pub head: Head,
    pub build: motion::Build,
    pub phone: Option<Mesh>,
}

/// An initial seated commuter emitted as an individual articulated rig rather than baked into
/// `PlatformPeople::bodies`.
pub struct RiggedWaiter {
    pub slot: usize,
    pub rig: CommuterRig,
    pub rest_gaze: Gaze,
    pub seed: u64,
}

/// Turn angle in radians matching `timefly_people::motion::turned(turn)` (`+X` -> `(dir.x, 0, dir.y)`).
pub fn turn_of(dir: Vec2) -> f32 {
    dir.y.atan2(dir.x)
}

/// Floor point immediately in front of a bench slot where feet stand when rising or sitting.
pub fn bench_front(slot: &BenchSlot, size: f32) -> Vec2 {
    slot.origin.xz() + slot.face * (0.36 * size)
}

fn phone_mesh() -> Mesh {
    let mut l = Layers::default();
    let tilt = Quat::from_rotation_z(-0.55);
    let mid = Vec3::new(0.295, 0.285, 0.0);
    l.on(Surface::Plain, PHONE_BODY)
        .cuboid(mid, Vec3::new(0.009, 0.145, 0.072), tilt);
    l.on(Surface::Plain, PHONE_SCREEN).cuboid(
        mid - tilt * Vec3::X * 0.004,
        Vec3::new(0.004, 0.13, 0.062),
        tilt,
    );
    l.mesh()
}

pub(super) fn build_rig(
    look: Look,
    dress: &Dress,
    seed: u64,
    rest_gaze: Gaze,
    with_phone: bool,
) -> CommuterRig {
    let size = look.tall();
    let torso = Torso::new(Vec3::ZERO, Vec3::Y * TRUNK_M * size, size, look.build);
    let clothes = Clothes {
        sleeves: 0.90,
        legs: 1.0,
        ..Clothes::new(hex(dress.coat), hex(dress.legs), hex(dress.shoes))
    };
    let dressed = (&clothes, look.skin());
    let mut upper = Layers::default();
    trunk(&mut upper, &torso, &clothes);
    let arms = BONES.map(|which| {
        let mut l = Layers::default();
        bone(&mut l, which, size, dressed);
        l.mesh()
    });
    let legs = BONES.map(|which| {
        let mut l = Layers::default();
        leg_bone(&mut l, which, size, dressed);
        l.mesh()
    });
    let mut shoe = Layers::default();
    flat_shoe(&mut shoe, size, clothes.shoes, clothes.trousers);
    let build = motion::Build {
        size,
        shoulders: [-1.0, 1.0].map(|side| torso.shoulder(side)),
        neck: torso.neck,
    };
    let head = Head {
        neck: Vec3::ZERO,
        yaw: 0.0,
        mind: Mind::new(seed, rest_gaze),
        ..Head::new(
            look,
            Headgear::new(dress.hat.0, hex(dress.hat.1)),
            Vec3::ZERO,
            seed,
        )
    };
    CommuterRig {
        trunk: upper.mesh(),
        arms,
        legs,
        shoe: shoe.mesh(),
        head,
        build,
        phone: with_phone.then(phone_mesh),
    }
}

/// Pose blending smoothly between seated on `slot` (`stand_t = 0.0`) and standing before it (`1.0`).
/// Output coordinates are relative to floor `y = 0`.
pub fn sit_stand_pose(build: &motion::Build, slot: &BenchSlot, stand_t: f32, phone: bool) -> Posed {
    let size = build.size;
    let s = motion::smooth(stand_t.clamp(0.0, 1.0));
    let turn = turn_of(slot.face);
    let facing = turned(turn);
    let front = bench_front(slot, size);
    let seat_xz = slot.origin.xz() - slot.face * 0.02;
    let hips_xz = seat_xz.lerp(front, s);
    let hip_y = (SEAT_HIGH_M + LAP_M) + (TALL_M * size - (SEAT_HIGH_M + LAP_M)) * s;
    let lean = 0.05 * (1.0 - s) - 0.24 * (PI * s).sin();
    let trunk = Isometry3d::new(
        Vec3::new(hips_xz.x, hip_y, hips_xz.y),
        facing * Quat::from_rotation_z(lean),
    );
    let stance = Stance {
        at: front,
        turn,
        wide: 0.11 * size,
    };
    let feet = [-1.0, 1.0].map(|side| Foot {
        at: stance.foot(side),
        turn,
        toe: 0.0,
    });
    let knees = [facing * Vec3::X; 2];
    let hands = std::array::from_fn(|idx| {
        let out = if idx == 0 { -1.0 } else { 1.0 };
        let seated = if phone {
            Vec3::new(0.27, 0.27, out * 0.055)
        } else {
            Vec3::new(0.24, 0.085, out * 0.13)
        };
        let standing = Vec3::new(0.03, -0.06 * size, out * 0.20 * size);
        let target = trunk * seated.lerp(standing, s);
        build.within(trunk, idx, target, 0.96)
    });
    let look_up = if phone { -0.45 * (1.0 - s) } else { -0.02 };
    let sees = trunk * (build.neck + Vec3::new(3.0, 0.2 * size + 3.0 * look_up, 0.0));
    build.posed(trunk, hands, feet, knees, sees)
}

/// Walking pose along `steps` at time `t` (coordinates relative to floor `y = 0`).
pub fn walk_pose(build: &motion::Build, steps: &Steps, t: f32) -> Posed {
    let size = build.size;
    let stance = steps.stance(t);
    let facing = turned(stance.turn);
    let (phase, going) = steps.swing(t);
    let bob = steps.bob(t);
    let hips = Vec3::new(stance.at.x, TALL_M * size + bob, stance.at.y);
    let trunk = Isometry3d::new(hips, facing * Quat::from_rotation_z(-0.05 * going));
    let feet = [-1.0, 1.0].map(|side| steps.foot(side, t));
    let knees = [facing * Vec3::X; 2];
    let hands = std::array::from_fn(|idx| {
        let side = if idx == 0 { -1.0 } else { 1.0 };
        let swing = phase.sin() * 0.19 * going * side;
        let hand =
            hips + facing * Vec3::new(swing, -0.06 * size + 0.03 * swing.abs(), side * 0.21 * size);
        build.within(trunk, idx, hand, 0.96)
    });
    let sees = hips + facing * Vec3::new(4.0, TRUNK_M * size + 0.15, 0.0);
    build.posed(trunk, hands, feet, knees, sees)
}

/// Standing pose beside a car stanchion pole, blending one arm from relaxed hang (`grip_t = 0.0`)
/// onto the pole (`grip_t = 1.0`). Output coordinates are relative to floor `y = 0`.
pub fn pole_hold_pose(
    build: &motion::Build,
    stand: Vec3,
    face: Vec2,
    pole: Vec3,
    grip_t: f32,
) -> Posed {
    let size = build.size;
    let s = motion::smooth(grip_t.clamp(0.0, 1.0));
    let turn = turn_of(face);
    let facing = turned(turn);
    let trunk = Isometry3d::new(Vec3::new(stand.x, TALL_M * size, stand.z), facing);
    let stance = Stance {
        at: stand.xz(),
        turn,
        wide: 0.11 * size,
    };
    let feet = [-1.0, 1.0].map(|side| Foot {
        at: stance.foot(side),
        turn,
        toe: 0.0,
    });
    let knees = [facing * Vec3::X; 2];
    let pole_local = trunk.inverse() * pole;
    let pole_side = usize::from(pole_local.z >= 0.0);
    let to_stand = (stand.xz() - pole.xz()).normalize_or_zero();
    let grip_y = (1.26 * size).clamp(1.10, 1.45);
    let grip_target = Vec3::new(
        pole.x + to_stand.x * 0.02,
        grip_y,
        pole.z + to_stand.y * 0.02,
    );
    let hands = std::array::from_fn(|idx| {
        let out = if idx == 0 { -1.0 } else { 1.0 };
        let relaxed = trunk * Vec3::new(0.04, -0.06 * size, out * 0.21 * size);
        let target = if idx == pole_side {
            relaxed.lerp(grip_target, s)
        } else {
            relaxed
        };
        build.within(trunk, idx, target, 0.96)
    });
    let sees = trunk * (build.neck + Vec3::new(3.0, 0.18 * size, 0.0));
    build.posed(trunk, hands, feet, knees, sees)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::subway::Era;
    use crate::subway::trains::Cabin;
    use crate::subway::waiters::alighting_rig;
    use timefly_core::deep_time::CalendarYear;
    use timefly_core::transport::subway::City;
    use timefly_core::transport::subway::trains::Stock;
    use timefly_people::figure::ARM_M;

    fn assert_posed_valid(p: &Posed, label: &str) {
        assert!(Vec3::from(p.trunk.translation).is_finite(), "{label} trunk");
        assert!(p.neck.is_finite(), "{label} neck");
        for side in 0..2 {
            assert!(
                p.shoes[side].translation.y >= -0.02,
                "{label} shoe y={}",
                p.shoes[side].translation.y
            );
            for half in 0..2 {
                assert!(p.arms[side][half].1.is_finite(), "{label} arm");
                assert!(p.legs[side][half].1.is_finite(), "{label} leg");
            }
        }
    }

    #[test]
    fn sit_stand_walk_and_pole_poses_stay_grounded_and_reach_every_pole() {
        let rig = alighting_rig(
            42,
            City::NewYork,
            Era {
                year: CalendarYear(2026),
            },
        );
        let slot = BenchSlot {
            origin: Vec3::new(0.0, 10.0, 0.0),
            face: Vec2::new(1.0, 0.0),
            island: false,
        };
        for t in [0.0, 0.25, 0.5, 0.75, 1.0] {
            assert_posed_valid(&sit_stand_pose(&rig.build, &slot, t, false), "sit_stand");
            assert_posed_valid(&sit_stand_pose(&rig.build, &slot, t, true), "sit_phone");
        }
        let from = Stance {
            at: bench_front(&slot, rig.build.size),
            turn: turn_of(slot.face),
            wide: 0.11 * rig.build.size,
        };
        let to = Stance {
            at: from.at + Vec2::new(3.0, 0.0),
            turn: turn_of(slot.face),
            wide: 0.11 * rig.build.size,
        };
        let steps = Steps::stroll(from, to, Some(turn_of(slot.face)), [0.0, 2.8]);
        for i in 0..=10 {
            let t = i as f32 * 0.28;
            assert_posed_valid(&walk_pose(&rig.build, &steps, t), "walk");
        }
        for stock in Stock::ALL {
            let cabin = Cabin::of(stock, false);
            for spot in cabin.pole_spots(1.0) {
                let posed = pole_hold_pose(&rig.build, spot.stand, spot.face, spot.pole, 1.0);
                assert_posed_valid(&posed, &format!("{stock:?}"));
                let dist = spot.stand.xz().distance(spot.pole.xz());
                assert!(dist < ARM_M * rig.build.size, "{stock:?}: {dist}");
            }
        }
    }
}
