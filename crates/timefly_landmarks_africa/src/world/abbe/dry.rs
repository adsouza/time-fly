//! Places where you'd want to bring a drink.
use super::*;

/// A juniper: a dark pointy tree. When it's dead it's a grey stick with its arms out.
fn juniper(s: &mut Site, p: Vec2, lo: f32, h: f32, i: usize, dead: bool) {
    let bark: Colour = if dead { [156, 146, 136] } else { [116, 92, 74] };
    s.post(
        bark,
        p,
        &[(0.045 * h, lo - 0.5), (0.02 * h, lo + 0.9 * h)],
        5,
    );
    if dead {
        for k in 0..s.steps(5, 3, 0) {
            let v = Vec2::from_angle(2.4 * k as f32 + i as f32) * 0.2 * h;
            let y = lo + (0.35 + 0.11 * k as f32) * h;
            s.rod(
                bark,
                Vec3::new(p.x, y, p.y),
                Vec3::new(p.x + v.x, y + 0.1 * h, p.y + v.y),
                0.012 * h,
            );
        }
        return;
    }
    s.post(
        tone([66, 98, 66], (i % 5) as i32 * 6 - 12),
        p,
        &[
            (0.14 * h, lo + 0.2 * h),
            (0.24 * h, lo + 0.34 * h),
            (0.15 * h, lo + 0.68 * h),
            (0., lo + h),
        ],
        s.steps(7, 6, 5),
    );
}

/// The Day forest. It's the only forest in the whole country, and it's got a bird in it that doesn't live anywhere else,
/// so it had better stay put.
pub(super) fn day(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [190., 170.];
    let high = move |p: Vec2| {
        let side = ease(184., 110., p.x.abs()) * ease(166., 100., p.y.abs());
        let gully = 12. * ease(26., 4., (p.x - 20. * (0.02 * p.y).sin() - 10.).abs());
        LOW + side * (22. - 0.12 * p.y + 7. * slow(p, 0.022) - gully).max(0.)
    };
    ground(s, half, [116, 104], high, |p, _, steep| {
        if steep > 0.75 {
            return mix([142, 126, 112], [106, 92, 82], 0.5 + 0.8 * slow(p, 0.06));
        }
        let (a, b): (Colour, Colour) = if now {
            ([166, 146, 112], [142, 132, 92])
        } else {
            ([112, 126, 76], [136, 132, 88])
        };
        mix(a, b, 0.5 + 0.8 * slow(p, 0.04))
    });
    let top = 48.4;
    for i in 0..s.steps(260, 170, 60) {
        let p = Vec2::new(-150. + 300. * odd(i), -136. + 272. * odd(i + 400));
        if p.distance(Vec2::new(-46., 30.)) < 24. {
            continue;
        }
        let dead = now && odd(i + 77) < 0.55;
        if now && odd(i + 51) < 0.35 {
            continue;
        }
        // Nobody's allowed to be taller than the tall one.
        let room = top - 0.4 - high(p);
        if room > 4. {
            juniper(s, p, high(p), (8. + 5. * odd(i + 9)).min(room), i, dead);
        }
    }
    let p = Vec2::new(-90., -40.);
    juniper(s, p, high(p), top - high(p), 2, false);
    // Francolins. They're a sort of brown chicken, and they're very busy.
    for i in 0..if now { 3 } else { 8 } {
        let p = Vec2::new(-58. + 5. * i as f32, 24. + 12. * odd(i));
        bird(s, [126, 102, 82], p, 6. * odd(i), high(p), 0.15);
    }
    if now {
        // The Governor had a house up here, for when it got too hot. It did get too hot.
        let y = high(Vec2::new(-46., 30.));
        for (x, z, l, w, h) in [
            (-46., 24., 12., 0.6, 3.2),
            (-52., 29., 0.6, 10., 2.4),
            (-40., 29., 0.6, 10., 1.6),
        ] {
            s.broken([176, 156, 132], [x, z, l, w], y - 1., h);
        }
        folk(s, &[(-46., 42.), (-44.5, 42.6)], high(Vec2::new(-46., 42.)));
    } else {
        for i in 0..6 {
            let p = Vec2::new(-56. + 5. * i as f32, 40. + 7. * odd(i));
            cow(s, p, 5. * odd(i), high(p), i);
        }
        folk(s, &[(-38., 50.)], high(Vec2::new(-38., 50.)));
    }
}

/// A beira. It's a small antelope, and nearly half of it is ears.
fn beira(s: &mut Site, p: Vec2, turn: f32, lo: f32, buck: bool) {
    let b = Beast {
        coat: [166, 132, 116],
        size: [0.9, 0.8, 0.32],
        horns: if buck { 0.12 } else { 0. },
    };
    beast(s, b, p, turn, lo);
    if s.near() {
        s.placed(p, turn, |s| {
            for z in [-0.16, 0.16] {
                s.block([206, 176, 156], [0.46, z, 0.08, 0.13], lo + 0.96, lo + 1.3);
            }
        });
    }
}

/// Assamo. You won't see them. You'll see a stone with ears, and then you'll look again, and it's only a stone.
pub(super) fn assamo(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [170., 150.];
    let high = move |p: Vec2| {
        let side = ease(164., 110., p.x.abs()) * ease(146., 96., p.y.abs());
        let q = (p - Vec2::new(10., -46.)) / Vec2::new(1.5, 1.);
        let hill = 46. * ease(84., 12., q.length()) * (1. + 0.2 * slow(p, 0.045));
        LOW + side * (4. + hill + 1.6 * slow(p, 0.06)).max(0.)
    };
    ground(s, half, [122, 108], high, |p, y, steep| {
        let rock = mix([152, 122, 102], [112, 92, 84], 0.5 + 0.8 * slow(p, 0.07));
        let sand = mix([206, 172, 132], [182, 146, 112], 0.5 + 0.8 * slow(p, 0.05));
        mix(
            sand,
            rock,
            ease(0.3, 0.7, steep).max(ease(LOW + 12., LOW + 24., y)),
        )
    });
    for i in 0..s.steps(90, 60, 24) {
        let p = Vec2::new(-90. + 190. * odd(i), -112. + 150. * odd(i + 90));
        let c = tone([136, 112, 98], (i % 4) as i32 * 8 - 14);
        s.boulder(c, p, high(p) - 1., 1.3 + 1.6 * odd(i + 7));
    }
    for i in 0..s.steps(60, 40, 16) {
        let p = Vec2::new(-130. + 260. * odd(i + 5), -110. + 230. * odd(i + 205));
        thorn(s, p, high(p), 2. + 1.8 * odd(i));
    }
    let p = Vec2::new(8., -48.);
    thorn(s, p, high(p), 5.);
    for i in 0..if now { 5 } else { 11 } {
        let p = Vec2::new(-26. + 7. * i as f32, 8. + 22. * odd(i + 2));
        beira(s, p, 6. * odd(i), high(p), i % 3 == 0);
    }
    if now {
        folk(s, &[(-60., 70.), (-58., 70.8)], high(Vec2::new(-59., 70.)));
    }
}

/// A gerenuk. It's got a giraffe's neck on a small deer, and it has its dinner standing up, like somebody at a party.
fn gerenuk(s: &mut Site, p: Vec2, turn: f32, lo: f32, up: bool, buck: bool) {
    if !s.full() {
        return;
    }
    let c: Colour = [186, 126, 82];
    let y = lo;
    s.placed(p, turn, |s| {
        let v = |x: f32, h: f32, z: f32| Vec3::new(x, y + h, z);
        if up {
            s.beam(c, v(0., 0.85, 0.), v(0.34, 1.75, 0.), 0.3);
            s.beam(tone(c, 12), v(0.34, 1.7, 0.), v(0.56, 2.45, 0.), 0.12);
        } else {
            s.block(c, [0., 0., 1., 0.32], y + 0.68, y + 1.04);
            s.beam(tone(c, 12), v(0.44, 0.96, 0.), v(0.72, 1.7, 0.), 0.12);
        }
        if !s.near() {
            return;
        }
        let head = if up {
            v(0.66, 2.5, 0.)
        } else {
            v(0.82, 1.74, 0.)
        };
        s.block(c, [head.x, 0., 0.36, 0.14], head.y - 0.08, head.y + 0.08);
        for z in [-0.1, 0.1] {
            if up {
                s.rod(c, v(0., 0.9, z), v(-0.06, -0.05, z), 0.035);
                s.rod(c, v(0.36, 1.6, z), v(0.64, 1.3, z), 0.03);
            } else {
                for x in [-0.42, 0.42] {
                    s.rod(c, v(x, 0.75, z), v(x, -0.05, z), 0.035);
                }
            }
            if buck {
                let tip = head + Vec3::new(-0.2, 0.34, 1.2 * z);
                s.rod(
                    [72, 60, 52],
                    head + Vec3::new(-0.08, 0.06, 0.5 * z),
                    tip,
                    0.02,
                );
            }
        }
    });
}

/// Djalelo. All the low leaves are gone, and there's a reason, and it's standing on its back legs.
pub(super) fn djalelo(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [180., 150.];
    let bed = |p: Vec2| (p.y - 46. - 14. * (0.022 * p.x).sin()).abs();
    let high = move |p: Vec2| {
        let side = ease(174., 130., p.x.abs()) * ease(146., 104., p.y.abs());
        let walls = 34. * ease(-20., -90., p.y) * (1. + 0.24 * slow(p, 0.04));
        LOW + side * (3. + walls + 0.7 * slow(p, 0.05) - 1.6 * ease(13., 5., bed(p))).max(0.)
    };
    ground(s, half, [122, 102], high, |p, _, steep| {
        if steep > 0.5 {
            return mix([126, 102, 88], [96, 80, 74], 0.5 + 0.8 * slow(p, 0.06));
        }
        if bed(p) < 10. {
            return [226, 198, 156];
        }
        mix([196, 162, 122], [172, 146, 96], 0.5 + 0.8 * slow(p, 0.05))
    });
    for i in 0..s.steps(70, 46, 18) {
        let p = Vec2::new(-140. + 280. * odd(i + 3), -70. + 180. * odd(i + 303));
        if bed(p) > 8. && !(p.x.abs() < 50. && (0. ..36.).contains(&p.y)) {
            thorn(s, p, high(p), 3.5 + 2. * odd(i));
        }
    }
    let p = Vec2::new(-70., -106.);
    thorn(s, p, high(p), 9.);
    for i in 0..if now { 5 } else { 9 } {
        let p = Vec2::new(-40. + 10. * i as f32, 8. + 20. * odd(i));
        let y = high(p);
        let up = i % 3 != 2;
        if up {
            thorn(s, p + Vec2::new(1.5, 0.3), y, 3.4);
        }
        gerenuk(s, p, 0.3 * odd(i), y, up, i % 4 == 0);
    }
    if now {
        for i in 0..8 {
            let p = Vec2::new(40. + 5. * i as f32, 70. + 9. * odd(i));
            let b = Beast {
                coat: if i % 2 == 0 { WHITE } else { [92, 72, 62] },
                size: [1., 0.7, 0.36],
                horns: 0.15,
            };
            beast(s, b, p, 6. * odd(i), high(p));
        }
        folk(s, &[(36., 84.)], high(Vec2::new(36., 84.)));
    }
}

/// Lake Abbe. Hot water came up under the lake and left a bit of stone behind every time, and now the lake's gone off
/// and the chimneys are still here. Some of them are still smoking. They're allowed.
pub(super) fn abbe(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [300., 240.];
    let line = |x: f32| 30. * (0.012 * x).sin() - 20.;
    let high = move |p: Vec2| {
        if !now {
            return LOW;
        }
        let side = ease(296., 240., p.x.abs()) * ease(236., 190., p.y.abs());
        LOW + side * (1. + 2.4 * ease(40., 6., (p.y - line(p.x)).abs()) + 0.3 * slow(p, 0.05))
    };
    ground(s, half, [96, 78], high, |p, _, _| {
        if !now {
            return mix([82, 142, 146], [46, 102, 126], 0.5 + 0.7 * slow(p, 0.02));
        }
        let crust = mix([232, 222, 206], [202, 182, 156], 0.5 + 0.9 * slow(p, 0.05));
        let d = (p - Vec2::new(70., 96.)).length() - 24. + 8. * slow(p, 0.06);
        if d < 0. {
            return [112, 162, 156];
        }
        mix([126, 156, 82], crust, ease(4., 26., d))
    });
    let stone: Colour = [196, 166, 136];
    for i in 0..s.steps(54, 40, 22) {
        let x = -236. + 9. * i as f32 * 54. / s.steps(54, 40, 22) as f32 + 5. * odd(i);
        let p = Vec2::new(x, line(x) + 50. * (odd(i + 60) - 0.5));
        let big = i % 6 == 3;
        let h = if big {
            30. + 10. * odd(i)
        } else {
            7. + 15. * odd(i)
        };
        let r = 2.6 + 0.16 * h;
        let sunk = if now { 0. } else { 22. };
        if h < sunk + 1. {
            continue;
        }
        let lo = high(p) - 1. - sunk;
        let c = tone(stone, (i % 5) as i32 * 9 - 20);
        let rows = [
            (1.5 * r, lo),
            (1.05 * r, lo + 0.22 * h),
            (0.96 * r, lo + 0.4 * h),
            (0.62 * r, lo + 0.62 * h),
            (0.66 * r, lo + 0.76 * h),
            (0.2 * r, lo + h),
        ];
        s.post(c, p, &rows, s.steps(9, 7, 5));
        for k in 0..s.steps(4, 2, 0) {
            let v = Vec2::from_angle(1.6 * k as f32 + i as f32) * 0.92 * r;
            let y = (lo + 0.12 * h * (k + 1) as f32).max(LOW - 1.);
            let t = 0.5 * h * (1. - 0.14 * k as f32);
            let side = [(0.4 * r, y), (0.26 * r, y + 0.6 * t), (0.06 * r, y + t)];
            s.post(tone(c, -10), p + v, &side, 6);
        }
    }
    // This one's the tallest. It's tall in both pictures, so you can find it again.
    let p = Vec2::new(-20., line(-20.) - 6.);
    let (lo, tall) = if now {
        (high(p) - 1., 50.)
    } else {
        (LOW - 23., 50.)
    };
    let rows = [
        (16., lo),
        (11., lo + 0.24 * tall),
        (9.6, lo + 0.5 * tall),
        (6., lo + 0.7 * tall),
        (6.6, lo + 0.82 * tall),
        (1.6, lo + tall),
    ];
    s.post(stone, p, &rows, s.steps(12, 9, 7));
    if now {
        for i in 0..24 {
            let p = Vec2::new(70., 96.) + Vec2::from_angle(2.4 * i as f32) * (6. + 13. * odd(i));
            bird(s, [242, 176, 176], p, 6. * odd(i), high(p), 0.9);
        }
        for i in 0..7 {
            let p = Vec2::new(-60. + 7. * i as f32, 66. + 9. * odd(i));
            cow(s, p, 6. * odd(i), high(p), i);
        }
        folk(s, &[(-70., 72.), (-68., 73.)], high(Vec2::new(-70., 72.)));
    } else {
        for i in 0..4 {
            let p = Vec2::new(-60. + 40. * i as f32, 74. + 30. * odd(i));
            canoe(s, p, 1.3 * i as f32, LOW);
        }
        for i in 0..6 {
            let p = Vec2::new(90. + 7. * (i % 3) as f32, 60. + 8. * (i / 3) as f32);
            hippo(s, p, 6. * odd(i), LOW);
        }
    }
}

/// Gasumo. It's a wet bit on a hill. If you drop a leaf in it, and nobody stops the leaf, it comes out in Egypt.
pub(super) fn gasumo(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [190., 190.];
    let spring = Vec2::new(90., -62.);
    let run = move |p: Vec2| p.x - spring.x + 20. * (0.03 * (p.y - spring.y)).sin();
    let high = move |p: Vec2| {
        let side = ease(186., 126., p.x.abs()) * ease(186., 126., p.y.abs());
        let hill = 26. * ease(110., -10., (p - Vec2::new(-90., 86.)).length());
        let dip = 5. * ease(28., 4., run(p).abs()) * ease(24., -16., p.y - spring.y);
        LOW + side * (12. + hill + 2. * slow(p, 0.03) - dip).max(0.)
    };
    ground(s, half, [116, 116], high, |p, _, steep| {
        let wet = ease(16., 6., run(p).abs()) * ease(6., -10., p.y - spring.y);
        let dry = mix([132, 156, 82], [162, 156, 92], 0.5 + 0.8 * slow(p, 0.03));
        let dry = mix(dry, [172, 122, 88], 0.7 * ease(0.5, 0.9, steep));
        mix(dry, [72, 126, 66], wet)
    });
    // There it is. That's the Nile. You could stop it with your foot.
    let n = 12;
    for i in 0..n {
        let at = |k: usize| {
            let z = spring.y - 96. * k as f32 / n as f32;
            let x = spring.x - 20. * (0.03 * (z - spring.y)).sin();
            Vec3::new(x, high(Vec2::new(x, z)) + 0.12, z)
        };
        s.beam([126, 172, 182], at(i), at(i + 1), 0.5);
    }
    let y = high(spring);
    if now {
        s.block(
            [176, 172, 166],
            [spring.x, spring.y + 1.4, 3.4, 0.5],
            y - 1.,
            y + 1.3,
        );
        s.beam(
            [96, 96, 98],
            Vec3::new(spring.x, y + 0.8, spring.y + 1.2),
            Vec3::new(spring.x, y + 0.75, spring.y + 0.4),
            0.1,
        );
        s.block(
            [142, 186, 192],
            [spring.x, spring.y - 0.3, 1.4, 1.4],
            y - 0.3,
            y + 0.3,
        );
        let p = Vec2::new(-90., 86.);
        let y = high(p);
        s.block([166, 156, 142], [p.x, p.y, 7., 7.], y - 1.5, y + 0.3);
        let steps = s.steps(8, 5, 3);
        for i in 0..steps {
            let t = i as f32 / steps as f32;
            let w = 5.6 * (1. - t) + 0.5;
            s.block(
                tone([152, 142, 130], (i % 2) as i32 * 10),
                [p.x, p.y, w, w],
                y + 3.8 * t,
                y + 3.8 * (t + 1. / steps as f32) + 0.2,
            );
        }
        folk(
            s,
            &[
                (spring.x + 4., spring.y + 3.),
                (spring.x + 5., spring.y + 2.),
            ],
            high(spring + Vec2::new(4., 3.)),
        );
        folk(s, &[(-84., 92.)], high(Vec2::new(-84., 92.)));
    } else {
        for i in 0..8 {
            let p = Vec2::new(-20. + 9. * i as f32, 10. + 20. * odd(i));
            cow(s, p, 6. * odd(i), high(p), i);
        }
        folk(
            s,
            &[(spring.x + 3., spring.y + 1.), (spring.x + 4.2, spring.y)],
            high(spring + Vec2::new(3., 1.)),
        );
        for i in 0..4 {
            let p = Vec2::new(-60. + 10. * i as f32, -60. + 8. * odd(i));
            hut(s, p, high(p), 2.6);
        }
    }
    wood(s, half, if now { 90 } else { 60 }, 9., high, |p| {
        p.distance(Vec2::new(-90., 86.)) < 26. || run(p).abs() < 20. || slow(p, 0.03) > -0.1
    });
    let p = Vec2::new(-112., 40.);
    bush(s, p, high(p), 13., 1);
}
