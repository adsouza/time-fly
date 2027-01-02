//! Villages that go up hills. Somebody had all that flat bit, and they put bananas on it.
use super::*;

/// A stone house with little windows, its front on `+z`. `roofed` or not.
fn stone(
    s: &mut Site,
    c: Colour,
    p: Vec2,
    turn: f32,
    [l, w]: [f32; 2],
    [lo, h]: [f32; 2],
    roofed: bool,
) {
    s.placed(p, turn, |s| {
        s.taper(c, [0., 0., l, w], lo - 3., lo + h, [0.95 * l, 0.95 * w]);
        if roofed {
            s.block(
                [176, 146, 112],
                [0., 0., 0.84 * l, 0.84 * w],
                lo + h - 0.1,
                lo + h + 0.1,
            );
            for z in [-1., 1.] {
                s.block(
                    tone(c, 10),
                    [0., 0.45 * w * z, 0.95 * l, 0.4],
                    lo + h - 0.1,
                    lo + h + 0.6,
                );
            }
        } else {
            s.block(
                SHADE,
                [0., 0., 0.78 * l, 0.72 * w],
                lo + h - 0.1,
                lo + h + 0.04,
            );
        }
        if !s.near() {
            return;
        }
        let floors = (h / 3.) as usize;
        for f in 0..floors {
            let y = lo + 3. * f as f32;
            for k in [-0.26, 0.26] {
                let at = Vec3::new(k * l, y, 0.5 * w + 0.03);
                let size = if f == 0 && k < 0. {
                    [0., 1.9]
                } else {
                    [1.2, 2.]
                };
                s.patch(SHADE, at, Vec2::Y, [-0.35, 0.35], size);
            }
        }
    });
}

/// Zee Ain. It's a white hill with a grey village on. There's a stream that's never stopped, so there's bananas.
pub(super) fn zee_ain(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [150., 130.];
    let hill = Vec2::new(0., -18.);
    let up = move |p: Vec2| ((p - hill) / Vec2::new(66., 54.)).length();
    let high = move |p: Vec2| {
        let side = ease(146., 112., p.x.abs()) * ease(126., 96., p.y.abs());
        LOW + side * (3. + 34. * ease(1.05, 0.06, up(p)) + 0.8 * slow(p, 0.06))
    };
    let brook = |p: Vec2| (p.y - 62. - 9. * (0.03 * p.x).sin()).abs();
    ground(s, half, [110, 96], high, |p, _, _| {
        if brook(p) < 2.2 {
            return [122, 166, 166];
        }
        if up(p) < 0.96 {
            return mix([236, 232, 224], [206, 198, 188], 0.5 + 0.8 * slow(p, 0.08));
        }
        let farm = mix([82, 132, 62], [112, 148, 72], 0.5 + 0.8 * slow(p, 0.07));
        if p.y > 28. && p.x.abs() < 96. {
            return farm;
        }
        mix([166, 146, 122], [142, 124, 104], 0.5 + 0.8 * slow(p, 0.05))
    });
    let rows = [(0.16, 3), (0.34, 9), (0.52, 15), (0.71, 21)];
    let mut i = 0;
    for (r, n) in rows {
        for k in 0..n {
            let a = TAU * (k as f32 + 0.3 * odd(i)) / n as f32;
            let p = hill + Vec2::from_angle(a) * Vec2::new(66., 54.) * r;
            let floors = [2., 3., 2., 4., 1.5, 3.][(i * 5) % 6];
            let c = tone([126, 116, 106], (26. * odd(i)) as i32 - 13);
            let size = [6.4 + 1.6 * odd(i + 3), 5.4 + odd(i + 5)];
            let roofed = !now || i % 3 == 0;
            let h = if roofed {
                3. * floors
            } else {
                3. * floors * (0.6 + 0.4 * odd(i))
            };
            if i != 12 {
                stone(s, c, p, a - 0.5 * PI, size, [high(p), h], roofed);
            }
            i += 1;
        }
    }
    let p = hill + Vec2::new(8., 42.);
    let y = high(p);
    s.block(WHITE, [p.x, p.y, 9., 6.], y - 3., y + 4.);
    s.block(WHITE, [p.x + 5.6, p.y, 2.2, 2.2], y - 3., y + 8.4);
    s.dome_on(WHITE, [p.x + 5.6, p.y], y + 8.4, 1.1, 1.3);
    for i in 0..s.steps(150, 90, 24) {
        // Bananas. They're the only tree that's mostly leaf.
        let p = Vec2::new(-88. + 176. * odd(i + 60), 34. + 46. * odd(i + 260));
        if brook(p) < 4. {
            continue;
        }
        let y = high(p);
        let h = 3. + 1.4 * odd(i);
        s.post(
            [92, 152, 62],
            p,
            &[
                (0.16, y - 0.2),
                (0.2, y + 0.6 * h),
                (1.3, y + 0.86 * h),
                (0., y + h),
            ],
            5,
        );
    }
    let p = hill;
    let y = high(p);
    stone(s, [122, 112, 102], p, 0.2, [7., 6.], [y, 14.5], true);
    let all = [(-20., 52.), (-18., 53.), (12., 54.), (30., 50.)];
    folk(s, &all, high(Vec2::new(0., 52.)));
}

/// A tall house at Rijal Almaa. It's got a white line round everything, like somebody was worried it'd get out.
fn palace(s: &mut Site, p: Vec2, turn: f32, lo: f32, [l, floors]: [f32; 2], i: usize, dull: bool) {
    let c = tone([112, 92, 78], (22. * odd(i)) as i32 - 11);
    let white: Colour = if dull {
        [206, 196, 182]
    } else {
        [242, 238, 230]
    };
    let h = 3.1 * floors;
    s.placed(p, turn, |s| {
        s.taper(
            c,
            [0., 0., l, 0.9 * l],
            lo - 5.,
            lo + h,
            [0.93 * l, 0.84 * l],
        );
        s.block(
            [166, 136, 106],
            [0., 0., 0.8 * l, 0.7 * l],
            lo + h - 0.1,
            lo + h + 0.12,
        );
        for z in [-1., 1.] {
            s.block(
                white,
                [0., 0.4 * l * z, 0.94 * l, 0.5],
                lo + h - 0.1,
                lo + h + 0.7,
            );
            s.block(
                white,
                [0.45 * l * z, 0., 0.5, 0.82 * l],
                lo + h - 0.1,
                lo + h + 0.7,
            );
        }
        if !s.full() {
            return;
        }
        let paint: [Colour; 4] = [[72, 132, 152], [196, 82, 62], [222, 176, 72], [86, 142, 92]];
        for f in 0..floors as usize {
            let y = lo + 3.1 * f as f32;
            let out = 0.45 * l - 0.03 * l * f as f32 / floors + 0.1;
            s.block(white, [0., out - 0.12, 0.95 * l, 0.16], y + 2.9, y + 3.05);
            for k in [-0.3, 0., 0.3] {
                if f == 0 && k != 0. {
                    continue;
                }
                let at = |off: f32| Vec3::new(k * l, 0., out + off);
                s.patch(
                    white,
                    at(0.02) + Vec3::Y * y,
                    Vec2::Y,
                    [-0.65, 0.65],
                    [0.7, 2.5],
                );
                let door: Colour = paint[(i + f) % 4];
                s.patch(
                    door,
                    at(0.06) + Vec3::Y * y,
                    Vec2::Y,
                    [-0.4, 0.4],
                    [0.9, 2.2],
                );
            }
        }
        s.patch(
            paint[(i + 1) % 4],
            Vec3::new(0., lo, 0.45 * l + 0.18),
            Vec2::Y,
            [-0.6, 0.6],
            [0., 2.3],
        );
    });
}

/// Rijal Almaa. Every house is a castle and they're all next door to each other.
pub(super) fn rijal(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [130., 116.];
    let high = move |p: Vec2| {
        let side = ease(126., 92., p.x.abs()) * ease(112., 82., p.y.abs());
        LOW + side * (3. + 26. * ease(34., -74., p.y) + 1.2 * slow(p, 0.06))
    };
    ground(s, half, [100, 90], high, |p, _, _| {
        let rock = mix([142, 126, 106], [116, 104, 90], 0.5 + 0.8 * slow(p, 0.05));
        let green = mix([112, 132, 76], [136, 142, 86], 0.5 + 0.8 * slow(p, 0.07));
        if p.y > 26. && p.x.abs() < 50. {
            return [186, 166, 136];
        }
        mix(rock, green, 0.5 + 0.9 * slow(p, 0.035))
    });
    let all = [
        (-50., 6., 9., 4.),
        (-34., 10., 10., 5.),
        (-16., 6., 11., 6.),
        (4., 8., 10., 5.),
        (22., 4., 11., 4.),
        (42., 8., 9., 5.),
        (-44., -14., 9., 4.),
        (-26., -12., 10., 5.),
        (-6., -14., 11., 5.),
        (14., -14., 9., 4.),
        (32., -16., 10., 5.),
        (-32., -36., 9., 4.),
        (-10., -36., 10., 4.),
        (12., -38., 9., 4.),
        (52., -12., 8., 3.),
    ];
    for (i, (x, z, l, floors)) in all.into_iter().enumerate() {
        let p = Vec2::new(x, z);
        palace(
            s,
            p,
            0.24 * odd(i) - 0.12,
            high(p),
            [l, floors],
            i,
            now && i % 4 == 3,
        );
    }
    for i in 0..s.steps(40, 24, 8) {
        let p = Vec2::new(-96. + 192. * odd(i + 40), -86. + 168. * odd(i + 90));
        if p.x.abs() < 60. && p.y.abs() < 54. || p.y > 24. && p.x.abs() < 54. {
            continue;
        }
        thorn(s, p, high(p), 4. + 2. * odd(i));
    }
    let y = high(Vec2::new(0., 40.));
    let n = if now { 12 } else { 22 };
    let crowd: Vec<_> = (0..n)
        .map(|i| (-30. + 60. * odd(i), 32. + 16. * odd(i + 50)))
        .collect();
    folk(s, &crowd, y);
    if !now {
        caravan(s, 6, Vec2::new(-40., 48.), Vec2::new(10., 46.), high);
    }
}

/// Kherfi. It's a block of flats, and everybody in it's a bee.
pub(super) fn hives(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [110., 100.];
    let crag = Vec2::new(-26., -50.);
    let high = move |p: Vec2| {
        let side = ease(106., 78., p.x.abs()) * ease(96., 70., p.y.abs());
        let hill = 11. * ease(40., -50., p.y);
        LOW + side * (3. + hill + 9. * ease(26., 9., p.distance(crag)) + 0.7 * slow(p, 0.07))
    };
    ground(s, half, [90, 82], high, |p, _, steep| {
        if steep > 0.9 {
            return [146, 126, 106];
        }
        let rock = mix([186, 162, 132], [156, 134, 108], 0.5 + 0.8 * slow(p, 0.05));
        mix(rock, [136, 146, 86], ease(0.3, 0.8, 0.5 + slow(p, 0.05)))
    });
    let c: Colour = [176, 156, 130];
    for row in 0..8 {
        let z = 30. - 8. * row as f32;
        let worn = now && row % 3 == 1;
        let n = if worn { 3 } else { 5 };
        for k in 0..n {
            let x = -22. + 9.2 * k as f32 + 3. * odd(row);
            let y = high(Vec2::new(x, z));
            let h = if worn { 1.5 } else { 2.5 };
            s.block(
                tone(c, (row as i32 % 3) * 7 - 7),
                [x, z, 9.3, 2.2],
                y - 1.2,
                y + h,
            );
            if !s.full() {
                continue;
            }
            for shelf in 0..if worn { 2 } else { 3 } {
                for hole in 0..9 {
                    let u = x - 4. + hole as f32;
                    let at = Vec3::new(u, y + 0.2 + 0.75 * shelf as f32, z + 1.13);
                    s.patch(SHADE, at, Vec2::Y, [-0.24, 0.24], [0., 0.46]);
                }
            }
        }
    }
    // The fort. It's for watching who's after the honey.
    let y = high(crag);
    s.taper(
        [152, 132, 110],
        [crag.x, crag.y, 11., 9.],
        y - 4.,
        y + 15.4,
        [9.4, 7.6],
    );
    s.block(
        [166, 146, 122],
        [crag.x, crag.y, 9.8, 8.],
        y + 15.3,
        y + 16.2,
    );
    for k in [-2.4, 2.4] {
        for f in 0..4 {
            let at = Vec3::new(
                crag.x + k,
                y + 2.4 + 3.2 * f as f32,
                crag.y + 4.5 - 0.1 * f as f32,
            );
            s.patch(SHADE, at, Vec2::Y, [-0.24, 0.24], [0., 0.9]);
        }
    }
    let y = high(Vec2::new(0., 42.));
    folk(s, &[(-6., 40.), (4., 44.), (5.4, 44.4)], y);
    if !now {
        folk(s, &[(-14., 26.), (8., 18.)], high(Vec2::new(0., 22.)));
    }
    for i in 0..s.steps(34, 24, 8) {
        let p = Vec2::new(-88. + 176. * odd(i + 20), -76. + 152. * odd(i + 120));
        if p.x.abs() < 36. || p.distance(crag) < 20. {
            continue;
        }
        thorn(s, p, high(p), 4. + 2. * odd(i));
    }
}
