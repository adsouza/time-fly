//! The mission of Jalpan in the Sierra Gorda. The Pame people built it and carved the front, and there's a
//! rabbit and a double-headed eagle on it, because nobody told them not to.
use super::*;

const OCHRE: Colour = [206, 134, 82];
const YELLOW: Colour = [230, 194, 122];
const RED_WALL: Colour = [186, 98, 72];
const FRONT: f32 = -20.;

pub(super) fn mission(s: &mut Site) {
    let now = s.phase == Some("now");
    let c = if s.phase == Some("left") {
        [tone(OCHRE, -26), tone(YELLOW, -40)]
    } else {
        [OCHRE, YELLOW]
    };
    body(s, [c[1], c[0]], [FRONT + 2., 21.], [0., 6.4], 11.);
    body(s, [c[1], c[0]], [6., 17.], [0., 9.6], 11.);
    dome(s, [c[1], c[0]], Vec2::new(11.5, 0.), 4.8, [11.6, 2., 4.6]);
    s.block(c[0], [FRONT + 1., 0., 3., 12.8], 0., 14.);
    Front {
        x: FRONT - 0.5,
        z: 0.,
        wide: 5.6,
        rows: &[5.8, 11., 14.6],
        stone: c[1],
        columns: 3,
    }
    .build(s);
    carving(s, c, now);
    Tower {
        at: Vec2::new(FRONT + 2.6, 9.),
        half: 2.9,
        foot: 11.,
        wall: c[0],
        trim: c[1],
        tiers: &[Tier(2.5, 5., 1), Tier(1.9, 4., 1)],
        bells: true,
        cap: (c[1], 2.6),
    }
    .build(s);
    // The friars' yard on the south side, with its arches.
    let wall = if s.phase == Some("left") {
        [196, 178, 150]
    } else {
        LIME
    };
    for q in [
        [0., 37., 34., 5.],
        [-15., 26., 5., 20.],
        [15., 26., 5., 20.],
        [0., 15., 34., 5.],
    ] {
        s.block(wall, q, 0., 5.);
        cornice(s, RED_WALL, q, 5.);
    }
    for i in 0..5 {
        s.light(
            DARK,
            Vec3::new(-10. + 5. * i as f32, 0.6, 34.4),
            Vec2::NEG_Y,
            [2.6, 3.6],
            false,
        );
        s.light(
            DARK,
            Vec3::new(-17.6, 0.6, 18. + 4. * i as f32),
            Vec2::NEG_X,
            [2.4, 3.6],
            false,
        );
    }
    s.post(
        PAVING,
        Vec2::new(0., 26.),
        &[(1.5, 0.), (1.5, 0.9), (0.4, 1.), (0.3, 2.2), (0., 2.4)],
        8,
    );
    yard(s);
    if s.phase != Some("left") {
        folk(
            s,
            &[(-28., 2.), (-29., 3.), (-32., -6.), (-40., 4.), (-41., 5.)],
            0.63,
        );
    }
}

/// Leaves, grapes, corn and an eagle with two heads.
fn carving(s: &mut Site, c: [Colour; 2], clock: bool) {
    let x = FRONT - 1.3;
    if s.full() {
        for i in 0..15 {
            for j in 0..9 {
                let [z, y] = [-5.2 + 0.74 * i as f32, 1.2 + 1.36 * j as f32];
                if z.abs() < 1.9 || (i + j) % 2 == 1 {
                    continue;
                }
                s.block(c[0], [x + 0.35, z, 0.24, 0.36], y, y + 0.5);
            }
        }
        for side in [-1., 1.] {
            s.rod(
                DARK,
                Vec3::new(x, 2.6, side * 4.4),
                Vec3::new(x, 3.6, side * 4.8),
                0.13,
            );
            s.rod(
                DARK,
                Vec3::new(x, 2.6, side * 4.4),
                Vec3::new(x, 3.6, side * 4.),
                0.13,
            );
            s.block(DARK, [x, side * 4.4, 0.3, 0.7], 2., 2.8);
        }
    }
    if clock {
        s.block(YELLOW, [x, 0., 0.3, 2.6], 11.2, 14.4);
        s.medal(LIME, Vec3::new(x - 0.18, 12.9, 0.), Vec2::NEG_X, 1.1);
        s.medal(DARK, Vec3::new(x - 0.22, 12.9, 0.), Vec2::NEG_X, 0.14);
    }
}

/// The churchyard in front, with a low wall and a cross.
fn yard(s: &mut Site) {
    for side in [-1., 1.] {
        s.block(RED_WALL, [-44., 20. * side, 46., 0.8], 0., 1.8);
        s.block(RED_WALL, [-67., 11.6 * side, 0.8, 17.], 0., 1.8);
        s.block(OCHRE, [-67., 3. * side, 1.4, 1.4], 0., 5.);
    }
    s.arch_bay(OCHRE, [-67., 0., 4.6, 1.4], 3., 2., 6.);
    s.block(PAVING, [-43., 0., 46., 5.], 0., 0.63);
    s.block(PAVING, [-44., 0., 2.6, 2.6], 0., 1.4);
    cross(s, Vec2::new(-44., 0.), 1.3, 3.4);
    for (x, z) in [(-58., -13.), (-56., 13.), (-34., -14.), (-34., 13.)] {
        laurel(s, Vec2::new(x, z), 6.);
    }
}
