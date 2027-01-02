//! Where the land stops. People always put something there.
use super::*;

/// Sand going down to the sea. `+z` is the sea, and `at` is where it starts.
fn beach(s: &mut Site, half: [f32; 2], at: f32) -> impl Fn(Vec2) -> f32 + Copy + use<> {
    let shore = move |p: Vec2| p.y - at - 4. * (0.03 * p.x).sin();
    let high = move |p: Vec2| {
        LOW + 2.2 * ease(2., -16., shore(p))
            + 0.9 * ease(-16., -34., shore(p))
            + 0.3 * slow(p, 0.05) * ease(-24., -40., shore(p))
    };
    ground(s, half, [122, 108], high, move |p, _, _| {
        let d = shore(p);
        if d > -5. {
            let wave = (0.4 * d + 0.7 * (0.06 * p.x).sin()).sin();
            let sea = mix([92, 172, 172], [46, 112, 142], ease(8., 50., d));
            let sea = mix(
                sea,
                [232, 242, 238],
                ease(0.5, 0.95, wave) * ease(18., 4., d),
            );
            return mix([212, 196, 158], sea, ease(-3., 4., d));
        }
        mix([240, 224, 184], [142, 156, 92], ease(-22., -36., d))
    });
    high
}

/// Chibuene. They've come from Arabia with beads and a blue bowl, and they want to know if anybody's got any gold.
pub(super) fn chibuene(s: &mut Site) {
    let trade = s.phase == Some("trade");
    let half = [140., 124.];
    let high = beach(s, half, 26.);
    for i in 0..s.steps(34, 34, 14) {
        let p = Vec2::new(-104. + 6.3 * i as f32, -26. - 50. * odd(i));
        if p.distance(Vec2::new(0., -30.)) > 30. {
            palm(
                s,
                p,
                high(p),
                if i == 0 { 15. } else { 9. + 5. * odd(i + 3) },
            );
        }
    }
    if trade {
        for (x, z, a) in [(-34., 52., 0.2), (16., 64., 3.3), (52., 46., 0.5)] {
            dhow(s, Vec2::new(x, z), a, LOW);
        }
        for i in 0..12 {
            let p = Vec2::new(
                -27. + 9. * (i % 6) as f32 + 3. * odd(i),
                -28. - 15. * (i / 6) as f32,
            );
            hut(s, p, high(p) - 0.1, 2.3);
        }
        for (i, c) in [
            [66, 122, 166],
            [226, 82, 66],
            [236, 196, 76],
            [112, 172, 152],
            [236, 232, 222],
        ]
        .into_iter()
        .enumerate()
        {
            let p = Vec2::new(-16. + 8. * i as f32, 4. + 2. * odd(i));
            let y = high(p);
            s.block([196, 166, 116], [p.x, p.y, 4., 2.8], y - 0.2, y + 0.14);
            for j in 0..6 {
                let q = p + Vec2::new(-1.2 + 1.2 * (j % 3) as f32, -0.6 + 1.2 * (j / 3) as f32);
                s.post(c, q, &[(0.2, y), (0.36, y + 0.36), (0.22, y + 0.6)], 7);
            }
            folk(s, &[(p.x - 1., p.y - 2.4), (p.x + 1., p.y + 2.4)], y);
        }
        // Melting the gold. It's in a pot as big as an egg cup.
        let p = Vec2::new(30., -12.);
        let y = high(p);
        for (r, h, c) in [(0.9, 0.7, [226, 122, 46]), (0.5, 1.3, [246, 192, 76])] {
            s.post(c, p, &[(r, y - 0.2), (0., y + h)], 6);
        }
        folk(s, &[(31.6, -12.4), (28.6, -11.)], y);
    } else {
        for i in 0..6 {
            canoe(
                s,
                Vec2::new(-50. + 17. * i as f32, 20. + 3. * odd(i)),
                1.3 + 0.3 * odd(i),
                LOW + 0.5,
            );
        }
        dhow(s, Vec2::new(30., 62.), 0.3, LOW);
        for i in 0..6 {
            let p = Vec2::new(-24. + 11. * i as f32, -36. - 6. * odd(i));
            let y = high(p);
            s.block([212, 190, 152], [p.x, p.y, 6., 4.6], y - 0.5, y + 2.4);
            s.ridged(THATCH, [p.x, p.y, 7.4, 6.], y + 2.3, 1.9);
        }
        folk(
            s,
            &[(-14., 10.), (-12., 11.), (8., 12.), (20., -20.)],
            high(Vec2::new(0., 8.)),
        );
    }
}

/// The fort on Ibo. It's a star. I think if you're going to be frightened of everybody you might as well be a nice shape. `+z` is the sea.
pub(super) fn ibo(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [150., 134.];
    let high = beach(s, half, 66.);
    let y = high(Vec2::ZERO) - 0.1;
    let wall: Colour = if now {
        [216, 208, 190]
    } else {
        [240, 236, 224]
    };
    let star = |k: f32, i: usize| {
        let r = if i.is_multiple_of(2) { 46. } else { 29. };
        Vec2::from_angle(-FRAC_PI_2 + TAU * i as f32 / 10.) * k * r
    };
    s.polygon(
        [206, 190, 156],
        &(0..10).map(|i| star(0.9, i)).collect::<Vec<_>>(),
        y - 0.8,
        y + 0.7,
    );
    for i in 0..10 {
        let j = (i + 1) % 10;
        let (a, b) = (star(1., i), star(1., j));
        let (c, d) = (star(0.88, j), star(0.88, i));
        s.polygon(wall, &[a, b, c, d], y - 1., y + 5.2);
        let (e, f) = (star(0.97, j), star(0.97, i));
        s.polygon(tone(wall, -14), &[a, b, e, f], y + 5.1, y + 6.3);
        // The step for standing on, so you can see over.
        let (g, h) = (star(0.76, j), star(0.76, i));
        s.polygon(tone(wall, -24), &[d, c, g, h], y, y + 2.6);
    }
    // The door. It's the bit facing away from the sea.
    let door = 0.5 * (star(1., 0) + star(1., 1));
    let out = Vec2::new(door.x, door.y).normalize();
    let along = star(1., 1) - star(1., 0);
    s.placed(door + 0.4 * out, along.to_angle(), |s| {
        s.block(tone(wall, 9), [0., 0., 6.4, 3.], y - 0.6, y + 6.6);
        s.block([92, 62, 44], [0., 0., 3., 3.5], y - 0.4, y + 3.7);
        s.ridged(tone(wall, -9), [0., 0., 6.8, 3.2], y + 6.5, 1.4);
    });
    // The guns. There's fifteen. They go out through the points.
    for i in 0..15 {
        let k = 2 * (i / 3);
        let p = star(0.72 + 0.04 * (i % 3) as f32, k) + Vec2::new(2.4 * ((i % 3) as f32 - 1.), 0.);
        let v = star(1., k).normalize();
        let (a, b) = (p - 1.2 * v, p + 1.6 * v);
        s.rod(
            [62, 62, 66],
            Vec3::new(a.x, y + 3.4, a.y),
            Vec3::new(b.x, y + 3.8, b.y),
            0.3,
        );
        s.block(OAK, [p.x, p.y, 0.9, 0.9], y + 2.5, y + 3.3);
    }
    let roof: Colour = if now { [156, 92, 70] } else { [176, 86, 62] };
    for (x, z, l, w) in [
        (0., 11.5, 17., 5.),
        (-12.4, -2., 5., 14.),
        (12.4, -2., 5., 14.),
    ] {
        s.block(tone(wall, 6), [x, z, l, w], y + 0.6, y + 4.);
        s.ridged(roof, [x, z, l + 0.8, w + 0.8], y + 3.9, 1.5);
        for i in 0..3 {
            let t = (i as f32 - 1.) * 4.4;
            let (dx, dz, r) = if l > w {
                (t, -0.5 * w - 0.04, [1.3, 0.2])
            } else {
                (-0.5 * w * x.signum() - 0.04 * x.signum(), t, [0.2, 1.3])
            };
            s.block([86, 66, 52], [x + dx, z + dz, r[0], r[1]], y + 0.7, y + 2.9);
        }
    }
    s.block(wall, [0., 15.4, 4., 3.], y + 0.6, y + 7.4);
    s.taper(wall, [0., 15.4, 4.4, 3.4], y + 7.3, y + 9.6, [0.4, 0.4]);
    let pole = Vec2::new(0., -4.);
    s.post([232, 228, 218], pole, &[(0.2, y + 0.5), (0.12, y + 15.)], 6);
    s.block(
        if now { [56, 132, 82] } else { [236, 236, 236] },
        [1.8, -4., 3.4, 0.14],
        y + 12.4,
        y + 14.6,
    );
    folk(s, &[(3., 2.), (-4., 4.), (5., -8.), (2., -9.)], y + 0.7);
    for i in 0..s.steps(22, 22, 9) {
        let a = 3.4 + 0.15 * i as f32;
        let p = Vec2::from_angle(a) * Vec2::new(94., 84.) * (0.74 + 0.26 * odd(i));
        palm(s, p, high(p), 8. + 4. * odd(i));
    }
    dhow(s, Vec2::new(-30., 98.), 0.2, LOW);
    if !now {
        dhow(s, Vec2::new(36., 94.), 3., LOW);
    }
}

/// The fig trees at Nkhotakota. People were sold from this beach. It was a lot of people. So I'm not doing that bit, I'm doing the trees, and the quiet.
pub(super) fn figs(s: &mut Site) {
    let half = [110., 98.];
    let high = |p: Vec2| LOW + 0.9 + 0.4 * slow(p, 0.04);
    ground(s, half, [84, 74], high, |p, _, _| {
        let c = mix([192, 142, 102], [152, 146, 86], 0.5 + 0.8 * slow(p, 0.04));
        mix(c, [206, 172, 132], ease(4., 2.4, (p.y - 22.).abs()))
    });
    for (i, (x, z, h)) in [(-16., -4., 17.), (20., 2., 14.)].into_iter().enumerate() {
        let p = Vec2::new(x, z);
        let y = high(p);
        let bark: Colour = [156, 136, 116];
        s.post(
            bark,
            p,
            &[(2.6, y - 0.6), (1.5, y + 1.6), (1.3, y + 0.36 * h)],
            10,
        );
        for k in 0..6 {
            let v = Vec2::from_angle(1.05 * k as f32 + i as f32);
            let (a, b) = (p + 0.5 * v, p + 0.36 * h * v);
            s.rod(
                bark,
                Vec3::new(a.x, y + 0.3 * h, a.y),
                Vec3::new(b.x, y + 0.6 * h, b.y),
                0.5,
            );
            s.boulder(
                tone([82, 122, 62], (k % 3) * 9 - 9),
                b,
                y + 0.48 * h,
                0.27 * h,
            );
        }
        s.post(
            [92, 132, 68],
            p,
            &[
                (0.34 * h, y + 0.56 * h),
                (0.4 * h, y + 0.76 * h),
                (0.2 * h, y + 0.95 * h),
                (0., y + h),
            ],
            9,
        );
        let q = p + Vec2::new(4.6, 7.);
        s.taper(
            [212, 206, 192],
            [q.x, q.y, 1.6, 0.9],
            high(q) - 0.3,
            high(q) + 1.6,
            [1.2, 0.5],
        );
        for a in 0..10 {
            let q = p + Vec2::from_angle(0.63 * a as f32) * 5.4;
            s.boulder([226, 222, 210], q, high(q) - 0.1, 0.44);
        }
    }
    folk(
        s,
        &[(-10., 6.), (-8.8, 6.4), (-12., 7.), (25., 12.)],
        high(Vec2::new(-10., 6.)),
    );
    for i in 0..11 {
        let p = Vec2::new(
            -74. + 15. * i as f32,
            if i % 2 == 0 { 42. } else { -44. } + 8. * odd(i),
        );
        let y = high(p);
        s.block([196, 132, 98], [p.x, p.y, 8., 6.], y - 0.5, y + 2.6);
        s.ridged(
            if i % 3 == 0 { THATCH } else { TIN },
            [p.x, p.y, 9.4, 7.4],
            y + 2.5,
            1.9,
        );
        s.block([86, 62, 48], [p.x, p.y + 3., 1.1, 0.24], y, y + 2.);
    }
    for i in 0..s.steps(34, 30, 12) {
        let p = Vec2::from_angle(2.4 * i as f32) * Vec2::new(88., 78.) * (0.62 + 0.38 * odd(i));
        if (p.y.abs() - 46.).abs() > 9. && (p.y - 22.).abs() > 6. {
            bush(s, p, high(p), 7. + 4. * odd(i + 2), i);
        }
    }
}

/// Lake Chilwa. Sometimes it's a lake, and sometimes somebody's pulled the plug out. It's been seven times.
pub(super) fn chilwa(s: &mut Site) {
    let dry = s.phase == Some("dry");
    let half = [160., 142.];
    let reed = |p: Vec2| {
        let q = Vec2::from_angle(0.5).rotate(p)
            + 9. * Vec2::new((0.06 * p.y).sin(), (0.05 * p.x).sin());
        slow(q + Vec2::new(5., 22.), 0.05) + 0.5 * ease(40., 90., p.y)
    };
    let high = |p: Vec2| {
        LOW + if dry { 0.5 } else { 0. }
            + 0.5 * ease(0.12, 0.34, reed(p))
            + 1.4 * ease(96., 118., p.y)
    };
    ground(s, half, [122, 108], high, |p, y, _| {
        let marsh = if dry { [176, 166, 102] } else { [122, 156, 78] };
        if dry {
            let mud = mix([196, 182, 158], [172, 156, 134], 0.5 + 0.8 * slow(p, 0.06));
            return mix(mud, marsh, ease(0.1, 0.34, reed(p)));
        }
        if y < LOW + 0.1 {
            return mix([142, 152, 132], [122, 142, 132], 0.5 + 0.8 * slow(p, 0.03));
        }
        marsh
    });
    let stalk: Colour = if dry { [186, 166, 96] } else { [112, 146, 72] };
    for i in 0..s.steps(330, 150, 40) {
        let p = Vec2::from_angle(TAU * odd(i)) * Vec2::from(half) * (0.78 * odd(i + 300).sqrt());
        if reed(p) > 0.14 {
            let (y, h) = (high(p), 2. + 1.3 * odd(i + 60));
            s.post(
                stalk,
                p,
                &[(0.5, y - 0.3), (0.8, y + 0.5 * h), (0., y + h)],
                5,
            );
        }
    }
    // A house on a raft. It's made of the reeds it's in, so if you need a shelf you lean out.
    let homes = [
        (-34., 6.),
        (-20., 16.),
        (-44., 20.),
        (10., -6.),
        (22., 6.),
        (-6., -22.),
    ];
    for (i, (x, z)) in homes.into_iter().enumerate() {
        let p = Vec2::new(x, z);
        let y = if dry { high(p) } else { high(p).max(LOW + 0.1) };
        s.block([176, 152, 96], [x, z, 7., 6.], y - 0.5, y + 0.6);
        s.post(
            [196, 172, 112],
            p,
            &[(2.3, y + 0.5), (2., y + 1.9), (0., y + 3.6)],
            8,
        );
        s.block([82, 66, 50], [x, z + 2.1, 1.1, 0.4], y + 0.6, y + 1.8);
        if i % 2 == 0 {
            folk(s, &[(x + 2.6, z + 2.)], y + 0.6);
        }
    }
    for i in 0..9 {
        let p = Vec2::new(-62. + 16. * i as f32, -34. + 62. * odd(i + 6));
        if dry || reed(p) < 0.1 {
            canoe(s, p, 2. * odd(i), high(p));
            if !dry {
                folk(s, &[(p.x, p.y)], LOW + 0.3);
            }
        }
    }
    for i in 0..s.steps(90, 50, 0) {
        let p = Vec2::new(-70. + 150. * odd(i), -84. + 50. * odd(i + 90));
        if !dry {
            bird(
                s,
                [WHITE, [176, 142, 112], DARK][i % 3],
                p,
                TAU * odd(i),
                high(p),
                0.4,
            );
        }
    }
    if dry {
        for i in 0..16 {
            let p = Vec2::new(-30. + 90. * odd(i), -60. + 40. * odd(i + 9));
            cow(s, p, TAU * odd(i), high(p), i);
        }
        folk(
            s,
            &[(0., 20.), (4., 24.), (-60., 0.)],
            high(Vec2::new(0., 20.)),
        );
    }
    let tree = Vec2::new(-20., 116.);
    thorn(s, tree, high(tree), 8.);
}
