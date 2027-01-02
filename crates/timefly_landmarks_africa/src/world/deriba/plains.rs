//! Three very big parks in Sudan. You could walk about in one for a week and only meet the same gazelle.
use super::*;

/// Al Hassania. It's black hills and white sand and something very small and quick.
pub(super) fn hassania(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [140., 124.];
    let bed = |p: Vec2| (p.y - 16. * (0.026 * p.x).sin()).abs();
    let hills = [
        (-78., -66., 30.),
        (-20., -84., 22.),
        (70., -60., 34.),
        (92., 70., 24.),
        (-92., 64., 22.),
    ];
    let hill = |p: Vec2| {
        hills
            .iter()
            .map(|&(x, z, r)| 0.6 * r * ease(r, 0.2 * r, p.distance(Vec2::new(x, z))))
            .fold(0., f32::max)
    };
    // There's a pool at the bottom of the big hill. It's the only one, so it's very well known.
    let pool = |p: Vec2| ((p - Vec2::new(66., -22.)) / Vec2::new(15., 8.)).length();
    let high =
        |p: Vec2| LOW + (0.8 + 0.9 * ease(8., 18., bed(p)) + hill(p)) * ease(0.96, 1.25, pool(p));
    ground(s, half, [116, 102], high, |p, y, _| {
        if y < LOW + 0.12 {
            return [62, 112, 108];
        }
        let c = mix(sand(p), [82, 70, 66], ease(0.3, 2.4, hill(p)));
        mix([232, 214, 180], c, ease(7., 14., bed(p)))
    });
    for i in 0..14 {
        let p = Vec2::new(-80. + 160. * odd(i), -26. + 60. * odd(i + 30));
        let b = Beast {
            coat: [222, 178, 126],
            size: [0.95, 0.62, 0.3],
            horns: 0.32,
        };
        beast(s, b, p, 0.4 + odd(i), high(p));
    }
    for i in 0..s.steps(26, 26, 12) {
        let x = -124. + 248. * i as f32 / 26.;
        let side = if i % 2 == 0 { 1. } else { -1. };
        let p = Vec2::new(x, 16. * (0.026 * x).sin() + side * (12. + 7. * odd(i)));
        thorn(s, p, high(p), 4. + 2.6 * odd(i));
    }
    if now {
        for i in 0..5 {
            let p = Vec2::new(8. + 6. * i as f32, 48. - 1.6 * i as f32);
            camel(s, p, 0.2, high(p));
        }
        folk(
            s,
            &[(2., 50.), (4., 51.), (38., 42.)],
            high(Vec2::new(4., 50.)),
        );
    }
    let top = Vec2::new(70., -60.);
    s.boulder([92, 78, 72], top, high(top) - 1., 3.);
}

/// Dinder. Those are called mayas, and they're ponds the river forgot, and they're where everybody goes.
pub(super) fn dinder(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [132., 118.];
    // A pond with a bend in it, like a river that's been cut off.
    let pond = |p: Vec2| {
        let q = p - Vec2::new(0., -48.);
        ((q.length() - 62.) / 13.)
            .abs()
            .max(ease(-10., -40., q.y) * 3.)
    };
    let high = |p: Vec2| {
        LOW + 1.5 * ease(0.9, 1.9, pond(p)) + 0.2 * slow(p, 0.05) * ease(1.6, 3., pond(p))
    };
    ground(s, half, [110, 98], high, |p, y, _| {
        if y < LOW + 0.14 {
            return [102, 132, 116];
        }
        let straw = mix([196, 182, 106], [166, 162, 86], 0.5 + 0.8 * slow(p, 0.05));
        mix([106, 156, 66], straw, ease(1.4, 3.4, pond(p)))
    });
    for i in 0..16 {
        let p = Vec2::new(-34. + 68. * odd(i), -50. + 34. * odd(i + 20));
        let b = Beast {
            coat: [[176, 126, 82], [122, 96, 76]][i % 2],
            size: [1.5, 1., 0.5],
            horns: 0.6,
        };
        beast(s, b, p, TAU * odd(i + 2), high(p));
    }
    for i in 0..3 {
        let p = Vec2::new(72. + 4. * i as f32, -24. + 5. * i as f32);
        beast(s, LION, p, 3.2 + 0.3 * i as f32, high(p));
    }
    for i in 0..if now { 0 } else { 7 } {
        let p = Vec2::new(-98. + 9. * i as f32, 40. + 6. * odd(i));
        elephant(s, p, 0.2, high(p), [1., 0.9, 0.5][i % 3]);
    }
    for i in 0..if now { 0 } else { 4 } {
        let p = Vec2::new(30. + 9. * i as f32, 52. + 5. * odd(i));
        giraffe(s, p, 4., high(p));
    }
    for i in 0..s.steps(110, 46, 0) {
        let a = 0.1 + 2.94 * odd(i);
        let p = Vec2::new(0., -48.) + Vec2::from_angle(a) * (62. + 20. * (odd(i + 300) - 0.5));
        bird(
            s,
            [[240, 236, 228], [72, 72, 82], [206, 196, 182]][i % 3],
            p,
            6. * odd(i + 5),
            LOW - 0.1,
            [0.9, 0.5][i % 2],
        );
    }
    for i in 0..3 {
        let a = 0.7 + 0.8 * i as f32;
        croc(
            s,
            Vec2::new(0., -48.) + Vec2::from_angle(a) * 75.,
            a + FRAC_PI_2,
            LOW + 0.5,
        );
    }
    if now {
        for i in 0..4 {
            let p = Vec2::new(-90. + 11. * i as f32, 64.);
            hut(s, p, high(p) - 0.1, 2.8);
        }
        folk(
            s,
            &[(-80., 54.), (-76., 53.), (-70., 55.)],
            high(Vec2::new(-76., 54.)),
        );
    }
    let top = Vec2::new(-56., -92.);
    thorn(s, top, high(top), 11.);
    for i in 0..s.steps(56, 56, 24) {
        let p = Vec2::from_angle(2.4 * i as f32) * Vec2::new(116., 102.) * (0.78 + 0.2 * odd(i));
        if p.y < 30. || p.x.abs() > 102. {
            thorn(s, p, high(p), 5. + 4. * odd(i));
        }
    }
}

/// Al Radom. It's where one sort of wood turns into another sort, with a river in so nobody argues about it.
pub(super) fn radom(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [132., 118.];
    let bed = |p: Vec2| (p.y - 22. * (0.024 * p.x).sin()).abs();
    let high =
        |p: Vec2| LOW + 2.6 * ease(13., 24., bed(p)) + 0.3 * slow(p, 0.05) * ease(24., 40., bed(p));
    ground(s, half, [110, 98], high, |p, y, _| {
        if y < LOW + 0.14 {
            return [116, 122, 92];
        }
        let c = mix([146, 166, 76], [176, 156, 86], 0.5 + 0.8 * slow(p, 0.05));
        mix([216, 192, 146], c, ease(0.5, 2.4, y - LOW))
    });
    for i in 0..5 {
        let x = -50. + 13. * i as f32;
        let p = Vec2::new(x, 22. * (0.024 * x).sin() + 5. * odd(i));
        if now {
            croc(s, p, TAU * odd(i), LOW);
        } else {
            hippo(s, p, TAU * odd(i), LOW);
        }
    }
    // Ants made those. Well, termites. They're taller than people and nobody's given them a plan.
    for i in 0..14 {
        let p = Vec2::new(-112. + 224. * odd(i), -100. + 190. * odd(i + 40));
        if bed(p) > 28. && p.length() < 112. {
            let y = high(p);
            s.taper(
                [176, 112, 76],
                [p.x, p.y, 2.2, 2.],
                y - 0.3,
                y + 1.6 + 1.6 * odd(i + 9),
                [0.6, 0.5],
            );
        }
    }
    for i in 0..if now { 7 } else { 22 } {
        let p = Vec2::new(-70. + 90. * odd(i), 52. + 26. * odd(i + 20));
        let b = Beast {
            coat: [72, 58, 52],
            size: [2.3, 1.4, 0.8],
            horns: 0.5,
        };
        beast(s, b, p, 5. + odd(i), high(p));
    }
    for i in 0..if now { 0 } else { 6 } {
        let p = Vec2::new(40. + 8. * i as f32, -44. - 6. * odd(i));
        elephant(s, p, 2.6, high(p), [1., 0.9, 0.5][i % 3]);
    }
    for i in 0..if now { 10 } else { 2 } {
        let p = Vec2::new(56. + 12. * (i % 4) as f32, 46. + 12. * (i / 4) as f32);
        hut(s, p, high(p) - 0.1, 2.6);
    }
    if now {
        for i in 0..9 {
            let p = Vec2::new(40. + 40. * odd(i), 34. + 8. * odd(i + 20));
            cow(s, p, TAU * odd(i), high(p), i);
        }
    }
    folk(
        s,
        &[(52., 40.), (54., 41.), (60., 38.)],
        high(Vec2::new(54., 40.)),
    );
    let n = if now { 90 } else { 150 };
    super::super::lofty::wood(s, half, n, 13., high, |p| {
        bed(p) < 22. || p.y > 30. && p.y < 88. && p.x > -84.
    });
}
