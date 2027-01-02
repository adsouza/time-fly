//! Two flat places with a lot of thinking in.
use super::*;

/// Nahalal. Somebody drew a circle and said, everybody gets a slice. So nobody's house is at the end. Every house is next
/// door but one to every other house, if you go round long enough.
pub(super) fn nahalal(s: &mut Site) {
    let now = s.phase == Some("now");
    let (inner, outer) = (150., 205.);
    let half = [400., 400.];
    const SLICES: usize = 60;
    let high = |p: Vec2| LOW + 2.6 * ease(396., 372., p.length());
    ground(s, half, [110, 110], high, |p, _, _| {
        let r = p.length();
        if r < outer + 46. {
            return mix([122, 156, 82], [146, 166, 92], 0.5 + 0.9 * slow(p, 0.05));
        }

        mix([146, 152, 86], [136, 126, 86], 0.5 + 0.9 * slow(p, 0.03))
    });
    let y = LOW + 2.6;
    let crop: [Colour; 5] = [
        [146, 102, 74],
        [126, 156, 72],
        [206, 182, 102],
        [96, 136, 66],
        [172, 122, 86],
    ];
    for i in 0..SLICES {
        let (a, b) = (
            i as f32 * TAU / SLICES as f32,
            (i as f32 + 0.93) * TAU / SLICES as f32,
        );
        let line = [(a, outer + 46.), (a, 366.), (b, 366.), (b, outer + 46.)]
            .map(|(a, r)| r * Vec2::from_angle(a));
        s.polygon(crop[(i * 7) % 5], &line, y - 1., y + 0.56);
    }
    // The lane round the middle. Laid down in bits, so it's round.
    let n = s.steps(60, 40, 20);
    for i in 0..n {
        let (a, b) = (
            TAU * i as f32 / n as f32,
            TAU * (i as f32 + 1.06) / n as f32,
        );
        for (r, w) in [(inner, 6.), (360., 5.)] {
            span(
                s,
                [206, 190, 156],
                w,
                [r * Vec2::from_angle(a), r * Vec2::from_angle(b)],
                [y - 1., y + 0.66],
            );
        }
    }
    for i in 0..8 {
        let d = Vec2::from_angle(TAU * i as f32 / 8. + 0.2);
        span(
            s,
            [206, 190, 156],
            4.,
            [46. * d, 148. * d],
            [y - 1., y + 0.57],
        );
    }
    let white: Colour = [236, 230, 214];
    for i in 0..SLICES {
        let a = TAU * (i as f32 + 0.5) / SLICES as f32;
        let p = (inner + 20.) * Vec2::from_angle(a);
        let bit = odd(i);
        s.placed(p, a + 0.5 * PI, |s| {
            if now || i % 3 > 0 {
                s.block(
                    tone(white, -(8. * bit) as i32),
                    [0., 0., 9., 8.],
                    y - 1.,
                    y + 3.4,
                );
                s.ridged(
                    tone(TILE, (16. * bit) as i32 - 8),
                    [0., 0., 10., 9.],
                    y + 3.35,
                    2.4,
                );
                s.light(
                    SHADE,
                    Vec3::new(1.6, y + 1., 4.04),
                    Vec2::Y,
                    [1.2, 1.5],
                    false,
                );
            } else {
                // Some of them are still a tent.
                s.taper([232, 226, 206], [0., 0., 5., 6.], y, y + 3.2, [0.3, 5.6]);
            }
        });
        // The cows live behind. They've got a slice as well.
        let (m, l) = if now {
            (48., 44. + 20. * bit)
        } else {
            (26., 11.)
        };
        s.placed((inner + 20. + m) * Vec2::from_angle(a), a, |s| {
            let roof: Colour = if now { [206, 208, 206] } else { TILE };
            s.block(tone(white, -12), [0., 0., l, 8.], y - 1., y + 3.);
            s.ridged(roof, [0., 0., l + 1., 9.], y + 2.95, 1.8);
        });
        if s.near() && i % 2 == 0 {
            let a = a + 0.04;
            cow(
                s,
                (inner + if now { 34. } else { 62. }) * Vec2::from_angle(a),
                a + bit,
                y,
                i,
            );
        }
    }
    // The middle. It's for everybody: the school, the hall, the milk, and the tower with the water in.
    for (i, (x, z, l, w, h)) in [
        (-34., -22., 46., 13., 6.),
        (30., -36., 13., 40., 6.),
        (26., 26., 34., 20., 8.),
        (-30., 34., 24., 14., 5.),
    ]
    .into_iter()
    .enumerate()
    {
        s.block(tone(white, -3 * i as i32), [x, z, l, w], y - 1., y + h);
        s.taper(
            TILE,
            [x, z, l + 1., w + 1.],
            y + h - 0.05,
            y + h + 3.,
            [(l - w * 0.8).max(0.5), (w - l * 0.8).max(0.5)],
        );
        for k in 0..(l / 5.) as usize {
            s.light(
                SHADE,
                Vec3::new(
                    x - 0.5 * l + 2.6 + 4.9 * k as f32,
                    y + 1.4,
                    z + 0.5 * w + 0.04,
                ),
                Vec2::Y,
                [1.6, 2.2],
                false,
            );
        }
    }
    for k in 0..4 {
        let d = 2.6 * Vec2::from_angle(0.25 * PI + 0.5 * PI * k as f32);
        s.beam(
            [196, 192, 182],
            point(d, y - 0.5),
            point(0.9 * d, y + 11.),
            0.6,
        );
    }
    s.post(
        white,
        Vec2::ZERO,
        &[(3.8, y + 10.8), (3.8, y + 15.), (0.4, y + 16.4)],
        12,
    );
    crowd(s, if now { 24 } else { 30 }, [0., 4., 90., 30.], y);
    for i in 0..s.steps(150, 90, 24) {
        let a = 2.4 * i as f32;
        let r = 60. + 76. * odd(i + 31);
        let p = r * Vec2::from_angle(a);
        let big = if now {
            7. + 4. * odd(i)
        } else {
            3. + 1.4 * odd(i)
        };
        if p.x.abs() < 54. && p.y.abs() < 58. {
            continue;
        }
        bush(s, p, y, big, i);
    }
    bush(s, Vec2::new(-70., 70.), y, 19., 1);
}

/// The Hula. It's a lake that somebody pulled the plug out of, and then they were sorry, and they put a bit back.
pub(super) fn hula(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [260., 220.];
    let pond = |p: Vec2| {
        let a = p.y.atan2(p.x);
        (p / Vec2::new(172., 156.)).length() + 0.09 * (3. * a + 1.).sin() + 0.05 * (7. * a).sin()
    };
    let high = move |p: Vec2| {
        let side = ease(256., 236., p.x.abs()) * ease(216., 196., p.y.abs());
        LOW + side * 1.6 * ease(0.96, 1.04, pond(p))
    };
    ground(s, half, [150, 128], high, |p, y, _| {
        if y < LOW + 0.5 {
            return mix([72, 122, 132], [102, 152, 150], 0.5 + 0.9 * slow(p, 0.025));
        }
        mix([96, 142, 70], [136, 162, 84], 0.5 + 0.9 * slow(p, 0.05))
    });
    // Papyrus. It's what paper was before it was paper.
    for i in 0..s.steps(560, 260, 60) {
        let a = 2.4 * i as f32;
        let p = Vec2::from_angle(a) * Vec2::new(172., 156.) * (0.62 + 0.36 * odd(i + 7));
        if !(0.52..1.03).contains(&pond(p)) || (p.x > 20. && p.y.abs() < 34.) {
            continue;
        }
        let h = 2.6 + 1.6 * odd(i);
        let w = 2.4 + 1.6 * odd(i + 9);
        s.post(
            tone([86, 136, 62], (i as i32 * 5) % 17 - 8),
            p,
            &[
                (0.45 * w, LOW - 0.1),
                (0.75 * w, LOW + 0.6 * h),
                (0.85 * w, LOW + 0.85 * h),
                (0.3, LOW + 1.1 * h),
            ],
            5,
        );
    }
    for i in 0..if now { 7 } else { 12 } {
        // Water buffalo. They go in up to the nose and they stay there, like it's a job.
        let p = Vec2::new(-20. - 90. * odd(i), -40. + 80. * odd(i + 20));
        beast(
            s,
            Beast {
                coat: [72, 66, 66],
                size: [2.3, 1.3, 0.9],
                horns: 0.5,
            },
            p,
            6. * odd(i + 3),
            LOW - 0.9,
        );
    }
    if now {
        // A path on stilts, so you can go and look and the frogs don't have to get up.
        let way = [
            (250., 20.),
            (150., 12.),
            (110., -22.),
            (40., -18.),
            (6., 14.),
        ]
        .map(Vec2::from);
        for i in 0..4 {
            span(
                s,
                [166, 136, 102],
                2.6,
                [way[i], way[i + 1]],
                [LOW + 1.1, LOW + 1.5],
            );
            for k in 0..8 {
                let p = way[i].lerp(way[i + 1], k as f32 / 8.);
                s.beam(OAK, point(p, LOW - 1.), point(p, LOW + 1.2), 0.25);
            }
        }
        let p = way[4];
        for k in 0..4 {
            let d = 2.4 * Vec2::from_angle(0.25 * PI + 0.5 * PI * k as f32);
            s.beam(OAK, point(p + d, LOW - 1.), point(p + d, LOW + 10.), 0.35);
        }
        s.block([166, 136, 102], [p.x, p.y, 5., 5.], LOW + 7., LOW + 7.4);
        s.taper(
            [146, 116, 82],
            [p.x, p.y, 6., 6.],
            LOW + 10.,
            LOW + 11.8,
            [0.4, 0.4],
        );
        crowd(s, 6, [130., 12., 30., 1.6], LOW + 1.5);
        // And the cranes. They were only going to stop for lunch.
        for i in 0..s.steps(90, 60, 0) {
            let p = Vec2::new(120. + 90. * odd(i), 66. + 60. * odd(i + 100));
            crane(s, p, high(p), 6. * odd(i + 7));
        }
        for i in 0..14 {
            let t = i as f32 - 6.5;
            bird(
                s,
                [152, 154, 158],
                Vec2::new(-60. + 5. * t.abs(), 6. * t),
                0.,
                LOW + 15.,
                0.,
            );
        }
    } else {
        // Houses made of mats. If you want to move, you roll it up.
        for i in 0..14 {
            let p = Vec2::new(
                198. + 20. * (i % 2) as f32 + 6. * odd(i + 2),
                -84. + 25. * (i / 2) as f32,
            );
            let y = high(p);
            s.placed(p, 0.3 * odd(i), |s| {
                s.block([206, 182, 122], [0., 0., 10., 5.6], y - 0.5, y + 2.3);
                s.ridged([176, 152, 96], [0., 0., 11., 6.6], y + 2.25, 1.9);
                s.light(SHADE, Vec3::new(0., y, 2.84), Vec2::Y, [1.1, 1.8], false);
            });
        }
        crowd(s, 18, [208., -4., 30., 150.], LOW + 1.6);
        for i in 0..5 {
            let p = Vec2::new(20. + 24. * i as f32, -30. + 60. * odd(i));
            s.placed(p, 3. * odd(i), |s| {
                s.taper(
                    [176, 152, 96],
                    [0., 0., 4., 0.9],
                    LOW - 0.1,
                    LOW + 0.5,
                    [5.6, 1.4],
                );
            });
            crowd(s, 1, [p.x, p.y, 0.5, 0.5], LOW + 0.4);
        }
    }
    bush(s, Vec2::new(-226., 180.), LOW + 1.5, 15., 1);
}

/// A crane, standing about on its thin legs.
fn crane(s: &mut Site, p: Vec2, y: f32, a: f32) {
    let c: Colour = [156, 158, 162];
    s.placed(p, a, |s| {
        s.beam(
            [72, 70, 72],
            Vec3::new(0., y - 0.1, 0.),
            Vec3::new(0., y + 0.7, 0.),
            0.1,
        );
        s.taper(c, [-0.1, 0., 0.8, 0.34], y + 0.66, y + 1., [0.5, 0.2]);
        s.beam(
            [62, 62, 66],
            Vec3::new(0.3, y + 0.85, 0.),
            Vec3::new(0.5, y + 1.5, 0.),
            0.1,
        );
        s.block([196, 62, 52], [0.56, 0., 0.2, 0.1], y + 1.44, y + 1.56);
    });
}
