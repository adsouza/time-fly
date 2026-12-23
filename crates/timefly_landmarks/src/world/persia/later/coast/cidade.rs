//! The Royal Fort of São Filipe over Cidade Velha: built after Drake sacked the town below, and sacked
//! itself by the French in 1712. Its thick walls follow the edge of the plateau.
//!
//! `+x` is east, `+z` south. The valley and the sea lie to the west and south.
use super::*;

const STONE: Colour = [168, 134, 102];
const DARKER: Colour = [142, 110, 84];
const PALE: Colour = [196, 170, 134];

/// The walls' line in tenths of a metre, from OpenStreetMap by way of the Overture Maps Foundation
/// (ODbL).
const WALLS: [[i16; 2]; 31] = [
    [-590, -270],
    [-575, -238],
    [-487, -153],
    [-491, -25],
    [-309, 148],
    [-249, 100],
    [-155, 245],
    [35, 463],
    [165, 603],
    [187, 607],
    [225, 591],
    [266, 440],
    [219, 390],
    [353, 211],
    [408, 265],
    [596, 133],
    [456, -33],
    [392, 4],
    [299, -288],
    [321, -301],
    [337, -276],
    [360, -300],
    [356, -543],
    [281, -566],
    [262, -550],
    [137, -455],
    [124, -509],
    [-31, -451],
    [-41, -383],
    [-540, -333],
    [-580, -310],
];

pub(super) fn fort(s: &mut Site) {
    let stage = s.phase.unwrap_or("now");
    let line = metres(&WALLS);
    s.with_finish(Finish::Stone, |s| {
        for (i, &a) in line.iter().enumerate() {
            let b = line[(i + 1) % line.len()];
            curtain(s, [a, b], stage == "ruin", i);
        }
        // Sentry boxes on the points of the bastions.
        for i in [0, 4, 8, 15, 21, 22, 27] {
            let p = line[i] * 0.985;
            if stage == "ruin" && i % 2 == 0 {
                continue;
            }
            let n = s.steps(12, 8, 6);
            s.post(PALE, p, &[(0.5, 4.4), (1.25, 5.6), (1.2, 8.2)], n);
            s.cupola(PALE, p, 8.2, 1.35, 1.2);
            if s.near() {
                for way in [0.7, 2.3, 3.9, 5.5].map(Vec2::from_angle) {
                    pane(s, SHADE, point(p + way * 1.18, 6.6), way, [0.22, 0.9]);
                }
            }
        }
        yard(s, stage);
    });
}

/// A wall that leans inward, with a walk behind its breast.
fn curtain(s: &mut Site, [a, b]: [Vec2; 2], broken: bool, seed: usize) {
    let long = a.distance(b);
    let n = if broken {
        ((long / 5.) as usize).clamp(1, s.steps(12, 5, 2))
    } else {
        1
    };
    for k in 0..n {
        let at = |k: usize| a.lerp(b, k as f32 / n as f32);
        let high = if broken {
            2.4 + 4. * spread(seed * 11 + k * 3)
        } else {
            6.2
        };
        segment(&mut s.m, DARKER, at(k), at(k + 1), 0., 0.45 * high, 2.6);
        segment(&mut s.m, STONE, at(k), at(k + 1), 0.45 * high, high, 1.8);
    }
    if broken || long < 6. {
        return;
    }
    // Gaps for guns in the breast of the wall.
    let way = (b - a) / long;
    let bays = if s.near() { (long / 5.) as usize } else { 1 };
    let gap = long / bays as f32;
    for k in 0..bays {
        let from = a + way * (gap * k as f32 + if s.near() { 0.6 } else { 0. });
        let to = a + way * (gap * (k + 1) as f32 - if s.near() { 0.6 } else { 0. });
        segment(&mut s.m, STONE, from, to, 6.2, 7.3, 1.2);
    }
}

/// The governor's house, the barracks, the chapel of São Gonçalo and the brick cistern.
fn yard(s: &mut Site, stage: &str) {
    let rooms = [
        [-24., -14., 20., 9., 5.4],
        [8., -30., 24., 8., 4.2],
        [14., 6., 9., 15., 4.8],
        [-6., 14., 12., 7., 4.],
    ];
    for (i, [x, z, l, w, h]) in rooms.into_iter().enumerate() {
        if stage == "built" {
            s.block(PALE, [x, z, l, w], 0., h);
            hip(s, ROOFTILE, [x, z, l, w], h, 0.24 * l.min(w));
            for k in 0..4 {
                for side in [-1., 1.] {
                    let p = Vec2::new(x + 0.22 * l * (k as f32 - 1.5), z + side * 0.5 * w);
                    s.panel(SHADE, p, Vec2::new(0., side), [0.9, 1.8], LOW);
                }
            }
            continue;
        }
        // Low walls with doorways, room behind room.
        let left = if stage == "ruin" { 0.6 } else { 0.35 };
        let high = h * left * (0.8 + 0.3 * spread(i));
        s.room(
            STONE,
            [x, z, l, w],
            0.6,
            [0., high],
            [[0., 0.], [0., 0.], [1.4, high], [0., 0.]],
        );
        s.block(STONE, [x - 0.15 * l, z, 0.6, w - 1.2], 0., 0.9 * high);
        s.block(STONE, [x + 0.2 * l, z, 0.6, w - 1.2], 0., 0.8 * high);
    }
    // The cistern's vault, half out of the ground, with its two well heads.
    let c = [-22., 2.];
    let brick = [178, 104, 76];
    s.block(brick, [c[0], c[1], 13., 5.2], 0., 1.1);
    s.taper(brick, [c[0], c[1], 13., 5.2], 1.1, 2.1, [13., 1.6]);
    for side in [-3.4, 3.4] {
        s.post(
            PALE,
            Vec2::new(c[0] + side, c[1]),
            &[(0.8, 1.8), (0.8, 2.7)],
            s.steps(10, 7, 5),
        );
        s.post(
            SHADE,
            Vec2::new(c[0] + side, c[1]),
            &[(0.55, 2.7), (0.5, 2.74)],
            s.steps(10, 7, 5),
        );
    }
    // Guns point over the valley and the town.
    for (x, z, turn) in [
        (-40., -12., 2.4),
        (-33., 2., 2.2),
        (2., 34., 1.9),
        (12., 46., 1.7),
        (30., 14., 0.7),
    ] {
        let way = Vec2::from_angle(turn);
        let p = Vec2::new(x, z);
        s.rod(
            SHADE,
            point(p - way * 1.2, 0.95),
            point(p + way * 1.4, 1.2),
            0.22,
        );
        s.block(WOOD, [x, z, 1.2, 1.2], 0., 0.8);
    }
}
