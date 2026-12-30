//! Seneca Village, as it was until 1857: the largest community of free Black property owners in New
//! York, some fifty houses, three churches and a school among gardens, where the city took the land
//! by law to make the park.
//!
//! `+x` is uptown, from 82nd Street to 86th, and `-z` toward Eighth Avenue. The lanes lie on the
//! streets that the city had only drawn on its map.
use super::figures::{clump, villager};
use super::ranges::Range;
use super::*;

const LANE: Colour = [164, 140, 106];
const BOARDS: [Colour; 6] = [
    [206, 196, 174],
    [168, 150, 122],
    [186, 172, 138],
    [148, 118, 92],
    [222, 214, 196],
    [132, 124, 112],
];
const SHINGLES: [Colour; 3] = [[104, 92, 80], [122, 104, 86], [88, 82, 78]];
const WHITE: Colour = [234, 228, 214];
const PANE: Colour = [66, 78, 84];
const BRICK: Colour = [150, 92, 72];
const RAIL: Colour = [138, 116, 90];
const EARTH: Colour = [124, 98, 70];
const LEAVES: [Colour; 3] = [[96, 128, 58], [120, 142, 66], [78, 110, 54]];

/// The lanes along which the houses stand, by where they cross `x`: 82nd Street to 86th.
const LANES: [f32; 5] = [-160., -80., 0., 80., 160.];
/// How far each runs toward Eighth Avenue and back.
const REACH: [f32; 2] = [-98., 96.];

pub(super) fn seneca_village(s: &mut Site) {
    let y = GROUND;
    for x in LANES {
        s.block(LANE, [x, -1., 5., REACH[1] - REACH[0]], 0., y + 0.05);
    }
    s.block(LANE, [0., -94., 330., 5.], 0., y + 0.05);
    s.block(LANE, [0., 40., 326., 3.6], 0., y + 0.05);
    // Where the map of 1856 has the most houses: between 83rd Street and 86th.
    let plots = [(0, 6), (1, 11), (2, 13), (3, 13), (4, 9)];
    let mut n = 0;
    for (lane, count) in plots {
        for k in 0..count {
            let side = if k % 2 == 0 { 1. } else { -1. };
            let z = REACH[0] + 14. + (k / 2) as f32 * 26. + if side > 0. { 0. } else { 11. };
            let x = LANES[lane] + side * (9. + (n * 5 % 4) as f32);
            if CHURCHES
                .iter()
                .any(|c| Vec2::new(c.0[0] - x, c.0[1] - z).length() < 18.)
                || x.abs() > 162.
                || z > REACH[1]
            {
                continue;
            }
            home(s, Vec2::new(x, z), side, n);
            n += 1;
        }
    }
    for &(at, long, high) in &CHURCHES {
        church(s, Vec2::from(at), long, high);
    }
    graves(s, Vec2::new(98., 62.));
    if s.near() {
        let coats: [Colour; 5] = [
            [132, 62, 58],
            [66, 84, 118],
            [178, 156, 108],
            [92, 84, 74],
            [208, 198, 178],
        ];
        for i in 0..16_usize {
            let at = Vec2::new(
                LANES[1 + i % 4] + 1.2 * ((i % 3) as f32 - 1.),
                -84. + 11. * i as f32,
            );
            // Two in three of the village were Black, and most of the others Irish.
            let skin = [[98, 68, 50], [128, 88, 62], [232, 190, 158]][i % 3];
            let dress = [coats[i % 5], coats[(i + 3) % 5].map(|v| v / 2)];
            villager(s, at, y + 0.05, 2.1 * i as f32, dress, skin);
        }
    }
}

/// The African Union Church and its school, the African Methodist Episcopal Zion church, and All
/// Angels': where each stands, how long and how high it is.
const CHURCHES: [([f32; 2], f32, f32); 3] = [
    ([64., -20.], 13., 5.),
    ([94., 10.], 15., 5.4),
    ([-14., -52.], 17., 6.),
];

fn home(s: &mut Site, at: Vec2, side: f32, i: usize) {
    let y = GROUND;
    let two = i.is_multiple_of(3);
    let (long, half) = ([7.5, 9., 6.4, 8.2][i % 4], [2.6, 3., 2.5][i % 3]);
    let eaves = y + if two { 4.9 } else { 2.7 };
    let line = [[at.x, at.y - 0.5 * long], [at.x, at.y + 0.5 * long]];
    let house = Range {
        line: &line,
        half,
        foot: 0.,
        eaves,
        ridge: eaves + 0.95 * half,
        over: 0.3,
    };
    house.draw(
        s,
        [
            (BOARDS[i % 6], Finish::Timber),
            (SHINGLES[i % 3], Finish::Timber),
        ],
    );
    house.windows(s, [PANE, WHITE], 2.8, [0.9, y + 1., y + 2.2], Head::Flat);
    if two {
        house.windows(s, [PANE, WHITE], 2.8, [0.9, y + 3.2, y + 4.4], Head::Flat);
    }
    s.with_finish(Finish::Brick, |s| {
        s.block(
            BRICK,
            [at.x, at.y + 0.5 * long - 0.6, 0.8, 0.7],
            y + 1.,
            eaves + 0.95 * half + 0.9,
        );
    });
    // The door is toward the lane, and the garden behind.
    let front = Wall::new([at.x - side * half, at.y], [-side, 0.], s.lod);
    front.pane(
        s.m.part([92, 66, 48]),
        Opening::new(0., 1., y + 0.1, y + 2.1, Head::Flat),
        0.05,
    );
    let bed = [at.x + side * (half + 6.5), at.y, 9., 12.];
    s.block(EARTH, bed, 0., y + 0.08);
    if i % 4 == 1 {
        let shed = [at.x + side * (half + 14.), at.y + 3., 4.6, 3.4];
        s.with_finish(Finish::Timber, |s| {
            s.block(BOARDS[5], shed, 0., y + 2.2);
            s.gabled(SHINGLES[1], [shed[0], shed[1], 5.2, 4.], [y + 2.2, y + 3.4]);
        });
    }
    if !s.near() {
        return;
    }
    for row in 0..5 {
        for k in 0..s.steps(7, 4, 1) {
            let u = bed[0] - 3.8 + 1.27 * k as f32 * if s.full() { 1. } else { 2. };
            let v = bed[1] - 4.8 + 2.4 * row as f32;
            let high = 0.35 + 0.2 * ((row + i) % 4) as f32;
            clump(
                s,
                LEAVES[(row + i) % 3],
                Vec2::new(u, v),
                y + 0.05,
                [0.42, high],
            );
        }
    }
    let [l, w] = [0.5 * bed[2] + 0.7, 0.5 * bed[3] + 0.7];
    let ring = [[-l, -w], [l, -w], [l, w], [-l, w]].map(|[u, v]| Vec2::new(bed[0] + u, bed[1] + v));
    for k in 0..4 {
        let [a, b] = [ring[k], ring[(k + 1) % 4]];
        for up in [0.45, 0.95] {
            s.rod(RAIL, point(a, y + up), point(b, y + up), 0.05);
        }
        for t in 0..5 {
            let p = point(a.lerp(b, t as f32 / 5.), y);
            s.rod(RAIL, p, p + 1.1 * Vec3::Y, 0.06);
        }
    }
}

/// A plain meeting house of white boards, with a small belfry over its door.
fn church(s: &mut Site, at: Vec2, long: f32, high: f32) {
    let y = GROUND;
    let line = [[at.x, at.y - 0.5 * long], [at.x, at.y + 0.5 * long]];
    let house = Range {
        line: &line,
        half: 0.28 * long,
        foot: 0.,
        eaves: y + high,
        ridge: y + high + 0.24 * long,
        over: 0.35,
    };
    house.draw(s, [(WHITE, Finish::Timber), (SHINGLES[2], Finish::Timber)]);
    house.windows(
        s,
        [PANE, WHITE],
        3.4,
        [1.1, y + 1.3, y + high - 0.9],
        Head::Round,
    );
    let front = at.y - 0.5 * long;
    let belfry = [at.x, front + 1.5, 2.2, 2.2];
    let top = y + high + 0.24 * long;
    s.with_finish(Finish::Timber, |s| {
        s.block(WHITE, belfry, y + high, top + 1.9);
        s.taper(
            SHINGLES[2],
            [belfry[0], belfry[1], 2.6, 2.6],
            top + 1.9,
            top + 4.6,
            [0.1, 0.1],
        );
    });
    let wall = Wall::new([at.x, front], [0., -1.], s.lod);
    let door = Opening::new(0., 1.7, y + 0.1, y + 2.7, Head::Flat);
    wall.pane(s.m.part([96, 72, 54]), door, 0.05);
    if s.near() {
        wall.frame(s.m.part(BOARDS[1]), door, 0.18, 0.08);
        let arch = Wall::new([belfry[0], front + 0.4], [0., -1.], s.lod);
        arch.pane(
            s.m.part([52, 50, 50]),
            Opening::new(0., 0.9, top + 0.3, top + 1.6, Head::Round),
            0.04,
        );
    }
}

fn graves(s: &mut Site, at: Vec2) {
    let y = GROUND;
    if s.near() {
        for i in 0..26_usize {
            let p = at + Vec2::new(2.6 * (i % 7) as f32 - 8., 3.4 * (i / 7) as f32 - 5.);
            let c = if i % 3 == 0 {
                [188, 184, 174]
            } else {
                [150, 146, 138]
            };
            s.block(
                c,
                [p.x, p.y, 0.6, 0.13],
                0.,
                y + 0.6 + 0.12 * (i * 5 % 4) as f32,
            );
        }
    }
}
