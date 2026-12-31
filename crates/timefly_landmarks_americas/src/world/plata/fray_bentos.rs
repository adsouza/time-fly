//! Fray Bentos. Cows went in at one end and pies came out at the other. `+x` is the river.
use super::*;

const COLD: Colour = [222, 216, 202];
const ZINC: Colour = [150, 156, 158];

pub(super) fn works(s: &mut Site) {
    let phase = s.phase.unwrap_or("museum");
    s.block([170, 158, 142], [0., 0., 112., 64.], 0., 0.62);
    let old = phase == "extract";
    let worn = phase == "quiet";
    // The old brick sheds, where they boiled it.
    for i in 0..4 {
        let z = -26. + 9.6 * i as f32;
        let c = if worn { tone(BRICK, -18) } else { BRICK };
        s.block(c, [-32., z, 40., 9.2], 0., 7.);
        s.ridged(
            if worn { [142, 96, 74] } else { ZINC },
            [-32., z, 41., 9.6],
            6.9,
            2.6,
        );
        s.light(
            LIME,
            Vec3::new(-52.04, 0.6, z),
            Vec2::NEG_X,
            [3.4, 4.4],
            true,
        );
        s.light(
            DARK,
            Vec3::new(-52.1, 0.6, z),
            Vec2::NEG_X,
            [2.6, 3.8],
            true,
        );
        s.medal(DARK, Vec3::new(-52.04, 7.6, z), Vec2::NEG_X, 0.6);
    }
    for i in 0..7 {
        sash(
            s,
            LIME,
            Vec3::new(-49. + 5.6 * i as f32, 2., 7.43),
            Vec2::Y,
            [1.4, 2.4],
        );
        sash(
            s,
            LIME,
            Vec3::new(-49. + 5.6 * i as f32, 2., -30.63),
            Vec2::NEG_Y,
            [1.4, 2.4],
        );
    }
    chimney(
        s,
        Vec2::new(-6., -22.),
        if old { 32. } else { 44. },
        !worn && phase != "museum",
    );
    if old {
        pens(s);
        for i in 0..5 {
            for j in 0..2 {
                s.block(
                    [176, 134, 88],
                    [10. + 3. * i as f32, -24. + 3. * j as f32, 2., 2.],
                    0.6,
                    2. + 0.6 * (i % 2) as f32,
                );
            }
        }
        folk(
            s,
            &[
                (4., 0.),
                (5., 1.),
                (12., -18.),
                (18., 4.),
                (2., 12.),
                (26., -12.),
            ],
            0.62,
        );
        return;
    }
    // The cold store. It's got hardly any windows, because the point is that the outside stays outside.
    let c = if worn { [186, 176, 158] } else { COLD };
    s.block(c, [29., -4., 46., 40.], 0., 26.);
    s.block(tone(c, -26), [29., -4., 46.8, 40.8], 25.2, 26.4);
    s.block(c, [14., -4., 9., 9.], 26.4, 32.);
    for k in 1..6 {
        s.block(
            tone(c, -18),
            [29., -4., 46.3, 40.3],
            4.3 * k as f32,
            4.3 * k as f32 + 0.25,
        );
    }
    for i in 0..9 {
        let x = 8.4 + 5.15 * i as f32;
        s.block(tone(c, -12), [x, -4., 0.7, 40.7], 0., 25.2);
        if i % 3 == 1 {
            for k in 0..5 {
                for side in [-1., 1.] {
                    let q = Vec3::new(x + 2.6, 5.6 + 4.3 * k as f32, -4. + 20.4 * side);
                    pane(
                        s,
                        if worn { DARK } else { PANE },
                        q,
                        Vec2::new(0., side),
                        [1.2, 1.],
                    );
                }
            }
        }
    }
    // A covered bridge for the sides of beef. They went along it hanging up.
    s.block(ZINC, [-1., 2., 14., 3.], 9., 12.);
    for x in [-6., 2.] {
        s.beam(DARK, Vec3::new(x, 0.6, 2.), Vec3::new(x, 9., 2.), 0.3);
    }
    if phase == "anglo" {
        pens(s);
        folk(
            s,
            &[
                (4., 24.),
                (5., 25.),
                (12., 22.),
                (20., 26.),
                (-12., 14.),
                (30., 22.),
                (31., 23.),
                (42., 25.),
                (-24., 13.),
                (-30., 14.),
            ],
            0.62,
        );
        for i in 0..6 {
            s.block(
                [188, 52, 44],
                [20. + 2.4 * i as f32, 20., 1.8, 1.8],
                0.6,
                1.9 + 0.7 * (i % 2) as f32,
            );
        }
    } else if worn {
        for i in 0..7 {
            s.boulder(
                [104, 128, 70],
                Vec2::new(-20. + 10. * i as f32, 20. + 3. * (i % 3) as f32),
                0.5,
                1.1,
            );
        }
        folk(s, &[(6., 24.)], 0.62);
    } else {
        // A tractor engine, with a fence, for people to look at. And a cow, for the cow's side of it.
        s.block([70, 100, 84], [10., 22., 5., 2.], 0.6, 2.4);
        for x in [8.4, 11.6] {
            s.placed(Vec2::new(x, 23.2), 0., |s| {
                s.medal(DARK, Vec3::new(0., 1.6, 0.), Vec2::Y, 0.9)
            });
        }
        cow(s, Vec2::new(20., 23.), 0.4);
        folk(
            s,
            &[
                (10., 26.),
                (11., 26.6),
                (20., 26.),
                (-12., 14.),
                (-13., 15.),
            ],
            0.62,
        );
    }
}

fn chimney(s: &mut Site, p: Vec2, top: f32, smoke: bool) {
    let n = s.steps(16, 12, 8);
    s.block(BRICK, [p.x, p.y, 5., 5.], 0., 5.);
    s.post(
        BRICK,
        p,
        &[
            (2., 5.),
            (1.3, top - 1.4),
            (1.7, top - 1.2),
            (1.7, top - 0.5),
            (1.3, top - 0.4),
            (1.3, top),
        ],
        n,
    );
    s.post(DARK, p, &[(1., top - 0.1), (0., top + 0.02)], n);
    if smoke {
        for i in 0..3 {
            s.boulder(
                [196, 194, 190],
                p + Vec2::new(-1.4, 0.9) * i as f32,
                top + 0.6 - 0.5 * i as f32,
                0.9,
            );
        }
    }
}

/// The cows are waiting. Nobody's told them what for.
fn pens(s: &mut Site) {
    for z in [12., 28.] {
        for y in [1.3, 2.1] {
            s.beam(OAK, Vec3::new(-54., y, z), Vec3::new(-14., y, z), 0.08);
        }
    }
    for i in 0..6 {
        let x = -54. + 8. * i as f32;
        for y in [1.3, 2.1] {
            s.beam(OAK, Vec3::new(x, y, 12.), Vec3::new(x, y, 28.), 0.08);
        }
        for z in [12., 20., 28.] {
            s.beam(OAK, Vec3::new(x, 0.5, z), Vec3::new(x, 2.4, z), 0.13);
        }
    }
    for i in 0..s.steps(15, 10, 5) {
        cow(
            s,
            Vec2::new(
                -51. + 8. * (i % 5) as f32 + 1.2 * (i / 5) as f32,
                14.6 + 4.6 * (i / 5) as f32,
            ),
            0.7 * i as f32,
        );
    }
}

fn cow(s: &mut Site, p: Vec2, turn: f32) {
    let c = [[128, 66, 42], [66, 48, 42], [146, 84, 52]][(10. * turn) as usize % 3];
    let v = Vec2::from_angle(turn);
    let q = |a: f32, b: f32, y: f32| point(p + a * v + b * v.perp(), 0.62 + y);
    s.beam(c, q(-0.8, 0., 1.05), q(0.7, 0., 1.1), 0.36);
    s.beam(c, q(0.7, 0., 1.2), q(1.25, 0., 1.35), 0.2);
    s.beam(LIME, q(1.2, 0., 1.36), q(1.42, 0., 1.28), 0.17);
    for (a, b) in [(-0.7, -0.24), (-0.7, 0.24), (0.6, -0.24), (0.6, 0.24)] {
        s.beam(c, q(a, b, 0.), q(a, b, 0.9), 0.09);
    }
}
