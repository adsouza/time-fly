//! The Peabody Institute: the marble hall of 1866 on the corner of Mount Vernon Place, and
//! beside it the George Peabody Library (1878), whose stack room lies behind the reading room.
//!
//! `+z` looks north, across Mount Vernon Place, and `+x` west. The library's porch stands at the
//! middle of the front, where the two halves meet.
mod front;
mod stacks;
#[cfg(test)]
mod tests;

use super::*;
use crate::interiors::{deco_box, solid_box, wall};
use crate::ornament::Panel;
use crate::parts::{block, lathe_sides};
use front::Bay;

const STONE: Colour = [214, 208, 194];
const SHADE: Colour = [190, 183, 168];
const PATINA: Colour = [124, 164, 152];
const OAK: Colour = [96, 60, 38];
const PLASTER: Colour = [222, 214, 196];
const FRAME: Colour = [84, 78, 70];
const GLOBE: Colour = [255, 240, 206];
/// The main floor, up the steps from the pavement.
const FLOOR: f32 = 1.1;
const EAVES: f32 = 17.;
/// Half the front, the wall between the halves, and the front and back walls.
const HALF: f32 = 27.5;
const PARTY: f32 = 3.5;
const FRONT: f32 = 23.3;
const BACK: f32 = -23.5;
const WALL: f32 = 0.6;
/// The stack wing's west wall, over a light well, and the wall between it and the front rooms.
const WELL: f32 = -2.9;
const SCREEN: f32 = 11.4;
/// The stack room's middle.
const STACKS: Vec2 = Vec2::new(-15.2, -3.);
/// The ceiling of the front rooms, half the porch's doorway and its head.
const CEILING: f32 = 7.6;
const DOOR: [f32; 2] = [1.3, 4.4];
/// The way from the entrance hall to the reading room (along `z`, and its head).
const WAY: [f32; 3] = [15.6, 19.6, 5.];
/// The ways from the reading room to the stack room, from its middle: half a way and its head.
const ARCHES: [f32; 3] = [-3.4, 0., 3.4];
const ARCH: [f32; 2] = [1.2, 4.3];
/// The stack roof's curb, about [`STACKS`], and its height.
const CURB: Vec2 = Vec2::new(4.3, 12.2);
const CURB_Y: f32 = 21.4;

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

fn v2(x: f32, y: f32) -> Vec2 {
    Vec2::new(x, y)
}

pub(super) fn institute(s: &mut Site) -> Option<()> {
    let library = match s.phase? {
        "hall" => false,
        "library" => true,
        _ => return None,
    };
    hall(s);
    if library {
        library_outside(s);
        if s.near() {
            entrance_hall(&mut s.m);
            reading_room(&mut s.m);
            lamps(&mut s.m);
            let room = stacks::room(s.0.lod);
            s.m.extend_placed(room, STACKS, 0.);
        }
    }
    Some(())
}

/// The first building, now the conservatory's: lecture and concert halls behind marble fronts.
fn hall(s: &mut Site) {
    let (mid, deep) = ((FRONT + BACK) / 2., FRONT - BACK);
    let (x, wide) = ((PARTY + HALF) / 2., HALF - PARTY);
    s.block(TOWN_BRICK, [x, mid, wide - 0.1, deep - 0.1], 0., EAVES);
    s.block(STONE, [x, FRONT - WALL / 2., wide, WALL], 0., EAVES);
    s.block(STONE, [HALF - WALL / 2., mid, WALL, deep], 0., EAVES);
    s.taper(PATINA, [x, mid, wide, deep], EAVES, EAVES + 1.5, [15., 38.]);
    s.set_down([0., FRONT], 0., |s| {
        let bays = [(7.5, Bay::Plain), (15.5, Bay::Door), (23.5, Bay::Plain)];
        front::draw(s, [PARTY, HALF], &bays);
    });
    s.set_down([HALF, mid], -PI / 2., |s| {
        let plain = [-15.7, 15.7].map(|x| (x, Bay::Plain));
        let tall = [-9.2, -4.6, 4.6, 9.2].map(|x| (x, Bay::Tall));
        let bays = [&plain[..], &tall[..], &[(0., Bay::Triple)]].concat();
        front::draw(s, [-deep / 2., deep / 2.], &bays);
    });
}

fn library_outside(s: &mut Site) {
    s.set_down([0., FRONT], 0., |s| {
        let bays = [
            (0., Bay::Porch),
            (-7.5, Bay::Plain),
            (-15.5, Bay::Triple),
            (-23.5, Bay::Plain),
        ];
        front::draw(s, [-HALF, PARTY], &bays);
        front::porch(s);
    });
    let mid = (FRONT + BACK) / 2.;
    let wing = [(WELL - HALF) / 2., mid, WELL + HALF, FRONT - BACK];
    // The low rooms that join the halves behind the light well.
    s.block(TOWN_BRICK, [0.3, -19.4, 6.4, 8.2], 0., 13.);
    s.roofing([0.3, -19.4, 6.4, 8.2], 13.);
    if s.near() {
        walls(&mut s.m);
        side_windows(s);
        roof(&mut s.m);
        s.taper(PATINA, [0.3, 17.3, 6.4, 12.], EAVES, 18.8, [1., 5.]);
    } else {
        s.block(STONE, wing, 0., EAVES);
        s.block(STONE, [0.3, 17.35, 6.4, 11.9], 0., EAVES);
        s.taper(PATINA, wing, EAVES, CURB_Y, [2. * CURB.x, 2. * CURB.y]);
    }
    let light = [STACKS.x, STACKS.y, 2. * CURB.x, 2. * CURB.y];
    s.block(SHADE, light, CURB_Y - 0.3, CURB_Y + 0.3);
    s.skin(GLASS, |s, c| {
        s.taper(c, light, CURB_Y + 0.3, CURB_Y + 2., [0.6, 18.])
    });
}

/// The library's hollow shell, and the solid storey over its front rooms.
fn walls(m: &mut Model) {
    let tall = [0., EAVES];
    // The inner walls stop short of the outer ones' faces.
    const IN: f32 = HALF - 0.1;
    let e = [-HALF, WELL];
    solid_box(
        m,
        SHADE,
        v(-IN, 0., BACK + 0.1),
        v(WELL - 0.1, FLOOR, SCREEN),
    );
    solid_box(m, SHADE, v(-IN, 0., SCREEN), v(PARTY, FLOOR, FRONT - 0.1));
    let door = [[-DOOR[0], DOOR[0], DOOR[1]]];
    let n = [FRONT - WALL, FRONT];
    wall(m, STONE, true, [-HALF, PARTY], n, [FLOOR, EAVES], &door);
    for x in [-HALF, WELL - WALL] {
        let across = [x, x + WALL];
        wall(m, TOWN_BRICK, false, [BACK, SCREEN], across, tall, &[]);
    }
    let x = [-HALF, -HALF + WALL];
    wall(m, TOWN_BRICK, false, [SCREEN, FRONT - WALL], x, tall, &[]);
    let inside = Panel::wall(v(-HALF + WALL, 0., 17.35), Vec3::X);
    inside.fill(m, PLASTER, 0.01, v2(-5.35, FLOOR), v2(5.35, CEILING));
    let x = [PARTY - WALL, PARTY];
    wall(m, PLASTER, false, [SCREEN, FRONT], x, tall, &[]);
    wall(m, TOWN_BRICK, true, e, [BACK, BACK + WALL], tall, &[]);
    // Behind the stack room's south end.
    let south = STACKS.y - stacks::END;
    wall(
        m,
        PLASTER,
        true,
        [-IN, WELL - 0.1],
        [south - WALL, south],
        tall,
        &[],
    );
    let ways = ARCHES.map(|x| [STACKS.x + x - ARCH[0], STACKS.x + x + ARCH[0], ARCH[1]]);
    let across = [SCREEN, SCREEN + WALL];
    let y = [FLOOR, EAVES];
    wall(m, PLASTER, true, [-IN, PARTY], across, y, &ways);
    let across = [WELL - WALL, WELL];
    let z = [SCREEN + WALL, FRONT - WALL];
    wall(m, PLASTER, false, z, across, [FLOOR, CEILING], &[WAY]);
    let lid = [
        v(-IN, CEILING, SCREEN),
        v(PARTY, CEILING + 0.4, FRONT - 0.1),
    ];
    solid_box(m, PLASTER, lid[0], lid[1]);
}

/// Sash windows in the brick sides, which no visitor sees from the square.
fn side_windows(s: &mut Site) {
    for (at, yaw, half) in [
        ([-HALF, 0.], PI / 2., 19.),
        ([WELL, -3.], -PI / 2., 10.),
        ([STACKS.x, BACK], PI, 9.),
    ] {
        s.set_down(at, yaw, |s| {
            let p = Panel::wall(Vec3::ZERO, Vec3::Z);
            let n = s.steps((half / 2.4) as usize, (half / 4.) as usize, 0);
            for i in 0..=n {
                let x = half * (2. * i as f32 / n as f32 - 1.);
                for y in [2.6, 7.2, 11.8] {
                    p.fill(&mut s.m, SHADE, 0.03, v2(x - 0.8, y - 0.2), v2(x + 0.8, y));
                    p.fill(&mut s.m, DARK, 0.03, v2(x - 0.6, y), v2(x + 0.6, y + 2.6));
                }
            }
        });
    }
}

/// Copper slopes from the eaves up to the skylight's curb, with nothing under them.
fn roof(m: &mut Model) {
    let (lo, hi) = (v2(-HALF, BACK), v2(WELL, FRONT));
    let corner = |sx: f32, sz: f32, t: f32| {
        let eave = v2(
            if sx < 0. { lo.x } else { hi.x },
            if sz < 0. { lo.y } else { hi.y },
        );
        let p = eave.lerp(STACKS + CURB * v2(sx, sz), t);
        v(p.x, EAVES + (CURB_Y - EAVES) * t, p.y)
    };
    let sides = [
        [(-1., -1.), (-1., 1.)],
        [(1., -1.), (1., 1.)],
        [(-1., -1.), (1., -1.)],
        [(-1., 1.), (1., 1.)],
    ];
    for [a, b] in sides {
        let at = |(x, z): (f32, f32), t: f32| corner(x, z, t);
        let slope = [at(a, 0.), at(b, 0.), at(b, 1.), at(a, 1.)];
        face(m.part(PATINA), &slope, Vec3::Y);
        for k in 0..6 {
            let [t0, t1] = [k, k + 1].map(|k| k as f32 / 6.);
            let ends = [at(a, t0), at(b, t0), at(a, t1), at(b, t1)];
            let low = ends.into_iter().reduce(Vec3::min).unwrap_or_default();
            let high = ends.into_iter().reduce(Vec3::max).unwrap_or_default();
            m.collide((low + high) / 2., high - low);
        }
    }
}

/// White marble laid with black squares over `lo` to `hi`.
fn chequers(m: &mut Model, [lo, hi]: [Vec2; 2], cell: f32) {
    let mid = (lo + hi) / 2.;
    let p = Panel::floor(v(mid.x, FLOOR, mid.y), Vec3::Z);
    let half = (hi - lo) / 2.;
    p.fill(m, MARBLE, 0.02, -half, half);
    let n = (half * 2. / cell).floor();
    for i in 0..n.x as usize {
        for j in 0..n.y as usize {
            if (i + j) % 2 == 0 {
                let c = (v2(i as f32, j as f32) + 0.5 - n / 2.) * cell;
                let r = v2(cell, cell) * 0.5;
                p.fill(m, stacks::BLACK, 0.035, c - r, c + r);
            }
        }
    }
}

/// Behind the porch: a marble floor, and George Peabody in marble at the far end.
fn entrance_hall(m: &mut Model) {
    let half = -WELL;
    let z = [SCREEN + WALL, FRONT - WALL];
    chequers(m, [v2(-half, z[0]), v2(half, z[1])], 0.8);
    for s in [-1.0f32, 1.] {
        for y in [[FLOOR, FLOOR + 0.3], [CEILING - 0.5, CEILING]] {
            let x = [s * half, s * (half - 0.12)];
            let (a, b) = (x[0].min(x[1]), x[0].max(x[1]));
            for ends in [[z[0], WAY[0] - 0.1], [WAY[1] + 0.1, z[1]]] {
                deco_box(m, OAK, v(a, y[0], ends[0]), v(b, y[1], ends[1]));
            }
        }
    }
    let c = v2(0., z[0] + 0.9);
    let foot = FLOOR + 1.5;
    let plinth = [
        v(c.x - 0.4, FLOOR, c.y - 0.4),
        v(c.x + 0.4, foot, c.y + 0.4),
    ];
    solid_box(m, stacks::BLACK, plinth[0], plinth[1]);
    let bust = [
        (0.2, 0.),
        (0.14, 0.12),
        (0.36, 0.3),
        (0.36, 0.42),
        (0.12, 0.58),
        (0.11, 0.66),
        (0.19, 0.8),
        (0.19, 0.95),
        (0., 1.1),
    ];
    let bust = bust.map(|(r, y)| (r, foot + y));
    lathe_sides(m.round_part(MARBLE), c, &bust, 12, 0.);
    m.collide(v(c.x, foot + 0.5, c.y), v(0.7, 1.1, 0.7));
}

/// The old reading room, where the library now shows its treasures.
fn reading_room(m: &mut Model) {
    let x = [-HALF + WALL, WELL - WALL];
    let z = [SCREEN + WALL, FRONT - WALL];
    chequers(m, [v2(x[0], z[0]), v2(x[1], z[1])], 1.2);
    let mid = (z[0] + z[1]) / 2.;
    // Bookcases against the east wall and between the ways to the stacks.
    let east = Panel::wall(v(x[0], 0., mid), Vec3::X);
    stacks::books(m, &east, 9., [FLOOR, FLOOR + 3.4], 7);
    let south = Panel::wall(v(STACKS.x, 0., z[0]), Vec3::Z);
    for (k, u) in [-8.6, 8.4].into_iter().enumerate() {
        stacks::books(
            m,
            &south.placed(v2(u, 0.), 1.),
            6.,
            [FLOOR, FLOOR + 3.4],
            11 + k as u32,
        );
    }
    // Light from the square, through the windows of the front.
    let north = Panel::wall(v(0., 0., z[1]), Vec3::NEG_Z);
    for x in [7.5, 13.6, 15.5, 17.4, 23.5] {
        front::arched(m, &north, [x, 2.6, 0.75, 5.4], [PLASTER, stacks::DAY]);
    }
    let top = Panel::ceiling(v((x[0] + x[1]) / 2., CEILING, mid), Vec3::Z);
    for i in 0..6 {
        for j in 0..3 {
            let c = v2(3.8 * (i as f32 - 2.5), 3.4 * (j as f32 - 1.));
            top.fill(m, stacks::GILT, 0.02, c - v2(1.6, 1.4), c + v2(1.6, 1.4));
            top.fill(m, stacks::CREAM, 0.03, c - v2(1.5, 1.3), c + v2(1.5, 1.3));
        }
    }
    for x in [-23., -7.6] {
        let (lo, hi) = (
            v(x - 1.4, FLOOR, mid - 0.5),
            v(x + 1.4, FLOOR + 0.9, mid + 0.5),
        );
        solid_box(m, OAK, lo, hi);
        let lid = v(0.1, 0., 0.1);
        let (lo, hi) = (lo.with_y(FLOOR + 0.9) + lid, hi.with_y(FLOOR + 1.15) - lid);
        block(m.glass_part(GLAZING), lo, hi);
    }
}

/// The front doors, and the lamps of the two rooms behind them.
fn lamps(m: &mut Model) {
    let door = [[-DOOR[0], DOOR[0], DOOR[1]]];
    m.hang_doors(OAK, true, &door, [FRONT - WALL / 2., -1.], FLOOR);
    let y = [FLOOR - 0.1, CEILING + 0.1];
    let z = [SCREEN + 0.1, FRONT - WALL + 0.1];
    let hall = [v(WELL - 0.3, y[0], z[0]), v(PARTY - 0.5, y[1], z[1])];
    let room = [v(-HALF + 0.5, y[0], z[0]), v(WELL - 0.3, y[1], z[1])];
    let mid = (z[0] + z[1]) / 2.;
    for (x, room) in [(0., hall), (-8.4, room), (-15.2, room), (-22., room)] {
        let at = v(x, 6., mid);
        m.light(at, 6., room);
        deco_box(
            m,
            stacks::GILT,
            v(x - 0.03, 6.2, mid - 0.03),
            v(x + 0.03, CEILING, mid + 0.03),
        );
        let globe = [(0.05, 5.7), (0.3, 5.9), (0.3, 6.1), (0.05, 6.3)];
        lathe_sides(m.glass_part(GLOBE), v2(x, mid), &globe, 10, 0.);
    }
}
