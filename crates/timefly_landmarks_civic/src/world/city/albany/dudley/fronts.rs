//! The outside: quoins, round-headed windows, the porch up its steps, the round tower whose top
//! turns, and the firs on the lawn.
use super::*;
use crate::world::facade::column;

const GRAVEL: Colour = [188, 176, 150];
const FIR: Colour = [58, 84, 58];
const TRUNK: Colour = [92, 72, 56];
/// The tower: its radius, its foot and the foot of the part that turns, and its top.
const TOWER: f32 = 3.9;
const TOWER_FOOT: f32 = 9.3;
const TURNING: f32 = 13.8;
pub(super) const TOP: f32 = 17.;

pub(super) fn draw(s: &mut Site) {
    tower(s);
    porch(s);
    windows(s);
    corners(s);
    grounds(s);
}

/// The round room for the great telescope, over the hall: the lower part is fixed, the upper
/// turns on iron balls, and a slit runs through its wall and roof.
fn tower(s: &mut Site) {
    let wide = 2. * (HALL + WALL) - 0.5;
    s.block(BUFF, [0., 0., wide, wide], PARAPET - 0.1, TOWER_FOOT - 0.25);
    s.block(
        BROWNSTONE,
        [0., 0., wide + 0.3, wide + 0.3],
        TOWER_FOOT - 0.25,
        TOWER_FOOT,
    );
    s.turn(BUFF, [0., 0.], &[(TOWER, TOWER_FOOT), (TOWER, TURNING)]);
    let ring = [
        (TOWER, TURNING - 0.5),
        (4.35, TURNING - 0.1),
        (4.35, TURNING + 0.15),
        (4.05, TURNING + 0.15),
        (4.05, TURNING + 0.95),
        (4.25, TURNING + 1.05),
        (4.25, TURNING + 1.2),
    ];
    s.turn(BROWNSTONE, [0., 0.], &ring);
    let cone = TURNING + 1.2;
    s.turn(
        TIN,
        [0., 0.],
        &[(4.1, cone), (0.35, 16.4), (0.2, TOP), (0., TOP)],
    );
    if !s.near() {
        return;
    }
    // The shutters over the slit, up one side and down the other.
    for way in [-1., 1.] {
        let (foot, eave, top) = (TURNING + 0.2, cone + 0.06, 16.46);
        let strip = [(4.1, foot), (4.3, eave), (0.35, top)];
        for w in strip.windows(2) {
            let [(r0, y0), (r1, y1)] = [w[0], w[1]];
            let quad = [
                v(-0.4, y0, way * r0),
                v(0.4, y0, way * r0),
                v(0.4, y1, way * r1),
                v(-0.4, y1, way * r1),
            ];
            face(s.m.part(SHUTTER), &quad, v(0., 0.5, way));
        }
    }
    let n = 8;
    for k in 0..n {
        let a = TAU * (k as f32 + 0.5) / n as f32;
        let wall = Wall::round(Vec2::ZERO, TOWER, a, s.lod);
        let o = Opening::new(0., 1.05, TOWER_FOOT + 0.7, TURNING - 0.8, Head::Round);
        sash(s, wall, o, false);
        let wall = Wall::round(Vec2::ZERO, TOWER - 0.05, a + PI / n as f32, s.lod);
        let y = [TOWER_FOOT, TURNING - 0.45];
        wall.rib(s.m.part(BROWNSTONE), [-0.3, 0.3], y, 0.2);
    }
    let n = s.steps(28, 0, 0);
    for k in 0..n {
        let p = radial(k, n) * 4.2;
        let (lo, hi) = (point(p, TURNING + 0.15), point(p, TURNING + 0.75));
        let r = v(0.07, 0., 0.07);
        deco_box(&mut s.m, BROWNSTONE, lo - r, hi + r);
    }
}

/// A round arcade on four slender columns, a pediment over it, and broad steps.
fn porch(s: &mut Site) {
    let foot = HALL + WALL;
    let (z, deep) = ((foot + PORCH) / 2., PORCH - foot);
    s.block(FREESTONE, [0., z, 2. * PORCH_HALF, deep], 0., FLOOR);
    s.block(
        PLASTER,
        [0., z, 2. * PORCH_HALF - 0.1, deep],
        6.9,
        EAVES - 0.45,
    );
    let lid = [0., z + 0.15, 2. * PORCH_HALF + 0.6, deep + 0.3];
    s.block(BROWNSTONE, lid, EAVES - 0.45, EAVES + 0.02);
    let (wide, rise) = (2. * PORCH_HALF + 0.6, 1.7);
    let back = Wall::new([0., foot - 0.1], [0., 1.], s.lod);
    let proud = deep + 0.35;
    back.gable(s.m.part(BROWNSTONE), [0., wide], [EAVES, rise], proud);
    if s.near() {
        let shrink = [EAVES + 0.2, rise - 0.5];
        back.gable(s.m.part(BUFF), [0., wide - 1.8], shrink, proud + 0.03);
    }
    for k in 0..4 {
        let half = 0.5 * wide * (1. - k as f32 / 4.);
        let y = EAVES + rise * (k as f32 + 0.5) / 4.;
        s.m.collide(v(0., y, z), v(2. * half, rise / 4., deep + 0.4));
    }
    // Eight steps down between two blocks.
    const RISERS: usize = 7;
    const TREAD: f32 = 0.36;
    for i in 0..RISERS {
        let at = PORCH + TREAD * (RISERS as f32 - i as f32 - 0.5);
        let top = (FLOOR * (i + 1) as f32 / (RISERS + 1) as f32).max(0.56 + 0.02 * i as f32);
        s.block(FREESTONE, [0., at, 5., TREAD], 0., top);
    }
    for side in [-1., 1.] {
        s.block(
            FREESTONE,
            [side * 3., PORCH + 0.9, 1., 1.8],
            0.,
            FLOOR + 0.1,
        );
    }
    let columns = [-3.45_f32, -1.15, 1.15, 3.45].map(|x| v2(x, PORCH - 0.4));
    let lod = s.lod;
    for c in columns {
        let r = v2(0.24, 0.24);
        column(s.m.part(BUFF), c, 0.24, [FLOOR, 5.4], lod);
        s.m.collide(point(c, 3.75), v(2. * r.x, 3.3, 2. * r.y));
    }
    if !s.near() {
        return;
    }
    let front = Wall::new([0., PORCH - 0.15], [0., 1.], s.lod);
    let arch = |u: f32, w: f32| Opening::new(u, w, FLOOR, 5.4 + w / 2., Head::Round);
    for u in [-2.3, 0., 2.3] {
        front.arch(s.m.part(BUFF), arch(u, 1.8), [2.3, 6.95], [-0.5, 0.]);
    }
    for side in [-1., 1.] {
        let wall = Wall::new([side * 3.7, z - 0.05], [side, 0.], s.lod);
        wall.arch(
            s.m.part(BUFF),
            arch(0., 1.9),
            [deep - 0.1, 6.95],
            [-0.5, 0.],
        );
        // The door's stone frame.
        let (a, b) = (side * DOOR[0], side * (DOOR[0] + 0.3));
        let (lo, hi) = (v(a.min(b), FLOOR, foot), v(a.max(b), DOOR[1], foot + 0.12));
        deco_box(&mut s.m, BROWNSTONE, lo, hi);
    }
    let (lo, hi) = (v(-1.35, DOOR[1], foot), v(1.35, DOOR[1] + 0.35, foot + 0.2));
    deco_box(&mut s.m, BROWNSTONE, lo, hi);
}

/// A sash window: from outside, dark glass in a stone frame; from `inside`, daylight in a wooden
/// one.
pub(super) fn sash(s: &mut Site, wall: Wall, o: Opening, inside: bool) {
    let (frame, bar) = if inside {
        (OAK, OAK)
    } else {
        (BROWNSTONE, PLASTER)
    };
    if inside {
        wall.pane(s.m.part(rooms::DAY), o, 0.03);
    } else {
        wall.pane(s.m.glass_part(GLAZING), o, 0.05);
    }
    if !s.full() {
        return;
    }
    wall.frame(s.m.part(frame), o, 0.2, 0.12);
    let b = s.m.part(frame);
    let sill = [o.u - o.w / 2. - 0.28, o.u + o.w / 2. + 0.28];
    wall.rib(b, sill, [o.lo - 0.2, o.lo], 0.2);
    let b = s.m.part(bar);
    let half = o.w / 2.;
    let spring = o.hi - half;
    wall.bar(
        b,
        [o.u - 0.03, o.u + 0.03],
        [o.lo, o.hi - 0.03],
        [0.05, 0.08],
    );
    for y in [(o.lo + spring) / 2., spring] {
        wall.bar(
            b,
            [o.u - half, o.u + half],
            [y - 0.03, y + 0.03],
            [0.05, 0.08],
        );
    }
}

/// Where the main storey's windows are, each wall seen from outside, and how thick it is.
pub(super) fn lights(lod: Lod) -> Vec<(Wall, f32, Opening)> {
    let tall = |u: f32| Opening::new(u, 1.1, FLOOR + 0.95, 6.3, Head::Round);
    let mut out = Vec::new();
    for side in [-1.0f32, 1.] {
        let end = Wall::new([side * (WING_END + WALL), 0.], [side, 0.], lod);
        out.extend([-1.75, 1.75].map(|u| (end, WALL, tall(u))));
        let porch = Wall::new([side * 2.6, HALL + WALL], [0., 1.], lod);
        out.push((porch, WALL, tall(0.)));
        for z in [-6., -9.6, -12.8, -16.9, -20.3] {
            let flank = Wall::new([side * (NORTH + WALL), z], [side, 0.], lod);
            out.push((flank, WALL, tall(0.)));
        }
        let middle = side * (NORTH + BETWEEN) / 2.;
        let back = Wall::new([middle, NORTH_END - WALL], [0., -1.], lod);
        out.push((back, WALL, tall(0.)));
    }
    out
}

fn windows(s: &mut Site) {
    if !s.near() {
        return;
    }
    for (wall, _, o) in lights(s.lod) {
        sash(s, wall, o, false);
    }
    for side in [-1., 1.] {
        for way in [-1., 1.] {
            // The slit's shutters up the middle of a bay.
            let r = way * (WING + BAY + THIN);
            let wall = Wall::new([side * WING_X, r], [0., way], s.lod);
            let slit = Opening::new(0., 0.7, FLOOR + 0.3, BAY_TOP - 0.1, Head::Flat);
            wall.pane(s.m.part(SHUTTER), slit, 0.04);
            if s.full() {
                wall.frame(s.m.part(BROWNSTONE), slit, 0.18, 0.1);
            }
        }
    }
}

/// Blocks of brownstone, long and short by turns, up the corners.
fn corners(s: &mut Site) {
    let n = s.steps(9, 1, 0);
    let (hall, wing) = (HALL + WALL, [WING_END + WALL, WING + WALL]);
    let step = (EAVES - 0.4 - FLOOR) / n.max(1) as f32;
    for x in [-1.0f32, 1.] {
        for z in [-1.0f32, 1.] {
            let mut ends = vec![v2(x * wing[0], z * wing[1])];
            ends.push(if z < 0. {
                v2(x * (NORTH + WALL), NORTH_END - WALL)
            } else {
                v2(x * hall, hall)
            });
            for at in ends {
                for k in 0..n {
                    let [a, b] = if k % 2 == 0 { [0.62, 0.4] } else { [0.4, 0.62] };
                    let y = FLOOR + step * k as f32;
                    let inner = at - v2(x * a, z * b);
                    let outer = at + v2(x, z) * 0.07;
                    let (lo, hi) = (inner.min(outer), inner.max(outer));
                    let top = y + step - s.steps(5, 0, 0) as f32 * 0.01;
                    deco_box(&mut s.m, BROWNSTONE, point(lo, y), point(hi, top));
                }
            }
        }
    }
}

/// A gravel walk from the steps, and firs about the lawn.
fn grounds(s: &mut Site) {
    let steps = PORCH + 2.6;
    s.block(
        GRAVEL,
        [0., (steps + 15.5) / 2., 4.4, 15.5 - steps],
        0.,
        0.57,
    );
    for (x, z, h) in [
        (-14.5, 9., 8.),
        (13.5, 11.5, 6.5),
        (-10.5, -12., 9.),
        (11., -15.5, 7.5),
        (15., -8., 5.5),
        (-14.5, -21., 7.),
        (-7.5, 13., 4.5),
    ] {
        s.block(TRUNK, [x, z, 0.3, 0.3], 0., 0.2 * h);
        for (r, lo, hi) in [(0.26, 0.12, 0.55), (0.2, 0.36, 0.78), (0.13, 0.6, 1.)] {
            s.roundel(FIR, [x, z], &[(r * h, lo * h), (0., hi * h)]);
        }
    }
}
