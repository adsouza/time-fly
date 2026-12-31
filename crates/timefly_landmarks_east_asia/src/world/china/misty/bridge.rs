//! Guanyin Bridge, at the foot of Lushan. A hundred and seven stones that have been leaning on each other
//! since 1014. It goes along `x`, and the stream comes down from `-z`.
use super::*;

const STONE: Colour = [172, 162, 144];
const HALF: f32 = 12.2;
const WIDE: f32 = 4.94;
const SPAN: f32 = 10.33;
/// How far the stream's bed is under the deck.
const DEEP: f32 = 10.7;

pub(super) fn arch(s: &mut Site) {
    let phase = s.phase.unwrap_or("old");
    let top = DEEP + LOW;
    // The banks, which the bridge is stuck between.
    for side in [-1., 1.] {
        s.placed(Vec2::new(side * 24.6, 0.), 0., |s| {
            s.crag(
                &[GREY_BRICK, LEAF, tone(LEAF, 8)],
                &[
                    (ring([19.6, 30.], 1., 4), -2.),
                    (ring([18.6, 27.], 1., 9), 0.6 * top),
                    (ring([15.4, 23.], 1., 13), top - 0.2),
                ],
                3.4,
                0.04,
            );
        });
        s.block(
            STONE,
            [
                side * 0.5 * (HALF + 0.5 * SPAN + 6.),
                0.,
                HALF + 6. - 0.5 * SPAN,
                WIDE,
            ],
            0.,
            top - 0.6,
        );
    }
    s.block([112, 142, 138], [0., 0., 22., 62.], 0., LOW);
    for i in 0..s.steps(30, 16, 6) {
        let z = -30. + 60. * odd(i + 30);
        if z.abs() > 4. {
            s.boulder(
                tone(GREY_BRICK, 9 * (i as i32 % 3)),
                Vec2::new(-5. + 10. * odd(i), z),
                LOW,
                0.5 + 0.9 * odd(i + 60),
            );
        }
    }
    // Seven rows of blocks side by side, each cut to hook into the next.
    let n = s.steps(15, 11, 7);
    let rows = s.steps(7, 7, 1);
    let r = 0.5 * SPAN;
    let spring = top - 0.95 - r;
    let on = |k: f32, i: usize| {
        let a = PI * i as f32 / n as f32;
        Vec2::new(-k * a.cos(), spring + k * a.sin())
    };
    for row in 0..rows {
        let w = WIDE / rows as f32;
        let z0 = -0.5 * WIDE + w * row as f32;
        let gap = if rows > 1 { 0.03 } else { 0. };
        for i in 0..n {
            let c = tone(STONE, 10 * ((i + 2 * row) as i32 % 3) - 10);
            let [a, b, d, e] = [on(r, i), on(r, i + 1), on(r + 0.94, i + 1), on(r + 0.94, i)];
            let q = |v: Vec2, z: f32| Vec3::new(v.x, v.y, z);
            let [lo, hi] = [z0 + gap, z0 + w - gap];
            let inward = q(-0.5 * (a + b) + Vec2::Y * 2. * spring, 0.);
            face(
                s.m.part(c),
                &[q(a, lo), q(b, lo), q(b, hi), q(a, hi)],
                inward - Vec3::Y * spring,
            );
            for (z, out) in [(lo, Vec3::NEG_Z), (hi, Vec3::Z)] {
                face(s.m.part(c), &[q(a, z), q(b, z), q(d, z), q(e, z)], out);
            }
            // What's over the arch, up to the road.
            if row == 0 {
                for (z, out) in [(-0.5 * WIDE, Vec3::NEG_Z), (0.5 * WIDE, Vec3::Z)] {
                    let t = top - 0.55;
                    let up = [q(e, z), q(d, z), Vec3::new(d.x, t, z), Vec3::new(e.x, t, z)];
                    face(s.m.part(tone(STONE, -16)), &up, out);
                }
            }
        }
    }
    s.block(
        tone(STONE, 8),
        [0., 0., 2. * HALF + 12., WIDE + 0.3],
        top - 0.6,
        top,
    );
    for z in [-0.5 * WIDE, 0.5 * WIDE] {
        s.block(STONE, [0., z, 2. * HALF, 0.22], top, top + 0.7);
        for i in 0..s.steps(9, 7, 4) {
            let k = (s.steps(9, 7, 4) - 1) as f32;
            s.block(
                STONE,
                [HALF * (2. * i as f32 / k - 1.), z, 0.34, 0.34],
                top,
                top + 1.05,
            );
        }
    }
    for i in 0..s.steps(16, 9, 5) {
        let side = if i.is_multiple_of(2) { -1. } else { 1. };
        let z = -22. + 44. * odd(i + 90);
        if z.abs() > 4.5 {
            s.tree(
                Vec2::new(side * (13. + 9. * odd(i + 50)), z),
                0.8 * top,
                9. + 6. * odd(i + 120),
            );
        }
    }
    match phase {
        "new" => folk(s, &[(-2., 0.6), (0.6, -0.4), (2., 0.5)], top),
        "poets" => {
            // They've come to drink the water, which is the sixth best there is. There was a list.
            pavilion(s, top);
            folk(s, &[(17., 9.), (18.4, 10.4), (1., 0.)], top - 0.1);
        }
        _ => {
            pavilion(s, top);
            folk(
                s,
                &[(-6., 0.4), (-4., -0.6), (0., 0.3), (5., 0.2), (6., -0.8)],
                top,
            );
        }
    }
}

fn pavilion(s: &mut Site, y: f32) {
    let p = Vec2::new(19., 9.);
    s.block(GRANITE, [p.x, p.y, 6., 6.], y - 1.4, y - 0.05);
    for (a, b) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
        s.post(
            RED,
            p + 2.1 * Vec2::new(a, b),
            &[(0.17, y - 0.1), (0.17, y + 3.)],
            6,
        );
    }
    s.swept_roof(GREY_TILE, p, Vec2::splat(3.4), 0.1, [y + 2.9, 2.2]);
}
