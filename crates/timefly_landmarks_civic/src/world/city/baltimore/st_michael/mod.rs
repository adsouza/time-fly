//! St. Michael the Archangel's, the Ukrainian Catholic church of 1991 on the south edge of
//! Patterson Park: a square hall on four pillars, a round tower against each of its sides, and
//! five gold domes, after Saint Sophia's in Kyiv.
//!
//! `+z` looks north, across Eastern Avenue, and `+x` west, over Montford Avenue. The church is
//! drawn about its middle, under the great dome, and set down behind its lawn.
mod domes;
mod icons;
mod inside;
mod shell;
#[cfg(test)]
mod tests;

use super::*;
use crate::interiors::{deco_box, solid_box, wall};
use crate::models::Collider;
use crate::ornament::Panel;
use crate::parts::{lathe_sides, prism, round_colliders};
use shell::{arched, ring, screen};

const STUCCO: Colour = [203, 191, 168];
const TRIM: Colour = [220, 211, 193];
const EAVE: Colour = [186, 177, 160];
/// The stucco in the shade of the openings that hold nothing.
const HOLLOW: Colour = [156, 145, 124];
const FLAT: Colour = [204, 203, 198];
const GILT: Colour = [218, 168, 58];
const PANES: Colour = [44, 54, 64];
const WOOD: Colour = [140, 84, 42];
const IRON: Colour = [96, 104, 116];
const BRONZE: Colour = [86, 100, 88];

/// The floor, a step over the pavement.
const FLOOR: f32 = 0.65;
/// Half the square hall outside and in, and its ceiling and flat roof.
const BODY: f32 = 7.5;
const HALL: f32 = 7.1;
const CEILING: f32 = 13.5;
const ROOF: f32 = 15.;
/// The towers: how far from the middle each stands, and its radius outside and in.
const TOWER: f32 = 9.3;
const ROUND: [f32; 2] = [2.9, 2.5];
/// The springing of the towers' arches.
const SPRING: f32 = 10.;
const EAVES: f32 = 16.4;
/// The curved outer walls: how far out they stand and how high.
const SKIRT: f32 = 11.25;
const SKIRT_Y: f32 = 11.6;
/// The great drum's radius outside and in, the head of the four arches under it, its own eaves
/// and the crown of the dome inside.
const DRUM: [f32; 2] = [5.2, 4.35];
const ARCHES: f32 = 8.6;
const DRUM_Y: f32 = ARCHES + DRUM[1];
const GREAT_EAVES: f32 = 19.4;
const CROWN: f32 = 23.;
/// The front doors: half their width, their head, and the wall they hang in.
const DOOR: [f32; 2] = [1.25, 3.9];
const PORTAL: [f32; 2] = [11.85, 12.5];
/// Where the church stands in its lot.
const PLACE: Vec2 = Vec2::new(-0.8, -4.4);

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

fn v2(x: f32, y: f32) -> Vec2 {
    Vec2::new(x, y)
}

/// The turns that carry the north side to each side: north, west, south and east.
const SIDES: [f32; 4] = [0., -PI / 2., PI, PI / 2.];

pub(super) fn draw(s: &mut Site) {
    s.set_down(PLACE.into(), 0., church);
    if s.near() {
        lot(s);
    }
}

fn church(s: &mut Site) {
    if s.near() {
        body(&mut s.m);
        inside::draw(s);
    } else {
        s.block(STUCCO, [0., 0., 2. * BODY, 2. * BODY], 0., ROOF);
        let drum = [ROOF, GREAT_EAVES].map(|y| (DRUM[0], y));
        s.post(STUCCO, Vec2::ZERO, &drum, 10);
    }
    for (k, yaw) in SIDES.into_iter().enumerate() {
        s.set_down([0., 0.], yaw, |s| {
            tower(s, k);
            flanks(s, k);
            corner(s, k == 0);
        });
    }
    if s.near() {
        porch(s);
    }
    domes::draw(s);
}

/// The hall's four walls, each with an arch to its tower, and its roof round the drum.
fn body(m: &mut Model) {
    let half = ROUND[1];
    let arch =
        |u: f32| (u.abs() < half).then(|| [FLOOR, SPRING + (half * half - u * u).max(0.).sqrt()]);
    for (k, yaw) in SIDES.into_iter().enumerate() {
        let mut side = Model::default();
        let paint = [STUCCO, inside::CREAM, inside::CREAM];
        // Two of the walls fit between the others.
        let end = if k % 2 == 0 { BODY } else { HALL };
        let mut us = shell::samples([-end, end], 0., half, 12);
        us.dedup();
        let plan = |u: f32| [v2(u, BODY), v2(u, HALL)];
        screen(&mut side, paint, &us, &plan, 0., &|_| ROOF, &arch);
        m.extend_placed(side, Vec2::ZERO, yaw);
    }
    let square = [Vec2::splat(-BODY + 0.05), Vec2::splat(BODY - 0.05)];
    let y = [CEILING, ROOF - 0.15];
    crate::interiors::ring_deck(m, FLAT, Vec2::ZERO, 24, DRUM[1] + 0.3, 0., square, y);
    // The great drum, its lining drawn from within.
    let c = Vec2::ZERO;
    let wall = [(DRUM[0], CEILING), (DRUM[0], GREAT_EAVES)];
    lathe_sides(m.round_part(STUCCO), c, &wall, 32, 0.);
    ring(
        m,
        c,
        [0., TAU],
        24,
        [DRUM[1], DRUM[0]],
        [DRUM_Y, GREAT_EAVES],
    );
}

/// The round tower on the north side, and its windows; the `k`th of the four.
fn tower(s: &mut Site, k: usize) {
    let c = v2(0., TOWER);
    let n = s.steps(32, 24, 10);
    if s.near() {
        // The doors' tower is open at its foot, between two of its sides. Up to the
        // hall's roof each ends in two straight cheeks, clear of the bay inside.
        let gap = PI / 2. - PI / 6.;
        let r = ROUND[0];
        let cheek = ROUND[1] + 0.06;
        let cut = (cheek / r).acos();
        let round = |m: &mut Model, [a0, a1]: [f32; 2], y: [f32; 2]| {
            let n = ((a1 - a0) / TAU * n as f32).ceil() as usize;
            shell::arc(m, STUCCO, c, [a0, a1], n, &[(r, y[0]), (r, y[1])], false);
        };
        let ends = if k == 0 {
            round(&mut s.m, [-cut, PI + cut], [DOOR[1], ROOF]);
            round(&mut s.m, [-cut, gap], [0., DOOR[1]]);
            round(&mut s.m, [PI - gap, PI + cut], [0., DOOR[1]]);
            vec![[0., gap], [PI - gap, PI]]
        } else {
            round(&mut s.m, [-cut, PI + cut], [0., ROOF]);
            vec![[0., PI]]
        };
        for side in [-1., 1.] {
            let z = [BODY, TOWER - r * cut.sin()];
            let [near, far] = z.map(|z| v(side * cheek, 0., z));
            let up = Vec3::Y * ROOF;
            let quad = [near, far, far + up, near + up];
            face(s.m.part(STUCCO), &quad, Vec3::X * side);
            let cap = [side * (cheek - 0.2), (z[0] + z[1]) / 2., 0.4, z[1] - z[0]];
            s.block(STUCCO, cap, ROOF - 0.3, ROOF);
        }
        round(&mut s.m, [-cut, PI + cut], [ROOF, EAVES]);
        round(&mut s.m, [PI + cut, TAU - cut], [ROOF - 0.2, EAVES]);
        for half in &ends {
            let foot = [0., DOOR[1]];
            ring(&mut s.m, c, *half, 12 / ends.len(), [ROUND[1], r], foot);
        }
        ring(&mut s.m, c, [0., PI], 12, [ROUND[1], r], [DOOR[1], EAVES]);
        ring(&mut s.m, c, [PI, TAU], 6, [1.5, r], [ROOF, EAVES]);
    } else {
        s.post(STUCCO, c, &[(ROUND[0], 0.), (ROUND[0], EAVES)], n);
    }
    if s.near() {
        for (turn, [wide, high], y) in inside::windows(k) {
            let out = Vec2::from_angle(turn);
            let p = Panel::wall(point(c + out * ROUND[0], y), point(out, 0.));
            window(&mut s.m, &p, [wide, high]);
        }
    }
}

/// An arched window, seen from outside: a rim of stucco round dark panes and their bars.
fn window(m: &mut Model, p: &Panel, [wide, high]: [f32; 2]) {
    p.paint(m, TRIM, 0.03, &arched(wide + 0.3, high + 0.15, 6));
    p.paint(m, PANES, 0.08, &arched(wide, high, 6));
    let bar = v2(wide / 2., 0.05);
    let mid = v2(0., 0.45 * high);
    p.fill(m, HOLLOW, 0.1, mid - bar, mid + bar);
}

/// The walls at each side of the north tower, which end in half rounds over the roof behind
/// them, and the fins that run back from them.
fn flanks(s: &mut Site, k: usize) {
    const HALF: f32 = 2.2;
    let mid = BODY - HALF;
    let (low, high) = (SKIRT_Y - 1.2, SKIRT_Y + 1.);
    for side in [-1., 1.] {
        let x = side * mid;
        // What stands behind the wall: rooms under a low flat roof.
        let back = if s.near() { SKIRT - 0.9 } else { SKIRT };
        let deep = back - BODY;
        let hold = [x, BODY + deep / 2., 2. * HALF, deep];
        let shade = if s.near() { HOLLOW } else { STUCCO };
        s.block(shade, hold, 0., 9.8);
        if !s.near() {
            s.block(STUCCO, [x, SKIRT - 0.2, 3.4, 0.4], 9.8, high);
            continue;
        }
        let round = |u: f32| low + (HALF * HALF - u * u).max(0.).sqrt();
        let shut = k == 1 && side < 0.;
        let slot = |u: f32| {
            let arch = |half: f32, [lo, spring]: [f32; 2]| {
                (u.abs() < half).then(|| [lo, spring + (half * half - u * u).max(0.).sqrt()])
            };
            if shut { None } else { arch(0.7, [6.1, 10.4]) }
        };
        let n = s.steps(12, 6, 2);
        let mut us = shell::samples([-HALF, HALF], 0., HALF, n);
        us.extend(shell::samples([-0.7, 0.7], 0., 0.7, s.steps(6, 4, 2)));
        shell::sort(&mut us);
        let paint = [STUCCO, STUCCO, TRIM];
        let plan = |u: f32| [v2(x + u, SKIRT), v2(x + u, SKIRT - 0.3)];
        screen(&mut s.m, paint, &us, &plan, 0., &round, &slot);
        let front = Panel::wall(v(x, 0., SKIRT), Vec3::Z);
        if shut {
            window(&mut s.m, &front.placed(v2(0.4, 9.2), 1.), [1., 1.8]);
            let (lo, hi) = (v2(-0.2, 5.9), v2(1., 7.8));
            front.fill(&mut s.m, HOLLOW, 0.03, lo - 0.1, hi + 0.1);
            front.fill(&mut s.m, PANES, 0.06, lo, hi);
            let mid = (lo + hi) / 2.;
            front.fill(
                &mut s.m,
                HOLLOW,
                0.08,
                v2(mid.x - 0.05, lo.y),
                v2(mid.x + 0.05, hi.y),
            );
            front.fill(
                &mut s.m,
                HOLLOW,
                0.08,
                v2(lo.x, mid.y - 0.05),
                v2(hi.x, mid.y + 0.05),
            );
        }
        if k == 0 {
            for u in [-1.35, 0., 1.35] {
                window(
                    &mut s.m,
                    &front.placed(v2(u + 0.1 * side, 1.6), 1.),
                    [0.55, 2.1],
                );
            }
        }
        // The fin beside the tower.
        let (z, half) = (SKIRT - 1.75, 1.45);
        let round = |u: f32| high - half + (half * half - u * u).max(0.).sqrt();
        let us = shell::samples([-half, half], 0., half, s.steps(10, 5, 2));
        let x = side * (mid - HALF);
        let plan = |u: f32| [v2(x, z + u), v2(x + side * 0.3, z + u)];
        screen(&mut s.m, paint, &us, &plan, 9.8, &round, &|_| None);
    }
}

/// The quarter-round wall between the north side's west flank and the west side's. The one over
/// the crossing is a tall arch, with the old church's bell in a round opening over it.
fn corner(s: &mut Site, bell: bool) {
    let n = s.steps(20, 10, 4);
    let wide = SKIRT - BODY;
    let at = |t: f32, r: f32| Vec2::splat(BODY) + Vec2::from_angle(t) * r;
    if bell && s.near() {
        // Along the wall, metres from its middle.
        let mid = PI / 4.;
        let half = 2.1;
        let plan = |u: f32| {
            let t = mid + u / wide;
            [at(t, wide), at(t, wide - 0.3)]
        };
        let long = wide * PI / 4.;
        let arch =
            |u: f32| (u.abs() < half).then(|| [0., 5.4 + (half * half - u * u).max(0.).sqrt()]);
        let us = shell::samples([-long, long], 0., half, n);
        let paint = [STUCCO, STUCCO, TRIM];
        screen(&mut s.m, paint, &us, &plan, 0., &|_| SKIRT_Y, &arch);
        // A flat roof closes the porch's top.
        let ring: Vec<Vec2> = (0..=8)
            .map(|i| at(PI / 2. * i as f32 / 8., wide - 0.25))
            .chain([Vec2::splat(BODY)])
            .collect();
        s.polygon(EAVE, &ring, 9.8, 10.);
        let out = point(Vec2::from_angle(mid), 0.);
        let p = Panel::wall(point(at(mid, wide), 9.6), out);
        p.star(&mut s.m, TRIM, 0.05, Vec2::ZERO, [0.75; 2], 10);
        p.star(&mut s.m, PANES, 0.09, Vec2::ZERO, [0.62; 2], 10);
        let c = at(mid, wide + 0.12);
        let cup = [
            (0.42, 9.2),
            (0.33, 9.35),
            (0.25, 9.65),
            (0.2, 9.85),
            (0.06, 9.95),
            (0.05, 10.2),
        ];
        s.post(BRONZE, c, &cup, 10);
    } else {
        let ring: Vec<Vec2> = (0..=n)
            .map(|i| at(PI / 2. * i as f32 / n as f32, wide))
            .chain([Vec2::splat(BODY)])
            .collect();
        s.polygon(STUCCO, &ring, 0., SKIRT_Y);
    }
    if s.near() {
        // Two small half rounds that stand along the chord behind the wall's head.
        let (a, b) = (at(PI / 2., wide - 0.8), at(0., wide - 0.8));
        let way = (b - a).normalize();
        let half = (b - a).length() / 4.;
        for t in [0.25, 0.75] {
            let c = a.lerp(b, t);
            let top = |u: f32| SKIRT_Y - 0.1 + (half * half - u * u).max(0.).sqrt();
            let us = shell::samples([-half, half], 0., half, s.steps(8, 4, 2));
            let out = Vec2::splat(0.18);
            let plan = |u: f32| [c + way * u + out, c + way * u];
            let paint = [STUCCO, STUCCO, TRIM];
            screen(&mut s.m, paint, &us, &plan, 9.8, &top, &|_| None);
        }
    }
}

/// The oak doors in their portal, under a canopy that bows out to each side of a round arch.
fn porch(s: &mut Site) {
    let m = &mut s.m;
    let half = 1.95;
    let door = [[-DOOR[0], DOOR[0], DOOR[1]]];
    wall(m, STUCCO, true, [-half, half], PORTAL, [FLOOR, 4.4], &door);
    solid_box(m, EAVE, v(-half, 0., PORTAL[0]), v(half, FLOOR, 14.2));
    m.hang_doors(WOOD, true, &door, [PORTAL[1] - 0.25, -1.], FLOOR);
    let over = Panel::wall(v(0., 4.4, PORTAL[1]), Vec3::Z);
    let lunette = arched(2. * half, half, 8);
    prism_wall(m, &lunette);
    over.paint(m, WOOD, 0.03, &arched(2.9, 1.45, 8));
    over.paint(m, PANES, 0.06, &arched(2.6, 1.3, 8));
    let hood = crate::interiors::Shell {
        outer: EAVE,
        inner: STUCCO,
        edge: TRIM,
    };
    let along = [PORTAL[0], 14.4];
    crate::interiors::vault(m, hood, false, along, 0., half, 0.3, 4.4, 0., 10);
    for side in [-1f32, 1.] {
        // Each wing of the canopy, from the arch back to the flank.
        let front = |t: f32| {
            let x = half + 0.05 + 3.4 * t;
            v2(side * x, SKIRT + 0.3 + 2.4 * (1. - t * t).sqrt())
        };
        let ring: Vec<Vec2> = (0..=6)
            .map(|i| front(i as f32 / 6.))
            .chain([v2(side * 5.4, SKIRT), v2(side * (half + 0.05), SKIRT)])
            .collect();
        prism(m.part(EAVE), &ring, 4.3, 4.7, true);
        let lid = v(side * (half + 1.7), 4.5, SKIRT + 1.2);
        m.collide(lid, v(3.4, 0.4, 2.4));
        // What fills the hood's back, where the tower curves away from it.
        for (x, y) in [(1.77, 5.6), (2., 5.2)] {
            let at = v(side * x, 4.4, PORTAL[0]);
            deco_box(m, EAVE, at - v(0.12, 0., 0.6), at + v(0.12, y - 4.4, 0.));
        }
        let lamp = v(side * 1.6, 3., PORTAL[1] + 0.15);
        deco_box(
            m,
            IRON,
            lamp - v(0.12, 0.3, 0.12),
            lamp + v(0.12, 0.3, 0.12),
        );
    }
    let high = Panel::wall(point(v2(0., TOWER + ROUND[0]), 7.2), Vec3::Z);
    icons::cross(m, &high, GILT, 1.);
}

/// The wall that fills the portal's round head.
fn prism_wall(m: &mut Model, outline: &[Vec2]) {
    let p = Panel::wall(v(0., 4.4, PORTAL[1] - 0.02), Vec3::Z);
    p.paint(m, STUCCO, 0., outline);
    let back = Panel::wall(v(0., 4.4, PORTAL[0]), Vec3::NEG_Z);
    back.paint(m, STUCCO, 0., outline);
    m.collide(v(0., 5.2, 12.1), v(3., 1.8, 0.8));
}

/// The iron fence and gateposts on the avenue, the parish's yellow sign and a white Virgin.
fn lot(s: &mut Site) {
    const NORTH: f32 = 22.;
    const WEST: f32 = 14.5;
    let gate = PLACE.x;
    let run = |s: &mut Site, a: Vec2, b: Vec2| {
        for y in [0.9, 1.75] {
            s.beam(IRON, point(a, y), point(b, y), 0.04);
        }
        let n = ((b - a).length() / if s.full() { 0.45 } else { 1.8 }).ceil();
        for i in 0..=n as usize {
            let p = a.lerp(b, i as f32 / n);
            s.m.part(IRON).prism(point(p, 0.3), point(p, 2.05), 0.03);
        }
    };
    run(s, v2(-14., NORTH), v2(gate - 2.2, NORTH));
    run(s, v2(gate + 2.2, NORTH), v2(WEST, NORTH));
    run(s, v2(WEST, NORTH), v2(WEST, -20.));
    for side in [-1., 1.] {
        s.block(EAVE, [gate + side * 1.9, NORTH, 0.8, 0.8], 0., 2.7);
    }
    let sign = v2(9.5, 11.5);
    s.set_down(sign.into(), -PI / 4., |s| {
        s.block([232, 178, 36], [0., 0., 1.3, 0.3], 0., 2.);
        s.block([232, 178, 36], [0., 0., 2.4, 0.34], 2., 3.4);
        let p = Panel::wall(v(0., 2., 0.17), Vec3::Z);
        let blue = [38, 122, 190];
        p.fill(&mut s.m, blue, 0.02, v2(-1.1, 0.85), v2(1.1, 1.3));
        for y in [0.15, 0.38, 0.61] {
            p.fill(&mut s.m, PANES, 0.02, v2(-0.9, y), v2(0.9, y + 0.1));
        }
    });
    let marble = [236, 234, 228];
    let at = v2(-9.5, 9.5);
    s.block(EAVE, [at.x, at.y, 0.8, 0.8], 0., 1.3);
    let lady = [
        (0.3, 1.3),
        (0.32, 1.7),
        (0.2, 2.3),
        (0.24, 2.6),
        (0.1, 2.75),
        (0.13, 2.9),
        (0., 3.1),
    ];
    s.post(marble, at, &lady, 8);
}
