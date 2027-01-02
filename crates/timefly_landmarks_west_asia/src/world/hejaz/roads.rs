//! Forts on the way to Mecca, and then a railway, which got there faster and then didn't get there at all.
use super::*;

/// A square fort with a round tower on each corner and its door on `+z`. `whole` is how much of it's still there.
fn fort(s: &mut Site, c: Colour, l: f32, [lo, h]: [f32; 2], r: f32, whole: bool) {
    let a = 0.5 * l;
    let t = 1.6;
    for (k, way) in [(-1., 0), (1., 0), (-1., 1), (1., 1)] {
        let n = 6;
        for i in 0..n {
            let u = -a + l * (i as f32 + 0.5) / n as f32;
            let bit = odd(i + 7 * way + if k > 0. { 31 } else { 13 });
            let top = if whole { h } else { h * (0.35 + 0.65 * bit) };
            let w = l / n as f32 + 0.02;
            let rect = if way == 0 {
                [u, k * a, w, t]
            } else {
                [k * a, u, t, w]
            };
            s.block(tone(c, (10. * bit) as i32 - 5), rect, lo - 1.2, lo + top);
        }
        if whole && s.near() {
            let (p, q) = if way == 0 {
                (Vec2::new(-a, k * (a + 0.4)), Vec2::new(a, k * (a + 0.4)))
            } else {
                (Vec2::new(k * (a + 0.4), -a), Vec2::new(k * (a + 0.4), a))
            };
            s.merlons(c, [p, q], lo + h, 1.8, [0.9, 0.8, 0.5]);
        }
    }
    for (i, (x, z)) in [(-1., -1.), (1., -1.), (-1., 1.), (1., 1.)]
        .into_iter()
        .enumerate()
    {
        let top = if whole || i == 1 {
            h + 1.6
        } else {
            h * (0.5 + 0.4 * odd(i))
        };
        let p = Vec2::new(a * x, a * z);
        s.post(
            c,
            p,
            &[(1.1 * r, lo - 1.2), (r, lo + 0.5 * h), (r, lo + top)],
            12,
        );
    }
    // The gate. You could get a camel in it if the camel wanted to.
    let gh = if whole { h + 1.2 } else { 0.86 * h };
    s.block(tone(c, 9), [0., a + 0.6, 7.4, 2.4], lo - 1.2, lo + gh);
    let line = [
        (-1.9, 0.),
        (-1.9, 3.4),
        (-1.2, 4.6),
        (0., 5.4),
        (1.2, 4.6),
        (1.9, 3.4),
        (1.9, 0.),
    ];
    s.relief(
        SHADE,
        Vec3::new(0., lo, a + 1.82),
        Vec2::Y,
        &line.map(Vec2::from),
        0.06,
    );
    // Rooms round the inside.
    for (i, k) in [-0.62, -0.2, 0.24, 0.64].into_iter().enumerate() {
        let top = if whole { 3.6 } else { 1.2 + 2. * odd(i + 60) };
        s.block(
            tone(c, -9),
            [k * a, -0.7 * a, 0.36 * a, 0.3 * a],
            lo - 0.5,
            lo + top,
        );
    }
}

/// Al-Azlam. The Egyptian camels stopped here. It's half way, so they kept half the biscuits here for coming back.
pub(super) fn azlam(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [130., 110.];
    let high = move |p: Vec2| {
        let side = ease(126., 92., p.x.abs()) * ease(106., 76., p.y.abs());
        LOW + side * (3. + 0.6 * slow(p, 0.05) * ease(30., 46., p.length()))
    };
    ground(s, half, [84, 72], high, |p, _, _| {
        mix(sand(p), [206, 196, 176], 0.4)
    });
    fort(s, [206, 186, 152], 39., [LOW + 3., 8.4], 4., !now);
    if now {
        for i in 0..s.steps(40, 24, 0) {
            let p = Vec2::from_angle(2.4 * i as f32) * (20. + 9. * odd(i));
            s.boulder([196, 176, 144], p, high(p) - 0.3, 0.4 + 0.4 * odd(i + 8));
        }
        folk(s, &[(5., 31.), (6.4, 31.6)], LOW + 3.);
    } else {
        caravan(s, 16, Vec2::new(-64., 46.), Vec2::new(34., 38.), high);
        for i in 0..7 {
            let p = Vec2::new(-52. + 13. * i as f32, 58. + 5. * odd(i));
            tent(s, [[226, 214, 186], [166, 92, 72]][i % 2], p, high(p));
        }
    }
    for i in 0..s.steps(22, 16, 7) {
        let p =
            Vec2::from_angle(2.4 * i as f32 + 0.4) * Vec2::new(96., 78.) * (0.66 + 0.34 * odd(i));
        if p.y < 24. {
            thorn(s, p, high(p), 3. + 1.6 * odd(i));
        }
    }
    let p = Vec2::new(-58., -40.);
    bush(s, p, high(p), 14., 1);
}

/// Al-Muazzam. There's a fort, and there's a big square hole for the rain, and there hardly is any rain. So when there
/// was, they kept it.
pub(super) fn muazzam(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [150., 130.];
    let pool = |p: Vec2| (p - Vec2::new(4., 12.)).abs().max_element();
    let high = move |p: Vec2| {
        let side = ease(146., 110., p.x.abs()) * ease(126., 92., p.y.abs());
        let dig = 4.4 * ease(31., 29., pool(p));
        LOW + side * (5. - dig + 0.4 * slow(p, 0.04) * ease(34., 44., pool(p)))
    };
    ground(s, half, [120, 104], high, |p, _, steep| {
        if pool(p) < 29.5 {
            return if now {
                mix([226, 208, 176], [206, 182, 146], 0.5 + 0.8 * slow(p, 0.05))
            } else {
                [112, 156, 152]
            };
        }
        if steep > 0.8 {
            return [186, 170, 146];
        }
        mix(sand(p), [232, 222, 202], 0.55)
    });
    let c: Colour = [212, 190, 152];
    let y = LOW + 5.;
    for k in [-1., 1.] {
        s.block(c, [4. + 31. * k, 12., 1.6, 63.6], y - 4.6, y + 0.9);
        s.block(c, [4., 12. + 31. * k, 63.6, 1.6], y - 4.6, y + 0.9);
    }
    for i in 0..12 {
        let t = i as f32;
        s.block(
            tone(c, 8),
            [28. - 0.9 * t, 36., 0.92, 7.],
            y - 4.6,
            y + 0.2 - 0.36 * t,
        );
    }
    s.placed(Vec2::new(-14.6, -46.), 0., |s| {
        fort(s, c, 24., [y, 9.], 2.9, !now)
    });
    if now {
        folk(s, &[(-10., -28.), (-8.6, -27.6)], y);
    } else {
        caravan(s, 18, Vec2::new(-74., 52.), Vec2::new(56., 56.), high);
        for i in 0..9 {
            let p = Vec2::new(44. + 9. * (i % 3) as f32, -40. + 11. * (i / 3) as f32);
            tent(
                s,
                [[226, 214, 186], [72, 112, 96], [176, 76, 62]][i % 3],
                p,
                high(p),
            );
        }
        let drink: Vec<_> = (0..8).map(|i| (-22. + 6. * i as f32, 46.)).collect();
        folk(s, &drink, y);
    }
    let p = Vec2::new(-62., -30.);
    bush(s, p, high(p), 13.5, 1);
}

/// A big steam engine pointing along `x`.
fn engine(s: &mut Site, c: Colour, p: Vec2, lo: f32, steaming: bool) {
    let [x, z] = p.to_array();
    s.block(SHADE, [x, z, 8., 2.], lo + 0.8, lo + 1.3);
    let y = lo + 2.3;
    s.beam(c, Vec3::new(x - 1.6, y, z), Vec3::new(x + 4.2, y, z), 1.6);
    s.post(
        c,
        Vec2::new(x + 3.5, z),
        &[(0.26, y + 0.5), (0.26, y + 1.6), (0.4, y + 1.9)],
        8,
    );
    s.post(
        c,
        Vec2::new(x + 1.2, z),
        &[(0.4, y + 0.6), (0.4, y + 1.2), (0., y + 1.5)],
        8,
    );
    s.block(c, [x - 2.8, z, 2.4, 2.5], lo + 1.3, lo + 4.1);
    s.block(tone(c, -14), [x - 2.8, z, 2.9, 2.9], lo + 4.1, lo + 4.3);
    for k in 0..4 {
        for d in [-1., 1.] {
            let u = x - 2.4 + 1.7 * k as f32;
            s.beam(
                SHADE,
                Vec3::new(u, lo + 0.75, z + 0.84 * d),
                Vec3::new(u, lo + 0.75, z + 1.04 * d),
                1.3,
            );
        }
    }
    if steaming && s.near() {
        for i in 0..4 {
            let at = Vec2::new(x + 2.6 - 1.7 * i as f32, z);
            s.boulder(
                [232, 230, 226],
                at,
                y + 2. + 0.7 * i as f32,
                0.6 + 0.25 * i as f32,
            );
        }
    }
}

/// A carriage, or what's left of one.
fn carriage(s: &mut Site, c: Colour, p: Vec2, lo: f32, whole: bool) {
    let [x, z] = p.to_array();
    s.block(SHADE, [x, z, 8.6, 2.2], lo + 0.8, lo + 1.1);
    for k in [-3., 3.] {
        s.block(SHADE, [x + k, z, 1.3, 1.8], lo, lo + 0.8);
    }
    if !whole {
        for k in 0..5 {
            for d in [-1., 1.] {
                s.block(
                    c,
                    [x - 4. + 2. * k as f32, z + 1.05 * d, 0.14, 0.14],
                    lo + 1.,
                    lo + 3.1,
                );
            }
        }
        return;
    }
    s.block(c, [x, z, 8.4, 2.4], lo + 1.1, lo + 3.4);
    s.block([206, 196, 176], [x, z, 8.8, 2.8], lo + 3.4, lo + 3.6);
    if s.near() {
        for k in 0..5 {
            let at = Vec3::new(x - 3.2 + 1.6 * k as f32, lo + 2., z + 1.23);
            s.patch(SHADE, at, Vec2::Y, [-0.45, 0.45], [0., 0.9]);
        }
    }
}

/// Al-Buwayr. The train used to stop here for a drink. Then there was a war, and it stopped here for good.
pub(super) fn buwayr(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [130., 100.];
    let high = move |p: Vec2| {
        let side = ease(126., 92., p.x.abs()) * ease(96., 68., p.y.abs());
        LOW + side * (3. + 0.5 * slow(p, 0.05) * ease(20., 34., p.length()))
    };
    ground(s, half, [92, 70], high, |p, _, _| {
        mix(sand(p), [166, 132, 112], 0.4)
    });
    let y = LOW + 3.;
    let bed: Colour = [146, 134, 120];
    s.block(bed, [0., 14., 176., 3.4], y - 1., y + 0.3);
    if !now {
        for i in 0..s.steps(88, 44, 0) {
            s.block(
                [96, 82, 74],
                [-87. + 2. * i as f32, 14., 0.3, 2.],
                y + 0.28,
                y + 0.4,
            );
        }
        for d in [-0.53, 0.53] {
            s.block([92, 88, 92], [0., 14. + d, 176., 0.1], y + 0.36, y + 0.52);
        }
    }
    let c: Colour = [122, 108, 100];
    for (x, l, h) in [(-4., 15., 8.6), (-26., 10., 4.6), (20., 12., 4.6)] {
        let h = if now && x > 0. { 2.6 } else { h };
        s.block(c, [x, -4., l, 9.], y - 1., y + h);
        s.block(tone(c, 16), [x, -4., l + 0.5, 9.5], y + h - 0.4, y + h);
        let n = (l / 3.) as usize;
        for k in 0..n {
            let u = x + 3. * (k as f32 - 0.5 * (n - 1) as f32);
            for f in 0..(h / 4.) as usize {
                let lo = y + 4.2 * f as f32 + if f == 0 { 0. } else { 0.6 };
                s.light(SHADE, Vec3::new(u, lo, 0.52), Vec2::Y, [1.3, 2.5], false);
            }
        }
    }
    // The water tower.
    let p = Vec2::new(44., -2.);
    s.block(c, [p.x, p.y, 5., 5.], y - 1., y + 5.2);
    let tank: Colour = if now { [142, 86, 62] } else { [86, 96, 102] };
    s.post(tank, p, &[(2.5, y + 5.2), (2.5, y + 8.), (0., y + 8.7)], 12);
    if now {
        let rust: Colour = [146, 84, 58];
        engine(s, rust, Vec2::new(-18., 15.), y + 0.1, false);
        carriage(s, tone(rust, 10), Vec2::new(-32., 14.), y + 0.1, false);
        carriage(s, rust, Vec2::new(-43., 14.4), y + 0.1, false);
        carriage(s, tone(rust, -8), Vec2::new(10., 14.), y + 0.1, false);
        folk(s, &[(-14., 20.), (-12.6, 20.6), (24., 22.)], y);
    } else {
        engine(s, [62, 72, 66], Vec2::new(24., 14.), y + 0.5, true);
        for i in 0..5 {
            let c: Colour = [[132, 62, 52], [102, 112, 82]][i % 2];
            carriage(s, c, Vec2::new(13. - 9.6 * i as f32, 14.), y + 0.5, true);
        }
        let all: Vec<_> = (0..14)
            .map(|i| (-34. + 4.6 * i as f32, 5. + 4. * odd(i)))
            .collect();
        folk(s, &all, y);
    }
    for i in 0..s.steps(18, 14, 6) {
        let p = Vec2::from_angle(2.4 * i as f32) * Vec2::new(92., 70.) * (0.7 + 0.3 * odd(i));
        if (p.y - 14.).abs() > 9. {
            thorn(s, p, high(p), 3.4 + 2. * odd(i));
        }
    }
    let p = Vec2::new(-60., -30.);
    bush(s, p, high(p), 13., 1);
}
