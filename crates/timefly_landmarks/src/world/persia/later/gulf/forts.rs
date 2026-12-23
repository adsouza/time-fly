//! Forts of the pearl coast: the great one of the kings of Hormuz and the Portuguese on the mound of
//! old Dilmun, the little one the pearling boats sailed from, and the last, which guards an empty
//! town in Qatar.
use super::*;

const CORAL_WALL: Colour = [206, 182, 142];
const CORAL_OLD: Colour = [186, 162, 124];
const SEA_WALL: Colour = [222, 208, 178];

/// Qal'at al-Bahrain. `+x` is east, `+z` south. The outline follows the map.
const WALLS: [[f32; 2]; 10] = [
    [-84., 47.],
    [-10., 62.],
    [16., 36.],
    [64., 6.],
    [80., -14.],
    [64., -34.],
    [22., -48.],
    [-20., -50.],
    [-76., -44.],
    [-78., 10.],
];
const TELL: f32 = 3.;

pub(super) fn bahrain(s: &mut Site) {
    let stage = s.phase.unwrap_or("now");
    let c = if stage == "bastions" {
        CORAL_WALL
    } else {
        CORAL_OLD
    };
    let line = WALLS.map(Vec2::from);
    // The dry moat's far bank, the bank under the wall, and the court.
    s.polygon(DUST, &line.map(|p| p * 1.02), 0., TELL);
    let ruined = stage == "ruin";
    let mut k = 0;
    each_side(&line, |a, b, _| {
        k += 1;
        if ruined {
            worn_wall(s, c, [a, b], 3.2, [3.6, 8.], k);
        } else {
            rampart(s, c, [a, b], [0., 10.], 4.2, 0.);
            parapet(s, c, [a, b], 10.);
        }
    });
    let high = if ruined { 0.62 } else { 1. };
    // The corner bastions, arrowheads with flat tops for cannon.
    for ([x, z], turn, r) in [
        ([-86., 53.], 2.45, 15.),
        ([-79., -46.], -2.4, 13.),
        ([88., 4.], 0.1, 15.),
    ] {
        s.placed(Vec2::new(x, z), turn, |s| {
            let head = [
                [-r, -0.62 * r],
                [0.3 * r, -0.86 * r],
                [1.05 * r, 0.],
                [0.3 * r, 0.86 * r],
                [-r, 0.62 * r],
            ];
            let head = head.map(Vec2::from);
            s.polygon(c, &head, 0., 11.4 * high);
            if !ruined {
                each_side(&head, |a, b, _| parapet(s, c, [a, b], 11.4));
            }
        });
    }
    let n = s.steps(22, 13, 8);
    for ([x, z], r, h) in [
        ([24., 44.], 8.5, 11.),
        ([0., 64.], 7., 19.),
        ([20., -50.], 6., 11.),
    ] {
        let h = h * high;
        s.post(
            c,
            Vec2::new(x, z),
            &[(r, 0.), (0.9 * r, h), (0.9 * r, h + 1.)],
            n,
        );
    }
    keep(s, c, high, ruined);
}

/// A low wall along the outer edge of a wall's top, with gaps for guns.
fn parapet(s: &mut Site, c: Colour, [a, b]: [Vec2; 2], y: f32) {
    if !s.near() {
        return;
    }
    let way = b - a;
    s.placed(0.5 * (a + b), way.y.atan2(way.x), |s| {
        let n = (way.length() / 4.2).max(1.) as usize;
        let l = way.length() / n as f32;
        for i in 0..n {
            let x = l * (i as f32 + 0.5) - 0.5 * way.length();
            s.block(c, [x, 0., 0.72 * l, 0.7], y, y + 1.2);
        }
    });
}

/// The older fort inside, its keep, the stables and the arch the visitors photograph.
fn keep(s: &mut Site, c: Colour, high: f32, ruined: bool) {
    s.block(c, [-12., 22., 20.5, 20.], TELL, TELL + 11.5 * high);
    s.block(c, [-40., 4., 26., 12.], TELL, TELL + 6. * high);
    s.block(c, [-34., -26., 34., 9.], TELL, TELL + 5. * high);
    s.block(c, [24., -8., 22.5, 10.5], TELL, TELL + 4.6 * high);
    for [a, b] in [
        [[-62., 30.], [-22., 30.]],
        [[-62., 30.], [-60., -30.]],
        [[-14., -40.], [10., -20.]],
        [[36., 4.], [56., -16.]],
    ] {
        let ends = [Vec2::from(a), Vec2::from(b)];
        worn_wall(
            s,
            c,
            ends,
            1.4,
            [TELL + 1.2, TELL + if ruined { 2.6 } else { 5. }],
            31,
        );
    }
    if !ruined {
        s.teeth(c, [-12., 22., 20.5, 20.], TELL + 11.5, 2.2);
        for (x, z) in [(-30., 12.), (-44., 12.), (6., 16.)] {
            s.bay(
                c,
                Vec2::new(x, z),
                TELL,
                [3., TELL + 4.2, TELL + 5.6],
                [2.4, 1.4],
                true,
            );
        }
    }
    if s.near() {
        let ends = [Vec2::new(-51., 10.), Vec2::new(-29., 10.)];
        s.blind(NIGHT, ends, Vec2::Y, 5, [TELL + 0.4, 1.8, 3. * high]);
        s.panel(NIGHT, Vec2::new(-1.8, 22.), Vec2::X, [2.2, 3.6], TELL);
    }
}

/// Qal'at Bu Mahir. `+x` is east, `+z` south, over the sea.
pub(super) fn bu_mahir(s: &mut Site) {
    let stage = s.phase.unwrap_or("now");
    let c = if stage == "ruin" { CORAL_OLD } else { SEA_WALL };
    s.block(DUST, [0., 0., 52., 58.], 0., LOW);
    let corner = [[-20., -22.], [20., -22.], [20., 22.], [-20., 22.]].map(Vec2::from);
    match stage {
        "fort" => {
            each_side(&corner, |a, b, _| rampart(s, c, [a, b], [0., 5.], 1.6, 0.7));
            for p in corner {
                drum(s, c, p, 4.8, [0., 8.]);
            }
            s.block(c, [0., -14., 26., 8.], 0., 4.);
            s.panel(TIMBER, Vec2::new(0., 22.8), Vec2::Y, [2.2, 3.], LOW);
        }
        "ruin" => {
            for i in 0..4 {
                worn_wall(s, c, [corner[i], corner[(i + 1) % 4]], 1.5, [0.8, 2.6], i);
                let n = s.steps(14, 9, 6);
                s.post(
                    c,
                    corner[i],
                    &[(5., 0.), (4., 1.9 + 1.6 * spread(i)), (0., 2.4)],
                    n,
                );
            }
        }
        _ => {
            // One tower, a stair of rooms behind it, and the low line of the rest.
            drum(s, c, corner[3] + Vec2::new(6., -4.), 4.9, [0., 7.6]);
            s.placed(Vec2::new(-10., -1.), 0.42, |s| {
                rampart(
                    s,
                    c,
                    [Vec2::new(-2.3, -14.), Vec2::new(-2.3, 14.)],
                    [0., 4.4],
                    0.9,
                    0.6,
                );
                rampart(
                    s,
                    c,
                    [Vec2::new(2.3, -14.), Vec2::new(2.3, 14.)],
                    [0., 4.4],
                    0.9,
                    0.6,
                );
                s.block(c, [0., 0., 4.4, 27.], 0., 3.4);
                for z in [-9., 0., 9.] {
                    s.panel(TIMBER, Vec2::new(2.75, z), Vec2::X, [1.1, 2.1], LOW);
                }
            });
            for i in 0..3 {
                worn_wall(s, c, [corner[i], corner[(i + 1) % 4]], 1.3, [0.9, 1.1], i);
            }
            // The boardwalk where the pearling path begins.
            s.block(TIMBER, [4., 26., 40., 3.4], 0., 0.9);
        }
    }
}

/// Al Zubarah Fort. A square with three round towers and one square one. `+x` is east of south.
pub(super) fn zubarah(s: &mut Site) {
    const HALF: f32 = 11.4;
    let c = CORAL_WALL;
    s.block(DUST, [0., 0., 46., 46.], 0., LOW);
    let corner = [[-HALF, -HALF], [HALF, -HALF], [HALF, HALF], [-HALF, HALF]].map(Vec2::from);
    s.with_finish(Finish::Plaster, |s| {
        each_side(&corner, |a, b, _| {
            rampart(s, c, [a, b], [0., 6.2], 1.3, 1.1)
        });
        let court = [0., 0., 13., 13.];
        ring(s, c, [0., 0., 22.6, 22.6], court, [0., 4.6]);
        for (i, p) in corner.into_iter().enumerate() {
            let q = p * 1.12;
            if i == 0 {
                s.taper(c, [q.x, q.y, 6.4, 6.4], 0., 9.4, [5.6, 5.6]);
                s.block(c, [q.x, q.y, 6.6, 6.6], 7.6, 9.6);
                s.teeth(c, [q.x, q.y, 6.6, 6.6], 9.6, 1.3);
            } else {
                drum(s, c, q, 3.4, [0., 9.2]);
            }
        }
    });
    s.panel(TIMBER, Vec2::new(0., HALF + 0.6), Vec2::Y, [2.2, 2.9], LOW);
    s.block(FLAGS, [0., 0., 13., 13.], 0., LOW + 0.1);
    if s.near() {
        for side in [-1., 1.] {
            let ends = [Vec2::new(-6.5, side * 6.5), Vec2::new(6.5, side * 6.5)];
            s.blind(NIGHT, ends, Vec2::new(0., -side), 3, [LOW, 1.2, 2.2]);
            for x in [-5., 5.] {
                let p = Vec2::new(x, side * (HALF + 0.42));
                s.panel(NIGHT, p, Vec2::new(0., side), [0.3, 0.8], 3.8);
            }
        }
    }
    s.room(c, [2.6, 1.6, 2., 2.], 0.4, [0., 1.5], [[0., 0.]; 4]);
}
