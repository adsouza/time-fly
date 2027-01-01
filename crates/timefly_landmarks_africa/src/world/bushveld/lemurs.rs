//! Madagascar, down the wet side, where lunch is poisonous and they've decided to have it anyway.
use super::*;

/// By the Namorona at Ranomafana. The river comes down along `x` in steps, and `-z` is north.
pub(super) fn ranomafana(s: &mut Site) {
    let phase = s.phase.unwrap_or("station");
    let brook = |p: Vec2| p.y - 30. - 9. * (0.035 * p.x).sin();
    let step =
        |x: f32| 3. * ease(-62., -58., x) + 3.4 * ease(-10., -6., x) + 3. * ease(44., 48., x);
    let high = |p: Vec2| {
        let d = brook(p).abs();
        step(p.x) * ease(16., 9., d)
            + ease(9., 16., d) * 9.4
            + 2.4 * ease(8., 13., d)
            + 0.55 * (d - 62.).max(0.)
    };
    ground(s, [150., 124.], [104, 86], high, |p, _, steep| {
        let d = brook(p).abs();
        if d < 9. {
            if steep > 0.4 { LIME } else { [122, 122, 98] }
        } else if d < 14. {
            [142, 132, 122]
        } else {
            FLOOR
        }
    });
    // Rocks for the river to go round.
    for i in 0..s.steps(40, 26, 12) {
        let x = -110. + 220. * odd(i + 3);
        let p = Vec2::new(x, 30. + 9. * (0.035 * x).sin() + 18. * odd(i + 103) - 9.);
        s.boulder([112, 106, 102], p, high(p) + 0.5, 0.8 + 1.3 * odd(i + 203));
    }
    let open = |p: Vec2| (p / Vec2::new(33., 16.)).length();
    let grove = Vec2::new(46., -14.);
    forest(
        s,
        [150., 124.],
        170,
        |p| high(p) + 0.3,
        |p| brook(p).abs() < 13. || open(p) < 1. || p.distance(grove) < 12.,
    );
    let lemur = |s: &mut Site, p: Vec2, y: f32| {
        if s.near() {
            let c = [222, 152, 72];
            s.boulder(c, p, y, 0.24);
            s.boulder([242, 196, 112], p + Vec2::new(0.14, 0.), y + 0.3, 0.16);
            s.rod(
                c,
                Vec3::new(p.x - 0.2, y, p.y),
                Vec3::new(p.x - 0.4, y - 0.8, p.y),
                0.06,
            );
        }
    };
    for i in 0..s.steps(64, 36, 14) {
        let a = grove + Vec2::from_angle(TAU * odd(i + 4)) * (10. * odd(i + 104).sqrt());
        let lean = Vec2::from_angle(TAU * odd(i + 204)) * 2.4;
        let (y, h) = (high(a) + 0.4, 9. + 5. * odd(i + 304));
        s.beam(
            [122, 152, 72],
            Vec3::new(a.x, y - 0.4, a.y),
            Vec3::new(a.x + lean.x, y + h, a.y + lean.y),
            0.12,
        );
        s.boulder([132, 166, 82], a + lean, y + h, 1.1);
        if i % 7 == 2 {
            lemur(s, a + 0.3 * lean + Vec2::new(0.2, 0.2), y + 0.3 * h);
        }
    }
    let g = high(Vec2::ZERO) + LOW - 0.1;
    match phase {
        "found" => {
            for (x, z) in [(-16., 0.), (-10., -4.), (-3., -5.)] {
                tent(s, [206, 122, 62], Vec2::new(x, z), g);
            }
            s.ridged([92, 122, 142], [-10., 5., 7., 4.], g + 2., 1.);
            for (x, z) in [(-13., 3.4), (-7., 3.4), (-7., 6.6), (-13., 6.6)] {
                s.block(OAK, [x, z, 0.16, 0.16], g - 0.4, g + 2.1);
            }
            folk(s, &[(30., -10.), (28.6, -8.), (-9., 5.)], g);
        }
        // It goes down the hill a floor at a time, with grass on its head.
        "station" => {
            for (i, (x, w)) in [(-14., 18.), (2., 16.), (16., 12.)].into_iter().enumerate() {
                let top = g + 3.4 * (3 - i) as f32;
                s.block([172, 142, 116], [x, -3., w, 12.], g - 0.8, top);
                s.block([112, 142, 78], [x, -3., w - 1., 11.], top - 0.2, top + 0.3);
                if s.near() {
                    for f in 0..3 - i {
                        let y = g + 3.4 * f as f32;
                        s.block([92, 116, 128], [x, 3., w - 2.4, 0.2], y + 0.9, y + 2.5);
                    }
                }
            }
            folk(s, &[(22., 6.), (24., 5.4), (30., -8.), (31.4, -9.)], g);
        }
        _ => {}
    }
}
