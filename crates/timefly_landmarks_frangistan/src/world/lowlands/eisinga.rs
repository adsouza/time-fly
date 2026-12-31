//! Eise Eisinga's house on a canal in Franeker. In 1774 people were told that the planets would crash
//! into each other; to show that they would not, a wool comber built the solar system into the ceiling of
//! the living room, and it still keeps time. The fly can go in and look up. `+z` is the canal.
use super::*;
use crate::interiors as kit;

const BRICKS: Colour = [148, 84, 66];
const TRIM: Colour = [226, 220, 204];
const PANE: Colour = [70, 80, 90];
const NIGHT: Colour = [44, 84, 140];
const GROOVE: Colour = [226, 206, 150];
const BOARD: Colour = [138, 104, 72];
const PLASTER: Colour = [214, 206, 186];
/// The front's plane, the living room's sides, its back, and its floor and ceiling: a good deal higher and
/// wider than the real one, so that the fly can turn round in it.
const FRONT: f32 = 18.;
const ROOM: [f32; 2] = [-6.6, -0.5];
const BACK: f32 = 9.;
const FLOOR: f32 = kit::FLOOR_Y;
const CEILING: f32 = 5.4;
const DOOR: [f32; 2] = [-2.5, -0.9];

pub(super) fn house(s: &mut Site) {
    s.block(COBBLES, [0., 0., 15.6, 41.], 0., 0.62);
    // The house with the stars in it, and the one beside it that is the way in now.
    own_house(s);
    let x = 3.6;
    s.block(BRICKS, [x, FRONT - 9., 6.8, 18.], 0., 6.6);
    s.taper(TILES, [x, FRONT - 9., 7., 18.], 6.6, 10.4, [0.2, 18.]);
    gable(s, x, 6.8, [6.6, 10.4], false);
    panes(s, x, &[-2., 0.1], &[-2., 0., 2.], 2.2);
    // The workshops behind, where the wool was combed.
    for (x, z, d) in [(-3.4, -9., 11.), (3.8, -11., 14.)] {
        s.block(BRICKS, [x, z, 6., d], 0., 3.8);
        s.taper(TILES, [x, z, 6.5, d + 0.4], 3.8, 6.6, [0.2, d + 0.4]);
    }
}

fn own_house(s: &mut Site) {
    let (mid, wide) = (-3.55, 7.1);
    let [x0, x1] = ROOM;
    if s.near() {
        let m = &mut s.m;
        kit::wall(
            m,
            BRICKS,
            true,
            [mid - 0.5 * wide, mid + 0.5 * wide],
            [FRONT - 0.4, FRONT],
            [0., CEILING + 0.1],
            &[[DOOR[0], DOOR[1], FLOOR + 2.6]],
        );
        for (a, b) in [(mid - 0.5 * wide, x0), (x1, mid + 0.5 * wide)] {
            kit::solid_box(
                m,
                BRICKS,
                Vec3::new(a, 0., BACK),
                Vec3::new(b, CEILING + 0.1, FRONT - 0.4),
            );
        }
        s.block(
            BRICKS,
            [mid, 0.5 * BACK - 0.2, wide, BACK - 0.4],
            0.,
            CEILING,
        );
        s.block(
            BOARD,
            [mid, 0.5 * (BACK + FRONT), wide - 0.2, FRONT - BACK - 0.5],
            0.,
            FLOOR,
        );
        s.block(BRICKS, [mid, 9., wide, 18.], CEILING + 0.1, 6.4);
        living_room(s);
        s.m.hang_doors(
            OAK,
            true,
            &[[DOOR[0], DOOR[1], FLOOR + 2.6]],
            [FRONT - 0.2, -1.],
            FLOOR,
        );
    } else {
        s.block(BRICKS, [mid, 9., wide, 18.], 0., 6.4);
    }
    s.taper(TILES, [mid, 9., wide, 18.], 6.4, 10.8, [0.2, 18.]);
    gable(s, mid, wide, [6.4, 10.8], true);
    panes(s, mid, &[-2.3, -0.4], &[-2.2, 0., 2.2], 2.);
}

/// Everything that turns: the sun in the middle of a blue ceiling, a slot for each planet with a gilt ball
/// hanging in it, the signs of the zodiac round the edge, and the pendulum's clock over the cupboard bed.
fn living_room(s: &mut Site) {
    let [x0, x1] = ROOM;
    let c = Vec2::new(0.5 * (x0 + x1), 0.5 * (BACK + FRONT) - 0.1);
    let half = 0.5 * (x1 - x0);
    s.block(
        NIGHT,
        [c.x, c.y, x1 - x0, FRONT - BACK - 0.8],
        CEILING,
        CEILING + 0.12,
    );
    // Beams of the ceiling run between the slots.
    let n = s.steps(40, 24, 12);
    let ring = |s: &mut Site, colour: Colour, r: f32, wide: f32, y: f32| {
        let part = s.m.part(colour);
        for i in 0..n {
            let at = |i: usize, r: f32| point(c + radial(i, n) * r, y);
            let quad = [at(i, r), at(i, r + wide), at(i + 1, r + wide), at(i + 1, r)];
            face(part, &quad, Vec3::NEG_Y);
        }
    };
    // Mercury to Saturn: how far out, how big, and where they stood when the work was done.
    let planets = [
        (0.12, 0.05, 0.6),
        (0.2, 0.065, 2.4),
        (0.29, 0.07, 4.1),
        (0.4, 0.06, 5.6),
        (0.66, 0.13, 1.4),
        (0.9, 0.11, 3.3),
    ];
    for (r, size, turn) in planets {
        let r = r * half;
        ring(s, GROOVE, r, 0.035, CEILING - 0.02);
        let p = c + Vec2::from_angle(turn) * r;
        let y = CEILING - 0.42;
        s.rod(GOLD, point(p, y), point(p, CEILING), 0.012);
        s.m.round_part(GOLD);
        s.post(
            GOLD,
            p,
            &[
                (0., y - size),
                (0.8 * size, y - 0.6 * size),
                (size, y),
                (0.8 * size, y + 0.6 * size),
                (0., y + size),
            ],
            8,
        );
    }
    s.post(
        GOLD,
        c,
        &[
            (0., CEILING - 0.3),
            (0.13, CEILING - 0.2),
            (0.16, CEILING - 0.1),
            (0.1, CEILING),
        ],
        12,
    );
    for i in 0..12 {
        let v = radial(i, 12);
        s.rod(
            GOLD,
            point(c + v * 0.16, CEILING - 0.05),
            point(c + v * 0.3, CEILING - 0.03),
            0.015,
        );
        let p = c + v * 0.985 * half;
        s.block(TRIM, [p.x, p.y, 0.22, 0.22], CEILING - 0.03, CEILING + 0.02);
    }
    // The dials for the moon and the day stand over the cupboard beds at the back.
    s.block(PLASTER, [c.x, BACK - 0.2, x1 - x0, 0.36], FLOOR, CEILING);
    s.block(
        [70, 110, 116],
        [c.x, BACK + 0.12, 4.8, 0.3],
        FLOOR,
        FLOOR + 2.6,
    );
    for u in [-1.2, 1.2] {
        s.light(
            DARK,
            Vec3::new(c.x + u, FLOOR + 0.5, BACK + 0.3),
            Vec2::Y,
            [1.5, 1.7],
            true,
        );
    }
    for (i, u) in [-1.9, -0.95, 0., 0.95, 1.9].into_iter().enumerate() {
        let at = Vec3::new(c.x + u, FLOOR + 3.4, BACK);
        s.medal(GOLD, at + Vec3::Z * 0.02, Vec2::Y, 0.4);
        s.medal(
            if i == 2 { TRIM } else { NIGHT },
            at + Vec3::Z * 0.05,
            Vec2::Y,
            0.34,
        );
        let hand = Vec2::from_angle(0.9 * i as f32) * 0.28;
        let a = at + Vec3::Z * 0.09;
        s.rod(GOLD, a, a + Vec3::new(hand.x, hand.y, 0.), 0.018);
    }
    // The pendulum hangs down between them.
    let a = Vec3::new(c.x, FLOOR + 2.95, BACK + 0.34);
    s.rod(GOLD, a, a - Vec3::Y * 1.5, 0.015);
    s.medal(GOLD, a - Vec3::Y * 1.6, Vec2::Y, 0.12);
    s.m.light(
        Vec3::new(c.x, CEILING - 1.5, c.y),
        7.,
        [Vec3::new(x0, FLOOR, BACK), Vec3::new(x1, CEILING, FRONT)],
    );
}

/// The neck of brick, or the steps, that stands before a roof.
fn gable(s: &mut Site, x: f32, w: f32, [eaves, ridge]: [f32; 2], neck: bool) {
    let n = 6;
    for k in 0..n {
        let y = |k: usize| eaves + (ridge + 0.4 - eaves) * k as f32 / n as f32;
        let wide = if neck {
            [1., 0.62, 0.5, 0.46, 0.42, 0.3][k]
        } else {
            1. - k as f32 / n as f32
        };
        s.block(BRICKS, [x, FRONT - 0.1, wide * w, 0.5], y(k), y(k + 1));
    }
    s.block(TRIM, [x, FRONT + 0.05, w, 0.4], eaves - 0.24, eaves);
    if neck {
        // The sun and the planets, for those who only see the outside.
        s.medal(GOLD, Vec3::new(x - 2.4, 3.95, FRONT + 0.04), Vec2::Y, 0.22);
        for (i, r) in [0.05, 0.07, 0.08, 0.06, 0.14, 0.12].into_iter().enumerate() {
            let at = Vec3::new(x - 1.8 + 0.7 * i as f32, 3.95, FRONT + 0.04);
            s.medal(TRIM, at, Vec2::Y, r);
        }
    }
}

fn panes(s: &mut Site, x: f32, low: &[f32], high: &[f32], door: f32) {
    let mut pane = |u: f32, y: f32, [w, h]: [f32; 2]| {
        let at = Vec3::new(x + u, y, FRONT);
        s.square_pane(
            TRIM,
            at - Vec3::Y * 0.1 + Vec3::Z * 0.02,
            Vec2::Y,
            [w + 0.3, h + 0.25],
        );
        s.square_pane(PANE, at + Vec3::Z * 0.07, Vec2::Y, [w, h]);
        if s.near() {
            let c = at + Vec3::Z * 0.14;
            s.rod(TRIM, c, c + Vec3::Y * h, 0.04);
        }
    };
    for &u in low {
        pane(u, 1.4, [1.2, 2.1]);
    }
    for &u in high {
        pane(u, 4.3, [1.1, 1.6]);
    }
    if x > 0. {
        s.square_pane(OAK, Vec3::new(x + door, 0.64, FRONT), Vec2::Y, [1.1, 2.5]);
    }
}
