//! Djémila's square of the Severan emperors: their temple on its steps, and the arch of Caracalla
//! across from it. `+x` runs west by north, from the temple's door toward the arch.
use super::*;

const STONE: Colour = [206, 184, 146];
const WORN_STONE: Colour = [178, 160, 126];
const PAVING: Colour = [176, 164, 140];
/// The paving's top.
const LO: f32 = 0.62;
/// The temple's middle, its podium's length and width, and its floor.
const TEMPLE: Vec2 = Vec2::new(-21., 17.);
const SIZE: [f32; 2] = [21., 12.];
const FLOOR: f32 = 5.2;
/// The columns, "more than 10 m high".
const COLUMN: [f32; 2] = [0.55, 10.2];
const ARCH: Vec2 = Vec2::new(28., -17.);
const ARCH_TOP: f32 = LO + 12.5;

pub(super) fn forum(s: &mut Site) {
    s.with_finish(Finish::Stone, |s| {
        let square = [
            [30., -26.],
            [34., -8.],
            [22., 25.],
            [-8., 27.],
            [-9., -14.],
            [4., -27.],
        ]
        .map(Vec2::from);
        let ground = if s.phase == Some("ruin") {
            SCRUB
        } else {
            PAVING
        };
        s.polygon(ground, &square, 0., LO);
        temple(s);
        // The arch's way through runs askew to the square.
        s.placed(ARCH, 109_f32.to_radians(), gate);
        walks(s);
        if s.phase != Some("forum") {
            let n = s.steps(60, 26, 9);
            s.strewn(WORN_STONE, [8., 4., 38., 38.], LO - 0.2, n, 0.9);
        }
    });
}

fn temple(s: &mut Site) {
    let whole = s.phase == Some("forum");
    let c = if whole { STONE } else { WORN_STONE };
    let (x, z) = (TEMPLE.x, TEMPLE.y);
    let [l, w] = SIZE;
    // The terrace with its sixteen steps, then the podium with its own flight.
    s.block(c, [x, z, l + 5., w + 7.], 0., 3.2);
    let front = x + 0.5 * l;
    let foot = Vec3::new(front + 8.2, LO, z);
    s.climb(c, foot, Vec3::new(front + 2.5, 3.2, z), w + 1., 0.);
    s.block(c, [x - 1.6, z, l - 3.2, w], 3.2, FLOOR);
    let up = Vec3::new(front + 0.6, 3.3, z);
    s.climb(c, up, Vec3::new(front - 3.2, FLOOR, z), w - 1.6, 3.2);
    for side in [-1., 1.] {
        s.block(
            c,
            [front - 1.4, z + side * (0.5 * w - 0.4), 3.6, 0.8],
            3.2,
            FLOOR,
        );
    }
    let head = FLOOR + COLUMN[1];
    let eaves = head + 1.7;
    let hall = [x - 4.4, z, l - 8.8, w - 0.8];
    let wall = if whole { eaves } else { FLOOR + 8.6 };
    let door = [3.4, 6.4];
    s.room(c, hall, 0.9, [FLOOR, wall], [NONE, door, NONE, NONE]);
    if !whole {
        s.broken(
            c,
            [hall[0], z - 0.5 * hall[3] + 0.45, hall[2], 0.9],
            wall,
            1.6,
        );
        s.broken(
            c,
            [hall[0], z + 0.5 * hall[3] - 0.45, hall[2], 0.9],
            wall,
            1.1,
        );
    }
    // Four columns across the porch and one more behind each corner.
    let (a, b) = (front - 4.1, 0.5 * w - 0.8);
    let posts = [
        (a, -b),
        (a, -b / 3.),
        (a, b / 3.),
        (a, b),
        (a - 3.4, -b),
        (a - 3.4, b),
    ];
    for (i, (px, pz)) in posts.into_iter().enumerate() {
        let share = match s.phase {
            Some("forum") => 1.,
            Some("ruin") => 0.1 + 0.3 * spread(i + 2),
            _ if i == 0 || i == 4 => 1.,
            _ => 0.35 + 0.4 * spread(i),
        };
        let p = Vec2::new(px, z + pz);
        s.order_column(c, Order::Corinthian, p, FLOOR, COLUMN, share);
    }
    if whole {
        s.block(c, [x - 1.4, z, l - 2.8, w], head, eaves);
        s.gable(c, [x - 1.4, z, l - 3., w - 0.4], eaves, 2.5);
        s.with_finish(Finish::RoofTile, |s| {
            s.gable(CLAY_TILE, [x - 1.4, z, l - 2.6, w + 0.8], eaves + 0.15, 2.8);
        });
    }
}

/// One tall way through between pairs of columns on feet, three statues' feet on top.
fn gate(s: &mut Site) {
    let ruin = s.phase == Some("ruin");
    let c = if ruin { WORN_STONE } else { STONE };
    let top = if ruin { LO + 9.6 } else { ARCH_TOP - 1.3 };
    s.gateway(c, Vec2::ZERO, [0., top], [11., 2.4], &[[0., 4.3, 7.4]]);
    if ruin {
        s.broken(c, [0., 0., 2.2, 10.], top, 0.9);
    } else {
        s.block(c, [0., 0., 3., 11.6], top, top + 0.4);
        for (z, w) in [(0., 2.8), (-4., 1.6), (4., 1.6)] {
            s.block(c, [0., z, 2., w], top + 0.4, ARCH_TOP);
        }
    }
    for side in [-1., 1.] {
        for (i, z) in [-4.7, -2.9, 2.9, 4.7].into_iter().enumerate() {
            let p = Vec2::new(side * 1.6, z);
            s.block(c, [p.x, z, 0.85, 0.85], 0., LO + 2.1);
            if ruin && spread(i * 3 + usize::from(side > 0.)) > 0.4 {
                continue;
            }
            s.smooth_column(c, p, LO + 2.1, [0.27, 5.4]);
            if !ruin {
                s.block(c, [p.x, z, 0.9, 0.9], LO + 7.5, LO + 8.6);
            }
        }
        for z in [-3.8, 3.8] {
            let line = arch(0.9, 2.3, false, s.steps(5, 3, 2));
            let at = Vec3::new(side * 1.2, LO + 3.3, z);
            s.relief(DARK, at, Vec2::X * side, &line, 0.05);
        }
    }
}

/// The covered walks round the square, of which one row of columns still shows.
fn walks(s: &mut Site) {
    let whole = s.phase == Some("forum");
    let rows = [
        ([[-7., 26.], [21., 24.]], 9),
        ([[-8., -13.], [4., -26.]], 6),
        ([[5., -26.], [21., -25.]], 6),
    ];
    for (i, (ends, n)) in rows.into_iter().enumerate() {
        let [a, b] = ends.map(Vec2::from);
        let share = if whole {
            1.
        } else if s.phase == Some("dug") && i == 0 {
            0.8
        } else {
            0.14
        };
        let c = if whole { STONE } else { WORN };
        s.row(c, [a, b], n, LO, [0.32, 4.6], share);
        if whole {
            segment(&mut s.m, c, a, b, LO + 4.6, LO + 5.3, 0.8);
            let back = (b - a).perp().normalize() * 3.;
            let away = if back.dot(a + b) > 0. { back } else { -back };
            let [p, q] = [a + away, b + away];
            segment(&mut s.m, PLASTER, p, q, 0., LO + 5.5, 0.5);
            s.with_finish(Finish::RoofTile, |s| {
                let mid = 0.5 * away;
                segment(
                    &mut s.m,
                    CLAY_TILE,
                    a + mid,
                    b + mid,
                    LO + 5.3,
                    LO + 5.6,
                    3.8,
                );
            });
        }
    }
}
