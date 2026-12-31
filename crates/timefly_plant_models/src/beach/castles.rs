//! Sandcastles, with the buckets, spades and pennants left at them.

use crate::prelude::*;
use timefly_geom::{Builder, coloured_mesh, taper};

const CASTLE_SAND: [u8; 3] = [198, 168, 116];
const MOUND_SAND: [u8; 3] = [174, 145, 96];
const RECESS_SAND: [u8; 3] = [120, 95, 62];
const STICK: [u8; 3] = [118, 86, 56];
const FLAG_RED: [u8; 3] = [216, 56, 46];
const FLAG_YELLOW: [u8; 3] = [234, 184, 42];
const FLAG_BLUE: [u8; 3] = [44, 122, 210];
const TOY_CORAL: [u8; 3] = [218, 72, 58];

/// Broad tamped base mound extending below `y = 0` so slopes never leave the castle floating.
fn mound(b: &mut Builder, r_bot: f32, r_top: f32, top_y: f32) {
    taper(b, Vec3::Y * -0.14, Vec3::Y * top_y, r_bot, r_top);
}

/// `count` merlon blocks arranged evenly around a circle at `centre`.
fn merlons_ring(b: &mut Builder, centre: Vec3, radius: f32, count: usize, size: Vec3) {
    for i in 0..count {
        let a = std::f32::consts::TAU * i as f32 / count as f32;
        let pos = centre + Vec3::new(a.sin() * radius, size.y * 0.5, a.cos() * radius);
        b.cuboid(pos, size, Quat::from_rotation_y(a));
    }
}

/// `count` merlon blocks spaced evenly along the straight line from `start` to `end`.
fn merlons_line(b: &mut Builder, start: Vec3, end: Vec3, count: usize, size: Vec3) {
    let dir = (end - start).normalize_or(Vec3::X);
    let rot = Quat::from_rotation_y(dir.x.atan2(dir.z));
    for i in 0..count {
        let t = if count > 1 {
            i as f32 / (count - 1) as f32
        } else {
            0.5
        };
        let pos = start.lerp(end, t) + Vec3::Y * (size.y * 0.5);
        b.cuboid(pos, size, rot);
    }
}

/// Driftwood flagstick with a thin closed pennant near the top.
fn pennant(stick: &mut Builder, flag: &mut Builder, base: Vec3, height: f32) {
    let top = base + Vec3::Y * height;
    taper(stick, base, top, 0.009, 0.006);
    // Use a thin 3D wedge/cuboid pair so the pennant stays visible from both sides.
    let mid_y = top.y - 0.036;
    flag.cuboid(
        Vec3::new(base.x + 0.045, mid_y, base.z),
        Vec3::new(0.088, 0.056, 0.009),
        Quat::IDENTITY,
    );
    flag.cuboid(
        Vec3::new(base.x + 0.105, mid_y, base.z),
        Vec3::new(0.038, 0.032, 0.008),
        Quat::IDENTITY,
    );
}

/// Small tapered beach pail, either upright (with a dark interior recess) or upturned.
fn bucket(toy: &mut Builder, dark: &mut Builder, pos: Vec3, upright: bool) {
    let (r_bot, r_top) = if upright {
        (0.062, 0.090)
    } else {
        (0.090, 0.062)
    };
    let top = pos + Vec3::Y * 0.17;
    taper(toy, pos - Vec3::Y * 0.02, top, r_bot, r_top);
    if upright {
        taper(
            dark,
            pos + Vec3::Y * 0.145,
            pos + Vec3::Y * 0.174,
            0.072,
            0.075,
        );
    }
}

/// Small angled toy spade planted into the sand mound.
fn spade(toy: &mut Builder, pos: Vec3) {
    let tilt = Quat::from_rotation_z(-0.28) * Quat::from_rotation_y(0.45);
    let grip = pos + tilt * (Vec3::Y * 0.30);
    taper(toy, pos + Vec3::Y * 0.04, grip, 0.011, 0.010);
    toy.cuboid(
        grip + tilt * (Vec3::Y * 0.02),
        Vec3::new(0.072, 0.018, 0.020),
        tilt,
    );
    toy.cuboid(
        pos + tilt * (Vec3::Y * 0.045),
        Vec3::new(0.095, 0.105, 0.014),
        tilt,
    );
}

pub fn fortress() -> Mesh {
    let (mut sand, mut mound_b, mut dark) =
        (Builder::default(), Builder::default(), Builder::default());
    let (mut stick, mut flag, mut toy) =
        (Builder::default(), Builder::default(), Builder::default());
    mound(&mut mound_b, 0.72, 0.56, 0.06);

    // Square curtain walls with merlons.
    let wall_y = 0.12;
    let wall_h = 0.24;
    let wall_t = 0.11;
    let span = 0.68;
    let wall_defs = [
        (
            Vec3::new(0.0, wall_y, 0.34),
            Vec3::new(span, wall_h, wall_t),
            Vec3::new(-0.22, 0.24, 0.34),
            Vec3::new(0.22, 0.24, 0.34),
        ),
        (
            Vec3::new(0.0, wall_y, -0.34),
            Vec3::new(span, wall_h, wall_t),
            Vec3::new(-0.22, 0.24, -0.34),
            Vec3::new(0.22, 0.24, -0.34),
        ),
        (
            Vec3::new(0.34, wall_y, 0.0),
            Vec3::new(wall_t, wall_h, span),
            Vec3::new(0.34, 0.24, -0.22),
            Vec3::new(0.34, 0.24, 0.22),
        ),
        (
            Vec3::new(-0.34, wall_y, 0.0),
            Vec3::new(wall_t, wall_h, span),
            Vec3::new(-0.34, 0.24, -0.22),
            Vec3::new(-0.34, 0.24, 0.22),
        ),
    ];
    for (centre, size, a, b) in wall_defs {
        sand.cuboid(centre, size, Quat::IDENTITY);
        merlons_line(&mut sand, a, b, 3, Vec3::new(0.068, 0.056, 0.068));
    }

    // Four tapered corner turrets.
    for sx in [-1.0f32, 1.0] {
        for sz in [-1.0f32, 1.0] {
            let base = Vec3::new(sx * 0.36, -0.06, sz * 0.36);
            taper(
                &mut sand,
                base,
                Vec3::new(sx * 0.36, 0.44, sz * 0.36),
                0.14,
                0.115,
            );
            merlons_ring(
                &mut sand,
                Vec3::new(sx * 0.36, 0.44, sz * 0.36),
                0.082,
                4,
                Vec3::new(0.052, 0.055, 0.052),
            );
        }
    }

    // Central keep and red pennant.
    sand.cuboid(
        Vec3::new(0.0, 0.29, 0.0),
        Vec3::new(0.30, 0.58, 0.30),
        Quat::IDENTITY,
    );
    for sx in [-1.0f32, 1.0] {
        for sz in [-1.0f32, 1.0] {
            sand.cuboid(
                Vec3::new(sx * 0.115, 0.61, sz * 0.115),
                Vec3::new(0.068, 0.06, 0.068),
                Quat::IDENTITY,
            );
        }
    }
    pennant(&mut stick, &mut flag, Vec3::new(0.0, 0.58, 0.0), 0.24);

    // Gatehouse doorway recess on +Z wall and upright blue bucket beside the castle.
    dark.cuboid(
        Vec3::new(0.0, 0.11, 0.398),
        Vec3::new(0.11, 0.16, 0.02),
        Quat::IDENTITY,
    );
    bucket(&mut toy, &mut dark, Vec3::new(0.54, 0.0, 0.40), true);

    coloured_mesh([
        (sand, CASTLE_SAND),
        (mound_b, MOUND_SAND),
        (dark, RECESS_SAND),
        (stick, STICK),
        (flag, FLAG_RED),
        (toy, FLAG_BLUE),
    ])
}

pub fn turret() -> Mesh {
    let (mut sand, mut mound_b, mut dark) =
        (Builder::default(), Builder::default(), Builder::default());
    let (mut stick, mut flag, mut toy) =
        (Builder::default(), Builder::default(), Builder::default());
    mound(&mut mound_b, 0.64, 0.48, 0.07);

    // Tall central tapered tower with conical spire.
    taper(&mut sand, Vec3::Y * -0.04, Vec3::Y * 0.52, 0.23, 0.17);
    taper(&mut sand, Vec3::Y * 0.52, Vec3::Y * 0.78, 0.19, 0.015);
    pennant(&mut stick, &mut flag, Vec3::new(0.0, 0.76, 0.0), 0.20);

    // Three flanking turrets with conical caps.
    let heights = [0.34f32, 0.40, 0.30];
    for (i, h) in heights.into_iter().enumerate() {
        let a = std::f32::consts::TAU * i as f32 / 3.0 + 0.52;
        let x = a.sin() * 0.30;
        let z = a.cos() * 0.30;
        taper(
            &mut sand,
            Vec3::new(x, -0.04, z),
            Vec3::new(x, h, z),
            0.125,
            0.095,
        );
        taper(
            &mut sand,
            Vec3::new(x, h, z),
            Vec3::new(x, h + 0.16, z),
            0.11,
            0.014,
        );
    }

    // Arched doorway recess and narrow upper windows on the central tower.
    dark.cuboid(
        Vec3::new(0.0, 0.14, 0.215),
        Vec3::new(0.10, 0.16, 0.025),
        Quat::IDENTITY,
    );
    dark.cuboid(
        Vec3::new(0.0, 0.40, 0.185),
        Vec3::new(0.042, 0.075, 0.022),
        Quat::IDENTITY,
    );
    dark.cuboid(
        Vec3::new(0.185, 0.36, 0.0),
        Vec3::new(0.022, 0.070, 0.042),
        Quat::IDENTITY,
    );
    dark.cuboid(
        Vec3::new(-0.185, 0.36, 0.0),
        Vec3::new(0.022, 0.070, 0.042),
        Quat::IDENTITY,
    );

    // Toy spade stuck into the mound.
    spade(&mut toy, Vec3::new(-0.44, 0.02, 0.28));

    coloured_mesh([
        (sand, CASTLE_SAND),
        (mound_b, MOUND_SAND),
        (dark, RECESS_SAND),
        (stick, STICK),
        (flag, FLAG_YELLOW),
        (toy, TOY_CORAL),
    ])
}

pub fn bucket_castle() -> Mesh {
    let (mut sand, mut mound_b, mut dark) =
        (Builder::default(), Builder::default(), Builder::default());
    let (mut stick, mut flag, mut toy) =
        (Builder::default(), Builder::default(), Builder::default());
    mound(&mut mound_b, 0.54, 0.40, 0.05);

    // Low outer ring of bastions with an open front gap (+Z).
    for i in 0..6 {
        let a = std::f32::consts::PI * 0.26 + i as f32 * (std::f32::consts::TAU * 0.74 / 5.0);
        let p = Vec3::new(a.sin() * 0.34, 0.08, a.cos() * 0.34);
        let rot = Quat::from_rotation_y(a);
        sand.cuboid(p, Vec3::new(0.15, 0.14, 0.09), rot);
        sand.cuboid(p + Vec3::Y * 0.095, Vec3::new(0.068, 0.055, 0.068), rot);
    }

    // Twin upturned-bucket towers linked by a short wall with a dark doorway recess.
    taper(
        &mut sand,
        Vec3::new(-0.16, -0.04, -0.02),
        Vec3::new(-0.16, 0.48, -0.02),
        0.15,
        0.11,
    );
    taper(
        &mut sand,
        Vec3::new(0.16, -0.04, 0.02),
        Vec3::new(0.16, 0.38, 0.02),
        0.145,
        0.11,
    );
    merlons_ring(
        &mut sand,
        Vec3::new(-0.16, 0.48, -0.02),
        0.082,
        4,
        Vec3::new(0.048, 0.048, 0.048),
    );
    merlons_ring(
        &mut sand,
        Vec3::new(0.16, 0.38, 0.02),
        0.080,
        4,
        Vec3::new(0.046, 0.046, 0.046),
    );
    sand.cuboid(
        Vec3::new(0.0, 0.15, 0.0),
        Vec3::new(0.24, 0.26, 0.12),
        Quat::IDENTITY,
    );
    dark.cuboid(
        Vec3::new(0.0, 0.10, 0.064),
        Vec3::new(0.085, 0.13, 0.02),
        Quat::IDENTITY,
    );

    pennant(&mut stick, &mut flag, Vec3::new(-0.16, 0.48, -0.02), 0.20);
    bucket(&mut toy, &mut dark, Vec3::new(0.42, 0.0, -0.22), false);

    coloured_mesh([
        (sand, CASTLE_SAND),
        (mound_b, MOUND_SAND),
        (dark, RECESS_SAND),
        (stick, STICK),
        (flag, FLAG_BLUE),
        (toy, FLAG_YELLOW),
    ])
}
