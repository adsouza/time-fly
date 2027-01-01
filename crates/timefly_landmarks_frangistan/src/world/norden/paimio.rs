//! Paimio, a hospital for people whose lungs were ill, before there were pills for it. The cure was to lie
//! outside, so it's mostly balconies. `+x` runs along the rooms, a little north of east; `+z` is the sun.
use super::*;

const WALL: Colour = [240, 238, 230];
const RAIL: Colour = [226, 150, 92];
const GREY: Colour = [168, 170, 170];

pub(super) fn hospital(s: &mut Site) {
    let open = s.phase == Some("air");
    rooms(s);
    balconies(s, open);
    middle(s);
    behind(s);
    for (i, (x, z)) in [
        (-60., 24.),
        (-44., 32.),
        (-22., 28.),
        (4., 34.),
        (28., 30.),
        (66., 30.),
        (80., 8.),
        (-66., -10.),
        (-64., -40.),
        (60., -44.),
        (74., -26.),
    ]
    .into_iter()
    .enumerate()
    {
        pine(s, Vec2::new(x, z), 17. + (i * 3 % 5) as f32, i);
    }
    folk(s, &[(-6., 18.), (-7., 19.), (20., 20.), (-14., -44.)], 0.62);
    if !open {
        folk(s, &[(-12., -46.), (6., -40.)], 0.62);
    }
}

/// The long thin block of bedrooms, seven floors, with one big window each to the south.
fn rooms(s: &mut Site) {
    let c = [-10., 0., 78., 8.6];
    s.block(GREY, [-10., 0., 78.4, 9.], 0., 1.);
    s.block(WALL, c, 0.9, 23.6);
    s.block(GREY, [-10., 0., 78.6, 9.2], 23.5, 23.9);
    if s.near() {
        for k in 0..6 {
            let y = 1.8 + 3.6 * k as f32;
            for x in crate::world::facade::bays(76., 19) {
                s.square_pane(PANE, Vec3::new(-10. + x, y, 4.34), Vec2::Y, [2.6, 2.]);
            }
            s.block(PANE, [-10., -4.32, 74., 0.1], y + 0.3, y + 1.7);
        }
    }
    // The deck on the roof, with a thin lid.
    s.block(WALL, [-10., -2.4, 78., 3.], 23.8, 26.6);
    s.block(WALL, [-10., 0., 78.4, 7.4], 26.5, 26.9);
    for x in crate::world::facade::bays(76., 13) {
        s.block(WALL, [-10. + x, 3.2, 0.3, 0.3], 23.8, 26.6);
    }
    s.beam(
        RAIL,
        Vec3::new(-49., 24.8, 4.3),
        Vec3::new(29., 24.8, 4.3),
        0.08,
    );
}

/// The wing of balconies, turned a bit to catch the sun, where everybody lay in rows under blankets.
fn balconies(s: &mut Site, open: bool) {
    s.placed(Vec2::new(29., 0.), 0.26, |s| {
        for k in 0..7 {
            let y = 0.6 + 3.55 * k as f32;
            s.block(WALL, [14.4, 0., 28.8, 5.6], y, y + 0.35);
            s.block(WALL, [14.4, -2.6, 28.8, 0.4], y, y + 3.6);
            if k == 6 {
                break;
            }
            if open {
                s.block(WALL, [14.4, 2.7, 28.8, 0.16], y + 0.3, y + 1.1);
                s.beam(
                    RAIL,
                    Vec3::new(0.2, y + 1.35, 2.7),
                    Vec3::new(28.6, y + 1.35, 2.7),
                    0.07,
                );
                if s.near() {
                    for i in 0..9 {
                        let x = 2.4 + 3. * i as f32;
                        s.block([222, 214, 196], [x, 0.4, 0.8, 2.], y + 0.7, y + 0.95);
                        s.block([176, 92, 74], [x, 0.8, 0.8, 1.1], y + 0.94, y + 1.1);
                        s.block([224, 180, 150], [x, -0.4, 0.3, 0.3], y + 0.95, y + 1.2);
                    }
                }
            } else {
                // Later on they put glass in and made them into rooms.
                s.block(WALL, [14.4, 2.6, 28.8, 0.3], y + 0.3, y + 1.3);
                s.block(PANE, [14.4, 2.6, 28.8, 0.24], y + 1.25, y + 3.2);
                s.block(WALL, [14.4, 2.6, 28.8, 0.3], y + 3.1, y + 3.6);
            }
        }
        for x in [0.4, 7.2, 14.4, 21.6, 28.4] {
            s.block(WALL, [x, -0.6, 0.5, 0.8], 0., 22.);
        }
    });
}

/// The stairs and lift, and the front door under its bent roof.
fn middle(s: &mut Site) {
    s.block(WALL, [-6., -12., 12., 16.], 0., 25.4);
    s.block(PANE, [-12.1, -12., 0.1, 3.], 3., 23.);
    s.square_pane(PANE, Vec3::new(-6., 2., -20.04), Vec2::NEG_Y, [6., 20.]);
    let ring: Vec<Vec2> = [
        (-13., -20.),
        (1., -20.),
        (3., -23.),
        (2., -27.),
        (-3., -29.),
        (-8., -27.6),
        (-12., -28.6),
        (-15., -25.),
    ]
    .map(Vec2::from)
    .to_vec();
    s.polygon(WALL, &ring, 3.9, 4.3);
    for p in [(-12., -26.), (0., -26.), (-5., -27.)] {
        s.block(GREY, [p.0, p.1, 0.3, 0.3], 0., 4.);
    }
    s.square_pane(OAK, Vec3::new(-6., 0.6, -20.08), Vec2::NEG_Y, [3., 2.6]);
}

/// The wing with the dining room and its high windows, the boiler house, and one tall chimney.
fn behind(s: &mut Site) {
    s.placed(Vec2::new(-24., -27.), 0.5, |s| {
        let c = [-6., 0., 34., 12.];
        s.block(WALL, c, 0., 13.);
        s.block(GREY, [-6., 0., 34.4, 12.4], 12.9, 13.2);
        if s.near() {
            for x in crate::world::facade::bays(32., 8) {
                s.square_pane(PANE, Vec3::new(-6. + x, 5., 6.04), Vec2::Y, [3., 6.4]);
                for y in [1.6, 5.2, 8.8] {
                    s.square_pane(PANE, Vec3::new(-6. + x, y, -6.04), Vec2::NEG_Y, [2.4, 1.7]);
                }
            }
        }
    });
    s.placed(Vec2::new(8., -42.), 0.9, |s| {
        let c = [0., 0., 26., 11.];
        s.block(WALL, c, 0., 9.);
        s.block(GREY, [0., 0., 26.4, 11.4], 8.9, 9.2);
        glaze(s, None, c, &[1.6, 5.2], [2., 1.8, 3.4]);
    });
    let p = Vec2::new(24., -34.);
    s.post(
        WALL,
        p,
        &[(1.4, 0.), (1.1, 34.), (0., 34.1)],
        s.steps(12, 8, 6),
    );
    s.post(
        DARK,
        p,
        &[(1.15, 33.), (1.12, 34.4), (0., 34.5)],
        s.steps(12, 8, 6),
    );
}
