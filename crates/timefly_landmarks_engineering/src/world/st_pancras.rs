//! St Pancras's train shed as a room to fly through (issue 821). Barlow's single span (1868)
//! springs from the platforms between brick side walls lit by a row of high windows; its
//! glazed screen closes the top of the open north end, and the south end is the hotel's
//! brick gable with the great clock over the platforms. A Midland train stands at a platform
//! until the 2007 rebuilding, then a Eurostar, with "The Meeting Place" under the clock.
//!
//! Model space as [`super::stations::st_pancras`]: the shed's axis on `z = 0..` with the
//! hotel across its south end at `+z`.

use super::super::beckon::WayIn;
use super::super::interiors::{self as kit, FLOOR_Y};
use super::super::parts::block;
use super::*;

/// The shed's half span at the springing, the springing and the arch's rise.
pub(super) const HALF_M: f32 = 36.5;
pub(super) const SPRING_M: f32 = 12.0;
pub(super) const RISE_M: f32 = 18.0;
/// The shed's north (open) end and where the hotel's gable closes the south end.
pub(super) const NORTH_Z: f32 = -134.0;
pub(super) const GABLE_Z: [f32; 2] = [77.8, 79.2];
/// The side walls across `x`, and the bottom of the north screen.
const SIDE_X: [f32; 2] = [37.2, 39.2];
pub(super) const SCREEN_FOOT_M: f32 = 23.0;
const WINDOWS: usize = 14;
const BRICK_IN: Colour = [150, 84, 60];
/// Window glass, apart from the matte [`GLASS`] colour so the two keep separate meshes.
const GLAZING: Colour = [104, 148, 163];
const BRONZE: Colour = [96, 74, 46];

/// The arch's half width at height `y` (the springing's span below it).
fn half_at(y: f32) -> f32 {
    let t = ((y - SPRING_M) / RISE_M).clamp(0.0, 1.0);
    HALF_M * (1.0 - t * t).sqrt()
}

/// The side walls, the north screen and the south gable, at every distance.
pub(super) fn enclose(s: &mut Site) {
    let bay = (GABLE_Z[0] - NORTH_Z) / WINDOWS as f32;
    let windows: Vec<[f32; 3]> = (0..WINDOWS)
        .map(|i| {
            let mid = NORTH_Z + bay * (i as f32 + 0.5);
            [mid - bay * 0.22, mid + bay * 0.22, 10.0]
        })
        .collect();
    for sign in [-1.0, 1.0] {
        let across = SIDE_X.map(|x| x * sign);
        let across = [across[0].min(across[1]), across[0].max(across[1])];
        let along = [NORTH_Z, GABLE_Z[1]];
        kit::wall(&mut s.m, BRICK, false, along, across, [0.0, 5.0], &[]);
        kit::wall(&mut s.m, BRICK, false, along, across, [5.0, 12.6], &windows);
    }
    let n = s.steps(10, 5, 3);
    for i in 0..n {
        let y0 = SPRING_M + RISE_M * i as f32 / n as f32;
        let y1 = SPRING_M + RISE_M * (i + 1) as f32 / n as f32;
        let w = half_at(y0);
        // The hotel's gable: one course per band, as wide as the arch at its foot.
        kit::solid_box(
            &mut s.m,
            BRICK_IN,
            Vec3::new(-w, y0, GABLE_Z[0]),
            Vec3::new(w, y1, GABLE_Z[1]),
        );
        if y1 > SCREEN_FOOT_M {
            let lo = Vec3::new(-w, y0.max(SCREEN_FOOT_M), NORTH_Z - 0.3);
            let hi = Vec3::new(w, y1, NORTH_Z + 0.3);
            block(s.m.glass_part(GLAZING), lo, hi);
            s.m.collide((lo + hi) * 0.5, hi - lo);
        }
    }
    kit::solid_box(
        &mut s.m,
        BRICK_IN,
        Vec3::new(-HALF_M - 0.7, 0.0, GABLE_Z[0]),
        Vec3::new(HALF_M + 0.7, SPRING_M, GABLE_Z[1]),
    );
}

/// The clock, the booking hall's doors and the trains, close up only.
pub(super) fn fittings(s: &mut Site) {
    if !s.near() {
        return;
    }
    // The trains' open end is the way in, over the roof of the platforms beyond it.
    s.m.ways_in.push(WayIn {
        at: Vec2::new(0.0, NORTH_Z),
        inward: Vec2::Y,
        y: [10.0, 20.0],
    });
    let shed = [
        Vec3::new(-HALF_M - 0.7, 0.0, NORTH_Z),
        Vec3::new(HALF_M + 0.7, SPRING_M + RISE_M, GABLE_Z[0]),
    ];
    for z in [-108.0, -66.0, -24.0, 18.0, 58.0] {
        s.m.light(Vec3::new(0.0, 19.0, z), 24.0, shed);
    }
    let face_z = GABLE_Z[0] - 0.05;
    clock_north(s, Vec3::new(0.0, 21.0, face_z), 2.8);
    for x in [-24.0, -8.0, 8.0, 24.0] {
        kit::deco_box(
            &mut s.m,
            DARK,
            Vec3::new(x - 2.0, FLOOR_Y + 0.8, face_z - 0.05),
            Vec3::new(x + 2.0, 7.5, face_z),
        );
    }
    if s.phase.is_none() {
        // "The Meeting Place" (2007): the bronze couple on their plinth under the clock.
        let c = Vec2::new(0.0, 62.0);
        kit::solid_box(
            &mut s.m,
            STONE,
            Vec3::new(c.x - 2.0, 1.45, c.y - 2.0),
            Vec3::new(c.x + 2.0, 3.0, c.y + 2.0),
        );
        for dx in [-0.7, 0.7] {
            kit::solid_box(
                &mut s.m,
                BRONZE,
                Vec3::new(c.x + dx - 0.6, 3.0, c.y - 0.5),
                Vec3::new(c.x + dx + 0.6, 11.0, c.y + 0.5),
            );
        }
        train(s, 2, [230, 226, 215], [242, 196, 40]);
    } else {
        train(s, 2, [110, 30, 35], DARK);
    }
}

/// One train standing beside the platform of track `i` of the shed's seven, its nose north.
fn train(s: &mut Site, i: usize, body: Colour, nose: Colour) {
    let p = 2.0 * HALF_M / 7.0;
    let x = -HALF_M + p * (i as f32 + 0.5) + p * 0.22;
    let cars = s.steps(8, 4, 0);
    for k in 0..cars {
        let z0 = NORTH_Z + 16.0 + k as f32 * 20.5;
        let colour = if k == 0 { nose } else { body };
        kit::solid_box(
            &mut s.m,
            colour,
            Vec3::new(x - 1.45, 1.0, z0),
            Vec3::new(x + 1.45, 4.6, z0 + 20.0),
        );
    }
}

/// A clock face looking north down the shed, with its two hands.
fn clock_north(s: &mut Site, p: Vec3, r: f32) {
    let rim: Vec<_> = (0..24)
        .map(|i| p + (radial(i, 24) * r).extend(0.))
        .collect();
    face(s.m.part(WHITE), &rim, Vec3::NEG_Z);
    for d in [Vec3::new(-0.2, 0.8, 0.0), Vec3::new(0.5, 0.2, 0.0)] {
        s.rod(
            DARK,
            p - Vec3::Z * 0.08,
            p - Vec3::Z * 0.08 + d * r,
            r * 0.065,
        );
    }
}

#[cfg(test)]
#[path = "st_pancras_tests.rs"]
mod tests;
