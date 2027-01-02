//! Hills that aren't hills. Somebody made them, out of mud, and then it rained for four thousand years.
use super::*;

/// One storey of a mud mountain, with stripes down it. It's so the rain's got somewhere to go.
fn storey(s: &mut Site, c: Colour, [x, z]: [f32; 2], [l, w]: [f32; 2], [lo, hi]: [f32; 2]) {
    let lean = 0.1 * (hi - lo);
    s.taper(c, [x, z, l, w], lo, hi, [l - 2. * lean, w - 2. * lean]);
    if !s.near() {
        return;
    }
    let dark = tone(c, -20);
    let n = (l / 5.) as usize;
    let m = (w / 5.) as usize;
    for k in [-1., 1.] {
        for i in 0..n {
            let u = x - 0.5 * l + l * (i as f32 + 0.5) / n as f32;
            let (a, b) = (
                Vec3::new(u, lo, z + k * 0.5 * w),
                Vec3::new(
                    x + (u - x) * (1. - 2. * lean / l),
                    hi - 0.3,
                    z + k * (0.5 * w - lean),
                ),
            );
            s.beam(dark, a, b, 0.8);
        }
        for i in 0..m {
            let u = z - 0.5 * w + w * (i as f32 + 0.5) / m as f32;
            let (a, b) = (
                Vec3::new(x + k * 0.5 * l, lo, u),
                Vec3::new(
                    x + k * (0.5 * l - lean),
                    hi - 0.3,
                    z + (u - z) * (1. - 2. * lean / w),
                ),
            );
            s.beam(dark, a, b, 0.8);
        }
    }
}

/// Stairs going up towards `-z`, from `z` down to the wall.
fn stairs(s: &mut Site, c: Colour, [x, wide]: [f32; 2], [from, to]: [f32; 2], [lo, hi]: [f32; 2]) {
    let n = s.steps(18, 10, 5);
    for i in 0..n {
        let t = i as f32 / n as f32;
        let d = (from - to) / n as f32;
        let z = from - d * (i as f32 + 0.5);
        s.block(
            c,
            [x, z, wide, d + 0.02],
            lo - 0.6,
            lo + (hi - lo) * (t + 1. / n as f32),
        );
    }
}

/// Nippur. Enlil lived on top. He was the boss of all the other gods, so he got the most stairs.
pub(super) fn nippur(s: &mut Site) {
    let now = s.phase == Some("now");
    if now {
        return nippur_now(s);
    }
    let y = LOW + 4.;
    plain(s, [130., 116.], 4., |p| {
        let paved = p.x.abs() < 74. && p.y.abs() < 62.;
        if paved {
            [214, 192, 152]
        } else {
            mix(dust(p), [132, 146, 86], ease(66., 84., p.length()))
        }
    });
    let c: Colour = [202, 166, 118];
    storey(s, c, [0., -16.], [58., 39.], [y - 0.6, y + 11.]);
    storey(s, tone(c, -12), [0., -17.], [40., 26.], [y + 11., y + 18.]);
    storey(s, tone(c, 9), [0., -18.], [25., 17.], [y + 18., y + 24.]);
    s.block([92, 112, 142], [0., -18., 13., 9.], y + 24., y + 29.);
    s.block([216, 186, 136], [0., -18., 14., 10.], y + 28.6, y + 29.4);
    arch(
        s,
        SHADE,
        Vec3::new(0., y + 24., -13.44),
        Vec2::Y,
        [2.4, 3.8],
    );
    stairs(s, tone(c, 14), [0., 7.], [31., 3.], [y, y + 11.]);
    stairs(s, tone(c, 14), [0., 5.], [2.4, -5.], [y + 11., y + 18.]);
    stairs(s, tone(c, 14), [0., 4.], [-5.2, -10.], [y + 18., y + 24.]);
    for x in [-1., 1.] {
        s.girder(
            tone(c, 14),
            5.,
            Vec3::new(28. * x, y + 0.6, 6.4),
            Vec3::new(4. * x, y + 11., 6.4),
            [y - 0.5, y - 0.5],
        );
    }
    // The yard, and the kitchen. Gods have to have their dinner too. Somebody else eats it.
    for (x, z, l, w) in [
        (0., -58., 148., 5.),
        (0., 58., 148., 5.),
        (-72., 0., 5., 118.),
        (72., 0., 5., 118.),
    ] {
        s.block(tone(c, -5), [x, z, l, w], y - 1., y + 6.);
    }
    s.block(c, [0., 60., 16., 9.], y - 1., y + 9.);
    arch(s, SHADE, Vec3::new(0., y, 64.54), Vec2::Y, [4., 6.6]);
    for i in 0..6 {
        let x = 44. + 9. * (i % 3) as f32;
        let z = 10. + 18. * (i / 3) as f32;
        s.block(tone(c, i * 3 - 8), [x, z, 9.04, 16.], y - 1., y + 4.2);
    }
    for z in [8., 15., 22.] {
        s.dome_on([172, 136, 102], [-52., z], y, 2.2, 2.2);
        if s.near() {
            s.boulder([206, 202, 196], Vec2::new(-52., z - 1.), y + 2.8, 0.7);
        }
    }
    crowd(s, 34, [0., 44., 90., 18.], y);
    crowd(s, 6, [0., 16., 4., 18.], y + 3.);
    for i in 0..s.steps(34, 24, 10) {
        let p = Vec2::from_angle(2.4 * i as f32) * Vec2::new(98., 86.) * (0.9 + 0.1 * odd(i));
        if p.x.abs() > 78. || p.y.abs() > 68. {
            palm(s, p, y - 0.6, 8. + 3. * odd(i));
        }
    }
}

/// Nippur, later. Some people came to dig it up and there was nowhere to stay, so they built a house on the top of it.
/// With the bricks. From it.
fn nippur_now(s: &mut Site) {
    let half = [130., 116.];
    let c = Vec2::new(0., -16.);
    let high = move |p: Vec2| {
        let side = ease(126., 84., p.x.abs()) * ease(112., 74., p.y.abs());
        let d = ((p - c) / Vec2::new(38., 30.)).length();
        let cone = 21. * ease(1.15, 0.24, d + 0.1 * slow(p, 0.12));
        let gully = 1.8 * slow(p, 0.1) * ease(0.2, 0.8, d) * ease(2.6, 1.4, d);
        LOW + side * (4. + cone + gully + 1.6 * slow(p, 0.05)).max(0.6)
    };
    ground(s, half, [110, 98], high, |p, _, _| {
        mix([206, 182, 146], [172, 146, 112], 0.5 + 0.8 * slow(p, 0.06))
    });
    let y = high(c) - 0.4;
    let b = BRICK;
    s.block(b, [0., -16., 13., 9.], y - 2., y + 4.);
    s.block(tone(b, 10), [0., -16., 13.5, 9.5], y + 3.6, y + 4.5);
    s.block(b, [4., -17., 4., 5.], y + 4., y + 7.2);
    for x in [-4., 0., 4.] {
        arch(s, SHADE, Vec3::new(x, y + 0.3, -11.44), Vec2::Y, [1.6, 2.6]);
    }
    let old: Colour = [186, 142, 100];
    for i in 0..9 {
        let x = -28. + 7. * i as f32;
        let p = Vec2::new(x, 7. + 2. * odd(i));
        let y = high(p);
        s.block(
            tone(old, (i as i32 * 7) % 15 - 7),
            [p.x, p.y, 7.02, 3.4],
            y - 3.,
            y + 2. + 2.6 * odd(i + 5),
        );
    }
    for (i, (x, z)) in [(-52., 42.), (46., 40.), (10., 52.)]
        .into_iter()
        .enumerate()
    {
        let p = Vec2::new(x, z);
        let y = high(p);
        for k in 0..5 {
            let u = p + Vec2::new(4.2 * k as f32 - 8., 3. * odd(k + 5 * i));
            s.block(
                tone(old, 5),
                [u.x, u.y, 0.9, 9.],
                y - 2.,
                y + 0.7 + odd(k + i),
            );
        }
    }
    crowd(s, 6, [0., 34., 20., 8.], high(Vec2::new(0., 34.)));
    for i in 0..s.steps(16, 12, 5) {
        let p = Vec2::from_angle(2.4 * i as f32) * Vec2::new(88., 78.) * (0.8 + 0.2 * odd(i));
        thorn(s, p, high(p), 1.8 + odd(i));
    }
}

/// Aqar Quf. It's the inside of a mud mountain. All the outside's come off. It looks like a tooth.
pub(super) fn aqar_quf(s: &mut Site) {
    let now = s.phase == Some("now");
    let y = LOW + 3.;
    plain(s, [130., 124.], 3., |p| {
        let c = mix(
            dust(p),
            [146, 156, 96],
            ease(0.55, 0.9, 0.5 + slow(p, 0.04)),
        );
        if p.length() < 62. { dust(p) } else { c }
    });
    let c: Colour = [206, 172, 122];
    storey(s, c, [0., 0.], [69., 67.], [y - 0.6, y + 9.]);
    stairs(s, tone(c, 12), [0., 8.], [62., 30.], [y, y + 9.]);
    for x in [-1., 1.] {
        s.girder(
            tone(c, 12),
            7.,
            Vec3::new(34. * x, y + 0.6, 36.6),
            Vec3::new(4. * x, y + 9., 36.6),
            [y - 0.5, y - 0.5],
        );
    }
    if now {
        // The middle. They put reeds in the mud, every few bricks, and it's the reeds that stayed.
        let worn = [
            (22., 20., 9.),
            (20.4, 18.6, 15.),
            (19., 19.2, 21.),
            (19.6, 17., 27.),
            (17.4, 16.6, 33.),
            (18., 14.6, 39.),
            (15., 13., 45.),
            (11., 10., 50.),
        ];
        for (i, w) in worn.windows(2).enumerate() {
            let ((l, k, lo), (l2, k2, hi)) = (w[0], w[1]);
            let x = 1.3 * odd(i) - 0.6;
            let tint = tone([186, 146, 102], (i as i32 * 7) % 17 - 8);
            s.taper(
                tint,
                [x, -x, 1.6 * l, 1.6 * k],
                y + lo - 0.1,
                y + hi,
                [1.6 * l2, 1.6 * k2],
            );
            if s.near() {
                for j in 1..4 {
                    let t = j as f32 / 4.;
                    let (l, k) = (l + (l2 - l) * t, k + (k2 - k) * t);
                    let h = y + lo + (hi - lo) * t;
                    s.block(
                        [112, 86, 62],
                        [x, -x, 1.6 * l + 0.3, 1.6 * k + 0.3],
                        h,
                        h + 0.3,
                    );
                }
            }
        }
        s.boulder([176, 138, 96], Vec2::ZERO, y + 49., 3.);
        for i in 0..s.steps(40, 26, 0) {
            let p = Vec2::from_angle(2.4 * i as f32) * (20. + 10. * odd(i));
            s.boulder([182, 146, 104], p, y + 8.8, 0.7 + 0.9 * odd(i + 3));
        }
        s.rooms_broken(tone(c, -12), [76., 4., 34., 46.], 1.6, 1.4);
        crowd(s, 9, [0., 76., 24., 10.], y);
    } else {
        for (i, (l, lo, hi)) in [
            (54., 9., 20.),
            (42., 20., 31.),
            (31., 31., 41.),
            (20., 41., 50.),
        ]
        .into_iter()
        .enumerate()
        {
            let tint = [tone(c, -12), tone(c, 7), tone(c, -12), tone(c, 7)][i];
            storey(s, tint, [0., -1.], [l, l - 2.], [y + lo, y + hi]);
            let front = 0.5 * l - 2.;
            stairs(
                s,
                tone(c, 14),
                [0., 5.],
                [front + 7., front],
                [y + lo, y + hi],
            );
        }
        s.block([82, 116, 152], [0., -1., 10., 9.], y + 50., y + 55.);
        s.block([222, 196, 146], [0., -1., 11., 10.], y + 54.6, y + 55.5);
        for (x, z, l, w) in [(76., 4., 34., 46.), (-76., 6., 30., 40.)] {
            s.block(tone(c, -8), [x, z, l, w], y - 1., y + 5.);
            s.block(
                dust(Vec2::new(x, z)),
                [x, z, 0.4 * l, 0.4 * w],
                y + 4.9,
                y + 5.06,
            );
        }
        crowd(s, 34, [0., 80., 70., 24.], y);
        for i in 0..s.steps(30, 22, 10) {
            let p = Vec2::from_angle(2.4 * i as f32) * Vec2::new(98., 94.) * (0.94 + 0.06 * odd(i));
            if p.y < 62. {
                palm(s, p, y - 0.4, 8. + 3. * odd(i));
            }
        }
    }
}

/// A goat.
const GOAT: Beast = Beast {
    coat: [146, 116, 92],
    size: [0.9, 0.6, 0.34],
    horns: 0.35,
};

/// Bestansur. It's ever so old. They'd only just started having houses, and they'd already run out of room, so they put
/// grandma under the floor. They liked her there.
pub(super) fn bestansur(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [120., 104.];
    let brook = |p: Vec2| (p.x - 72. - 9. * (0.05 * p.y).sin()).abs();
    let high = move |p: Vec2| {
        let side = ease(116., 88., p.x.abs()) * ease(100., 74., p.y.abs());
        let mound = if now { 6.6 } else { 1.6 };
        LOW + side * (3. + mound * ease(54., 14., p.length()) + 0.4 * slow(p, 0.06))
    };
    ground(s, half, [110, 96], high, |p, _, _| {
        if brook(p) < 3. {
            return [112, 152, 156];
        }
        let wild = mix([136, 156, 86], [172, 166, 102], 0.5 + 0.8 * slow(p, 0.05));
        if now {
            if p.length() > 56. && p.x < 50. {
                let row = (p.x * 0.09).sin() > 0.;
                return if row { [122, 156, 76] } else { [166, 142, 102] };
            }
            return mix(wild, [186, 166, 122], 0.5);
        }
        mix([196, 168, 126], wild, ease(30., 46., p.length()))
    });
    let mud: Colour = [186, 146, 106];
    if now {
        for (x, z, l, w) in [(-10., 6., 12., 9.), (12., -8., 10., 10.)] {
            let p = Vec2::new(x, z);
            let y = high(p);
            s.block([132, 102, 76], [x, z, l, w], y - 0.5, y + 0.7);
            for i in 0..4 {
                let u = x - 0.36 * l + 0.24 * l * i as f32;
                s.block(mud, [u, z, 0.5, 0.8 * w], y + 0.6, y + 1.2);
            }
            s.block(mud, [x, z, 0.8 * l, 0.5], y + 0.6, y + 1.2);
        }
        let y = high(Vec2::new(12., -8.));
        for (x, z) in [(6., -14.), (18., -14.), (6., -2.), (18., -2.)] {
            s.beam(
                METAL,
                Vec3::new(x, y - 0.5, z),
                Vec3::new(x, y + 3.4, z),
                0.16,
            );
        }
        s.ridged([226, 222, 210], [12., -8., 13.4, 13.4], y + 3.3, 1.5);
        folk(
            s,
            &[(-12., 6.), (-8., 5.), (-4.6, 12.), (10., -6.), (14., -9.)],
            high(Vec2::new(-10., 6.)) + 0.7,
        );
    } else {
        for i in 0..27 {
            let a = 2.4 * i as f32;
            let r = 5.2 * (i as f32).sqrt();
            let p = (Vec2::from_angle(a) * r / 6.4).round() * Vec2::new(7.2, 6.2);
            let y = high(p);
            let h = 2.5 + 0.9 * odd(i);
            let tint = tone(mud, (i as i32 * 5) % 19 - 9);
            s.block(tint, [p.x, p.y, 6.4, 5.4], y - 1., y + h);
            s.block(
                tone(mud, 16),
                [p.x, p.y, 5.6, 4.6],
                y + h - 0.1,
                y + h + 0.1,
            );
            if s.near() {
                s.block(SHADE, [p.x + 1.6, p.y, 1., 1.], y + h, y + h + 0.16);
                for k in [-0.5, 0.5] {
                    let at = Vec3::new(p.x + 1.6 + k, y + h - 0.6, p.y - 0.4);
                    s.rod(OAK, at, at + Vec3::new(0., 1.9, 0.7), 0.1);
                }
            }
        }
        for (x, z) in [(0., 0.), (7.2, 6.2), (-14.4, 6.2), (-7.2, -12.4)] {
            folk(s, &[(x - 1.4, z + 0.8)], high(Vec2::new(x, z)) + 3.3);
        }
        for i in 0..14 {
            let p = Vec2::new(46. + 12. * odd(i), -30. + 50. * odd(i + 20));
            beast(s, GOAT, p, 6. * odd(i), high(p));
        }
        folk(
            s,
            &[(42., -12.), (44., 12.), (-42., 18.), (-44., 10.)],
            high(Vec2::new(44., 0.)),
        );
    }
    for i in 0..s.steps(36, 26, 9) {
        let p = Vec2::from_angle(2.4 * i as f32) * Vec2::new(92., 80.) * (0.72 + 0.28 * odd(i));
        if brook(p) > 4. && (p.x > 50. || p.length() > 76.) {
            bush(s, p, high(p), 4. + 2. * odd(i), i);
        }
    }
    let p = Vec2::new(-62., -46.);
    bush(s, p, high(p), 15., 1);
}
