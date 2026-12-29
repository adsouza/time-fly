//! The rooms: the hall about the stone pier that rises into the tower, with its electric clock;
//! the meridian circle and the transit in the arms; the library; and the computing rooms, with
//! the difference engine in the western one. What each room held besides the instruments is not
//! recorded: the shelves, desks and lamps are guesses.
use super::fronts::{lights, sash};
use super::*;
use crate::difference_engine::{Engine, Make};
use crate::ornament::Facets;
use crate::parts::{block, lathe_sides};

/// Daylight through a pane.
pub(super) const DAY: Colour = [214, 226, 234];
const MARBLE: Colour = [226, 222, 211];
const SLATE: Colour = [78, 82, 88];
const BOARDS: Colour = [150, 112, 74];
const LIMESTONE: Colour = [176, 172, 160];
const BRASS: Colour = [201, 160, 84];
const PAPER: Colour = [238, 232, 214];
const RUG: Colour = [128, 48, 42];
const GLOBE: Colour = [255, 240, 206];
const BINDINGS: [Colour; 4] = [[104, 44, 34], [72, 58, 40], [52, 66, 52], [140, 104, 60]];
/// Half the pier, ten feet square.
const PIER: f32 = 1.52;
/// The middles of the computing rooms, west and east, and the engine's place in the western one.
const ROOM_X: f32 = (NORTH + BETWEEN) / 2.;
const ENGINE_Z: f32 = -19.8;
const TABLE: f32 = 0.74;

/// The engine, on its table in the western computing room, its figures toward the door.
pub(super) const ENGINE: Engine = Engine {
    at: Vec3::new(-ROOM_X, FLOOR + TABLE, ENGINE_Z),
    yaw: 0.,
};

pub(super) fn draw(s: &mut Site) {
    floors(&mut s.m);
    hall(s);
    let full = s.full();
    let m = &mut s.m;
    ENGINE.stand(m, Make::Stockholm, full);
    table(m, [-ROOM_X, ENGINE_Z], [1., 0.42]);
    desk(m, [-3.62, -17.1], PI / 2.);
    for z in [-16.9, -20.3] {
        desk(m, [3.62, z], -PI / 2.);
    }
    desk(m, [1.0, -18.6], PI / 2.);
    library(m, full);
    stairs(m);
    for side in [-1., 1.] {
        instruments(m, side, full);
    }
    lamps(m);
    for (wall, thick, o) in lights(s.lod) {
        let within = Wall {
            at: wall.at - wall.out * thick,
            out: -wall.out,
            ..wall
        };
        sash(s, within, Opening { u: -o.u, ..o }, true);
    }
}

fn floors(m: &mut Model) {
    let slab = |m: &mut Model, c: Colour, lo: Vec2, hi: Vec2| {
        block(m.part(c), point(lo, FLOOR - 0.1), point(hi, FLOOR));
        m.collide(point((lo + hi) / 2., FLOOR - 0.1), point(hi - lo, 0.2));
    };
    slab(m, MARBLE, v2(-HALL, -HALL), v2(HALL, HALL + WALL));
    slab(m, BOARDS, v2(-NORTH, NORTH_END), v2(NORTH, -HALL));
    for side in [-1.0f32, 1.] {
        let (a, b) = (side * HALL, side * WING_END);
        slab(m, BOARDS, v2(a.min(b), -WING), v2(a.max(b), WING));
        for way in [-1.0f32, 1.] {
            let z = [way * WING, way * (WING + BAY)];
            let x = side * WING_X;
            let (lo, hi) = (z[0].min(z[1]), z[0].max(z[1]));
            slab(m, BOARDS, v2(x - BAY, lo), v2(x + BAY, hi));
        }
    }
    // Slate squares over the hall's marble.
    let p = Panel::floor(v(0., FLOOR, 0.), Vec3::Z);
    let cell = 2. * HALL / 10.;
    for i in 0..10 {
        for j in 0..10 {
            if (i + j) % 2 == 0 {
                let lo = v2(i as f32, j as f32) * cell - HALL;
                p.fill(m, SLATE, 0.012, lo, lo + cell);
            }
        }
    }
}

/// The pier for the great telescope, the clock on its face, and Charles Dudley's bust in a niche
/// opposite the door.
fn hall(s: &mut Site) {
    let m = &mut s.m;
    let (lo, hi) = (v(-PIER, FLOOR, -PIER), v(PIER, CEILING, PIER));
    solid_box(m, LIMESTONE, lo, hi);
    for y in [FLOOR, CEILING - 0.35] {
        let g = v(0.1, 0., 0.1);
        deco_box(m, FREESTONE, lo.with_y(y) - g, hi.with_y(y + 0.35) + g);
    }
    clock_case(s, PIER);
    let back = Wall::new([0., -HALL], [0., 1.], s.lod);
    let m = &mut s.m;
    let niche = Opening::new(0., 1.6, FLOOR + 1., FLOOR + 3.8, Head::Round);
    back.pane(m.part(FREESTONE), niche, 0.02);
    back.frame(m.part(MARBLE), niche, 0.18, 0.14);
    let foot = FLOOR + 1.2;
    let plinth = [v(-0.34, FLOOR, -4.2), v(0.34, foot, -3.52)];
    solid_box(m, LIMESTONE, plinth[0], plinth[1]);
    let bust = [
        (0.2, 0.),
        (0.13, 0.12),
        (0.35, 0.3),
        (0.35, 0.42),
        (0.12, 0.58),
        (0.11, 0.66),
        (0.18, 0.8),
        (0.18, 0.94),
        (0., 1.08),
    ];
    let bust = bust.map(|(r, y)| (r, foot + y));
    lathe_sides(m.round_part(MARBLE), v2(0., -3.86), &bust, 12, 0.);
    m.collide(v(0., foot + 0.5, -3.86), v(0.7, 1., 0.6));
}

/// The electric clock, Erastus Corning's gift, in a tall case on the pier's south face.
fn clock_case(s: &mut Site, z: f32) {
    let front = Wall::new([0., z + 0.3], [0., 1.], s.lod);
    let m = &mut s.m;
    solid_box(m, OAK, v(-0.55, FLOOR, z), v(0.55, FLOOR + 3.3, z + 0.3));
    deco_box(
        m,
        OAK,
        v(-0.68, FLOOR + 3.3, z),
        v(0.68, FLOOR + 3.5, z + 0.42),
    );
    let door = Opening::new(0., 0.6, FLOOR + 0.5, FLOOR + 2.2, Head::Flat);
    front.pane(m.part(SHUTTER), door, 0.01);
    front.rib(
        m.part(BRASS),
        [-0.02, 0.02],
        [FLOOR + 1., FLOOR + 2.1],
        0.04,
    );
    let bob = v(0., FLOOR + 0.95, z + 0.36);
    m.part(BRASS)
        .cuboid(bob, v(0.24, 0.24, 0.04), Quat::from_rotation_z(PI / 4.));
    clock(s, 0., z + 0.32, FLOOR + 2.75, 0.4);
}

/// A table with four legs, `half` its size, with its top [`TABLE`] over the floor.
fn table(m: &mut Model, [x, z]: [f32; 2], half: [f32; 2]) {
    let top = FLOOR + TABLE;
    let h = v(half[0], 0., half[1]);
    let c = v(x, 0., z);
    let (lo, hi) = (c.with_y(top - 0.06) - h, c.with_y(top) + h);
    deco_box(m, OAK, lo, hi);
    for sx in [-1., 1.] {
        for sz in [-1., 1.] {
            let leg = c + v(sx * (half[0] - 0.08), 0., sz * (half[1] - 0.08));
            let r = v(0.05, 0., 0.05);
            deco_box(m, OAK, leg.with_y(FLOOR) - r, leg.with_y(top - 0.06) + r);
        }
    }
    m.collide(c.with_y(FLOOR + TABLE / 2.), v(2. * h.x, TABLE, 2. * h.z));
}

/// A computer's desk with a sloping top, papers and a stool, its back to the wall behind it:
/// unturned, it looks along `+z`.
fn desk(m: &mut Model, at: [f32; 2], yaw: f32) {
    let mut own = Model::default();
    let b = own.part(OAK);
    let ends = [
        (-0.6, FLOOR),
        (-0.6, FLOOR + 1.0),
        (0.6, FLOOR + 1.0),
        (0.6, FLOOR),
    ];
    for x in [ends[0].0, ends[2].0 - 0.06] {
        block(b, v(x, FLOOR, -0.35), v(x + 0.06, FLOOR + 0.8, 0.3));
    }
    block(b, v(-0.6, FLOOR + 0.55, -0.35), v(0.6, FLOOR + 0.8, 0.3));
    let slope = Quat::from_rotation_x(0.2);
    b.cuboid(v(0., FLOOR + 0.88, 0.), v(1.24, 0.05, 0.72), slope);
    block(b, v(-0.2, FLOOR + 0.5, 0.62), v(0.2, FLOOR + 0.55, 1.));
    for (x, z) in [(-0.16, 0.66), (0.16, 0.66), (-0.16, 0.96), (0.16, 0.96)] {
        block(
            b,
            v(x - 0.02, FLOOR, z - 0.02),
            v(x + 0.02, FLOOR + 0.5, z + 0.02),
        );
    }
    let b = own.part(PAPER);
    b.cuboid(v(-0.18, FLOOR + 0.915, 0.03), v(0.32, 0.02, 0.42), slope);
    b.cuboid(v(0.22, FLOOR + 0.915, 0.0), v(0.3, 0.02, 0.4), slope);
    own.collide(v(0., FLOOR + 0.48, 0.), v(1.24, 0.96, 0.72));
    // The table's `yaw` runs from +x toward +z.
    m.extend_placed(own, at.into(), -yaw);
}

/// Shelves of books on `p`, `wide` metres across.
fn books(m: &mut Model, p: &Panel, wide: f32, seed: usize) {
    let mut f = Facets::default();
    let out = p.right.cross(p.up);
    let mut put = |c: Colour, lift: f32, [x0, x1]: [f32; 2], [y0, y1]: [f32; 2]| {
        let ring = [v2(x0, y0), v2(x1, y0), v2(x1, y1), v2(x0, y1)];
        let ring = ring.map(|q| p.point(q) + out * lift);
        f.push(c, ring.to_vec(), out);
    };
    let half = wide / 2.;
    let (rows, high) = (7, 0.42);
    put(
        OAK,
        0.03,
        [-half, half],
        [FLOOR, FLOOR + 0.1 + rows as f32 * high],
    );
    for j in 0..rows {
        let y = FLOOR + 0.1 + high * j as f32;
        let sets = (wide / 0.45).ceil() as usize;
        let step = (wide - 0.1) / sets as f32;
        for k in 0..sets {
            let dice = (seed * 131 + j * 17 + k * 5).wrapping_mul(2_654_435_761) >> 12;
            let x = 0.05 - half + step * k as f32;
            let tall = high * (0.62 + (dice % 7) as f32 * 0.03);
            put(
                BINDINGS[dice % 4],
                0.05,
                [x, x + step - 0.03],
                [y, y + tall],
            );
        }
    }
    f.draw(m);
}

/// Bookcases, a long table on a rug, and a celestial globe.
fn library(m: &mut Model, full: bool) {
    let mid = (STAIRS - THIN + LIBRARY) / 2.;
    if full {
        let south = Panel::wall(v(0., 0., STAIRS - THIN), Vec3::NEG_Z);
        books(m, &south.placed(v2(-1.4, 0.), 1.), 5., 1);
        let north = Panel::wall(v(0., 0., LIBRARY), Vec3::Z);
        books(m, &north, 2.7, 2);
        for side in [-1.0f32, 1.] {
            let p = Panel::wall(v(side * NORTH, 0., mid), -side * Vec3::X);
            books(m, &p, 1.6, 4 + side as usize);
        }
    }
    let rug = Panel::floor(v(0.8, FLOOR, mid), Vec3::Z);
    rug.fill(m, RUG, 0.015, v2(-2., -1.5), v2(2., 1.5));
    table(m, [0.8, mid], [1.3, 0.55]);
    let top = FLOOR + TABLE;
    let ball = |k: usize| {
        let a = PI * k as f32 / 6.;
        (0.2 * a.sin(), top + 0.36 - 0.2 * a.cos())
    };
    let ball: [(f32, f32); 7] = std::array::from_fn(ball);
    lathe_sides(m.round_part(SLATE), v2(0., mid), &ball, 12, 0.);
    let stand = [(0.14, top), (0.03, top + 0.05), (0.03, top + 0.17)];
    lathe_sides(m.part(BRASS), v2(0., mid), &stand, 8, 0.);
    for x in [0.9, 1.4] {
        deco_box(
            m,
            PAPER,
            v(x, top, mid - 0.2),
            v(x + 0.3, top + 0.04, mid + 0.2),
        );
    }
}

/// The stairs to the round room, up the east side of the stair hall.
fn stairs(m: &mut Model) {
    let z = [STAIRS + 0.1, STAIRS + 1.3];
    let n = 14;
    for k in 0..n {
        let x = 0.3 + 0.27 * k as f32;
        let top = FLOOR + (CEILING - FLOOR) * (k + 1) as f32 / n as f32;
        let foot = (top - 0.6).max(FLOOR);
        deco_box(m, OAK, v(x, foot, z[0]), v(x + 0.28, top, z[1]));
        m.collide(
            v(x + 0.14, (FLOOR + top) / 2., (z[0] + z[1]) / 2.),
            v(0.28, top - FLOOR, z[1] - z[0]),
        );
    }
}

/// An instrument room, west (`side` -1) or east: a telescope slung between two stone piers so
/// that it swings along the meridian, and a collimator on its own pier in each bay.
fn instruments(m: &mut Model, side: f32, full: bool) {
    let x = side * WING_X;
    let axis = FLOOR + 2.1;
    for e in [-1.0f32, 1.] {
        let at = x + e * 0.85;
        let (lo, hi) = (v(at - 0.3, FLOOR, -0.45), v(at + 0.3, axis + 0.15, 0.45));
        solid_box(m, LIMESTONE, lo, hi);
    }
    let swing = Quat::from_rotation_x(0.6);
    let b = m.part(BRASS);
    b.prism(v(x - 0.6, axis, 0.), v(x + 0.6, axis, 0.), 0.09);
    let end = swing * (Vec3::Z * 1.25);
    b.prism(v(x, axis, 0.) - end, v(x, axis, 0.) + end, 0.1);
    m.collide(v(x, axis, 0.), v(0.5, 1.6, 2.2));
    // The meridian circle's divided rings, east; the transit has a small one to set it by.
    let ring = if side > 0. { 0.5 } else { 0.2 };
    for e in [-0.4, 0.4] {
        let b = m.part(BRASS);
        let n = if full { 20 } else { 8 };
        for k in 0..n {
            let turn = Quat::from_rotation_x(TAU * k as f32 / n as f32);
            let c = v(x + e, axis, 0.) + turn * (Vec3::Y * ring);
            let long = TAU * ring / n as f32 * 1.1;
            b.cuboid(c, v(0.04, 0.06, long), turn);
            if k % (n / 4) == 0 {
                let c = v(x + e, axis, 0.) + turn * (Vec3::Y * ring / 2.);
                b.cuboid(c, v(0.03, ring, 0.04), turn);
            }
        }
    }
    for way in [-1.0f32, 1.] {
        let z = way * (WING + 0.9);
        let (lo, hi) = (
            v(x - 0.28, FLOOR, z - 0.35),
            v(x + 0.28, axis - 0.2, z + 0.35),
        );
        solid_box(m, LIMESTONE, lo, hi);
        let y = axis - 0.02;
        let b = m.part(BRASS);
        b.prism(v(x, y, z - 0.55), v(x, y, z + 0.55), 0.07);
        for d in [-0.25, 0.25] {
            block(
                b,
                v(x - 0.05, y - 0.2, z + d - 0.03),
                v(x + 0.05, y, z + d + 0.03),
            );
        }
    }
}

/// The front doors, and a lamp or two in every room.
fn lamps(m: &mut Model) {
    let door = [[-DOOR[0], DOOR[0], DOOR[1]]];
    m.hang_doors(OAK, true, &door, [HALL + WALL / 2., -1.], FLOOR);
    let room = |x: [f32; 2], z: [f32; 2]| {
        let g = 0.12;
        [
            v(x[0] - g, FLOOR - g, z[0] - g),
            v(x[1] + g, CEILING + g, z[1] + g),
        ]
    };
    let hall = room([-HALL, HALL], [-HALL, HALL]);
    let stair = room([-NORTH, NORTH], [STAIRS, -HALL - WALL]);
    let library = room([-NORTH, NORTH], [LIBRARY, STAIRS - THIN]);
    let rooms = [NORTH_END, LIBRARY - THIN];
    let [west, east] = [[-NORTH, -BETWEEN], [BETWEEN, NORTH]].map(|x| room(x, rooms));
    let wing = [HALL + WALL, WING_END];
    let deep = [-WING - BAY, WING + BAY];
    let transit = room([-wing[1], -wing[0]], deep);
    let circle = room(wing, deep);
    let mid = (STAIRS - THIN + LIBRARY) / 2.;
    for (x, z, room) in [
        (-2.9, 0., hall),
        (2.9, 0., hall),
        (0., 2.9, hall),
        (-2.2, (STAIRS - HALL - WALL) / 2., stair),
        (-2.2, mid, library),
        (2.2, mid, library),
        (-ROOM_X, ENGINE_Z + 2., west),
        (-ROOM_X, ENGINE_Z - 1.4, west),
        (ROOM_X, -18.6, east),
        (-WING_X, 1.9, transit),
        (-WING_X, -1.9, transit),
        (WING_X, 1.9, circle),
        (WING_X, -1.9, circle),
    ] {
        let y = CEILING - 1.3;
        m.light(v(x, y, z), 5., room);
        deco_box(
            m,
            BRASS,
            v(x - 0.015, y + 0.15, z - 0.015),
            v(x + 0.015, CEILING, z + 0.015),
        );
        let globe = [(0.04, -0.18), (0.16, -0.06), (0.16, 0.06), (0.04, 0.18)];
        let globe = globe.map(|(r, d)| (r, y + d));
        lathe_sides(m.glass_part(GLOBE), v2(x, z), &globe, 10, 0.);
    }
}
