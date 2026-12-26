//! The Slave Route monument under Le Morne Brabant. People who had escaped lived on the mountain. Stones
//! from many countries stand in a garden round a middle one, on which somebody breaks a chain.
//!
//! `+x` is east, `+z` south; the mountain rises in the south-east.
use super::*;

const PAVING: Colour = [172, 160, 138];
const DARK: Colour = [74, 72, 74];

pub(super) fn monument(s: &mut Site) {
    s.with_finish(Finish::Stone, |s| {
        let n = s.steps(30, 18, 10);
        s.post(PAVING, Vec2::ZERO, &[(11., 0.), (11., LOW)], n);
        s.post(BASALT, Vec2::ZERO, &[(4.6, LOW), (4.6, 1.1)], n);
        s.post(BASALT, Vec2::ZERO, &[(3.2, 1.1), (3.2, 1.5)], n);
        middle(s);
        for i in 0..9 {
            let a = 0.35 + 0.698 * i as f32;
            let p = Vec2::from_angle(a) * (18. + 3. * (i % 2) as f32);
            s.placed(p, a - 0.5 * PI, |s| country(s, i));
        }
        for i in 0..s.steps(40, 24, 12) {
            let a = std::f32::consts::TAU * i as f32 / 40.;
            if (a - 3.5).abs() > 0.2 {
                s.boulder(BASALT, Vec2::from_angle(a) * 26., 0., 0.8);
            }
        }
    });
    for i in 0..8 {
        let p = Vec2::from_angle(0.7 + 0.785 * i as f32) * 24.;
        if i % 2 == 0 {
            palm(s, p, 7. + 3. * spread(i));
        } else {
            s.tree(p, 0., 5. + 2. * spread(i));
        }
    }
}

/// A slab split by a rising figure with both arms up.
fn middle(s: &mut Site) {
    s.taper(DARK, [-0.9, 0., 1.3, 0.9], 1.5, 5.2, [0.8, 0.6]);
    s.taper(DARK, [1., 0., 1.2, 0.9], 1.5, 4.4, [0.7, 0.6]);
    let line = [
        (0.34, 1.5),
        (0.3, 3.),
        (0.42, 4.1),
        (0.16, 4.45),
        (0.24, 4.75),
        (0., 5.05),
    ];
    s.post([112, 106, 104], Vec2::new(0., 0.5), &line, s.steps(9, 6, 5));
    for side in [-1., 1.] {
        s.rod(
            [112, 106, 104],
            Vec3::new(0.3 * side, 4.05, 0.5),
            Vec3::new(1.05 * side, 5.7, 0.55),
            0.13,
        );
        for k in 0..s.steps(4, 2, 0) {
            let y = 5.6 - 0.22 * k as f32;
            s.block(DARK, [1.08 * side, 0.55, 0.16, 0.16], y - 0.16, y);
        }
    }
}

/// One country's stone: a slab, a pillar, a pair of heads or a ring, by turns.
fn country(s: &mut Site, i: usize) {
    let c = [BASALT, CORAL, [150, 112, 92]][i % 3];
    s.block(PAVING, [0., 0., 3., 2.4], 0., LOW);
    match i % 4 {
        0 => {
            s.taper(c, [0., 0., 1.5, 0.6], LOW, 3.4, [1., 0.4]);
            s.roundel(DARK, [0., 0.32], &[(0.4, 2.4)]);
        }
        1 => {
            for x in [-0.5, 0.5] {
                let line = [(0.3, LOW), (0.24, 1.9), (0.34, 2.2), (0.3, 2.7), (0., 3.)];
                s.post(c, Vec2::new(x, 0.), &line, s.steps(9, 6, 5));
            }
        }
        2 => s.post(
            c,
            Vec2::ZERO,
            &[(0.55, LOW), (0.3, 2.), (0.5, 2.3), (0.2, 3.6), (0., 3.8)],
            s.steps(8, 6, 4),
        ),
        _ => {
            let n = s.steps(12, 8, 6);
            for k in 0..n {
                let on = |k: usize| {
                    let r = radial(k, n);
                    Vec3::new(1. * r.x, 1.75 + r.y, 0.)
                };
                s.rod(c, on(k), on(k + 1), 0.22);
            }
        }
    }
}
