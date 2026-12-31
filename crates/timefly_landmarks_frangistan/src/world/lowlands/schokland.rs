//! Middelbuurt on Schokland. A strip of peat in the Zuiderzee grew so narrow that its people lived on
//! three mounds behind a fence of piles, until the king made them leave in 1859. Since 1942 the sea has
//! been a field, and the island still stands up out of the wheat. `+x` runs north along it.
use super::*;

const CLAY: Colour = [116, 132, 84];
const PILES: Colour = [98, 84, 68];
const BOULDERS: Colour = [150, 144, 134];
const WATER: Colour = [86, 108, 116];
const WHEAT: Colour = [204, 182, 112];
const BOARDS: Colour = [74, 104, 92];
const PANE: Colour = [70, 80, 88];
const TRIM: Colour = [232, 226, 210];
/// The mound's top over the ground, and half its length and width there.
const TOP: f32 = 2.6;
const L: f32 = 58.;
const W: f32 = 25.;

pub(super) fn island(s: &mut Site) {
    let sea = !matches!(s.phase, Some("field"));
    let empty = s.phase == Some("left");
    let around = if sea { WATER } else { WHEAT };
    let finish = if sea { Finish::Glass } else { Finish::Matte };
    s.with_finish(finish, |s| s.block(around, [0., 0., 168., 104.], 0., 0.62));
    // The ridge of the island, and the mound that was heaped up on it.
    s.taper(CLAY, [0., 0., 166., 62.], 0.5, 1.1, [160., 56.]);
    s.taper(
        CLAY,
        [0., 0., 2. * L + 10., 2. * W + 10.],
        0.9,
        TOP,
        [2. * L, 2. * W],
    );
    palisade(s, sea);
    church(s);
    s.block(FLAGS, [0., 8., 100., 2.4], TOP - 0.2, TOP + 0.08);
    let houses: &[[f32; 3]] = if empty {
        &[[-30., -4., 0.]]
    } else {
        &[
            [-46., -4., 0.],
            [-34., -5., 1.],
            [-22., -4., 2.],
            [-40., 16., 1.],
            [-26., 16., 0.],
            [30., -5., 2.],
            [42., -4., 0.],
            [34., 16., 1.],
            [48., 15., 2.],
        ]
    };
    for &[x, z, k] in houses {
        house(
            s,
            Vec2::new(x, z),
            k as usize,
            if z > 0. { -1. } else { 1. },
        );
    }
    if empty {
        // They had to pull their own houses down; the outlines were left.
        for [x, z] in [[-46., -4.], [32., -5.], [44., -4.], [34., 16.], [-26., 16.]] {
            s.block(BRICK_DARK, [x, z, 8., 6.], TOP - 0.2, TOP + 0.24);
            s.block(CLAY, [x, z, 7.2, 5.2], TOP - 0.2, TOP + 0.3);
        }
    }
    if sea && !empty {
        for (x, z) in [(66., 40.), (-62., 42.)] {
            botter(s, Vec2::new(x, z));
        }
    }
}

/// Two rows of piles with stones between them, against ice and storms.
fn palisade(s: &mut Site, sea: bool) {
    let (l, w) = (L + 7.5, W + 7.5);
    let high = if sea { 3.4 } else { 2.9 };
    for side in [-1., 1.] {
        s.block(BOULDERS, [0., side * w, 2. * l, 1.8], 0., 1.9);
        s.block(BOULDERS, [side * l, 0., 1.8, 2. * w], 0., 1.9);
    }
    let gap = if s.full() {
        0.9
    } else if s.near() {
        2.4
    } else {
        return;
    };
    for (long, across, along_x) in [(l, w, true), (w, l, false)] {
        let n = (2. * long / gap) as usize;
        for i in 0..=n {
            let u = -long + 2. * long * i as f32 / n as f32;
            for side in [-1., 1.] {
                let v = side * (across + 1.1);
                let [x, z] = if along_x { [u, v] } else { [v, u] };
                let y = high - 0.3 * ((i * 7) % 5) as f32 / 4.;
                s.block(PILES, [x, z, 0.36, 0.36], 0., y);
            }
        }
    }
}

/// The church of 1834, plain as a barn, with a turret for one bell.
fn church(s: &mut Site) {
    let y = TOP;
    s.block(BRICK, [4., -5., 17., 10.], 0., y + 5.4);
    s.gabled(SLATE, [4., -5., 17.6, 10.6], [y + 5.4, y + 9.6]);
    for i in 0..4 {
        for side in [-1., 1.] {
            let at = Vec3::new(-1.4 + 3.7 * i as f32, y + 1.4, -5. + side * 5.);
            tracery(s, TRIM, at, Vec2::new(0., side), [1.4, 3.2]);
        }
    }
    let p = Vec2::new(-3., -5.);
    s.block(TRIM, [p.x, p.y, 1.9, 1.9], y + 8.6, y + 11.6);
    s.steep(SLATE, p, [1.5, y + 11.6, y + 14.4], 6);
    s.light(OAK, Vec3::new(-4.5, y, -5.), Vec2::NEG_X, [1.5, 2.8], true);
}

fn house(s: &mut Site, p: Vec2, k: usize, face_z: f32) {
    let c = [BOARDS, BRICK, [86, 92, 84]][k % 3];
    let y = TOP;
    s.block(c, [p.x, p.y, 8.4, 6.4], 0., y + 2.5);
    s.gabled(TILES, [p.x, p.y, 8.9, 7.], [y + 2.5, y + 5.6]);
    s.block(BRICK_DARK, [p.x + 2.6, p.y, 0.7, 0.7], y + 4., y + 6.4);
    let z = p.y + face_z * 3.2;
    let out = Vec2::new(0., face_z);
    for u in [-2.8, 2.8] {
        s.square_pane(TRIM, Vec3::new(p.x + u, y + 0.8, z), out, [1.2, 1.3]);
        s.square_pane(
            PANE,
            Vec3::new(p.x + u, y + 0.9, z + 0.05 * face_z),
            out,
            [0.95, 1.05],
        );
    }
    s.square_pane(OAK, Vec3::new(p.x, y, z), out, [1., 2.]);
}

/// A fishing boat with boards on its sides instead of a keel.
fn botter(s: &mut Site, p: Vec2) {
    let half = [(-6., 1.2), (-4., 2.), (1., 2.1), (4.6, 1.5), (6.4, 0.2)];
    let line: Vec<Vec2> = half
        .iter()
        .map(|&(x, z)| p + Vec2::new(x, z))
        .chain(half.iter().rev().map(|&(x, z)| p + Vec2::new(x, -z)))
        .collect();
    s.polygon(PILES, &line, 0.6, 1.7);
    s.rod(OAK, point(p + Vec2::X, 1.6), point(p + Vec2::X, 11.), 0.12);
    s.rod(
        OAK,
        point(p + Vec2::X, 2.6),
        point(p - Vec2::X * 5., 3.2),
        0.08,
    );
    let sail = [
        point(p + Vec2::X * 0.8, 2.8),
        point(p - Vec2::X * 4.8, 3.4),
        point(p - Vec2::X * 1.4, 10.4),
        point(p + Vec2::X * 0.8, 10.6),
    ];
    let part = s.m.part([158, 88, 62]);
    face(part, &sail, Vec3::Z);
    face(part, &sail, Vec3::NEG_Z);
}
