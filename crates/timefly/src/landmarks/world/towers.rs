//! Broadcast structures. Keep the skyline open between the legs, even in the far model.
use super::*;

pub(super) fn sutro_tower(s: &mut Site) {
    let levels = [
        (34., 0.),
        (26., 45.),
        (19., 91.),
        (16., 138.),
        (18., 184.),
        (27., 227.),
    ];
    for i in 0..3 {
        let leg = |j, (r, y)| point(radial(j, 3) * r, y);
        for (k, ab) in levels.windows(2).enumerate() {
            let (a, b) = (leg(i, ab[0]), leg(i, ab[1]));
            let (c, d) = (leg(i + 1, ab[0]), leg(i + 1, ab[1]));
            let paint = if k % 2 == 0 { RED } else { WHITE };
            s.beam(paint, a, b, 2.4);
            s.beam(paint, b, d, 1.8);
            if s.near() {
                s.rod(paint, a, d, 0.62);
                s.rod(paint, c, b, 0.62);
            }
            if s.full() {
                s.rod(WHITE, a.lerp(b, 0.5), c.lerp(d, 0.5), 0.45);
            }
        }
        let base = leg(i, levels[5]);
        for j in 0..7 {
            let v = Vec3::Y * (71. / 7.);
            s.beam(
                if j % 2 == 0 { RED } else { WHITE },
                base + v * j as f32,
                base + v * (j + 1) as f32,
                1.5 - 0.12 * j as f32,
            );
        }
    }
}
pub(super) fn canton_tower(s: &mut Site) {
    // Straight members between elliptical rings rotated relative to one another.
    let n = s.steps(24, 16, 10);
    let node = |i, t: f32| {
        let a = TAU * i as f32 / n as f32;
        let p = Vec2::from_angle(a) * Vec2::new(40., 29.);
        let q = Vec2::from_angle(a + 2.42) * Vec2::new(26., 20.);
        point(p.lerp(q, t), 454. * t)
    };
    s.turn(
        GLASS,
        [0., 0.],
        &[(10., 0.), (9., 315.), (14., 380.), (20., 433.), (18., 451.)],
    );
    for i in 0..n {
        s.beam(WHITE, node(i, 0.), node(i, 1.), 1.);
        let rows = s.steps(44, 19, 7);
        for j in 0..=rows {
            let t = j as f32 / rows as f32;
            s.rod(METAL, node(i, t), node(i + 1, t), 0.62);
            if s.full() && j > 0 {
                s.rod(METAL, node(i, t), node(i + 1, t - 1. / rows as f32), 0.32);
            }
        }
    }
    s.turn(
        METAL,
        [0., 0.],
        &[(22., 449.), (23., 454.), (5., 455.), (3., 516.), (1., 600.)],
    );
}
