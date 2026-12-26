//! The hilltop of Samaria: Omri's palace, and over it the temple that Herod put up to Augustus in
//! the city he called Sebaste. `+x` runs west and `+z` north, down the great stair.
use super::*;

const ASHLARS: Colour = [214, 198, 162];
const FALLEN: Colour = [186, 170, 136];
const NONE: [f32; 2] = [0., 0.];
/// The temple's middle, and the height of its floor over the court.
const HOUSE: Vec2 = Vec2::new(0., -40.);
const RAISED: f32 = 6.;
/// The court's middle.
const COURT: [f32; 4] = [0., 24., 85., 74.];

pub(super) fn hill(s: &mut Site) {
    s.with_finish(Finish::Stone, |s| match s.phase {
        Some("palace") => palace(s, true),
        Some("burnt") => palace(s, false),
        Some("temple") => temple(s),
        Some("ruin") => ruin(s, false),
        _ => ruin(s, true),
    });
}

/// The kings of Israel's palace on a platform cut from the rock, inside a wall of fine masonry.
fn palace(s: &mut Site, whole: bool) {
    let c = if whole { ASHLARS } else { FALLEN };
    let court = [0., 0., 124., 118.];
    s.block(PATCH, [0., 0., 121., 115.], 0., 0.62);
    if !whole {
        s.rooms_left(c, court, [1, 1], 2., [0., 2.6]);
        s.rooms_left(c, [18., -28., 54., 44.], [5, 4], 1.4, [0.6, 2.2]);
        s.rooms_left(c, [-34., 26., 40., 22.], [6, 2], 1.2, [0.6, 1.6]);
        s.block(c, [40., -49., 5., 1.6], 0.6, 5.4);
        s.strewn(c, [0., 0., 110., 104.], 0.5, s.steps(140, 60, 18), 1.4);
        return;
    }
    s.room(c, court, 2., [0., 5.4], [NONE, NONE, NONE, [4., 4.4]]);
    s.teeth(c, court, 5.4, 2.6);
    // Rooms between two walls all round, as in the hilltop forts of the time.
    for side in [-1., 1.] {
        s.block(ROOF, [side * 57., 0., 8., 114.], 4.2, 4.6);
        s.block(c, [side * 53.4, 0., 1., 106.], 0.6, 4.2);
    }
    s.yard_house(c, [18., -28., 54., 44.], 11., [0.6, 9.]);
    s.teeth(c, [18., -28., 54., 44.], 9., 2.4);
    s.block(c, [38., -40., 14., 14.], 9., 14.);
    s.teeth(c, [38., -40., 14., 14.], 14., 2.2);
    // The storerooms where the tax jars came in, and the house of ivory.
    s.yard_house(MUD, [-34., 26., 40., 24.], 6., [0.6, 4.8]);
    s.yard_house(PLASTER, [-36., -34., 26., 28.], 7., [0.6, 7.]);
    // The pool by the north wall.
    s.block(LIME, [30., 44., 12., 7.], 0.6, 1.5);
    s.block(WATER, [30., 44., 10.6, 5.6], 0.6, 1.52);
    for (x, z) in [(-8., 8.), (8., 30.), (-10., 44.), (48., 10.), (44., 26.)] {
        s.tree(Vec2::new(x, z), 0.6, 6.);
    }
}
const LIME: Colour = [204, 192, 164];

/// The temple of Augustus, which turns its front, eight steps up, to the court.
const TEMPLE: Temple = Temple {
    floor: [32., 23.4],
    columns: [7, 6],
    radius: 0.85,
    height: 14.,
    order: Order::Corinthian,
    steps: (2, 0.4),
    walls: ([-14.4, 9.8], 7.4, 1.4),
    porches: [0., 5.],
    entablature: 3.,
    rise: 3.6,
    tile: CLAY_TILE,
};

/// The court and the high platform behind it.
fn grounds(s: &mut Site, c: Colour) {
    let [x, z, l, w] = COURT;
    s.block(c, [x, z, l, w], 0., 1.2);
    let floor = if s.phase == Some("temple") {
        PATCH
    } else {
        SCRUB
    };
    s.block(floor, [x, z, l - 14., w - 8.], 1.2, 1.3);
    s.block(c, [HOUSE.x, HOUSE.y, 46., 54.], 0., 1.2 + RAISED);
    let foot = Vec3::new(0., 1.2, 0.5);
    s.climb(c, foot, Vec3::new(0., 1.2 + RAISED, -13.), 27., 0.);
    for side in [-1., 1.] {
        s.block(c, [side * 14.6, -6.4, 2., 14.], 0., 1.2 + RAISED);
    }
}

fn temple(s: &mut Site) {
    grounds(s, ASHLARS);
    s.placed(HOUSE, 0.5 * PI, |s| {
        TEMPLE.whole(s, &PLAIN);
        s.m.raise(1.2 + RAISED);
    });
    // Double walks round the court.
    let [x, z, l, w] = COURT;
    let n = s.steps(8, 6, 4);
    for side in [-1., 1.] {
        let out = x + side * 0.5 * l;
        s.block(ASHLARS, [out - side * 0.6, z, 1.2, w], 1.2, 7.4);
        s.block(CLAY_TILE, [out - side * 3.6, z, 7.2, w], 7.4, 8.);
        for i in 0..14 {
            let v = z + (w - 4.) * (i as f32 / 13. - 0.5);
            for d in [3.6, 6.8] {
                let p = Vec2::new(out - side * d, v);
                s.post(
                    MARBLE,
                    p,
                    &[(0.5, 1.2), (0.38, 1.7), (0.34, 6.8), (0.6, 7.4)],
                    n,
                );
            }
        }
    }
    let far = z + 0.5 * w;
    for side in [-1., 1.] {
        s.block(ASHLARS, [side * 24., far - 0.6, 36., 1.2], 1.2, 7.4);
    }
    s.block(ASHLARS, [0., far - 0.6, 12., 1.6], 6.2, 8.6);
    // Augustus in marble, whose broken statue was found by the stair.
    s.block(MARBLE, [0., 6.5, 5., 3.], 1.2, 2.6);
    s.figure(MARBLE, Vec2::new(0., 6.5), 2.6, 4.2);
    // The apsed building to the west, along the slope.
    s.room(
        ASHLARS,
        [36., -42., 14., 30.],
        1.2,
        [0., 8.],
        [NONE, NONE, NONE, [2.6, 4.]],
    );
    s.block(CLAY_TILE, [36., -42., 14.6, 30.6], 8., 8.6);
}

/// What stands: the steps, the platform's stones and low walls among olive trees.
fn ruin(s: &mut Site, dug: bool) {
    if dug {
        grounds(s, FALLEN);
        s.rooms_left(
            FALLEN,
            [HOUSE.x, HOUSE.y, 26., 29.],
            [1, 1],
            1.6,
            [1.2 + RAISED, 1.6],
        );
        s.rooms_left(FALLEN, [36., -42., 14., 30.], [1, 1], 1.4, [0., 2.8]);
        s.rooms_left(FALLEN, [-36., -40., 22., 30.], [4, 4], 1.2, [0., 1.4]);
        s.block(FALLEN, [0., 6.5, 5., 3.], 1.2, 2.4);
        let n = s.steps(12, 8, 5);
        for i in 0..9 {
            let side = if i % 2 == 0 { -1. } else { 1. };
            let p = Vec2::new(side * 38.4, -4. + 7. * i as f32);
            let hi = 1.8 + 2.4 * spread(i + 2);
            s.post(ASHLARS, p, &[(0.5, 1.2), (0.36, 1.7), (0.34, 1.2 + hi)], n);
        }
    } else {
        let [x, z, l, w] = COURT;
        s.block(EARTH, [x, z, l, w], 0., 1.);
        s.taper(EARTH, [HOUSE.x, HOUSE.y, 54., 60.], 0., 6.4, [44., 50.]);
        s.taper(EARTH, [0., -6., 30., 18.], 0., 5., [26., 2.]);
        s.rooms_left(
            FALLEN,
            [HOUSE.x, HOUSE.y, 26., 29.],
            [1, 1],
            1.6,
            [6.4, 2.6],
        );
    }
    s.strewn(FALLEN, [0., 20., 76., 60.], 1., s.steps(70, 30, 10), 1.4);
    // One wall's end that keeps its height.
    s.block(FALLEN, [-12., -53., 1.8, 3.], 6., 11.);
    for i in 0..s.steps(16, 12, 6) {
        let p = Vec2::new(
            78. * (spread(i * 3 + 1) - 0.5),
            14. + 44. * spread(i * 5 + 4),
        );
        if p.x.abs() > 8. {
            s.tree(p, 1., 4. + 1.6 * spread(i));
        }
    }
}
