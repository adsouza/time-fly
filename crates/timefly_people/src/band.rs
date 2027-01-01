//! Pure articulated walking-band hominin geometry and bipedal stride/forage poses.
//!
//! Used by the roaming wilderness hominin bands in `timefly::wildlife::hominins`.

use std::f32::consts::{PI, TAU};

use bevy_math::Isometry3d;
use bevy_math::prelude::*;
use bevy_mesh::Mesh;
use timefly_core::culture::hominins::Hominin;

use super::figure::{
    BONES, Clothes, Elbow, arm_m, bare_foot, bone_of, flat_shoe, leg_bone_of, leg_m, trunk,
};
use super::hats::Headgear;
use super::look::{Folk, Look};
use super::motion::{ANKLE_M, HIP_M, Posed, TRUNK_M};
use super::paint::{Layers, Rgb, Surface};
use super::shape::{Torso, ball, cord};
use super::{Gaze, Head, Mind};

/// What an adult hominin carries while foraging or travelling.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Tool {
    #[default]
    None,
    Spear,
    Handaxe,
    Stick,
}

/// Meshes and rig metadata for one roaming hominin walker.
#[derive(Clone, Debug)]
pub struct Parts {
    pub trunk: Mesh,
    pub arms: [Mesh; 2],
    pub legs: [Mesh; 2],
    pub foot: Mesh,
    pub tool: Option<Mesh>,
    pub head: Head,
    pub shoulders: [Vec3; 2],
    pub neck: Vec3,
    pub size: f32,
    pub kind: Hominin,
}

/// One member of a wild roaming hominin band.
#[derive(Clone, Debug)]
pub struct Walker {
    pub seed: u64,
    pub kind: Hominin,
    pub look: Look,
    pub worn: Headgear,
    pub clothes: Clothes,
    pub tool: Tool,
    pub parts: Parts,
    pub hip_m: f32,
    pub arm_m: f32,
    pub leg_m: f32,
    pub lean_rad: f32,
}

fn tool_mesh(tool: Tool, size: f32) -> Option<Mesh> {
    let wood: Rgb = [98, 68, 42];
    let stone: Rgb = [118, 114, 108];
    let mut l = Layers::default();
    match tool {
        Tool::None => return None,
        Tool::Spear => {
            let pts = [
                (Vec3::new(-0.45 * size, 0.0, 0.0), 0.017 * size),
                (Vec3::new(0.85 * size, 0.0, 0.0), 0.015 * size),
            ];
            cord(l.on(Surface::Weave, wood), &pts, 6);
            ball(
                l.on(Surface::Weave, stone),
                Vec3::new(0.95 * size, 0.0, 0.0),
                Vec3::new(0.11 * size, 0.022 * size, 0.036 * size),
                [4, 6],
            );
        }
        Tool::Handaxe => {
            ball(
                l.on(Surface::Weave, stone),
                Vec3::new(0.06 * size, 0.0, 0.0),
                Vec3::new(0.095 * size, 0.032 * size, 0.06 * size),
                [5, 7],
            );
        }
        Tool::Stick => {
            let pts = [
                (Vec3::new(-0.35 * size, 0.0, 0.0), 0.018 * size),
                (Vec3::new(0.65 * size, 0.0, 0.0), 0.014 * size),
            ];
            cord(l.on(Surface::Weave, wood), &pts, 6);
        }
    }
    Some(l.mesh())
}

/// Build an articulated roaming hominin walker deterministically from `seed`.
pub fn walker(
    seed: u64,
    kind: Hominin,
    folk: Folk,
    clothes: Clothes,
    worn: Headgear,
    tool: Tool,
    child: bool,
) -> Walker {
    let folk = folk.kind(kind);
    let mut look = if child {
        Look::child(seed, folk)
    } else {
        Look::new(seed, folk)
    };
    look.glasses = super::Glasses::None;
    let base_scale = if child { 0.78 } else { 1.0 };
    let size = look.tall() * base_scale;
    let arm_len = arm_m(kind);
    let leg_len = leg_m(kind);
    let hip_m = (leg_len + 0.055) * size;
    let lean_rad = match kind {
        Hominin::Australopithecus => 0.18,
        Hominin::Erectus => 0.05,
        _ => 0.03,
    };
    let neck = Vec3::new(0.0, TRUNK_M * size, 0.0);
    let torso = Torso::of(Vec3::ZERO, neck, size, look.build, kind);
    let shoulders = [-1.0, 1.0].map(|s| torso.shoulder(s));

    let mut body_layers = Layers::default();
    trunk(&mut body_layers, &torso, &clothes);
    let arms = BONES.map(|which| {
        let mut l = Layers::default();
        bone_of(&mut l, which, size, (&clothes, look.skin()), kind);
        l.mesh()
    });
    let legs = BONES.map(|which| {
        let mut l = Layers::default();
        leg_bone_of(&mut l, which, size, (&clothes, look.skin()), kind);
        l.mesh()
    });
    let mut foot_layers = Layers::default();
    if clothes.shoes == look.skin() || clothes.is_bare_fur() {
        bare_foot(&mut foot_layers, size, look.skin());
    } else {
        flat_shoe(&mut foot_layers, size, clothes.shoes, clothes.trousers);
    }
    let head = Head {
        look,
        worn,
        neck,
        yaw: 0.0,
        size: if child {
            0.88 * look.tall()
        } else {
            size.max(0.62)
        },
        mind: Mind::new(seed, Gaze::default()),
    };
    let tool_used = if child { Tool::None } else { tool };
    Walker {
        seed,
        kind,
        look,
        worn,
        clothes,
        tool: tool_used,
        parts: Parts {
            trunk: body_layers.mesh(),
            arms,
            legs,
            foot: foot_layers.mesh(),
            tool: tool_mesh(tool_used, size),
            head,
            shoulders,
            neck,
            size,
            kind,
        },
        hip_m,
        arm_m: arm_len,
        leg_m: leg_len,
        lean_rad,
    }
}

/// Pose a walker at local cycle time `t`, blending between walking (`walk_blend`) and foraging
/// (`forage_blend`) while facing `+x` in its own frame.
pub fn stride_pose(
    walker: &Walker,
    t: f32,
    speed_m_s: f32,
    walk_blend: f32,
    forage_blend: f32,
    look_at: Vec3,
) -> Posed {
    let size = walker.parts.size;
    let w = walk_blend.clamp(0.0, 1.0);
    let f = forage_blend.clamp(0.0, 1.0);
    let stride_hz = (0.7 + 0.9 * speed_m_s).clamp(0.7, 2.2);
    let phase = (t * stride_hz * TAU).rem_euclid(TAU);
    let stride = 0.30 * size * w;
    let lift = 0.095 * size * w;
    let bob = (phase * 2.0).sin().abs() * 0.032 * size * w;
    let crouch = 0.09 * size * f
        + if walker.kind == Hominin::Australopithecus {
            0.04 * size
        } else {
            0.0
        };

    let hip_y = (walker.hip_m + bob - crouch).max(0.2 * size);
    let lean = walker.lean_rad + 0.08 * w + 0.36 * f;
    let sway = (phase).sin() * 0.05 * w;
    let trunk = Isometry3d::new(
        Vec3::new(0.0, hip_y, 0.0),
        Quat::from_rotation_y(sway) * Quat::from_rotation_z(-lean),
    );

    let mut legs = [[(Isometry3d::IDENTITY, 1.0); 2]; 2];
    let mut shoes = [Isometry3d::IDENTITY; 2];
    let mut arms = legs;
    let leg_long = walker.leg_m * size;
    let arm_long = walker.arm_m * size;
    let knee_way = Vec3::X;
    for (side, out) in [-1.0_f32, 1.0_f32].into_iter().enumerate() {
        let lp = phase + if side == 1 { PI } else { 0.0 };
        let step_x = lp.sin() * stride;
        let step_y = (lp.cos()).max(0.0) * lift;
        let ankle = Vec3::new(step_x, ANKLE_M * size + step_y, out * HIP_M * size);
        let hip = trunk * (Vec3::Z * out * HIP_M * size);
        let leg = Elbow {
            shoulder: hip,
            hand: ankle,
            way: knee_way,
            long: leg_long,
        };
        legs[side] = BONES.map(|b| leg.place(b));
        let toe = lp.sin() * 0.14 * w;
        shoes[side] = Isometry3d::new(ankle, Quat::from_rotation_z(-toe));

        let ap = lp + PI;
        let swing_x = ap.sin() * 0.24 * size * w;
        let shoulder = trunk * walker.parts.shoulders[side];
        let idle_hand = shoulder
            + Vec3::new(
                0.08 * size + swing_x + 0.22 * size * f,
                -0.72 * arm_long - 0.08 * size * f,
                out * 0.04 * size,
            );
        let carry_hand = if side == 1 && walker.tool != Tool::None {
            shoulder + Vec3::new(0.24 * size + swing_x * 0.35, -0.42 * arm_long, 0.04 * size)
        } else {
            idle_hand
        };
        let arm = Elbow {
            shoulder,
            hand: carry_hand,
            way: trunk.rotation * Vec3::new(-0.35, -1.0, 0.55 * out),
            long: arm_long,
        };
        arms[side] = BONES.map(|b| arm.place(b));
    }

    let eyes = trunk * walker.parts.neck + Vec3::Y * 0.2 * size;
    let to = trunk.rotation.inverse() * (look_at - eyes);
    let yaw = to.z.atan2(to.x).clamp(-1.05, 1.05);
    let pitch =
        to.y.atan2(Vec2::new(to.x, to.z).length())
            .clamp(-0.45, 0.45);
    Posed {
        trunk,
        neck: Quat::from_rotation_y(-yaw) * Quat::from_rotation_z(pitch),
        arms,
        legs,
        shoes,
    }
}
