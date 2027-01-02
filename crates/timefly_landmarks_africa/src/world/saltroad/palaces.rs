//! A palace with a wall as fat as a house, a palace with a well that came first, and a mosque that kept growing.
use super::*;

/// The red the earth is round Zinder, before they paint it.
const EARTH: Colour = [192, 128, 92];

/// One of those raised-up patterns. Everybody in the street's got one and nobody's is the same. It faces `+z`.
pub(in crate::world) fn pattern(s: &mut Site, c: Colour, at: Vec3, r: f32, i: usize) {
    if !s.near() {
        return;
    }
    let p = |x: f32, y: f32| at + Vec3::new(r * x, r * y, 0.05);
    let lines: &[[f32; 4]] = [
        &[
            [-1., 0., 0., 1.],
            [0., 1., 1., 0.],
            [1., 0., 0., -1.],
            [0., -1., -1., 0.],
            [-0.4, 0., 0.4, 0.],
            [0., -0.4, 0., 0.4],
        ][..],
        &[
            [-1., -1., 1., 1.],
            [-1., 1., 1., -1.],
            [-1., -1., -1., 1.],
            [1., -1., 1., 1.],
        ],
        &[
            [-1., 0.6, 1., 0.6],
            [-1., -0.6, 1., -0.6],
            [-0.6, -1., -0.6, 1.],
            [0.6, -1., 0.6, 1.],
        ],
    ][i % 3];
    for &[a, b, c2, d] in lines {
        s.rod(c, p(a, b), p(c2, d), 0.09);
    }
}

/// Zinder's Birni. The gate's at `+z`, and the boulders were here before anybody.
pub(super) fn zinder(s: &mut Site) {
    let now = s.phase == Some("now");
    let high = |p: Vec2| LOW + 0.9 + 0.3 * slow(p, 0.06);
    ground(s, [108., 98.], [76, 68], high, |p, _, _| {
        mix([212, 152, 106], [196, 128, 86], 0.5 + 0.8 * slow(p, 0.05))
    });
    let y = LOW + 0.9;
    town_wall(s, y, now);
    sultan(s, y, now);
    for (i, (x, z, r)) in [
        (-58., -14., 8.5),
        (-66., -4., 6.),
        (-52., -3., 4.6),
        (56., -30., 7.6),
        (64., -22., 5.4),
        (-20., 38., 4.8),
        (44., 34., 5.6),
        (50., 40., 3.8),
    ]
    .into_iter()
    .enumerate()
    {
        // They're as round as eggs, and nobody's ever moved one, so the street goes round.
        s.boulder(
            tone([156, 132, 118], (i % 3) as i32 * 8 - 8),
            Vec2::new(x, z),
            y - 1.6,
            r,
        );
    }
    for i in 0..70 {
        let (a, b) = (i % 10, i / 10);
        let p = Vec2::new(-81. + 18. * a as f32, -74. + 16. * b as f32);
        let p = p + Vec2::new(3. * odd(i) - 1.5, 2.6 * odd(i + 50) - 1.3);
        let palace = p.x.abs() < 40. && p.y > -46. && p.y < 30.;
        let rock = (p.x.abs() - 58.).abs() < 16. && (p.y + 15.).abs() < 24.
            || (p - Vec2::new(46., 36.)).length() < 15.
            || (p - Vec2::new(-20., 38.)).length() < 13.;
        if palace || rock || p.x.abs() < 9. || p.y > 50. || !inside(p, [108., 98.], 0.82) {
            continue;
        }
        let c = tone(EARTH, (i % 5) as i32 * 8 - 14);
        let h = 3.4 + 1.8 * odd(i + 9);
        mudhouse(s, c, [p.x, p.y, 11.6, 9.6], high(p), h);
        if i % 2 == 0 {
            let paint: Colour = if now {
                [WHITE, [92, 142, 176], [226, 182, 82]][i % 3]
            } else {
                tone(c, 26)
            };
            pattern(
                s,
                paint,
                Vec3::new(p.x - 3.4, high(p) + 2., p.y + 4.85),
                0.9,
                i,
            );
        }
        if s.full() {
            for (u, v) in [(-0.47, -0.45), (0.47, -0.45), (-0.47, 0.45), (0.47, 0.45)] {
                let q = p + Vec2::new(11.6 * u, 9.6 * v);
                s.taper(
                    c,
                    [q.x, q.y, 0.9, 0.9],
                    high(p) + h - 0.2,
                    high(p) + h + 1.5,
                    [0.1, 0.1],
                );
            }
        }
    }
    for i in 0..16 {
        let p = Vec2::new(-26. + 52. * odd(i), 31. + 15. * odd(i + 21));
        if (p - Vec2::new(-20., 38.)).length() > 7. {
            folk(s, &[(p.x, p.y)], high(p));
        }
    }
    if !now {
        for i in 0..6 {
            let p = Vec2::new(2.5 * (i % 2) as f32 - 1.2, 50. + 5. * i as f32);
            camel(s, p, 0.5 * PI, high(p));
        }
    }
}

/// The wall. It's ten metres up, and it's thirteen metres through, so you'd want a sandwich.
fn town_wall(s: &mut Site, y: f32, now: bool) {
    let c = tone(EARTH, -6);
    for k in 0..12 {
        let at = |k: usize| {
            let x = -72. + 12. * k as f32;
            Vec2::new(x, 69. - 0.0035 * x * x)
        };
        let (a, b) = (at(k), at(k + 1));
        if k == 5 || k == 6 {
            continue;
        }
        let h = if !now {
            9.6
        } else if matches!(k, 1 | 2 | 8 | 9) {
            4. + 2.4 * odd(k)
        } else {
            continue;
        };
        s.walling(tone(c, -10), [a, b], 12.4, [y - 1., y + 0.2 * h]);
        s.walling(tone(c, -4), [a, b], 9., [y - 1., y + 0.48 * h]);
        s.walling(c, [a, b], 5.8, [y - 1., y + 0.76 * h]);
        s.walling(tone(c, 8), [a, b], 2.8, [y - 1., y + h]);
        if !now && s.near() {
            for j in 0..6 {
                let p = a.lerp(b, (j as f32 + 0.5) / 6.);
                s.taper(
                    c,
                    [p.x, p.y, 1.2, 1.2],
                    y + h - 0.1,
                    y + h + 1.1,
                    [0.3, 0.3],
                );
            }
        }
    }
    if now {
        return;
    }
    for x in [-9.5, 9.5] {
        s.taper(tone(c, 8), [x, 69., 8., 12.], y - 1., y + 11.6, [5.4, 8.]);
    }
    s.block(tone(c, 4), [0., 69., 12., 6.], y + 6.2, y + 10.4);
    for z in [72.04, 65.96] {
        let out = Vec2::new(0., (z - 69_f32).signum());
        s.light(
            tone(c, -40),
            Vec3::new(0., y + 6.3, z),
            out,
            [3., 2.4],
            true,
        );
    }
}

/// The sultan's house. There's eighty-two important people and a hundred and sixty-two guards, and they've all got to have somewhere to sit.
fn sultan(s: &mut Site, y: f32, now: bool) {
    let c = if now { [214, 158, 112] } else { EARTH };
    let trim: Colour = if now { WHITE } else { tone(EARTH, 30) };
    for (p, q) in [
        ((-34., 20.), (-9., 20.)),
        ((9., 20.), (34., 20.)),
        ((34., 20.), (34., -40.)),
        ((34., -40.), (-34., -40.)),
        ((-34., -40.), (-34., 20.)),
    ] {
        s.walling(c, [p.into(), q.into()], 1.1, [y - 0.8, y + 4.6]);
    }
    s.block(c, [0., 17., 20., 12.], y - 0.8, y + 9.6);
    s.block(tone(c, 8), [0., 15., 12., 8.], y + 9.5, y + 13.);
    for x in [-9.4, 9.4] {
        s.taper(c, [x, 22.6, 3., 3.], y - 0.8, y + 11.4, [1.8, 1.8]);
    }
    for (x, z, v) in [
        (-5.6, 18.6, 12.9),
        (5.6, 18.6, 12.9),
        (-5.6, 11.4, 12.9),
        (5.6, 11.4, 12.9),
    ] {
        s.taper(c, [x, z, 1., 1.], y + v, y + v + 1.9, [0.1, 0.1]);
    }
    s.light(DARK, Vec3::new(0., y, 23.04), Vec2::Y, [3.6, 4.6], true);
    for (i, x) in [-5.4, 5.4].into_iter().enumerate() {
        for (j, v) in [2.6, 7.].into_iter().enumerate() {
            pattern(s, trim, Vec3::new(x, y + v, 23.), 1.5, i + 2 * j);
        }
    }
    pattern(s, trim, Vec3::new(0., y + 7.2, 23.), 1.5, 1);
    for (i, x) in [-28., -21., -14., 14., 21., 28.].into_iter().enumerate() {
        pattern(s, trim, Vec3::new(x, y + 2.3, 20.55), 1.2, i);
    }
    for (i, (x, z, l, w, h)) in [
        (-22., -2., 14., 12., 4.4),
        (20., -4., 16., 12., 4.8),
        (-20., -26., 18., 13., 5.2),
        (4., -28., 15., 11., 7.4),
        (24., -27., 11., 14., 4.4),
        (-3., -7., 10., 9., 4.2),
    ]
    .into_iter()
    .enumerate()
    {
        mudhouse(s, tone(c, (i % 3) as i32 * 7 - 8), [x, z, l, w], y, h);
    }
    for i in 0..s.steps(14, 14, 0) {
        // The guards. They're in red and green, and they've practised not laughing.
        let x = -13. + 2. * i as f32;
        if x.abs() > 2.4 {
            s.figure(
                [[196, 52, 46], [62, 122, 72]][i % 2],
                Vec2::new(x, 26.),
                y,
                1.8,
            );
        }
    }
}

/// The Djermakoye's palace in Dosso. You come in at `+z`.
pub(super) fn dosso(s: &mut Site) {
    let now = s.phase == Some("now");
    let high = |p: Vec2| LOW + 0.9 + 0.2 * slow(p, 0.07);
    ground(s, [84., 76.], [62, 56], high, |p, _, _| {
        mix([216, 164, 116], [198, 138, 92], 0.5 + 0.8 * slow(p, 0.06))
    });
    let y = LOW + 0.9;
    let c: Colour = if now { [222, 178, 122] } else { [186, 132, 96] };
    let trim: Colour = if now { [156, 62, 46] } else { tone(c, 22) };
    for (p, q) in [
        ((-38., 30.), (-8., 30.)),
        ((8., 30.), (38., 30.)),
        ((38., 30.), (38., -36.)),
        ((38., -36.), (-38., -36.)),
        ((-38., -36.), (-38., 30.)),
    ] {
        s.walling(c, [p.into(), q.into()], 1., [y - 0.8, y + 3.4]);
    }
    s.block(c, [0., 29., 17., 9.], y - 0.8, y + 6.6);
    for x in [-8.4, -3.4, 3.4, 8.4] {
        s.taper(tone(c, 8), [x, 33.4, 2., 2.], y - 0.8, y + 8.2, [1., 1.]);
        s.boulder(if now { WHITE } else { c }, Vec2::new(x, 33.4), y + 8., 0.5);
    }
    s.light(DARK, Vec3::new(0., y, 33.54), Vec2::Y, [3.2, 4.2], true);
    for (i, x) in [-6., 6.].into_iter().enumerate() {
        pattern(s, trim, Vec3::new(x, y + 3., 33.5), 1.3, i);
    }
    for i in 0..8 {
        let x = [-34., -27., -20., -13., 13., 20., 27., 34.][i];
        pattern(s, trim, Vec3::new(x, y + 1.9, 30.5), 1., i);
    }
    // The house in the middle's got an upstairs. It was the only upstairs for miles.
    s.block(c, [0., -6., 24., 14.], y - 0.8, y + 5.);
    s.block(tone(c, 8), [0., -7., 15., 10.], y + 4.9, y + 9.2);
    for (x, z) in [(-12., 1.), (12., 1.), (-12., -13.), (12., -13.)] {
        s.taper(tone(c, 6), [x, z, 2., 2.], y - 0.8, y + 6.8, [0.8, 0.8]);
    }
    for (x, z) in [(-7.3, -2.2), (7.3, -2.2), (-7.3, -11.8), (7.3, -11.8)] {
        s.taper(tone(c, 6), [x, z, 1.4, 1.4], y + 4.8, y + 10.8, [0.5, 0.5]);
    }
    for (x, v, z) in [
        (0., 0., 1.04),
        (-7., 0., 1.04),
        (7., 0., 1.04),
        (-3.4, 5.1, -1.96),
        (3.4, 5.1, -1.96),
    ] {
        s.light(DARK, Vec3::new(x, y + v, z), Vec2::Y, [1.6, 2.8], true);
    }
    // The well was here first, and it's what the whole town's round.
    let well = Vec2::new(20., 14.);
    s.ring([156, 132, 116], well, [1.1, 1.8], y - 0.4, y + 1.1);
    for d in [-1.5, 1.5] {
        s.rod(
            OAK,
            Vec3::new(well.x + d, y, well.y),
            Vec3::new(well.x, y + 3., well.y),
            0.09,
        );
    }
    folk(s, &[(23., 15.), (21., 17.), (17.6, 13.)], y);
    if now {
        // Seven of them stayed. They're under here, and the new one's got to go past every morning.
        for k in 0..7 {
            let x = -30. + 2.8 * k as f32;
            s.block(WHITE, [x, -26., 1.3, 2.9], y - 0.4, y + 0.8);
        }
    }
    for (i, (x, z, l, w)) in [
        (-27., 4., 10., 13.),
        (-26., 20., 12., 8.),
        (28., -6., 11., 12.),
        (26., -25., 14., 9.),
        (4., -28., 13., 8.),
    ]
    .into_iter()
    .enumerate()
    {
        mudhouse(s, tone(c, (i % 3) as i32 * 7 - 8), [x, z, l, w], y, 3.4);
    }
    for i in 0..s.steps(34, 34, 20) {
        let p = Vec2::from_angle(TAU * i as f32 / 34.) * Vec2::new(68., 61.);
        let p = p * (0.9 + 0.1 * (i % 2) as f32);
        if p.x.abs() < 12. && p.y > 0. {
            continue;
        }
        if now {
            mudhouse(s, tone(MUD, (i % 4) as i32 * 7), [p.x, p.y, 8.6, 7.], y, 3.);
        } else {
            hut(s, p, high(p) - 0.1, 2.7);
        }
    }
    for (x, z) in [(-14., 15.), (-48., 42.), (50., 36.)] {
        s.tree(Vec2::new(x, z), y - 0.2, 8.6);
    }
    for i in 0..14 {
        let p = Vec2::new(-15. + 30. * odd(i), 40. + 14. * odd(i + 9));
        folk(s, &[(p.x, p.y)], high(p));
    }
}

/// Yaama's mosque. It faces Mecca at `+z`.
pub(super) fn yaama(s: &mut Site) {
    let grown = s.phase == Some("towers");
    let high = |p: Vec2| LOW + 0.8 + 0.15 * slow(p, 0.08);
    ground(s, [66., 62.], [52, 48], high, |p, _, _| {
        mix([218, 158, 108], [202, 134, 86], 0.5 + 0.8 * slow(p, 0.07))
    });
    let y = LOW + 0.8;
    let c: Colour = [204, 142, 98];
    let (a, b) = (13., 10.8);
    s.block(c, [0., 0., 2. * a, 2. * b], y - 0.8, y + 5.2);
    s.block(
        tone(c, -14),
        [0., 0., 2. * a - 1.4, 2. * b - 1.4],
        y + 5.1,
        y + 5.3,
    );
    s.taper(c, [0., b + 1.2, 4., 3.4], y - 0.8, y + 6.6, [3., 2.]);
    edging(s, c, [a, b], y + 5.2);
    for x in [-9., -4.5, 0., 4.5, 9.] {
        s.light(DARK, Vec3::new(x, y, -b - 0.04), -Vec2::Y, [1.6, 3.], true);
    }
    for z in [-6., 0., 6.] {
        for d in [-1., 1.] {
            let at = Vec3::new((a + 0.04) * d, y, z);
            s.light(DARK, at, Vec2::new(d, 0.), [1.5, 2.9], true);
        }
    }
    if grown {
        let n = s.steps(20, 14, 10);
        // He'd been to see some other mosques, and then he came home and couldn't stop.
        s.post(
            tone(c, 8),
            Vec2::ZERO,
            &[
                (5., y + 5.1),
                (4.9, y + 7.2),
                (4.3, y + 9.4),
                (2.8, y + 11.2),
                (1., y + 12.2),
                (0.3, y + 13.6),
            ],
            n,
        );
        for (i, (x, z)) in [(-a, -b), (a, -b), (-a, b), (a, b)].into_iter().enumerate() {
            tower(s, tone(c, 4), Vec2::new(x, z), y, i);
        }
    } else {
        for (x, z) in [(-a, -b), (a, -b), (-a, b), (a, b)] {
            s.post(
                c,
                Vec2::new(x, z),
                &[(1.5, y - 0.6), (1.2, y + 5.6), (0.2, y + 7.4)],
                10,
            );
        }
    }
    for (p, q) in [
        ((-24., -24.), (-3., -24.)),
        ((3., -24.), (24., -24.)),
        ((24., -24.), (24., 20.)),
        ((24., 20.), (-24., 20.)),
        ((-24., 20.), (-24., -24.)),
    ] {
        s.walling(tone(c, -6), [p.into(), q.into()], 0.6, [y - 0.8, y + 1.7]);
    }
    for i in 0..30 {
        let p = Vec2::from_angle(TAU * i as f32 / 30.) * Vec2::new(54., 50.);
        let p = p * (0.84 + 0.13 * (i % 2) as f32);
        if p.y < 0. && p.x.abs() < 7. {
            continue;
        }
        if i % 4 == 0 {
            // It's got a hat because it's full of millet.
            s.post(tone(c, 14), p, &[(1.3, y - 0.5), (1.7, y + 2.4)], 10);
            s.post(THATCH, p, &[(2.3, y + 2.2), (0., y + 4.2)], 10);
        } else {
            mudhouse(s, tone(c, i % 3 * 7 - 12), [p.x, p.y, 7.4, 6.], y, 2.9);
        }
    }
    for i in 0..18 {
        let p = Vec2::new(-15. + 30. * odd(i), -14. - 8. * odd(i + 9));
        folk(s, &[(p.x, p.y)], y);
        if !grown && i % 3 == 0 {
            s.boulder(tone(c, -18), p + Vec2::new(1.4, 0.), y - 0.2, 0.5);
        }
    }
    for (x, z) in [(-31., 8.), (32., -12.)] {
        s.tree(Vec2::new(x, z), y - 0.2, 7.);
    }
}

/// Little half-circles all the way round the top, like a pie.
fn edging(s: &mut Site, c: Colour, [a, b]: [f32; 2], y: f32) {
    let n = s.steps(13, 7, 0);
    for k in 0..n {
        let t = (k as f32 + 0.5) / n as f32 * 2. - 1.;
        for d in [-1., 1.] {
            for p in [
                Vec2::new(a * t, (b - 0.3) * d),
                Vec2::new((a - 0.3) * d, b * t),
            ] {
                s.post(
                    tone(c, 8),
                    p,
                    &[(0.62, y - 0.1), (0.5, y + 0.5), (0., y + 0.8)],
                    6,
                );
            }
        }
    }
}

/// The corner ones. They go stripe, stripe, stripe, and then they get carried away.
fn tower(s: &mut Site, c: Colour, p: Vec2, y: f32, i: usize) {
    let h = 15. + 0.5 * i as f32;
    s.taper(c, [p.x, p.y, 4.6, 4.6], y - 0.8, y + 0.62 * h, [3., 3.]);
    s.post(
        tone(c, 10),
        p,
        &[
            (1.9, y + 0.6 * h),
            (1.6, y + 0.78 * h),
            (1., y + 0.9 * h),
            (0.2, y + h),
        ],
        s.steps(12, 10, 8),
    );
    for k in 0..s.steps(5, 3, 0) {
        let t = (k as f32 + 1.) / 6.;
        let w = 4.6 - 1.6 * t + 0.5;
        let v = y + 0.62 * h * t;
        s.block(tone(c, 20), [p.x, p.y, w, w], v, v + 0.4);
    }
    for (u, v) in [(-1.2, -1.2), (1.2, -1.2), (-1.2, 1.2), (1.2, 1.2)] {
        s.taper(
            tone(c, 10),
            [p.x + u, p.y + v, 0.7, 0.7],
            y + 0.6 * h,
            y + 0.6 * h + 1.9,
            [0.1, 0.1],
        );
    }
}
