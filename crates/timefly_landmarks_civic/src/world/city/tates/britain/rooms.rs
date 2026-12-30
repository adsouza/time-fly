//! The sculpture hall down the middle and the picture rooms on both sides of it.
use super::*;
use crate::interiors::{Shell, vault};

const FLOORING: Colour = [128, 96, 66];
const DAMASK: [Colour; 4] = [[122, 52, 48], [70, 94, 78], [64, 82, 108], [116, 88, 58]];
/// The hall's springing, and the roof over its vault.
const SPRING: f32 = LEVEL + 8.4;
pub(super) const SPINE: f32 = 19.2;
/// The rooms' ceiling.
const CEILING: f32 = LEVEL + 7.8;
/// The way from room to room, west of the hall and east of it, and the ways into the hall.
const HEAD: f32 = LEVEL + 4.2;
const WEST_ROW: &[[f32; 3]] = &[[MID - 19., MID - 14.6, HEAD]];
const EAST_ROW: &[[f32; 3]] = &[[MID + 14.6, MID + 19., HEAD]];
const FROM_ROTUNDA: &[[f32; 3]] = &[[ROTUNDA_Z - 3.8, ROTUNDA_Z + 3.8, ARCH_TOP]];
const FROM_HALL: [&[[f32; 3]]; 3] = [
    &[[10., 14.6, HEAD]],
    &[[-12.6, -8., HEAD]],
    &[[-35.2, -30.6, HEAD]],
];

/// The older half of the parodies, by the year of the original.
const WORKS: [Work; 28] = [
    ("parody-arnolfini", 0.711, 1434),
    ("parody-ermine", 0.743, 1490),
    ("parody-vitruvian", 0.769, 1490),
    ("parody-self-portrait-28", 0.723, 1500),
    ("parody-mona-lisa", 0.671, 1503),
    ("parody-creation", 2.186, 1512),
    ("parody-henry-viii", 0.568, 1537),
    ("parody-vertumnus", 0.807, 1591),
    ("parody-basket", 1.264, 1599),
    ("tate-cholmondeley-ladies", 1.963, 1605),
    ("parody-cavalier", 0.821, 1624),
    ("parody-night-watch", 1.151, 1642),
    ("parody-meninas", 1.297, 1656),
    ("parody-milkmaid", 0.891, 1658),
    ("parody-pearl-earring", 0.855, 1665),
    ("tate-hogarth", 0.931, 1735),
    ("parody-napoleon", 0.821, 1801),
    ("parody-wanderer", 0.781, 1818),
    ("tate-hay-wain", 1.449, 1821),
    ("parody-great-wave", 1.487, 1831),
    ("tate-temeraire", 1.346, 1839),
    ("parody-washington", 1.739, 1851),
    ("parody-horse-fair", 2.128, 1855),
    ("parody-gleaners", 1.336, 1857),
    ("parody-whistlers-mother", 1.124, 1871),
    ("parody-madame-x", 0.734, 1884),
    ("tate-carnation-lily", 0.885, 1886),
    ("tate-lady-of-shalott", 1.304, 1888),
];
/// How many of them hang in each room: those west of the hall from the front to the back, and
/// then those east of it.
const SHARES: [[usize; 4]; 2] = [[4, 4, 3, 3], [4, 4, 3, 3]];

pub(super) fn draw(s: &mut Site, age: Age) {
    let rooms = if age == Age::First { 3 } else { 4 };
    let mut works = WORKS.as_slice();
    // Room by room from the front, so that the first half has the earlier pictures.
    for k in 0..rooms {
        for (side, shares) in [-1., 1.].into_iter().zip(SHARES) {
            let (here, rest) = works.split_at(shares[k]);
            works = rest;
            room(s, side, k, k + 1 == rooms, here);
        }
    }
    nave(s, age);
}

/// One room: its walls, its roof light and its pictures.
fn room(s: &mut Site, side: f32, k: usize, last: bool, works: &[Work]) {
    let [z1, z0] = [PARTS[k], PARTS[k + 1]];
    let near = if k == 0 { SQUARE } else { NAVE_WALL };
    let ends = |a: f32, b: f32| {
        [
            (MID + side * a).min(MID + side * b),
            (MID + side * a).max(MID + side * b),
        ]
    };
    let [x0, x1] = ends(near, ROOMS_OUT);
    let [a0, a1] = ends(near + 0.8, ROOMS_OUT - 0.8);
    let row_ways = if side < 0. { WEST_ROW } else { EAST_ROW };
    let from_hall = if k == 0 {
        FROM_ROTUNDA
    } else {
        FROM_HALL[k - 1]
    };
    let none: &'static [[f32; 3]] = &[];
    let north = if last { none } else { row_ways };
    let south = if k == 0 { none } else { row_ways };
    let damask = DAMASK[(k + usize::from(side > 0.) * 2) % 4];
    let hall = Hall {
        wing: [x0, x1, z0, z1],
        hall: [a0, a1, z0 + 0.6, z1 - 0.6],
        y: [LEVEL, CEILING],
        top: EAVES,
        ways: if side < 0. {
            [north, south, none, from_hall]
        } else {
            [north, south, from_hall, none]
        },
        foot: LEVEL,
        stone: PORTLAND,
        lining: damask,
        paving: FLOORING,
    };
    hall.build(&mut s.m);
    let (x, z) = ((a0 + a1) / 2., (z0 + z1) / 2.);
    // A coved ceiling with a long lantern, which stands out on the roof.
    let (hw, hd) = ((a1 - a0) / 2., (z1 - z0) / 2. - 0.6);
    let y = CEILING - 0.08;
    let ring = |w: f32, d: f32, y: f32| {
        [
            v(x - w, y, z - d),
            v(x + w, y, z - d),
            v(x + w, y, z + d),
            v(x - w, y, z + d),
        ]
    };
    face(s.m.part(PLASTER), &ring(hw, hd, y), Vec3::NEG_Y);
    face(
        s.m.part(SKYLIGHT),
        &ring(hw - 4., hd - 4., y - 0.05),
        Vec3::NEG_Y,
    );
    s.taper(
        LEAD,
        [x, z, 2. * hw - 6., 2. * hd - 6.],
        EAVES,
        EAVES + 1.9,
        [2. * hw - 9., 2. * hd - 8.],
    );
    for (at, out, len) in [
        ([x, z - hd], [0., 1.], 2. * hw),
        ([x, z + hd], [0., -1.], 2. * hw),
        ([a0, z], [1., 0.], 2. * hd),
        ([a1, z], [-1., 0.], 2. * hd),
    ] {
        let wall = Wall::new(at, out, s.lod);
        wall.rib(
            s.m.part(SHADE),
            [-len / 2., len / 2.],
            [CEILING - 0.6, CEILING - 0.08],
            0.3,
        );
    }
    bench(s, [x, z + 3.2], LEVEL, [3.2, 1.]);
    // Two or three on the long outer wall, and one or two on the wall toward the hall's far end.
    let (outer, others) = works.split_at(2);
    let out = Wall::new([if side < 0. { a0 } else { a1 }, z], [-side, 0.], s.lod);
    row(s, GILT, out, [-hd + 0.5, hd - 0.5], LEVEL + 3.1, 4.2, outer);
    let ends = [
        (z1 - 0.6, -1., south.is_empty()),
        (z0 + 0.6, 1., north.is_empty()),
    ];
    for ((at, face, whole), &work) in ends.into_iter().zip(others) {
        // Beside the way through, on the side away from the hall; or in the middle of a whole wall.
        let end = Wall::new([x, at], [0., face], s.lod);
        let beside = [2.8, hw - 0.4].map(|u| u * side * face);
        let span = if whole {
            [-hw + 1., hw - 1.]
        } else {
            [beside[0].min(beside[1]), beside[0].max(beside[1])]
        };
        row(s, GILT, end, span, LEVEL + 3.1, 3.8, &[work]);
    }
    let room = hall.room_and(if side < 0. {
        [0., 0.9, 0.7, 0.7]
    } else {
        [0.9, 0., 0.7, 0.7]
    });
    for dz in [-5., 5.] {
        daylight(s, 0.85, v(x, CEILING - 1.6, z + dz), 14., room);
    }
}

/// The sculpture hall: a flat glass roof at first, and since 1937 a stone vault to the back.
fn nave(s: &mut Site, age: Age) {
    let first = age == Age::First;
    let end = if first { OLD_BACK + 1. } else { NAVE_END };
    let stone = if first { PLASTER } else { [178, 170, 150] };
    let along = [end, SQUARE_BACK];
    let m = &mut s.m;
    solid_box(
        m,
        MARBLE,
        v(MID - NAVE_WALL, 0., end),
        v(MID + NAVE_WALL, LEVEL, SQUARE_BACK),
    );
    let ways: Vec<[f32; 3]> = FROM_HALL
        .iter()
        .take(if first { 2 } else { 3 })
        .map(|w| w[0])
        .collect();
    for x in [[MID - NAVE_WALL, MID - NAVE], [MID + NAVE, MID + NAVE_WALL]] {
        wall(m, stone, false, along, x, [LEVEL, SPINE - 0.7], &ways);
    }
    let close = if first { OLD_BACK } else { NAVE_END - 1.4 };
    let (lo, hi) = (
        v(MID - NAVE_WALL, 0., close),
        v(MID + NAVE_WALL, SPINE - 0.7, end),
    );
    solid_box(m, stone, lo, hi);
    // Its front end over the way from the rotunda, whose square stops at the eaves.
    let front = [
        v(MID - NAVE_WALL, EAVES, SQUARE_BACK),
        v(MID + NAVE_WALL, SPINE - 0.7, SQUARE_BACK + 0.6),
    ];
    solid_box(m, stone, front[0], front[1]);
    solid_box(
        m,
        LEAD,
        v(MID - NAVE_WALL, SPINE - 0.7, close),
        v(MID + NAVE_WALL, SPINE, SQUARE_BACK + 0.6),
    );
    if first {
        let y = SPRING + 2.4;
        solid_box(
            m,
            PLASTER,
            v(MID - NAVE, y, end),
            v(MID + NAVE, y + 0.3, SQUARE_BACK),
        );
        let pane = [
            v(MID - 3.6, y - 0.05, end + 2.),
            v(MID + 3.6, y - 0.05, end + 2.),
            v(MID + 3.6, y - 0.05, SQUARE_BACK - 2.),
            v(MID - 3.6, y - 0.05, SQUARE_BACK - 2.),
        ];
        face(m.part(SKYLIGHT), &pane, Vec3::NEG_Y);
    } else {
        let segs = s.steps(14, 10, 0);
        let shell = Shell {
            outer: stone,
            inner: stone,
            edge: SHADE,
        };
        vault(
            &mut s.m, shell, false, along, MID, NAVE, 0.4, SPRING, 0., segs,
        );
        for k in 0..12 {
            let z = end + 2.8 + 5.65 * k as f32;
            vault(
                &mut s.m,
                shell,
                false,
                [z - 0.45, z + 0.45],
                MID,
                NAVE - 0.22,
                0.22,
                SPRING,
                0.,
                segs,
            );
        }
        // Long lights in the crown.
        for k in 0..11 {
            let z = end + 5.6 + 5.65 * k as f32;
            let y = SPRING + NAVE - 0.24;
            let pane = [
                v(MID - 1.3, y, z - 1.8),
                v(MID + 1.3, y, z - 1.8),
                v(MID + 1.3, y, z + 1.8),
                v(MID - 1.3, y, z + 1.8),
            ];
            face(s.m.part(SKYLIGHT), &pane, Vec3::NEG_Y);
        }
    }
    for (x, out) in [(MID - NAVE, 1.), (MID + NAVE, -1.)] {
        let side = Wall::new([x, (end + SQUARE_BACK) / 2.], [out, 0.], s.lod);
        let half = (SQUARE_BACK - end) / 2.;
        side.rib(s.m.part(SHADE), [-half, half], [SPRING - 0.5, SPRING], 0.32);
        for way in &ways {
            // A pair of Ionic columns by each way through.
            for z in [way[0] - 0.7, way[1] + 0.7] {
                let segs = s.steps(12, 8, 0);
                let c = v2(x + 0.55 * out, z);
                crate::interiors::column(&mut s.m, stone, c, 0.42, [LEVEL, SPRING - 0.5], segs);
            }
        }
    }
    sculpture(s, end);
    let room = [
        v(MID - NAVE_WALL - 0.1, LEVEL - 0.1, end - 0.1),
        v(MID + NAVE_WALL + 0.1, SPINE - 0.7, SQUARE_BACK + 1.4),
    ];
    let n = if first { 3 } else { 5 };
    for z in bays(SQUARE_BACK - end, n) {
        daylight(
            s,
            0.8,
            v(MID, 13.6, (end + SQUARE_BACK) / 2. + z),
            14.,
            room,
        );
    }
}

/// Marbles and bronzes down the middle of the hall, some with wings of their own.
fn sculpture(s: &mut Site, end: f32) {
    const BRONZE: Colour = [92, 72, 50];
    let n = ((SQUARE_BACK - end) / 11.) as usize;
    for k in 0..n {
        let z = SQUARE_BACK - 7. - 11. * k as f32;
        let side = if k % 2 == 0 { -1. } else { 1. };
        let at = v(MID + side * 2.6, LEVEL, z);
        plinth(s, at);
        let c = if k % 3 == 1 { BRONZE } else { MARBLE };
        let foot = at + Vec3::Y * 1.1;
        let yaw = if side < 0. { 0.3 } else { PI - 0.3 };
        statue(s, c, foot, yaw, 2.1);
        if k % 2 == 1 {
            wings(s, c, Stand::new(foot, yaw, 2.1));
        }
    }
}

fn plinth(s: &mut Site, at: Vec3) {
    s.block(SHADE, [at.x, at.z, 1.2, 1.2], at.y, at.y + 1.1);
    s.course(
        MARBLE,
        [at.x, at.z, 1.2, 1.2],
        [at.y + 0.95, at.y + 1.12],
        0.1,
    );
}

/// A dragonfly's four wings on a statue's back.
fn wings(s: &mut Site, c: Colour, st: Stand) {
    let n = s.steps(8, 5, 0);
    for (y, tip, out) in [(0.76, 0.98, 0.52), (0.7, 0.56, 0.48)] {
        for z in [-1f32, 1.] {
            let path = [
                (v(-0.06, y, 0.03 * z), 0.012, 0.03),
                (v(-0.13, (y + tip) / 2., 0.5 * out * z), 0.012, 0.075),
                (v(-0.17, tip, 0.92 * out * z), 0.01, 0.06),
                (v(-0.18, tip + 0.01, out * z), 0.004, 0.01),
            ];
            tube(s.m.part(c), &st, &path, n);
        }
    }
}
