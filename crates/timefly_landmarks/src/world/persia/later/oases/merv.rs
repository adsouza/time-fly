//! The tomb of Sultan Sanjar in Merv, 1157: a cube of brick with a gallery round its top and a
//! dome that was turquoise and could be seen a day's ride away. The Mongols burned the town round
//! it in 1221. A fly can go in.
use super::super::super::super::super::parts::hollow_dome;
use super::*;

const HALF: f32 = 13.5;
const WALL: f32 = 14.;
const LOFT: f32 = 19.4;

pub(super) fn tomb(s: &mut Site) {
    let stage = s.phase.unwrap_or("mended");
    let town = stage == "blue";
    let ruin = stage == "burned";
    s.block(
        if town { FLAGS } else { LOESS },
        [0., 0., 62., 62.],
        0.,
        LOW,
    );
    let brick = if ruin { WORN } else { BUFF };
    s.with_finish(Finish::Brick, |s| {
        let door = [3.2, 5.];
        s.room(
            brick,
            [0., 0., 27., 27.],
            5.,
            [0., WALL],
            [door, door, [0.; 2], [0.; 2]],
        );
        // The corners inside turn the square into eight sides under the dome.
        s.room(brick, [0., 0., 19.6, 19.6], 1.5, [WALL, LOFT], [[0.; 2]; 4]);
        if ruin {
            broken_gallery(s);
        } else {
            gallery(s, town);
        }
        dome(s, town, brick);
    });
    s.block(FLAGS, [0., 0., 2.2, 3.4], LOW, LOW + 0.9);
    if town {
        beside(s, false);
    } else if ruin {
        beside(s, true);
    }
}

fn dome(s: &mut Site, blue: bool, brick: Colour) {
    let skin = if blue { TURQUOISE } else { WORN };
    let (r, rise) = if blue { (9.4, 17.) } else { (8.9, 8.6) };
    s.ring(brick, Vec2::ZERO, [8., 9.6], WALL + 1., LOFT + 0.6);
    if !s.near() {
        s.onion(skin, Vec2::ZERO, LOFT, [r, rise], 0.);
        return;
    }
    let (n, rings) = (s.steps(32, 18, 8), s.steps(8, 5, 3));
    hollow_dome(
        &mut s.m,
        Vec2::ZERO,
        0.,
        TAU,
        7.9,
        r,
        LOFT,
        rise,
        n,
        rings,
        skin,
        CREAM,
        BUFF,
        12,
    );
}

/// Arches all round the top of the walls, with a walk behind them.
fn gallery(s: &mut Site, town: bool) {
    for i in 0..4 {
        let out = radial(i, 4);
        s.placed(Vec2::ZERO, facing(out), |s| {
            let gap = 27. / 5.;
            for k in 0..5 {
                let p = Vec2::new((k as f32 - 2.) * gap, HALF - 0.6);
                if s.near() {
                    s.bay(BUFF, p, WALL, [gap - 1.6, 18.2, LOFT], [1.6, 1.], true);
                } else {
                    s.block(BUFF, [p.x, p.y, gap, 1.], WALL, LOFT);
                }
            }
            s.block(FIRED, [0., HALF - 0.6, 27.2, 1.3], LOFT, LOFT + 0.5);
            let blue = if town { TURQUOISE } else { FIRED };
            s.block(blue, [0., HALF + 0.05, 26.4, 0.2], WALL - 1., WALL - 0.3);
        });
    }
}

fn broken_gallery(s: &mut Site) {
    for i in 0..4 {
        let out = radial(i, 4);
        s.placed(Vec2::ZERO, facing(out), |s| {
            for k in 0..s.steps(6, 4, 2) {
                let n = s.steps(6, 4, 2) as f32;
                let h = 1. + 4.6 * spread(i * 5 + k * 3) * spread(k * 7 + 1);
                let p = [27. * ((k as f32 + 0.5) / n - 0.5), HALF - 0.8, 2.4, 1.5];
                s.taper(WORN, p, WALL, WALL + h, [1.7, 1.1]);
            }
        });
    }
}

/// The mosque and the palace it leaned against.
fn beside(s: &mut Site, burned: bool) {
    let halls = [
        [22.5, -12., 16., 26.],
        [22.5, 16., 16., 24.],
        [-22.5, 14., 16., 30.],
    ];
    for (i, at) in halls.into_iter().enumerate() {
        if burned {
            worn_room(s, LOESS, at, 1.4, [0.9, 3.6], i * 9);
        } else {
            s.with_finish(Finish::Plaster, |s| {
                s.block(ADOBE, at, 0., 7. - i as f32);
                s.teeth(ADOBE, at, 7. - i as f32, 3.);
            });
        }
    }
}
