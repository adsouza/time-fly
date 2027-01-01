//! Three places where the ground stops and you've got to be careful.
use super::*;

/// A dragon tree. If you cut it, it bleeds. It's only sap, but it's very good at it.
fn dragon(s: &mut Site, p: Vec2, lo: f32, h: f32) {
    let bark: Colour = [172, 162, 146];
    s.post(bark, p, &[(0.1 * h, lo - 0.8), (0.06 * h, lo + 0.5 * h)], 7);
    let n = s.steps(7, 5, 3);
    let fork = Vec3::new(p.x, lo + 0.48 * h, p.y);
    for i in 0..n {
        let a = Vec2::from_angle(TAU * i as f32 / n as f32 + h);
        let end = fork + Vec3::new(0.3 * h * a.x, 0.3 * h, 0.3 * h * a.y);
        s.beam(bark, fork, end, 0.05 * h);
        let q = Vec2::new(end.x, end.z);
        s.post(
            tone([92, 126, 96], if i % 2 == 0 { 8 } else { -6 }),
            q,
            &[
                (0.05 * h, end.y - 0.02 * h),
                (0.19 * h, end.y + 0.06 * h),
                (0., end.y + 0.16 * h),
            ],
            7,
        );
    }
    s.post(
        [102, 136, 102],
        p,
        &[
            (0.05 * h, lo + 0.76 * h),
            (0.22 * h, lo + 0.86 * h),
            (0., lo + h),
        ],
        7,
    );
}

/// The dragon trees on Jbel Imzi. The valley's at `+z`.
pub(super) fn ajgal(s: &mut Site) {
    let found = s.phase == Some("found");
    let wall = |p: Vec2| {
        let w = p.y + 5. * (0.07 * p.x).sin() + 2. * (0.19 * p.x).sin();
        ease(22., 13., w) + ease(-6., -16., w) + ease(-36., -46., w)
    };
    let high =
        |p: Vec2| LOW + 0.6 + 12. * wall(p) + 5. * ease(40., -90., p.y) + 0.5 * slow(p, 0.09);
    ground(s, [112., 98.], [112, 96], high, |p, y, steep| {
        let c = mix([142, 132, 82], [176, 142, 102], 0.5 + 0.8 * slow(p, 0.07));
        let band = if (1.3 * y).sin() > 0. { 9 } else { -9 };
        mix(c, tone([172, 116, 86], band), 1.7 * steep - 0.3)
    });
    for i in 0..s.steps(46, 34, 20) {
        let row = (i % 3) as f32;
        let x = -98. + 196. * odd(i);
        let z = [4., -26., -58.][i % 3] + 6. * (odd(i + 50) - 0.5) - 5. * (0.07 * x).sin();
        let p = Vec2::new(x, z);
        if row > 0. || x.abs() > 9. {
            dragon(s, p, high(p), 6. + 5. * odd(i + 90));
        }
    }
    let p = Vec2::new(0., 3.);
    dragon(s, p, high(p), 13.);
    for i in 0..26 {
        let p = Vec2::new(-104. + 208. * odd(i + 300), 42. + 48. * odd(i + 340));
        bush(s, p, high(p), 4.5, i);
    }
    let y = high(Vec2::new(0., 30.));
    if found {
        folk(s, &[(-3., 31.), (1., 32.), (4., 30.)], y);
        folk(s, &[(7., 4.)], high(Vec2::new(7., 4.)));
        tent(
            s,
            [226, 186, 92],
            Vec2::new(18., 42.),
            high(Vec2::new(18., 42.)),
        );
        s.rod(
            [236, 226, 206],
            Vec3::new(7., high(Vec2::new(7., 4.)) + 0.9, 4.6),
            Vec3::new(5., y + 0.5, 28.),
            0.05,
        );
    } else {
        folk(s, &[(2.2, 3.6)], high(Vec2::new(2.2, 3.6)));
        // Somebody's painted some goats on a rock, with the tree. Not the tree with the goats.
        s.taper(
            [206, 176, 142],
            [-12., 34., 9., 3.],
            y - 0.6,
            y + 4.4,
            [7., 2.4],
        );
        for (x, v) in [(-14.4, 1.4), (-12.2, 2.3), (-10.2, 1.2)] {
            let at = Vec3::new(x, y + v, 35.56);
            s.patch([156, 42, 36], at, Vec2::Y, [-0.7, 0.7], [0., 0.5]);
            s.patch([156, 42, 36], at, Vec2::Y, [0.5, 1.], [0.4, 0.9]);
        }
        folk(s, &[(-12., 38.), (-9.4, 38.6)], y);
    }
}

/// A monk seal, asleep, which is what they mostly do.
fn seal(s: &mut Site, p: Vec2, turn: f32, lo: f32, k: f32) {
    let c: Colour = if k < 0.7 {
        [66, 60, 58]
    } else {
        [122, 112, 102]
    };
    s.placed(p, turn, |s| {
        s.boulder(c, Vec2::ZERO, lo - 0.1 * k, 0.55 * k);
        if s.near() {
            s.boulder(c, Vec2::new(0.7 * k, 0.), lo - 0.1 * k, 0.42 * k);
            s.boulder(c, Vec2::new(1.2 * k, 0.), lo, 0.27 * k);
            s.boulder(tone(c, 10), Vec2::new(-0.7 * k, 0.), lo - 0.1 * k, 0.36 * k);
            s.boulder(c, Vec2::new(-1.2 * k, 0.), lo - 0.06 * k, 0.2 * k);
        }
    });
}

/// Where the caves are.
const CAVES: [f32; 3] = [-34., 0., 31.];

/// The seals at Cabo Blanco. The sea's at `+z`.
pub(super) fn seals(s: &mut Site) {
    let beach = s.phase == Some("beach");
    let few = s.phase == Some("few");
    let line = |x: f32| 4. * (0.08 * x).sin() + 2. * (0.21 * x).sin();
    let high = |p: Vec2| {
        let z = p.y - line(p.x);
        let cave: f32 = CAVES.iter().map(|x| ease(9., 6.4, (p.x - x).abs())).sum();
        let cliff = ease(6., -1., z + 6.4 * cave);
        let sand = if beach {
            ease(46., 8., z)
        } else {
            1.4 * ease(26., 7., z)
        };
        LOW + 0.1 + 1.2 * sand + 17. * cliff + 0.4 * slow(p, 0.08) * cliff
    };
    ground(s, [112., 98.], [112, 98], high, |p, y, steep| {
        if y < LOW + 0.35 && p.y > 8. {
            return mix([82, 142, 152], [56, 106, 132], (p.y - 20.) / 60.);
        }
        let c = mix([222, 196, 152], [206, 172, 126], 0.5 + 0.8 * slow(p, 0.07));
        let band = if (1.2 * y).sin() > 0. { 9 } else { -9 };
        mix(c, tone([206, 172, 132], band), 1.7 * steep - 0.3)
    });
    let y = LOW + 1.4;
    // The caves. You can only get in by swimming, and you've got to hold your breath, and they don't say hello.
    for (i, x) in CAVES.into_iter().enumerate() {
        let z = line(x) + 5.4;
        s.block(DARK, [x, z - 6.4, 15., 2.], y - 1.2, y + 6.6);
        s.taper(
            [204, 170, 130],
            [x, z - 5.4, 20., 6.],
            y + 4.8,
            LOW + 18.4,
            [18., 3.],
        );
        for k in 0..4 {
            let at = Vec2::new(x - 6. + 4. * k as f32, z - 3. + 0.5 * odd(k + 4 * i));
            s.boulder([196, 162, 124], at, y + 4.2 + 0.8 * odd(k + 9 * i), 1.5);
        }
        if !beach {
            for k in 0..if few { 2 } else { 6 } {
                let p = Vec2::new(x - 4. + 1.9 * k as f32, z + 3. + 2. * odd(k + 7 * i));
                seal(
                    s,
                    p,
                    6. * odd(k + 11 * i),
                    high(p),
                    if k % 3 == 2 { 0.6 } else { 1.1 },
                );
            }
        }
    }
    if beach {
        for i in 0..s.steps(90, 60, 20) {
            let p = Vec2::new(-86. + 172. * odd(i), 12. + 14. * odd(i + 130));
            seal(
                s,
                p,
                6. * odd(i + 260),
                high(p),
                if i % 4 == 3 { 0.6 } else { 1.1 },
            );
        }
    } else {
        for i in 0..s.steps(20, 14, 5) {
            let p = Vec2::new(-60. + 120. * odd(i), 21. + 12. * odd(i + 30));
            s.boulder([186, 156, 122], p, high(p) - 0.6, 0.9 + 1.2 * odd(i + 60));
        }
    }
    if few {
        let p = Vec2::new(12., -8.);
        folk(s, &[(12., -8.), (14., -9.)], high(p));
        tent(
            s,
            [222, 206, 172],
            Vec2::new(28., -24.),
            high(Vec2::new(28., -24.)),
        );
    }
}

/// The balconies of Ghoufi. The river goes along `x`, at the bottom, and everyone lives up the side.
pub(super) fn ghoufi(s: &mut Site) {
    let home = s.phase == Some("home");
    let bend = |x: f32| 9. * (0.035 * x).sin();
    let side = |p: Vec2| p.y - bend(p.x);
    let high = |p: Vec2| {
        let d = side(p);
        let far = ease(-10., -15., d)
            + ease(-22., -27., d)
            + 1.4 * ease(-36., -42., d)
            + 1.4 * ease(-52., -60., d);
        let near = 1.6 * ease(38., 50., d) + 1.6 * ease(60., 72., d);
        LOW + 0.3 + ease(2.6, 4.4, d.abs()) + 7.4 * (far + near) + 0.3 * slow(p, 0.09)
    };
    ground(s, [112., 100.], [106, 104], high, |p, y, steep| {
        let d = side(p);
        if d.abs() < 3. {
            return [116, 146, 126];
        }
        let garden = ease(22., 15., (d - 4.).abs());
        let c = mix([206, 162, 116], [186, 142, 102], 0.5 + 0.8 * slow(p, 0.07));
        let c = mix(c, [122, 132, 76], 0.8 * garden);
        let band = if (1.1 * y).sin() > 0. { 10 } else { -10 };
        mix(c, tone([196, 146, 106], band), 1.6 * steep - 0.3)
    });
    for row in 0..3 {
        let z = [-18.5, -31.5, -47.][row];
        for i in 0..11 {
            let j = i + 11 * row;
            let x = -62. + 11.6 * i as f32 + 4. * odd(j);
            if odd(j + 40) < 0.16 {
                continue;
            }
            let p = Vec2::new(x, z + bend(x));
            let c = tone([206, 160, 116], (24. * odd(j + 80)) as i32 - 12);
            let (l, h) = (7. + 3. * odd(j + 20), 3. + 2.6 * odd(j + 60));
            let at = [p.x, p.y - 1., l, 5.4];
            if home || odd(j + 9) > 0.45 {
                house(s, c, at, high(p), [1.4, h]);
            } else {
                s.walling(
                    c,
                    [
                        Vec2::new(x - 0.5 * l, at[1] + 2.4),
                        Vec2::new(x + 0.5 * l, at[1] + 2.4),
                    ],
                    0.7,
                    [high(p) - 1.4, high(p) + 0.4 * h],
                );
                s.block(
                    c,
                    [x - 0.4 * l, at[1], 0.8, 4.8],
                    high(p) - 1.4,
                    high(p) + 0.9 * h,
                );
            }
        }
    }
    // The pantry. It's the tallest, because of cousins.
    let p = Vec2::new(4., -31. + bend(4.));
    s.taper(
        [212, 168, 124],
        [p.x, p.y, 8., 7.],
        high(p) - 1.5,
        high(p) + 11.6,
        [7., 6.],
    );
    for k in 0..3 {
        door(
            s,
            [p.x - 1.4 + 1.4 * k as f32, p.y + 3.45],
            high(p) + 1. + 3. * k as f32,
            [0.8, 1.],
        );
    }
    palms(s, [100., 30.], 90, high, |p| {
        !(5. ..14.).contains(&side(p).abs()) || side(p) > 0. && p.y > 30.
    });
    let y = high(Vec2::new(0., 8.));
    if home {
        folk(s, &[(-12., 10.), (3., 9.), (18., 14.), (30., 12.)], y);
        for i in 0..6 {
            let x = -40. + 15. * i as f32;
            let p = Vec2::new(x, -14.4 + bend(x));
            folk(s, &[(p.x, p.y)], high(p));
        }
    } else {
        let p = Vec2::new(10., 78.);
        folk(s, &[(10., 78.), (12., 79.), (6., 78.4)], high(p));
        let at = Vec2::new(30., 84.);
        house(s, [226, 206, 176], [30., 84., 12., 7.], high(at), [1., 4.]);
    }
}
