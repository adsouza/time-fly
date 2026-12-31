//! La Isabelica, a coffee farm up in the clouds near Santiago. A man from Haiti owned it, and he owned the
//! people who did the work too. `-x` looks at the drying floors.
use super::*;

const LIMED: Colour = [214, 204, 180];
const FLOOR: Colour = [190, 180, 160];

pub(super) fn farm(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let burnt = phase == "burnt";
    house(s, burnt);
    // The drying floors, with a low wall round each so that the beans stay in.
    for (i, (x, z)) in [(-30., -13.), (-30., 13.), (-54., -13.), (-54., 13.)]
        .into_iter()
        .enumerate()
    {
        let y = if x < -40. { 0.7 } else { 1.5 };
        s.block(OLD_WALL, [x, z, 23., 25.], 0., y);
        s.block(FLOOR, [x, z, 22., 24.], y - 0.05, y + 0.08);
        for side in [-1., 1.] {
            s.block(OLD_WALL, [x, z + 12.2 * side, 23., 0.6], y, y + 0.4);
            s.block(OLD_WALL, [x + 11.2 * side, z, 0.6, 25.], y, y + 0.4);
        }
        if phase == "coffee" {
            // Coffee, red when it's new and brown when it's dry.
            let c: Colour = [[150, 54, 44], [128, 84, 54], [104, 74, 52], [150, 54, 44]][i];
            for k in 0..4 {
                s.block(c, [x - 7.6 + 5. * k as f32, z, 3.4, 19.], y, y + 0.24);
            }
        }
    }
    mill(s, phase);
    if phase == "coffee" {
        for i in 0..3 {
            hut(s, [2. + 9. * i as f32, 38., 6.4, 4.4], 0., 2.2);
        }
        for (x, z) in [
            (-28., -8.),
            (-33., -16.),
            (-52., 10.),
            (-50., -18.),
            (-26., 18.),
        ] {
            let y = if x < -40. { 0.8 } else { 1.6 };
            s.figure([226, 220, 204], Vec2::new(x, z), y, 1.65);
            s.beam(
                OAK,
                point(Vec2::new(x + 0.4, z), y + 1.1),
                point(Vec2::new(x + 1.6, z + 0.6), y + 0.2),
                0.04,
            );
        }
        s.figure([52, 58, 84], Vec2::new(-9.4, 0.), 1., 1.75);
    }
    // Coffee bushes on the slope, under tall trees so that they don't get too much sun.
    let n = s.steps(12, 8, 5);
    for i in 0..n {
        for j in 0..4 {
            let p = Vec2::new(
                -62. + 100. * i as f32 / (n - 1) as f32,
                -34. - 5. * j as f32,
            );
            s.boulder([64, 104, 58], p, 0., 1.3);
        }
    }
    for (x, z, h) in [
        (-58., -44., 15.),
        (-30., -54., 17.),
        (4., -46., 16.),
        (30., -52., 18.),
        (34., 22., 16.),
        (26., 46., 15.),
        (-70., 30., 14.),
    ] {
        s.tree(Vec2::new(x, z), 0., if burnt { 0.7 * h } else { h });
    }
    if phase == "now" {
        folk(s, &[(-14., 6.), (-15., 7.), (-20., -4.), (8., 24.)], 1.6);
    }
}

/// Two floors: the machines and the coffee below and the family above. There's a ditch round it and one way in.
fn house(s: &mut Site, burnt: bool) {
    let c = [4., 0., 22., 17.];
    s.block(OLD_WALL, [4., 0., 27., 22.], 0., 1.);
    if burnt {
        s.rooms_left(LIMED, c, [3, 2], 0.8, [0.9, 6.4]);
        for i in 0..5 {
            s.beam(
                DARK,
                Vec3::new(-4. + 4. * i as f32, 1.2, -5.),
                Vec3::new(-1. + 4. * i as f32, 3.4, 4.),
                0.2,
            );
        }
        return;
    }
    s.block(LIMED, c, 0.9, 7.6);
    s.hipped(TILES, [4., 0., 25.6, 20.6], [7.2, 11.6]);
    for side in [-1., 1.] {
        let v = Vec2::new(0., side);
        for i in 0..5 {
            let x = -4.4 + 4.2 * i as f32;
            s.light(DARK, Vec3::new(x, 1.1, 8.52 * side), v, [1.7, 2.3], false);
            s.light(OAK, Vec3::new(x, 4.4, 8.52 * side), v, [1.4, 2.3], false);
        }
    }
    for z in [-5.6, -2.8, 2.8, 5.6] {
        s.light(
            OAK,
            Vec3::new(-7.02, 4.4, z),
            Vec2::NEG_X,
            [1.4, 2.3],
            false,
        );
        s.light(
            DARK,
            Vec3::new(-7.02, 1.1, z),
            Vec2::NEG_X,
            [1.7, 2.3],
            false,
        );
    }
    s.light(
        OAK,
        Vec3::new(-7.04, 4.2, 0.),
        Vec2::NEG_X,
        [1.7, 2.8],
        false,
    );
    // The little bridge up to the only door.
    s.block(OAK, [-10., 0., 6.2, 1.8], 3.9, 4.1);
    s.stairs([-15.4, 0., 5., 1.8], 1.4, 4.);
    s.post(
        [150, 116, 66],
        Vec2::new(-6., -7.),
        &[(0.34, 6.4), (0.2, 6.9), (0., 7.)],
        6,
    );
}

/// The round mill, where a mule pulls a wheel along a trough to get the skins off.
fn mill(s: &mut Site, phase: &str) {
    let p = [30., -8.];
    s.ring(OLD_WALL, p.into(), [3.6, 5.2], 0., 0.9);
    s.ring(DARK, p.into(), [4., 4.8], 0.8, 0.94);
    s.post(OAK, p.into(), &[(0.24, 0.), (0.2, 3.)], 6);
    if phase != "burnt" {
        s.beam(
            OAK,
            Vec3::new(p[0], 1.6, p[1]),
            Vec3::new(p[0], 1.6, p[1] + 7.6),
            0.12,
        );
        s.placed(Vec2::new(p[0], p[1] + 4.4), 0., |s| {
            s.medal(OAK, Vec3::new(0.14, 1.6, 0.), Vec2::X, 0.85);
            s.medal(OAK, Vec3::new(-0.14, 1.6, 0.), Vec2::NEG_X, 0.85);
        });
    }
    if phase == "coffee" {
        super::portobelo::mule(s, Vec2::new(p[0] - 0.8, p[1] + 7.4), 0., Vec2::NEG_X, None);
    }
}
