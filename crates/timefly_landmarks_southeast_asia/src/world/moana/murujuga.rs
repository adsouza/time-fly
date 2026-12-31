//! Murujuga: hills that are heaps of red rock, with nobody having heaped them. A million pictures are on them,
//! and some aren't for everyone, so there aren't any on these. `+z` is the sea.
use super::*;

const RUST: Colour = [156, 82, 58];
const SPINIFEX: Colour = [178, 176, 112];

pub(super) fn heaps(s: &mut Site) {
    let phase = s.phase.unwrap_or("listed");
    s.block([188, 128, 92], [0., 0., 124., 84.], 0., LOW);
    let hills = [
        (Vec2::new(-34., -16.), [24., 17.], 17.),
        (Vec2::new(4., -22.), [22., 14.], 13.),
        (Vec2::new(38., -10.), [19., 21.], 20.),
    ];
    for (k, (c, size, high)) in hills.into_iter().enumerate() {
        // A core, so there's no daylight in the middle, then rocks all over it.
        for (a, b) in [(0.92, 0.), (0.7, 0.3), (0.42, 0.62)] {
            let ring: Vec<Vec2> = shore(size, a).iter().map(|p| *p + c).collect();
            s.polygon(tone(RUST, -44), &ring, 0.3, high * (b + 0.24));
        }
        let n = s.steps(230, 110, 44);
        let fat = if s.near() { 1. } else { 1.4 };
        for i in 0..n {
            let r = (i as f32 / n as f32).sqrt();
            let a = 2.399_963 * i as f32 + k as f32;
            let p = c + Vec2::new(size[0] * r * a.cos(), size[1] * r * a.sin());
            let y = high * (1. - r * r) * 0.9;
            let big = fat * (0.9 + 1.5 * odd(i + 31 * k));
            let col = tone(RUST, 16 * (i as i32 % 4) - 26);
            s.placed(p, 3. * odd(i), |s| {
                s.taper(
                    col,
                    [0., 0., 1.7 * big, 1.2 * big],
                    y - 0.8 * big,
                    y + 0.62 * big,
                    [1.1 * big, 0.8 * big],
                );
            });
        }
        s.block(RUST, [c.x, c.y, 2.6, 2.], high - 1., high + 1.4);
    }
    for i in 0..s.steps(44, 26, 12) {
        let p = Vec2::new(-58. + 116. * odd(i), 12. + 28. * odd(i + 22));
        s.dome_on(SPINIFEX, [p.x, p.y], LOW - 0.1, 0.8 + 0.5 * odd(i), 0.6);
    }
    for (x, z) in [(-14., 6.), (16., 8.), (50., 26.), (-50., 24.)] {
        s.beam(
            [222, 214, 202],
            Vec3::new(x, 0.3, z),
            Vec3::new(x + 0.7, 5., z),
            0.34,
        );
        for q in 0..3 {
            s.boulder(
                [128, 142, 92],
                Vec2::new(x + 1.6 * q as f32 - 1.2, z),
                5. + 0.7 * (q % 2) as f32,
                1.4,
            );
        }
    }
    match phase {
        "fires" => {
            for (x, z) in [(-22., 22.), (10., 20.)] {
                for i in 0..6 {
                    s.boulder(
                        tone(RUST, -30),
                        Vec2::new(x, z) + 0.8 * radial(i, 6),
                        LOW - 0.1,
                        0.3,
                    );
                }
                s.post(
                    [240, 150, 64],
                    Vec2::new(x, z),
                    &[(0.42, LOW), (0., 1.7)],
                    6,
                );
            }
            folk(
                s,
                &[
                    (-24., 22.),
                    (-20.6, 23.4),
                    (-22., 24.6),
                    (8., 20.),
                    (11., 22.),
                    (32., 26.),
                    (-2., 30.),
                ],
                LOW,
            );
        }
        _ => {
            // A walkway, so that no one treads on anybody.
            let path = [(-20., 40.), (-16., 20.), (-6., 6.), (8., 2.), (20., 4.)]
                .map(|(x, z)| Vec2::new(x, z));
            for w in path.windows(2) {
                s.strip([150, 142, 130], [w[0], w[1]], [LOW, 1.2], 1.8);
                for q in [-0.85, 0.85] {
                    let off = q * (w[1] - w[0]).normalize().perp();
                    s.rod(
                        [120, 82, 62],
                        point(w[0] + off, 2.2),
                        point(w[1] + off, 2.2),
                        0.05,
                    );
                    s.rod(
                        [120, 82, 62],
                        point(w[0] + off, 1.),
                        point(w[0] + off, 2.2),
                        0.05,
                    );
                }
            }
            folk(
                s,
                &[(-17., 26.), (-15.6, 19.), (-6., 6.), (7., 2.), (19., 4.)],
                1.2,
            );
        }
    }
}
