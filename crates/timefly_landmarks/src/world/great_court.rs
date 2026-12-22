//! The British Museum's quadrangle across its three lives (issue 821). Smirke's museum
//! (1852) stands round an open court; from 1857 the Round Reading Room fills its middle,
//! ringed by the iron book stacks, a corridor through them from the front hall to its door;
//! in 2000 the stacks are gone and Foster's glass roof spans from the court's walls to the
//! Reading Room's drum, two stairs curving round the drum to the upper level. Up close the
//! front hall opens through the south range into the court, and the Reading Room is hollow
//! under its dome, its desks radiating from the centre.
//!
//! Model space as the `london-british-museum` site: the court about the origin, the portico
//! and the front door at `+z`.

use super::super::castles;
use super::super::doors::{BRONZE, OAK};
use super::super::interiors::{self as kit, FLOOR_Y, Shell};
use super::super::parts::hollow_dome;
use super::*;

/// The court's walls: the wings' inner faces across `x` and `z`.
pub(super) const COURT_X: f32 = 54.5;
pub(super) const COURT_Z: [f32; 2] = [-44.5, 42.5];
/// The south range across `z`, its wall top under the cornice, and the front door's half width
/// (between the portico's middle columns) and head.
const SOUTH: [f32; 2] = [42.5, 73.5];
pub(super) const SOUTH_TOP_M: f32 = 22.6;
const DOOR_HALF_M: f32 = 1.5;
pub(super) const DOOR_TOP_M: f32 = 10.0;
/// The Reading Room's wall (apothems), its door's head, its drum's top in 1857 and as raised
/// to carry the glass roof in 2000, and its dome's rise.
pub(super) const READING_ROOM: [f32; 2] = [20.5, 22.0];
pub(super) const READING_DOOR_TOP_M: f32 = 6.0;
pub(super) const DRUM_TOP_M: [f32; 2] = [21.0, 24.0];
pub(super) const DOME_RISE_M: f32 = 12.0;
/// The book stacks' height and the corridor's half width through them.
pub(super) const STACKS_TOP_M: f32 = 12.0;
pub(super) const CORRIDOR_HALF_M: f32 = 3.0;
const STACKS_IN: f32 = 26.0;
/// The glass roof at the walls, and how much it bows up between walls and drum.
pub(super) const ROOF_FOOT_M: f32 = 20.0;
const ROOF_BOW_M: f32 = 2.0;
/// The upper level round the drum and the stairs' radii.
pub(super) const UPPER: [f32; 2] = [8.4, 9.2];
const UPPER_R: f32 = 27.0;
const STAIR_R: [f32; 2] = [27.0, 30.5];
pub(super) const LEAD: Colour = [118, 124, 130];
const IRON: Colour = [92, 96, 100];
const READING_WALL: Colour = [196, 184, 156];
const READING_DOME: Colour = [176, 196, 210];
const DESK: Colour = [96, 66, 44];
const PAVING: Colour = [226, 220, 204];

/// The south range up close: its front door open into the court, the paving through it.
pub(super) fn south_range(s: &mut Site) {
    let door = [[-DOOR_HALF_M, DOOR_HALF_M, DOOR_TOP_M]];
    kit::wall(
        &mut s.m,
        PALE,
        true,
        [-88., 88.],
        SOUTH,
        [0., SOUTH_TOP_M],
        &door,
    );
    s.m.hang_doors(BRONZE, true, &door, [SOUTH[1] - 0.6, -1.], FLOOR_Y);
    let front = s.m.doors[0];
    s.m.light_doorway(&front);
    let hall = [
        Vec3::new(-DOOR_HALF_M, 0., COURT_Z[1] - 2.),
        Vec3::new(DOOR_HALF_M, DOOR_TOP_M, SOUTH[1]),
    ];
    s.m.light(Vec3::new(0., DOOR_TOP_M - 2., SOUTH[0] + 8.), 10., hall);
    s.block(PALE, [0., 58., 176.8, 31.8], SOUTH_TOP_M, 24.);
    kit::floor(
        &mut s.m,
        PAVING,
        Vec2::new(-COURT_X, COURT_Z[0]),
        Vec2::new(COURT_X, COURT_Z[1]),
    );
    kit::floor(
        &mut s.m,
        PAVING,
        Vec2::new(-DOOR_HALF_M, SOUTH[0]),
        Vec2::new(DOOR_HALF_M, SOUTH[1]),
    );
}

/// The Reading Room hollow: its drum's wall with the south door, the dome and the desks.
pub(super) fn reading_room(s: &mut Site, top: f32) {
    let shell = Shell {
        outer: STONE,
        inner: READING_WALL,
        edge: STONE,
    };
    // Twenty-four sides, phased so side 6 faces the door's way (`+z`).
    let door = [[6.0, READING_DOOR_TOP_M]];
    let [r_in, r_out] = READING_ROOM;
    kit::drum(
        &mut s.m,
        shell,
        Vec2::ZERO,
        24,
        -PI / 24.,
        READING_ROOM,
        [0., top],
        &door,
    );
    let plane = r_out - 0.4;
    let half = plane * (PI / 24.).tan();
    let way = [[-half, half, READING_DOOR_TOP_M]];
    let ways_in = s.m.ways_in.len();
    s.m.hang_doors(OAK, true, &way, [plane, -1.], FLOOR_Y);
    // An inner door: the way in from outside is the front one.
    s.m.ways_in.truncate(ways_in);
    let room = Vec3::new(r_in + 0.4, top + DOME_RISE_M, r_in + 0.4);
    let room = [room.with_y(0.) * Vec3::new(-1., 1., -1.), room];
    s.m.light(Vec3::Y * 0.75 * top, 22., room);
    let (segs, rings) = (s.steps(32, 20, 12), s.steps(8, 5, 3));
    hollow_dome(
        &mut s.m,
        Vec2::ZERO,
        0.,
        TAU,
        r_in,
        r_out,
        top,
        DOME_RISE_M,
        segs,
        rings,
        LEAD,
        READING_DOME,
        LEAD,
        16,
    );
    kit::dome_lid(&mut s.m, Vec2::ZERO, READING_ROOM, top, DOME_RISE_M, 8);
    castles::round(
        &mut s.m,
        DESK,
        Vec2::ZERO,
        &[(3.5, FLOOR_Y), (3.5, 1.8)],
        segs,
    );
    if !s.full() {
        return;
    }
    for k in 0..18 {
        let a = TAU * (k as f32 + 0.5) / 18.;
        let d = Vec2::from_angle(a);
        for j in 0..4 {
            let p = d * (7.0 + 2.8 * j as f32);
            let lo = Vec3::new(p.x - 0.6, FLOOR_Y, p.y - 0.6);
            kit::deco_box(&mut s.m, DESK, lo, lo + Vec3::new(1.2, 0.8, 1.2));
        }
    }
}

/// The iron book stacks (1857-1997) filling the court round the Reading Room, the corridor
/// from the front hall left open.
pub(super) fn stacks(s: &mut Site) {
    let [z0, z1] = COURT_Z;
    let (x, c) = (COURT_X, CORRIDOR_HALF_M);
    for [a, b, lo, hi] in [
        [-x, -STACKS_IN, z0, z1],
        [STACKS_IN, x, z0, z1],
        [-STACKS_IN, STACKS_IN, z0, -STACKS_IN],
        [-STACKS_IN, -c, STACKS_IN, z1],
        [c, STACKS_IN, STACKS_IN, z1],
    ] {
        let at = [(a + b) * 0.5, (lo + hi) * 0.5, b - a, hi - lo];
        s.block(IRON, at, 0., STACKS_TOP_M);
    }
    let way = [
        Vec3::new(-c, 0., READING_ROOM[1]),
        Vec3::new(c, STACKS_TOP_M, z1),
    ];
    s.m.light(Vec3::new(0., STACKS_TOP_M - 3., 32.), 10., way);
}

/// A point round the court's walls at `u` of the way round (each wall a quarter).
fn wall_point(u: f32) -> Vec2 {
    let [z0, z1] = COURT_Z;
    let corners = [
        Vec2::new(COURT_X, z0),
        Vec2::new(COURT_X, z1),
        Vec2::new(-COURT_X, z1),
        Vec2::new(-COURT_X, z0),
    ];
    let t = (u.rem_euclid(1.0)) * 4.0;
    let k = (t.floor() as usize).min(3);
    corners[k].lerp(corners[(k + 1) % 4], t - k as f32)
}

/// Foster's glass roof (2000) from the court's walls to the Reading Room's raised drum.
pub(super) fn roof(s: &mut Site) {
    let rows = s.steps(48, 24, 12);
    let cols = s.steps(6, 4, 2);
    let r_out = READING_ROOM[1];
    s.shell(GLASS, rows, cols, |u, v| {
        let outer = wall_point(u);
        let p = outer.lerp(outer.normalize() * r_out, v);
        let y = ROOF_FOOT_M + (DRUM_TOP_M[1] - ROOF_FOOT_M) * v + ROOF_BOW_M * (PI * v).sin();
        Vec3::new(p.x, y, p.y)
    });
    let court = [
        Vec3::new(-COURT_X, 0., COURT_Z[0]),
        Vec3::new(COURT_X, ROOF_FOOT_M, COURT_Z[1]),
    ];
    for (x, z) in [(-40., -34.), (40., -34.), (-40., 32.), (40., 32.)] {
        s.m.light(Vec3::new(x, 15., z), 24., court);
    }
}

/// The upper level round the drum and the two stairs curving up to it from beside the
/// Reading Room's door.
pub(super) fn stairs(s: &mut Site) {
    s.ring(
        PALE,
        Vec2::ZERO,
        [READING_ROOM[1], UPPER_R],
        UPPER[0],
        UPPER[1],
    );
    let n = 16;
    for (from, to) in [(0.35 * PI, -0.48 * PI), (0.65 * PI, 1.48 * PI)] {
        for k in 0..n {
            let (t0, t1) = (k as f32 / n as f32, (k + 1) as f32 / n as f32);
            let (a0, a1) = (from + (to - from) * t0, from + (to - from) * t1);
            let pts = [
                Vec2::from_angle(a0) * STAIR_R[0],
                Vec2::from_angle(a0) * STAIR_R[1],
                Vec2::from_angle(a1) * STAIR_R[1],
                Vec2::from_angle(a1) * STAIR_R[0],
            ];
            let lo = pts.iter().copied().reduce(Vec2::min).expect("corners");
            let hi = pts.iter().copied().reduce(Vec2::max).expect("corners");
            let y = FLOOR_Y + (UPPER[1] - FLOOR_Y) * t1;
            kit::solid_box(
                &mut s.m,
                PALE,
                Vec3::new(lo.x, 0., lo.y),
                Vec3::new(hi.x, y, hi.y),
            );
        }
    }
}

#[cfg(test)]
#[path = "great_court_tests.rs"]
mod tests;
