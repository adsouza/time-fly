//! The outside: the Portland stone front with its giant columns over a rusticated ground floor,
//! the mansard roof, and the plain backs.
use super::*;

const PANE: Colour = [52, 60, 66];
const SPANDREL: Colour = [70, 74, 74];
const BANNER: Colour = [186, 36, 62];
const BLUE_GLASS: Colour = [40, 72, 158];
const LEAD: Colour = [132, 138, 136];
/// The head of the ground floor, and the foot and head of the giant columns.
const BASE: f32 = 7.;
const ORDER: [f32; 2] = [7.6, 17.9];
/// How far the mansard leans in, and where it stands from.
const LEAN: [f32; 2] = [0.4, 2.4];

pub(super) fn draw(s: &mut Site) {
    roof(s);
    if !s.near() {
        return;
    }
    centre(s);
    for z in pavilions() {
        pavilion(s, z);
    }
    flanks(s);
    steps(s);
}

/// The ground floor's stone between openings, in courses with a groove between each two.
fn rustic(s: &mut Site, wall: Wall, u: [f32; 2], y: [f32; 2]) {
    if u[1] - u[0] < 0.05 {
        return;
    }
    wall.rib(s.m.part(PORTLAND), u, y, 0.36);
    if !s.full() {
        return;
    }
    let n = ((y[1] - y[0]) / 0.7).round().max(1.);
    let high = (y[1] - y[0]) / n;
    for k in 0..n as usize {
        let foot = y[0] + high * k as f32;
        wall.rib(s.m.part(PORTLAND), u, [foot + 0.05, foot + high], 0.45);
    }
}

/// A tall window of dark glass with metal between its three storeys.
fn tall_window(s: &mut Site, wall: Wall, u: f32, w: f32) {
    let [lo, hi] = [ORDER[0] + 0.5, ORDER[1] - 0.7];
    wall.pane(s.m.part(PANE), Opening::new(u, w, lo, hi, Head::Flat), 0.05);
    let half = w / 2.;
    for foot in [FLOORS[2] - 1.1, FLOORS[2] + 0.1 + 3.2] {
        wall.rib(
            s.m.part(SPANDREL),
            [u - half, u + half],
            [foot, foot + 1.1],
            0.2,
        );
    }
    if s.full() {
        for x in [-0.25, 0.25] {
            let at = u + w * x;
            wall.rib(s.m.part(IRON), [at - 0.05, at + 0.05], [lo, hi], 0.14);
        }
        let frame = Opening::new(u, w, lo, hi, Head::Flat);
        wall.frame(s.m.part(PORTLAND), frame, 0.22, 0.24);
    }
}

/// The front between the pavilions: eleven bays of doors and windows below, and windows between
/// twelve giant columns above.
fn centre(s: &mut Site) {
    let wall = Wall::new([FACE, MID], [1., 0.], s.lod);
    for k in -5..=5 {
        let u = BAY * k as f32;
        let (left, right) = (u - DOOR_HALF, u + DOOR_HALF);
        rustic(s, wall, [u - BAY / 2., left], [0., BASE]);
        rustic(s, wall, [right, u + BAY / 2.], [0., BASE]);
        rustic(s, wall, [left, right], [DOOR_TOP, BASE]);
        if i32::abs(k) > 1 {
            rustic(s, wall, [left, right], [0., 1.4]);
            let o = Opening::new(u, 2. * DOOR_HALF, 1.4, DOOR_TOP, Head::Flat);
            wall.pane(s.m.part(PANE), o, 0.05);
        }
        tall_window(s, wall, u, 2.7);
    }
    let along = [-BETWEEN, BETWEEN];
    let b = s.m.part(PORTLAND);
    wall.rib(b, along, [BASE, ORDER[0]], 0.9);
    wall.rib(b, along, [ORDER[1], CORNICE - 0.7], 1.15);
    wall.rib(b, along, [CORNICE - 0.7, CORNICE], 1.75);
    wall.rib(b, along, [PARAPET - 0.2, PARAPET + 0.02], 0.5);
    s.m.collide(v(FACE + 0.6, 19.05, MID), v(1.2, 2.3, 2. * BETWEEN));
    for z in [-1.0f32, 1.] {
        // The ground floor's thickness, clear of the doors.
        let (a, b) = (z * (BAY + DOOR_HALF), z * BETWEEN);
        s.m.collide(
            v(FACE + 0.23, 3.8, MID + (a + b) / 2.),
            v(0.46, 7.6, (b - a).abs()),
        );
    }
    for k in 0..12 {
        giant(s, MID - BETWEEN + BAY * k as f32);
    }
    for z in [MID - 3. * BAY - 2.25, MID + 3. * BAY + 2.25] {
        // Long banners hang from the first floor.
        let lo = v(FACE + 0.95, 2.6, z - 0.5);
        deco_box(&mut s.m, BANNER, lo, v(FACE + 1.02, 7., z + 0.5));
    }
}

/// One of the giant Ionic columns, half sunk in the wall.
fn giant(s: &mut Site, z: f32) {
    let at = [FACE + 0.35, z];
    let [lo, hi] = ORDER;
    let n = s.steps(14, 8, 0);
    let shaft = [
        (0.9, lo),
        (0.9, lo + 0.3),
        (0.72, lo + 0.5),
        (0.62, hi - 0.6),
    ];
    crate::parts::lathe_sides(s.m.round_part(PORTLAND), at.into(), &shaft, n, 0.);
    s.m.collide(v(at[0], (lo + hi) / 2., z), v(1.4, hi - lo, 1.4));
    let m = &mut s.m;
    deco_box(
        m,
        PORTLAND,
        v(FACE, hi - 0.3, z - 0.85),
        v(FACE + 1.15, hi, z + 0.85),
    );
    for side in [-1., 1.] {
        // The scrolls of its capital.
        let c = v(FACE + 0.35, hi - 0.45, z + side * 0.72);
        let b = m.part(PORTLAND);
        b.prism(c, c + Vec3::X * 0.75, 0.24);
    }
}

/// An end pavilion: pilasters in pairs about a niche with a window in it.
fn pavilion(s: &mut Site, [z0, z1]: [f32; 2]) {
    let mid = (z0 + z1) / 2.;
    let half = (z1 - z0) / 2.;
    let wall = Wall::new([FRONT, mid], [1., 0.], s.lod);
    rustic(s, wall, [-half, -1.], [0., BASE]);
    rustic(s, wall, [1., half], [0., BASE]);
    rustic(s, wall, [-1., 1.], [4.4, BASE]);
    rustic(s, wall, [-1., 1.], [0., 1.4]);
    let low = Opening::new(0., 2., 1.4, 4.4, Head::Flat);
    wall.pane(s.m.part(PANE), low, 0.05);
    let along = [-half, half];
    let b = s.m.part(PORTLAND);
    wall.rib(b, along, [BASE, ORDER[0]], 0.5);
    wall.rib(b, along, [ORDER[1], CORNICE - 0.7], 0.4);
    wall.rib(b, along, [CORNICE - 0.7, CORNICE], 0.95);
    for side in [-1., 1.] {
        for u in [1.95, half - 0.75] {
            let u = side * u;
            wall.rib(b, [u - 0.55, u + 0.55], ORDER, 0.25);
            wall.rib(b, [u - 0.7, u + 0.7], [ORDER[1] - 0.6, ORDER[1]], 0.36);
        }
    }
    let niche = Opening::new(0., 1.7, 10., 14.2, Head::Round);
    s.window([PANE, PORTLAND], wall, niche);
}

/// The sides, towards the lane and the Natural History Museum: four tall windows by the front
/// and rows of plain ones behind.
fn flanks(s: &mut Site) {
    for (z, out, x0) in [
        (NORTH, -1., RANGE),
        (SIDES[1], 1., BACK),
        (SIDES[0], -1., BACK),
    ] {
        let x1 = if z == SIDES[0] { RANGE } else { FRONT };
        let mid = (x0 + x1) / 2.;
        let wall = Wall::new([mid, z], [0., out], s.lod);
        let half = (x1 - x0) / 2.;
        let b = s.m.part(PORTLAND);
        wall.rib(b, [-half, half], [BASE, ORDER[0]], 0.3);
        wall.rib(b, [-half, half], [CORNICE - 0.7, CORNICE], 0.8);
        let n = ((x1 - x0) / 4.6).floor();
        for k in 0..n as usize {
            let u = (k as f32 + 0.5) * 2. * half / n - half;
            tall_window(s, wall, u, 1.8);
            let low = Opening::new(u, 1.6, 1.4, 5., Head::Flat);
            s.window([PANE, PORTLAND], wall, low);
        }
    }
}

/// The ring of the mansard about the hall's glass, and the front range's own.
fn roof(s: &mut Site) {
    let whole = rect([BACK, FRONT], SIDES);
    let north = rect([RANGE, FRONT], [NORTH, HALL_Z[0] - 1.]);
    let [x, z, w, d] = north;
    let in_by = |k: usize| [w - 2. * LEAN[k], d - 2. * LEAN[k]];
    let foot = [x, z, in_by(0)[0], in_by(0)[1]];
    s.taper(SLATE, foot, PARAPET - 0.1, ROOF - 0.02, in_by(1));
    let [x, z, w, d] = whole;
    if !s.near() {
        let foot = [x, z, w - 2. * LEAN[0], d - 2. * LEAN[0]];
        let cap = [w - 2. * LEAN[1], d - 2. * LEAN[1]];
        s.taper(SLATE, foot, PARAPET - 0.1, ROOF, cap);
        s.block(
            PORTLAND,
            rect(hall::WELL_X, hall::WELL_Z),
            ROOF - 0.1,
            hall::VAULT,
        );
        return;
    }
    for (wall, len) in Wall::sides(whole, s.lod) {
        let deep = if len == w { d } else { w };
        slope(s, wall, len);
        lights(s, wall, len, deep);
    }
    // The flat over the hall, open at the well, and the leads behind the parapets.
    let [x0, x1] = [BACK + LEAN[1], FRONT - LEAN[1]];
    let [z0, z1] = [SIDES[0] + LEAN[1], SIDES[1] - LEAN[1]];
    let [wx0, wx1] = hall::WELL_X;
    let [wz0, wz1] = hall::WELL_Z;
    for (x, z) in [
        ([x0, x1], [z0, wz0]),
        ([x0, x1], [wz1, z1]),
        ([x0, wx0], [wz0, wz1]),
        ([wx1, x1], [wz0, wz1]),
    ] {
        solid_box(
            &mut s.m,
            LEAD,
            v(x[0], CEILING + 0.3, z[0]),
            v(x[1], ROOF, z[1]),
        );
    }
}

/// One side of the mansard.
fn slope(s: &mut Site, wall: Wall, len: f32) {
    let half = len / 2.;
    let at = |k: usize, side: f32, y: f32| wall.point(side * (half - LEAN[k]), y, -LEAN[k]);
    let quad = [
        at(0, -1., PARAPET - 0.1),
        at(0, 1., PARAPET - 0.1),
        at(1, 1., ROOF),
        at(1, -1., ROOF),
    ];
    face(s.m.part(SLATE), &quad, point(wall.out, 0.4));
    const ROWS: usize = 4;
    let high = (ROOF - PARAPET) / ROWS as f32;
    for i in 0..ROWS {
        let t = (i as f32 + 0.5) / ROWS as f32;
        let back = LEAN[0] + (LEAN[1] - LEAN[0]) * t;
        let c = wall.point(0., PARAPET + high * (i as f32 + 0.5), -back - 0.3);
        let along = wall.out.perp().abs() * (len - 2. * back);
        let size = along + wall.out.abs() * 0.6;
        s.m.collide(c, point(size, high));
    }
}

/// Skylights lying on a side of the mansard.
fn lights(s: &mut Site, wall: Wall, len: f32, deep: f32) {
    if !s.full() || len < deep {
        return;
    }
    let lean = (LEAN[1] - LEAN[0]) / (ROOF - PARAPET + 0.1);
    for u in crate::world::facade::bays(len - 12., 9) {
        let p = |du: f32, y: f32| {
            let back = LEAN[0] + lean * (y - PARAPET + 0.1);
            wall.point(u + du, y, -back + 0.06)
        };
        let [lo, hi] = [PARAPET + 1.6, PARAPET + 3.6];
        let quad = [p(-1.7, lo), p(1.7, lo), p(1.7, hi), p(-1.7, hi)];
        face(s.m.part(PANE), &quad, point(wall.out, 0.4));
    }
}

/// The broad step before the doors.
fn steps(s: &mut Site) {
    let half = BAY + DOOR_HALF + 0.6;
    let step = rect([FACE, FACE + 1.9], [MID - half, MID + half]);
    s.block(PORTLAND, step, 0., 0.58);
}

/// Plain windows along a block's north and south sides.
pub(super) fn plain(s: &mut Site, rect: [f32; 4], top: f32) {
    let floors = [
        (1.6, 5., Head::Flat),
        (8., 11.4, Head::Flat),
        (14.4, top - 2.4, Head::Flat),
    ];
    for (wall, len) in Wall::sides(rect, s.lod).into_iter().take(2) {
        s.window_rows([PANE, PORTLAND], wall, len, &floors, [5.2, 2.6]);
    }
}

/// The Wellcome Wing's blue glass, across the building's far end.
pub(super) fn blue(s: &mut Site, top: f32) {
    let glass = rect([-143.8, -143.4], [-14.8, 27.5]);
    s.with_finish(Finish::Glass, |s| s.block(BLUE_GLASS, glass, 1., top - 0.6));
    let floors = [
        (3., 6., Head::Flat),
        (9., 12., Head::Flat),
        (15., 18., Head::Flat),
    ];
    for z in [-0.7, 28.] {
        let wall = Wall::new([-37., z], [0., if z > 0. { 1. } else { -1. }], s.lod);
        s.window_rows([PANE, METAL], wall, 84., &floors, [7., 4.]);
    }
}
