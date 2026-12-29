//! The Roosevelt Memorial's front on Central Park West: a triumphal arch between giant columns,
//! with broad steps, and the plain wings to either side of it.
use super::*;

/// The face of the arch, and the steps' head and foot.
const FACE: f32 = 105.2;
const STEPS: [f32; 2] = [106.6, 112.];
/// Half the arch's width, where it springs and the height of its columns' foot.
const ARCH: f32 = 6.6;
const SPRING: f32 = 17.6;
const ATTIC: f32 = 28.5;

pub(super) fn draw(s: &mut Site) {
    for (wing, top) in [
        ([74., 101., -48.4, -40.], 24.),
        ([74., 101., 0., 8.6], 24.),
        ([74., 95.3, -91., -48.4], EAVES),
    ] {
        s.block(MILFORD, rect(wing), 0., top);
        s.roofing(rect(wing), top);
    }
    s.block(
        MILFORD,
        rect([78., 97., -37., -3.]),
        rotunda::ROOF - 0.05,
        rotunda::ROOF + 0.8,
    );
    arch(s);
    steps(s);
    if s.near() {
        trim(s);
    }
    let lawn = [-84., -72., -60., -48., 8., 20., 32., 44.];
    trees(s, &lawn.map(|z| [106.5, z]), 11.);
}

/// The block before the rotunda, open in the middle as a deep arch.
fn arch(s: &mut Site) {
    let mid = ROTUNDA_Z;
    for side in [-1f32, 1.] {
        let (a, b) = (mid + side * ARCH, mid + side * 14.6);
        let pier = rect([101., FACE, a.min(b), a.max(b)]);
        s.block(MILFORD, pier, 0., ATTIC);
    }
    let crown = SPRING + ARCH;
    s.block(
        MILFORD,
        rect([101., FACE, mid - ARCH, mid + ARCH]),
        crown,
        ATTIC,
    );
    s.block(
        MILFORD,
        rect([101., FACE + 0.5, mid - 14.9, mid + 14.9]),
        ATTIC,
        ATTIC + 1.,
    );
    s.block(
        MILFORD,
        rect([101., FACE - 0.4, mid - 14.2, mid + 14.2]),
        ATTIC + 1.,
        ATTIC + 4.6,
    );
    s.block(
        MILFORD,
        rect([101., FACE, mid - ARCH, mid + ARCH]),
        0.,
        LEVEL,
    );
    if !s.near() {
        return;
    }
    let front = Wall::new([101., mid], [1., 0.], s.lod);
    let o = Opening::new(0., 2. * ARCH, LEVEL, crown, Head::Round);
    front.arch(s.m.part(MILFORD), o, [2. * ARCH, crown], [0., FACE - 101.]);
    // The corners over the arch's curve.
    for side in [-1f32, 1.] {
        for k in 0..4 {
            let u = ARCH * (0.62 + 0.1 * k as f32);
            let y = SPRING + (ARCH * ARCH - u * u).sqrt();
            let high = crown - y;
            s.m.collide(
                v(103.1, y + high / 2., mid + side * (u + 0.33)),
                v(4.2, high, 0.66),
            );
        }
    }
    // The bronze screen of glass behind it, over the doors.
    let screen = Opening::new(
        0.,
        2. * ARCH - 0.4,
        rotunda::DOOR_TOP + 1.2,
        crown - 0.3,
        Head::Round,
    );
    front.pane(s.m.part(PANE), screen, 0.06);
    let b = s.m.part(BRONZE);
    for u in [-4.8, -3.2, -1.6, 0., 1.6, 3.2, 4.8f32] {
        let top = SPRING + (ARCH * ARCH - u * u).sqrt() - 0.4;
        front.rib(b, [u - 0.09, u + 0.09], [rotunda::DOOR_TOP + 1., top], 0.22);
    }
    for y in [10.2, 13.2, 16.2] {
        front.rib(b, [-ARCH, ARCH], [y, y + 0.22], 0.22);
    }
}

/// Giant columns with a statue on each, the inscribed attic, and windows in the wings.
fn trim(s: &mut Site) {
    let n = s.steps(16, 8, 0);
    for d in [-12.6, -8.6, 8.6, 12.6] {
        let c = v2(FACE + 0.95, ROTUNDA_Z + d);
        let foot = LEVEL + 1.6;
        s.block(MILFORD, [c.x, c.y, 1.9, 1.9], 0., foot);
        let shaft = [(0.92, foot), (0.76, foot + 0.5), (0.64, 20.), (0.95, 20.9)];
        crate::parts::lathe_sides(s.m.round_part(MILFORD), c, &shaft, n, 0.);
        s.m.collide(point(c, 13.5), v(1.5, 15., 1.5));
        s.block(MILFORD, [c.x - 0.1, c.y, 2., 2.], 20.9, 22.9);
        // Boone, Audubon, Lewis and Clark, each about 3.6 m tall.
        let figure = [
            (0.62, 22.9),
            (0.5, 24.2),
            (0.62, 25.4),
            (0.2, 25.8),
            (0.3, 26.2),
            (0.05, 26.7),
        ];
        crate::parts::lathe_sides(s.m.round_part(MILFORD), c, &figure, n.min(8), 0.);
        s.m.collide(point(c, 24.8), v(1.2, 3.8, 1.2));
    }
    let front = Wall::new([FACE, ROTUNDA_Z], [1., 0.], s.lod);
    let b = s.m.part(MILFORD);
    for y in [[21.4, 21.9], [ATTIC - 0.7, ATTIC]] {
        front.rib(b, [-14.6, -ARCH - 0.2], y, 0.5);
        front.rib(b, [ARCH + 0.2, 14.6], y, 0.5);
    }
    if s.full() {
        letters(s);
    }
    let floors = [
        (1.4, 4., Head::Flat),
        (6.2, 10., Head::Flat),
        (12., 15., Head::Flat),
        (16.6, 20., Head::Flat),
    ];
    for (x, z, len) in [(101., -44.2, 8.), (101., 4.3, 8.), (95.3, -70., 40.)] {
        let wall = Wall::new([x, z], [1., 0.], s.lod);
        s.window_rows([PANE, MILFORD], wall, len, &floors, [4.2, 1.9]);
    }
    let north = Wall::new([84.6, -91.], [0., -1.], s.lod);
    s.window_rows([PANE, MILFORD], north, 20., &floors, [4.2, 1.9]);
    let west = Wall::new([74., -70.], [-1., 0.], s.lod);
    s.window_rows([PANE, MILFORD], west, 40., &floors, [4.2, 1.9]);
}

/// The inscriptions on the attic, as rows of dark strokes too small to read.
fn letters(s: &mut Site) {
    let wall = Wall::new([FACE - 0.4, ROTUNDA_Z], [1., 0.], s.lod);
    let b = s.m.part(TRIM);
    for (row, half) in [(0, 9.), (1, 12.4), (2, 7.)] {
        let y = ATTIC + 3.7 - 0.95 * row as f32;
        let n = (half / 0.31) as usize;
        for (k, u) in crate::world::facade::bays(2. * half, n).enumerate() {
            if k % 7 != 6 {
                wall.rib(b, [u - 0.18, u + 0.18], [y - 0.5, y], 0.03);
            }
        }
    }
}

/// The steps down to the street between two broad pedestals.
fn steps(s: &mut Site) {
    let [head, foot] = STEPS;
    let (z0, z1) = (ROTUNDA_Z - 13.6, ROTUNDA_Z + 13.6);
    s.block(MILFORD, rect([FACE - 0.1, head, z0, z1]), 0., LEVEL - 0.01);
    let n = s.steps(18, 9, 4);
    for k in 0..n {
        let t = |k: usize| head + (foot - head) * k as f32 / n as f32;
        let top = LEVEL * (1. - k as f32 / n as f32) - 0.02;
        if top > 0.55 {
            s.block(MILFORD, rect([t(k), t(k + 1), z0, z1]), 0., top);
        }
    }
    for z in [z0 - 1.5, z1 + 1.5] {
        s.block(
            MILFORD,
            rect([101., foot, z - 1.5, z + 1.5]),
            0.,
            LEVEL + 0.6,
        );
    }
}
