//! Grand Central Terminal hollow up close (issue 821). Three doors on 42nd Street open
//! through the facade into the waiting room (Vanderbilt Hall) and on into the Main
//! Concourse under its barrel vault, the zodiac painted on it in gold on blue-green, three
//! great windows in each end's lunette, the brass clock on the information booth at the
//! centre and the grand stairs up to the balconies at both ends, with passages out to
//! Vanderbilt and Lexington Avenues beside them. Far away the terminal is solid.
//!
//! Model space as [`super::stations::grand_central`]: `+z` faces 42nd Street, `x` runs along
//! the concourse.

use super::super::doors::BRONZE;
use super::super::interiors::{self as kit, FLOOR_Y, Shell};
use super::*;

/// The Main Concourse's inner half length, its inner sides across `z`, the vault's springing.
pub(super) const CONCOURSE_X: f32 = 42.0;
pub(super) const CONCOURSE_Z: [f32; 2] = [-21.0, 15.0];
pub(super) const SPRING_M: f32 = 20.0;
const VAULT_THICK_M: f32 = 1.0;
/// The lunette end walls' outer face, and the terminal's outer half width.
const END_X: f32 = 43.5;
const OUTER_X: f32 = 48.5;
/// Vanderbilt Hall inside: half length, its sides across `z`, its ceiling.
pub(super) const HALL_X: f32 = 30.0;
pub(super) const HALL_Z: [f32; 2] = [19.0, 35.0];
pub(super) const HALL_TOP_M: f32 = 17.0;
/// The facade's back and front, and the three 42nd Street doors' centres and half width.
const FACADE_Z: [f32; 2] = [37.0, 51.0];
pub(super) const DOORS_X: [f32; 3] = [-6.69, 0.0, 6.69];
const DOOR_HALF_M: f32 = 2.35;
const DOOR_TOP_M: f32 = 6.0;
/// The end balconies' floor and the stairs' width across `z`, about the concourse's axis.
pub(super) const BALCONY_M: [f32; 2] = [6.0, 7.0];
const STAIR_HALF_M: f32 = 6.0;
const STAIR_FOOT_X: f32 = 27.0;
pub(super) const BALCONY_X: f32 = 36.0;
/// The side passages out to the avenues, either side of the stairs, across `z`.
pub(super) const PASSAGES: [[f32; 2]; 2] = [[-19.0, -12.0], [6.0, 13.0]];
const PASSAGE_TOP_M: f32 = 8.0;
const COPPER: Colour = [76, 121, 111];
const ZODIAC: Colour = [74, 128, 142];
const GOLD: Colour = [214, 176, 92];
const MARBLE: Colour = [214, 198, 170];
/// Window glass, apart from the matte [`GLASS`] colour so the two keep separate meshes.
const GLAZING: Colour = [104, 148, 163];
const BRASS: Colour = [181, 148, 77];

fn axis() -> f32 {
    (CONCOURSE_Z[0] + CONCOURSE_Z[1]) * 0.5
}
fn half() -> f32 {
    (CONCOURSE_Z[1] - CONCOURSE_Z[0]) * 0.5
}

/// The terminal's body: the north offices, the concourse's hall under its copper roof, the
/// lower end wings, the waiting room's block and the 42nd Street facade.
pub(super) fn body(s: &mut Site) {
    let c = axis();
    let north = CONCOURSE_Z[0];
    s.block(
        STONE,
        [0., (-52. + north) * 0.5, 2. * OUTER_X, north + 52.],
        0.,
        29.,
    );
    // The roof over the concourse is a long gable (east-west); up close the vault inside it
    // carries the collisions.
    let before = s.m.colliders.len();
    s.taper(COPPER, [0., c, 2. * CONCOURSE_X, 46.], 29., 42., [82., 2.]);
    if s.near() {
        s.m.colliders.truncate(before);
        hollow(s);
        return;
    }
    s.block(STONE, [0., c, 2. * END_X, 2. * half()], 0., 29.);
    for sign in [-1., 1.] {
        let x = sign * (END_X + OUTER_X) * 0.5;
        s.block(STONE, [x, c, OUTER_X - END_X, 2. * half()], 0., SPRING_M);
    }
    let back = CONCOURSE_Z[1];
    s.block(
        STONE,
        [
            0.,
            (back + FACADE_Z[0]) * 0.5,
            2. * OUTER_X,
            FACADE_Z[0] - back,
        ],
        0.,
        29.,
    );
    s.block(PALE, [0., 44., 94., 14.], 0., 32.);
}

fn hollow(s: &mut Site) {
    kit::floor(
        &mut s.m,
        MARBLE,
        Vec2::new(-OUTER_X, -52.),
        Vec2::new(OUTER_X, FACADE_Z[1]),
    );
    let doors: Vec<[f32; 3]> = DOORS_X
        .iter()
        .map(|&x| [x - DOOR_HALF_M, x + DOOR_HALF_M, DOOR_TOP_M])
        .collect();
    kit::wall(
        &mut s.m,
        PALE,
        true,
        [-47., 47.],
        FACADE_Z,
        [0., 32.],
        &doors,
    );
    kit::wall(
        &mut s.m,
        STONE,
        true,
        [-OUTER_X, OUTER_X],
        [HALL_Z[1], FACADE_Z[0]],
        [0., 29.],
        &doors,
    );
    s.m.hang_doors(BRONZE, true, &doors, [FACADE_Z[1] - 0.8, -1.], FLOOR_Y);
    let middle = s.m.doors[1];
    s.m.light_doorway(&middle);
    // Vanderbilt Hall, and the wide way through into the concourse.
    let into = [[-8., 8., 10.]];
    kit::wall(
        &mut s.m,
        STONE,
        true,
        [-OUTER_X, OUTER_X],
        [CONCOURSE_Z[1], HALL_Z[0]],
        [0., 29.],
        &into,
    );
    for sign in [-1., 1.] {
        let (a, b) = (sign * HALL_X, sign * OUTER_X);
        let lo = Vec3::new(a.min(b), 0., HALL_Z[0]);
        let hi = Vec3::new(a.max(b), 29., HALL_Z[1]);
        kit::solid_box(&mut s.m, STONE, lo, hi);
    }
    let lo = Vec3::new(-HALL_X, HALL_TOP_M, HALL_Z[0]);
    kit::solid_box(
        &mut s.m,
        [226, 206, 160],
        lo,
        lo.with_y(HALL_TOP_M + 0.6).with_x(HALL_X).with_z(HALL_Z[1]),
    );
    kit::solid_box(
        &mut s.m,
        STONE,
        Vec3::new(-HALL_X, HALL_TOP_M + 0.6, HALL_Z[0]),
        Vec3::new(HALL_X, 29., HALL_Z[1]),
    );
    concourse(s);
    ends(s);
    lamps(s);
    if s.full() {
        for x in [-20., 0., 20.] {
            let p = Vec3::new(x, HALL_TOP_M - 3., (HALL_Z[0] + HALL_Z[1]) * 0.5);
            kit::deco_box(
                &mut s.m,
                GOLD,
                p - Vec3::new(0.9, 0., 0.9),
                p + Vec3::new(0.9, 2.6, 0.9),
            );
        }
    }
}

/// The chandeliers' light in Vanderbilt Hall and down the concourse.
fn lamps(s: &mut Site) {
    let hall = [
        Vec3::new(-HALL_X, 0., HALL_Z[0]),
        Vec3::new(HALL_X, HALL_TOP_M, HALL_Z[1]),
    ];
    for x in [-16., 16.] {
        let at = Vec3::new(x, HALL_TOP_M - 5., (HALL_Z[0] + HALL_Z[1]) * 0.5);
        s.m.light(at, 14., hall);
    }
    let concourse = [
        Vec3::new(-CONCOURSE_X, 0., CONCOURSE_Z[0]),
        Vec3::new(CONCOURSE_X, SPRING_M + half(), CONCOURSE_Z[1]),
    ];
    for x in [-26., 0., 26.] {
        s.m.light(Vec3::new(x, SPRING_M - 3., axis()), 20., concourse);
    }
}

/// The concourse's vault and its painted sky, the information booth and its clock.
fn concourse(s: &mut Site) {
    let (c, h) = (axis(), half());
    let shell = Shell {
        outer: STONE,
        inner: ZODIAC,
        edge: STONE,
    };
    let segs = s.steps(16, 10, 6);
    kit::vault(
        &mut s.m,
        shell,
        true,
        [-CONCOURSE_X, CONCOURSE_X],
        c,
        h,
        VAULT_THICK_M,
        SPRING_M,
        0.,
        segs,
    );
    if s.full() {
        // The zodiac's stars, in gold just under the vault.
        for i in 0..60 {
            let x = -CONCOURSE_X + 3. + (i * 37 % 79) as f32;
            let a = 0.15 * PI + 0.7 * PI * ((i * 17 % 23) as f32 / 22.);
            let p = Vec3::new(x, SPRING_M + a.sin() * (h - 0.15), c + a.cos() * (h - 0.15));
            kit::deco_box(&mut s.m, GOLD, p - Vec3::splat(0.18), p + Vec3::splat(0.18));
        }
    }
    let booth = [
        (3.2, FLOOR_Y),
        (3.2, 3.0),
        (2.6, 3.3),
        (0.45, 3.4),
        (0.45, 4.3),
        (0.8, 4.8),
        (0.75, 5.3),
        (0.3, 5.6),
        (0., 6.0),
    ];
    s.turn(MARBLE, [0., c], &booth[..4]);
    s.turn(BRASS, [0., c], &booth[3..]);
}

/// Each end: the stairs up to the balcony, the passages beside them, the lunette's windows.
fn ends(s: &mut Site) {
    let c = axis();
    let lunette = s.steps(12, 6, 4);
    let n = s.steps(14, 7, 4);
    for sign in [-1., 1.] {
        let x = |a: f32, b: f32| (sign * a).min(sign * b)..(sign * a).max(sign * b);
        let r = x(CONCOURSE_X, OUTER_X);
        let openings: Vec<[f32; 3]> = PASSAGES
            .iter()
            .map(|p| [p[0], p[1], PASSAGE_TOP_M])
            .collect();
        kit::wall(
            &mut s.m,
            STONE,
            false,
            CONCOURSE_Z,
            [r.start, r.end],
            [0., SPRING_M],
            &openings,
        );
        let plane = [sign * (OUTER_X - 0.6), -sign];
        s.m.hang_doors(BRONZE, false, &openings, plane, FLOOR_Y);
        let hung = s.m.doors.len();
        for i in hung - PASSAGES.len()..hung {
            let door = s.m.doors[i];
            s.m.light_doorway(&door);
        }
        let b = x(BALCONY_X, CONCOURSE_X);
        let deck = [
            Vec2::new(b.start, CONCOURSE_Z[0]),
            Vec2::new(b.end, CONCOURSE_Z[0]),
            Vec2::new(b.end, CONCOURSE_Z[1]),
            Vec2::new(b.start, CONCOURSE_Z[1]),
        ];
        kit::deck(&mut s.m, MARBLE, &deck, BALCONY_M);
        for k in 0..n {
            let (t0, t1) = (k as f32 / n as f32, (k + 1) as f32 / n as f32);
            let span = BALCONY_X - STAIR_FOOT_X;
            let r = x(STAIR_FOOT_X + span * t0, STAIR_FOOT_X + span * t1);
            kit::solid_box(
                &mut s.m,
                MARBLE,
                Vec3::new(r.start, 0., c - STAIR_HALF_M),
                Vec3::new(
                    r.end,
                    FLOOR_Y + (BALCONY_M[1] - FLOOR_Y) * t1,
                    c + STAIR_HALF_M,
                ),
            );
        }
        lunette_wall(s, sign, lunette);
    }
}

/// The lunette closing the vault's end, in bands as wide as the vault's outside at their foot,
/// with three tall windows across its middle.
fn lunette_wall(s: &mut Site, sign: f32, bands: usize) {
    let (c, h) = (axis(), half());
    let outer = h + VAULT_THICK_M;
    let (x0, x1) = (
        (sign * CONCOURSE_X).min(sign * END_X),
        (sign * CONCOURSE_X).max(sign * END_X),
    );
    let windows = [[-13., -6.], [-3.5, 3.5], [6., 13.]];
    for i in 0..bands {
        let y0 = SPRING_M + outer * i as f32 / bands as f32;
        let y1 = SPRING_M + outer * (i + 1) as f32 / bands as f32;
        let w = (outer * outer - (y0 - SPRING_M).powi(2)).max(0.).sqrt();
        let mut at = -w;
        let glazed = y0 >= SPRING_M + 1. && y1 <= SPRING_M + 14.;
        let cuts: &[[f32; 2]] = if glazed { &windows } else { &[] };
        for &[a, b] in cuts {
            let (a, b) = (a.max(-w), b.min(w));
            if b <= a {
                continue;
            }
            kit::solid_box(
                &mut s.m,
                STONE,
                Vec3::new(x0, y0, c + at),
                Vec3::new(x1, y1, c + a),
            );
            let (lo, hi) = (Vec3::new(x0, y0, c + a), Vec3::new(x1, y1, c + b));
            super::super::parts::block(s.m.glass_part(GLAZING), lo, hi);
            s.m.collide((lo + hi) * 0.5, hi - lo);
            at = b;
        }
        kit::solid_box(
            &mut s.m,
            STONE,
            Vec3::new(x0, y0, c + at),
            Vec3::new(x1, y1, c + w),
        );
    }
}

#[cfg(test)]
#[path = "grand_central_tests.rs"]
mod tests;
