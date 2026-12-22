//! The Reichstag's dome and plenary chamber up close (issue 821), as Foster rebuilt them in
//! 1999. Two doors behind the west portico lead into the chamber under its glass ceiling, the
//! blue seats fanned before the eagle. Above, the glass cupola stands open at its crown: the
//! mirrored cone hangs from under the opening down through the ceiling, and two ramps climb
//! round the inside of the glass to the top.
//!
//! Model space as the `reichstag-building` site: the body `137 × 96` m about the origin, the
//! west portico at `+z`, the roof at 28 m.

use super::super::castles;
use super::super::doors::BRONZE;
use super::super::interiors::{self as kit, FLOOR_Y};
use super::super::parts::block;
use super::*;

/// The body's half extents, the top of its walls (under the cornice) and the roof.
const BODY: [f32; 2] = [68.5, 48.0];
pub(super) const WALL_TOP_M: f32 = 26.6;
pub(super) const ROOF_M: f32 = 28.0;
/// The plenary chamber's half extents inside, and its glass ceiling's underside.
pub(super) const CHAMBER: [f32; 2] = [20.0, 18.0];
pub(super) const CEILING_M: f32 = 27.2;
/// The two doors' centres across `x`, each in the middle of a bay between the portico's columns.
pub(super) const DOORS_X: [f32; 2] = [-6.25, 6.25];
const DOOR_HALF_M: f32 = 1.6;
const DOOR_TOP_M: f32 = 12.0;
/// The cupola: radius, crown, and how far up its open crown begins (of a quarter turn).
pub(super) const DOME_R: f32 = 20.0;
pub(super) const DOME_TOP_M: f32 = 47.0;
pub(super) const OPEN_FROM: f32 = 0.85;
/// The mirrored cone's profile `(radius, height)`.
pub(super) const CONE: [(f32, f32); 4] = [(1.0, 20.0), (1.6, 28.0), (3.0, 34.0), (6.5, 42.0)];
/// The ramps' width, their foot and their top, and the turns each makes.
const RAMP_W: f32 = 2.2;
pub(super) const RAMP_Y: [f32; 2] = [28.6, 42.5];
const RAMP_TURNS: f32 = 1.5;
const GLAZING: Colour = [104, 148, 163];
const MIRROR: Colour = [196, 204, 210];
const SEAT: Colour = [48, 76, 150];
const EAGLE: Colour = [122, 126, 130];
const FLOOR: Colour = [150, 128, 104];

/// The cupola's inside radius at height `y`.
pub(super) fn dome_radius(y: f32) -> f32 {
    let t = ((y - ROOF_M) / (DOME_TOP_M - ROOF_M)).clamp(0.0, 1.0);
    DOME_R * (1.0 - t * t).sqrt()
}

/// The body round the chamber: solid wings, the front range with its two doors, the cornice
/// round the chamber's glass ceiling. The caller adds the facade's windows.
pub(super) fn body(s: &mut Site, colour: Colour) {
    let [bx, bz] = BODY;
    let [cx, cz] = CHAMBER;
    kit::floor(&mut s.m, FLOOR, Vec2::new(-cx, -cz), Vec2::new(cx, bz));
    for sign in [-1.0, 1.0] {
        let (a, b) = (sign * cx, sign * bx);
        kit::solid_box(
            &mut s.m,
            colour,
            Vec3::new(a.min(b), 0.0, -bz),
            Vec3::new(a.max(b), WALL_TOP_M, bz),
        );
    }
    kit::solid_box(
        &mut s.m,
        colour,
        Vec3::new(-cx, 0.0, -bz),
        Vec3::new(cx, WALL_TOP_M, -cz),
    );
    let doors: Vec<[f32; 3]> = DOORS_X
        .iter()
        .map(|&x| [x - DOOR_HALF_M, x + DOOR_HALF_M, DOOR_TOP_M])
        .collect();
    kit::wall(
        &mut s.m,
        colour,
        true,
        [-cx, cx],
        [cz, bz],
        [0.0, WALL_TOP_M],
        &doors,
    );
    s.m.hang_doors(BRONZE, true, &doors, [bz - 0.6, -1.0], FLOOR_Y);
    for door in s.m.doors.clone() {
        s.m.light_doorway(&door);
    }
    let room = [Vec3::new(-cx, 0.0, -cz), Vec3::new(cx, CEILING_M, cz)];
    for x in [-10.0, 10.0] {
        s.m.light(Vec3::new(x, 19.0, 0.0), 18.0, room);
    }
    // The cornice, cut round the chamber's ceiling.
    let (ox, oz) = (bx + 0.4, bz + 0.4);
    for [x0, z0, x1, z1] in [
        [-ox, -oz, -cx, oz],
        [cx, -oz, ox, oz],
        [-cx, -oz, cx, -cz],
        [-cx, cz, cx, oz],
    ] {
        kit::solid_box(
            &mut s.m,
            colour,
            Vec3::new(x0, WALL_TOP_M, z0),
            Vec3::new(x1, ROOF_M, z1),
        );
    }
    let (lo, hi) = (Vec3::new(-cx, CEILING_M, -cz), Vec3::new(cx, ROOF_M, cz));
    block(s.m.glass_part(GLAZING), lo, hi);
    s.m.collide((lo + hi) * 0.5, hi - lo);
    chamber(s);
}

/// The seats in rows facing the eagle on the east wall (`-z`), and the eagle.
fn chamber(s: &mut Site) {
    if !s.full() {
        return;
    }
    let c = Vec2::new(0.0, -CHAMBER[1] + 6.0);
    for row in 0..6 {
        let r = 7.0 + 2.0 * row as f32;
        let n = 8 + 3 * row;
        for k in 0..n {
            let a = 0.15 * PI + 0.7 * PI * (k as f32 + 0.5) / n as f32;
            let p = c + Vec2::new(a.cos(), a.sin()) * r;
            let lo = Vec3::new(p.x - 0.6, FLOOR_Y, p.y - 0.4);
            kit::deco_box(
                &mut s.m,
                SEAT,
                lo,
                lo + Vec3::new(1.2, 1.1 + 0.15 * row as f32, 0.8),
            );
        }
    }
    let z = -CHAMBER[1] + 0.05;
    for (x0, y0, x1, y1) in [
        (-1.6, 9.0, 1.6, 17.0),
        (-6.0, 12.0, 6.0, 16.0),
        (-0.8, 17.0, 0.8, 18.6),
    ] {
        kit::deco_box(
            &mut s.m,
            EAGLE,
            Vec3::new(x0, y0, z),
            Vec3::new(x1, y1, z + 0.3),
        );
    }
}

/// The cupola up close, open at the crown, its cone and its two ramps.
pub(super) fn dome(s: &mut Site) {
    let n = s.steps(36, 20, 12);
    let rings = s.steps(10, 6, 3);
    let inside = [
        Vec3::new(-DOME_R, ROOF_M, -DOME_R),
        Vec3::new(DOME_R, DOME_TOP_M, DOME_R),
    ];
    for x in [-11.0, 11.0] {
        s.m.light(Vec3::new(x, ROOF_M + 5.0, 0.0), 14.0, inside);
    }
    s.shell(GLASS, n, rings, |u, v| {
        let r = Vec2::from_angle(u * TAU);
        let t = v * OPEN_FROM * PI / 2.;
        Vec3::new(
            r.x * DOME_R * t.cos(),
            ROOF_M + (DOME_TOP_M - ROOF_M) * t.sin(),
            r.y * DOME_R * t.cos(),
        )
    });
    castles::round(&mut s.m, MIRROR, Vec2::ZERO, &CONE, n);
    let segs = (s.steps(48, 24, 12) as f32 * RAMP_TURNS) as usize;
    for start in [0.0, PI] {
        for k in 0..segs {
            let (t0, t1) = (k as f32 / segs as f32, (k + 1) as f32 / segs as f32);
            let y0 = RAMP_Y[0] + (RAMP_Y[1] - RAMP_Y[0]) * t0;
            let y1 = RAMP_Y[0] + (RAMP_Y[1] - RAMP_Y[0]) * t1;
            let (a0, a1) = (start + TAU * RAMP_TURNS * t0, start + TAU * RAMP_TURNS * t1);
            let outer = dome_radius(y1 + 1.2) - 0.4;
            let corners = [
                Vec2::from_angle(a0) * outer,
                Vec2::from_angle(a1) * outer,
                Vec2::from_angle(a1) * (outer - RAMP_W),
                Vec2::from_angle(a0) * (outer - RAMP_W),
            ];
            prism(s.m.part(METAL), &corners, y0 - 0.3, y1, true);
            let lo = corners.iter().copied().reduce(Vec2::min).expect("corners");
            let hi = corners.iter().copied().reduce(Vec2::max).expect("corners");
            let (mid, size) = ((lo + hi) * 0.5, hi - lo);
            s.m.collide(
                Vec3::new(mid.x, (y0 - 0.3 + y1) * 0.5, mid.y),
                Vec3::new(size.x, y1 - y0 + 0.3, size.y),
            );
        }
    }
}

#[cfg(test)]
#[path = "reichstag_tests.rs"]
mod tests;
