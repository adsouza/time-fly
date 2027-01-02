//! Three edges of the sea, and one of them isn't the sea, it's just very cross water.
use super::*;

/// Lake Assal. It's the lowest place in Africa. It's so salty you can't sink in it, and you can't drink it, and you
/// can't be a fish in it. You can only be a camel next to it.
pub(super) fn assal(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [300., 260.];
    let edge = |p: Vec2| p.x - 50. + 26. * (0.016 * p.y).sin() + 5. * slow(p, 0.05);
    let lava = |p: Vec2| -p.x - 130. + 14. * slow(p, 0.03) + 0.35 * p.y;
    let high = move |p: Vec2| {
        LOW + 0.5 * ease(0., -14., edge(p))
            + (11. + 3. * slow(p, 0.06)) * ease(-6., 42., lava(p))
            + 0.12 * slow(p, 0.15)
    };
    ground(s, half, [126, 110], high, |p, _, _| {
        let d = edge(p);
        if lava(p) > -2. {
            return mix(BASALT, [122, 92, 78], 0.5 + 0.9 * slow(p, 0.07));
        }
        if d > 0. {
            let shallow = mix([176, 236, 222], [72, 186, 192], ease(0., 26., d));
            return mix(shallow, [36, 112, 142], ease(26., 120., d));
        }
        mix([250, 250, 246], [232, 228, 218], 0.5 + 0.8 * slow(p, 0.06))
    });
    // Lumps of salt at the edge. They grow. Nobody waters them.
    for i in 0..s.steps(70, 46, 20) {
        let z = -190. + 380. * odd(i);
        let x = 50. - 26. * (0.016 * z).sin() + 14. * (odd(i + 90) - 0.7);
        let p = Vec2::new(x, z);
        s.boulder([252, 252, 248], p, LOW - 0.2, 0.7 + 1.1 * odd(i + 40));
    }
    let y = LOW + 0.5;
    for k in 0..if now { 2 } else { 9 } {
        // They go in a long line, with a bag each side, all the way to Ethiopia.
        let p = Vec2::new(-20. - 7. * k as f32, 30. + 3. * (0.9 * k as f32).sin());
        camel(s, p, 0., y);
        if s.near() {
            for side in [-0.55, 0.55] {
                s.block(
                    [226, 206, 166],
                    [p.x, p.y + side, 1., 0.5],
                    y + 1.1,
                    y + 1.8,
                );
            }
        }
    }
    if now {
        for i in 0..3 {
            let p = Vec2::new(-24. + 9. * i as f32, -22.);
            s.block([142, 106, 76], [p.x, p.y, 2.4, 1.2], y - 0.2, y + 0.9);
            for k in 0..5 {
                let q = Vec2::new(p.x - 0.9 + 0.45 * k as f32, p.y);
                s.boulder([252, 250, 244], q, y + 0.86, 0.17);
            }
        }
        folk(
            s,
            &[(-22., -20.), (-12., -20.), (20., -6.), (24., 4.), (26., 5.)],
            y,
        );
    } else {
        folk(
            s,
            &[(-12., 32.), (-44., 34.), (14., 12.), (17., 14.), (12., 16.)],
            y,
        );
        for i in 0..7 {
            let p = Vec2::new(8. + 3. * i as f32, 6. + 3. * odd(i));
            s.post([250, 250, 246], p, &[(1., y - 0.1), (0., y + 1.3)], 7);
        }
    }
    let p = Vec2::new(-196., 30.);
    s.boulder(BASALT, p, high(p) - 2., 9.);
}

/// Moucha. The whole island used to be underwater, being a reef, and then it stood up. So you're walking about on old
/// fish houses.
pub(super) fn moucha(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [190., 170.];
    let creek = |p: Vec2| {
        let w = 20. + 0.16 * (p.y + 40.).max(0.);
        (p.x - 22. * (0.024 * p.y).sin()).abs() - w + 30. * ease(-60., -110., p.y)
    };
    let sea = |p: Vec2| p.y - 84. + 8. * slow(p, 0.03);
    let high = move |p: Vec2| {
        let land = ease(0., 7., creek(p)) * ease(0., -12., sea(p));
        LOW + land * (1.6 + 1.8 * ease(40., 90., creek(p)) + 0.3 * slow(p, 0.08))
    };
    ground(s, half, [124, 112], high, |p, _, steep| {
        if creek(p) < 1. || sea(p) > -1. {
            let d = (sea(p) + 30.).max(-creek(p));
            return mix([122, 206, 192], [42, 126, 146], ease(6., 96., d));
        }
        if steep > 0.3 {
            return [206, 186, 152];
        }
        mix([226, 196, 156], [196, 162, 122], 0.5 + 0.8 * slow(p, 0.06))
    });
    for i in 0..s.steps(150, 90, 34) {
        let z = -96. + 158. * odd(i);
        let side = if i % 2 == 0 { -1. } else { 1. };
        let w = 20. + 0.16 * (z + 40.).max(0.) - 30. * ease(-60., -110., z);
        let x = 22. * (0.024 * z).sin() + side * (w - 7. * odd(i + 200));
        let p = Vec2::new(x, z);
        mangrove(
            s,
            p,
            LOW,
            if i == 4 { 6.5 } else { 3.6 + 1.8 * odd(i + 31) },
            i,
        );
    }
    // Coral, showing through. That one looks like a brain. It isn't thinking anything.
    for i in 0..s.steps(40, 26, 0) {
        let p = Vec2::new(-120. + 240. * odd(i), 92. + 34. * odd(i + 77));
        let c = [[186, 132, 116], [206, 176, 106], [142, 112, 146]][i % 3];
        s.boulder(c, p, LOW - 0.9, 1.2 + 0.5 * odd(i));
    }
    for i in 0..9 {
        let p = Vec2::new(-4. + 7. * (i % 3) as f32, 20. + 11. * (i / 3) as f32);
        bird(
            s,
            if i % 3 == 0 { [92, 98, 112] } else { WHITE },
            p,
            odd(i) * 6.,
            LOW - 0.1,
            0.5,
        );
    }
    if now {
        for i in 0..4 {
            let p = Vec2::new(70. + 13. * i as f32, 44.);
            let y = high(p);
            s.block([222, 206, 176], [p.x, p.y, 6., 5.], y - 0.5, y + 2.6);
            s.taper(THATCH, [p.x, p.y, 7.6, 6.6], y + 2.5, y + 4.6, [2., 0.4]);
            s.block(DARK, [p.x, p.y + 2.53, 1., 0.1], y, y + 2.);
        }
        folk(
            s,
            &[(76., 54.), (78., 55.), (98., 56.)],
            high(Vec2::new(78., 55.)),
        );
        for x in [70., 100.] {
            let p = Vec2::new(x, 90.);
            s.block(WHITE, [p.x, p.y, 7., 2.2], LOW - 0.4, LOW + 0.75);
        }
    } else {
        folk(
            s,
            &[(66., 60.), (68., 61.), (64., 62.)],
            high(Vec2::new(66., 60.)),
        );
        super::super::gulfs::dhow(s, Vec2::new(74., 100.), 0.3, LOW);
    }
}

/// A mangrove: a tree on tiptoe.
fn mangrove(s: &mut Site, p: Vec2, lo: f32, h: f32, i: usize) {
    let bark: Colour = [126, 102, 82];
    for k in 0..s.steps(3, 0, 0) {
        let v = Vec2::from_angle(2.1 * k as f32 + i as f32) * 0.9;
        s.rod(
            bark,
            Vec3::new(p.x, lo + 1.2, p.y),
            Vec3::new(p.x + v.x, lo - 0.3, p.y + v.y),
            0.08,
        );
    }
    s.post(
        tone([86, 124, 66], (i % 5) as i32 * 7 - 14),
        p,
        &[
            (0.2 * h, lo + 0.22 * h),
            (0.46 * h, lo + 0.5 * h),
            (0.3 * h, lo + 0.82 * h),
            (0., lo + h),
        ],
        7,
    );
}

/// Ras Siyyan. There's seven brothers and six of them are islands. This one held on. He's red, and he's a volcano, and on
/// the other side of the water it's Arabia.
pub(super) fn siyyan(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [640., 480.];
    let hill = |p: Vec2| {
        let q = p - Vec2::new(40., -70.);
        (q / Vec2::new(1.9, 1.)).length()
    };
    let shore = |p: Vec2| {
        let q = p - Vec2::new(-40., 60.);
        let blob = 250. - (q / Vec2::new(1.75, 1.05)).length();
        let neck = 92. - (p.x + 210. - 0.2 * p.y).abs();
        let bar = if p.y > 120. { neck } else { -400. };
        let bay = blob.min((p - Vec2::new(150., 270.)).length() - 190.);
        bay.max(bar) + 9. * slow(p, 0.02)
    };
    let high = move |p: Vec2| {
        let crater = 24. * ease(46., 8., (p - Vec2::new(60., -70.)).length());
        let peak = 122. * ease(172., 26., hill(p)) * (1. + 0.16 * slow(p, 0.022)) - crater;
        LOW + ease(0., 40., shore(p)) * (3.4 + peak.max(0.))
    };
    ground(s, half, [140, 112], high, |p, _, steep| {
        let d = shore(p);
        if d < 0. {
            return mix([96, 186, 176], [32, 82, 116], ease(0., -110., d));
        }
        if hill(p) < 176. {
            let red = mix([142, 66, 52], [102, 54, 50], 0.5 + 0.9 * slow(p, 0.03));
            return mix(
                red,
                [176, 112, 82],
                0.5 * ease(0.2, 0.9, steep) * (0.5 + slow(p, 0.05)),
            );
        }
        mix([236, 202, 152], [216, 176, 128], 0.5 + 0.8 * slow(p, 0.02))
    });
    // The bay side's all mangroves, one tree thick, holding on to the sand for dear life.
    for i in 0..s.steps(90, 60, 24) {
        let a = 2.2 + 2.5 * (i as f32 + 0.5 * odd(i)) / s.steps(90, 60, 24) as f32;
        let p = Vec2::new(150., 270.) + Vec2::from_angle(a) * (192. + 7. * odd(i + 7));
        if shore(p) < -6. || hill(p) < 176. || (p / Vec2::from(half)).length() > 0.78 {
            continue;
        }
        mangrove(s, p, high(p) - 0.2, 4. + 2. * odd(i), i);
    }
    for i in 0..12 {
        let p = Vec2::new(-90. + 11. * i as f32, 96. + 20. * odd(i));
        bird(s, WHITE, p, 6. * odd(i), high(p), 0.3);
    }
    if now {
        for i in 0..3 {
            let p = Vec2::new(-190. + 12. * i as f32, 70.);
            s.ridged([92, 122, 146], [p.x, p.y, 5., 3.4], high(p) - 0.1, 2.3);
        }
        folk(
            s,
            &[(-180., 78.), (-178., 79.)],
            high(Vec2::new(-180., 78.)),
        );
    } else {
        super::super::gulfs::dhow(s, Vec2::new(120., 250.), 0.5, LOW);
        folk(
            s,
            &[(-60., 100.), (-58., 101.)],
            high(Vec2::new(-60., 100.)),
        );
    }
}
