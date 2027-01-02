//! Front doors, mostly. One's a door to a country, one's to a swimming pool, and one's to a river.
use super::*;

/// Bab al Bahrain. It means the Door of Bahrain. There isn't a wall. You could go round, but that'd be rude.
pub(super) fn bab(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [84., 74.];
    let y = LOW + 1.6;
    flat(s, half, 1.6, |p| {
        if now {
            let k = ((p.x / 7.).floor() + (p.y / 7.).floor()).rem_euclid(2.);
            tone([206, 194, 174], if k > 0.5 { 7 } else { -5 })
        } else {
            mix([222, 206, 172], [204, 184, 148], 0.5 + 0.8 * slow(p, 0.08))
        }
    });
    let c: Colour = if now {
        [240, 230, 208]
    } else {
        [244, 240, 228]
    };
    let trim: Colour = if now {
        [206, 172, 124]
    } else {
        [222, 214, 196]
    };
    let d = 11.;
    // The middle: one tall arch for the road and a little one each side for people who aren't a road.
    for v in [-1., 1.] {
        s.block(c, [6.3 * v, 0., 3., d], y - 1., y + 8.);
        s.block(c, [11.8 * v, 0., 1.6, d], y - 1., y + 8.);
        s.block(c, [9.4 * v, 0., 3.3, d], y + 4.2, y + 8.);
        // Wings with offices in.
        s.block(tone(c, -5), [20.6 * v, 0., 16.2, d - 1.], y - 1., y + 9.);
        s.block(trim, [20.6 * v, 0., 16.8, d - 0.4], y + 8.9, y + 9.5);
        s.block(tone(c, 4), [29.5 * v, 0., 3.6, d + 1.], y - 1., y + 11.);
        s.block(trim, [29.5 * v, 0., 4.2, d + 1.6], y + 10.9, y + 11.5);
    }
    s.block(c, [0., 0., 25.2, d], y + 7.9, y + 13.);
    s.block(trim, [0., 0., 26., d + 0.8], y + 12.9, y + 13.6);
    s.block(c, [0., 0., 15., d - 1.], y + 13.5, y + 16.4);
    s.block(trim, [0., 0., 15.8, d - 0.2], y + 16.3, y + 16.9);
    for v in [-1., 1.] {
        let z = 0.5 * d * v;
        let out = Vec2::new(0., v);
        // Round the tops of the arches.
        for i in 0..18 {
            let a = PI * (i as f32 + 0.5) / 18.;
            s.placed(Vec2::new(4.8 * a.cos(), z - 0.5 * v), 0., |s| {
                let top = y + 7.9;
                let arch = y + 4.4 + 3.4 * a.sin();
                if top - arch > 0.1 {
                    s.block(tone(c, -3), [0., 0., 0.86, 0.9], arch, top + 0.05);
                }
            });
        }
        if s.near() {
            for k in [-1., 1.] {
                for j in 0..4 {
                    let x = k * (14.9 + 3.6 * j as f32);
                    let at = |h: f32| Vec3::new(x, y + h, z - 0.5 * v + 0.06 * v);
                    s.light(SHADE, at(0.9), out, [1.5, 2.6], now);
                    s.light(SHADE, at(5.2), out, [1.5, 2.4], now);
                    if now {
                        s.patch([66, 142, 146], at(4.2), out, [-0.9, 0.9], [0., 0.5]);
                    }
                }
            }
            for j in 0..7 {
                let at = Vec3::new(-9. + 3. * j as f32, y + 9.3, z + 0.06 * v);
                s.light(SHADE, at, out, [1.3, 2.4], now);
            }
        }
        if now {
            // Pointy bits. They were put on afterwards, to make it look more from here.
            let w = 0.5 * d - 0.3;
            s.merlons(
                c,
                [Vec2::new(-12.6, v * w), Vec2::new(12.6, v * w)],
                y + 13.5,
                1.8,
                [1.1, 0.9, 0.5],
            );
            for k in [-1., 1.] {
                s.merlons(
                    c,
                    [
                        Vec2::new(k * 13., v * (w - 0.5)),
                        Vec2::new(k * 27., v * (w - 0.5)),
                    ],
                    y + 9.4,
                    1.8,
                    [1.1, 0.9, 0.5],
                );
            }
        }
    }
    s.post(
        [236, 236, 232],
        Vec2::ZERO,
        &[(0.14, y + 16.5), (0.09, y + 24.)],
        6,
    );
    s.block([206, 44, 54], [1.9, 0., 3., 0.1], y + 21.6, y + 23.7);
    s.block([246, 246, 242], [0.5, 0., 0.9, 0.12], y + 21.6, y + 23.7);
    // The souk starts at the back. It's all lanes, and every one smells of something.
    for i in 0..14 {
        let p = Vec2::new(-50. + 15.5 * (i % 7) as f32, -34. - 15. * (i / 7) as f32);
        if !on(p * 1.12, half) || p.x.abs() < 6. {
            continue;
        }
        let h = 4.6 + 3. * odd(i);
        let c = tone([232, 220, 196], (i as i32 * 7) % 21 - 12);
        s.block(c, [p.x, p.y, 11.6, 11.], y - 1., y + h);
        s.block(
            tone(c, -14),
            [p.x, p.y, 12., 11.4],
            y + h - 0.1,
            y + h + 0.5,
        );
        let cloth: Colour = [[186, 62, 54], [66, 122, 112], [226, 168, 72]][i % 3];
        s.block(cloth, [p.x, p.y + 6.4, 9., 2.], y + 2.7, y + 2.9);
        if s.near() {
            for j in 0..3 {
                let at = Vec3::new(p.x - 3.2 + 3.2 * j as f32, y, p.y + 5.56);
                s.light(SHADE, at, Vec2::Y, [1.9, 2.4], false);
            }
        }
    }
    if now {
        s.ring(PALE, Vec2::new(0., 36.), [7.4, 8.4], y - 0.5, y + 0.85);
        s.post(
            [96, 166, 182],
            Vec2::new(0., 36.),
            &[(7.5, y - 0.5), (7.5, y + 0.6)],
            s.steps(28, 20, 12),
        );
        if s.near() {
            for i in 0..8 {
                let p = Vec2::new(0., 36.) + 4.4 * Vec2::from_angle(0.785 * i as f32);
                s.post([226, 242, 246], p, &[(0.16, y + 0.5), (0.05, y + 2.6)], 5);
            }
        }
        for i in 0..12 {
            let v = if i % 2 == 0 { -1. } else { 1. };
            palm(
                s,
                Vec2::new(22. * v, 14. + 8. * (i / 2) as f32),
                y,
                7. + 1.6 * odd(i),
            );
        }
    } else {
        // The sea used to come up to here, so there's boats.
        for i in 0..3 {
            hull(
                s,
                Vec2::new(-30. + 26. * i as f32, 54. - 5. * (i % 2) as f32),
                1.3,
                y,
            );
        }
        let donkey = Beast {
            coat: [156, 142, 126],
            size: [1.2, 1., 0.5],
            horns: 0.,
        };
        for i in 0..5 {
            beast(
                s,
                donkey,
                Vec2::new(-16. + 8. * i as f32, 24. + 4. * odd(i)),
                0.2,
                y,
            );
        }
    }
    crowd(s, if now { 34 } else { 26 }, [0., 18., 60., 18.], y);
    crowd(s, 7, [0., 0., 7., 20.], y);
}

/// Awali. They found oil, so they built a whole town for the people to get cold in. It had air conditioning before anybody. I went
/// in a house and had to come out and get my other jumper.
pub(super) fn awali(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [124., 106.];
    let y = LOW + 2.;
    let grow = if now { 1. } else { 0.45 };
    flat(s, half, 2., |p| {
        let sand = mix([220, 198, 160], [200, 176, 140], 0.5 + 0.9 * slow(p, 0.05));
        let lawn = ease(0.86, 0.74, (p / Vec2::from(half)).length());
        mix(
            sand,
            [126, 156, 84],
            lawn * (0.35 + 0.5 * grow) * ease(-0.7, 0.2, slow(p, 0.06)),
        )
    });
    let c: Colour = [240, 236, 224];
    let roofs: [Colour; 3] = [[206, 204, 196], [178, 112, 84], [156, 168, 164]];
    for i in 0..34 {
        // Two rows of bungalows, going round, and everybody gets a veranda.
        let (row, k) = (i / 17, i % 17);
        let a = TAU * (k as f32 + 0.5 * row as f32) / 17.;
        let p = Vec2::new(
            (67. + 29. * row as f32) * a.cos(),
            (56. + 25. * row as f32) * a.sin(),
        );
        if a.sin() > 0.93 || (row == 0 && a.sin() < -0.93) {
            continue;
        }
        s.placed(p, a - 0.5 * PI, |s| {
            let h = 3.2;
            s.block(
                tone(c, (i as i32 * 5) % 11 - 6),
                [0., -0.6, 11., 7.],
                y - 0.5,
                y + h,
            );
            s.hipped(
                roofs[i % 3],
                [0., 0., 12.8, 10.],
                [y + h - 0.05, y + h + 2.],
            );
            for j in 0..5 {
                s.block(
                    WHITE,
                    [-5.6 + 2.8 * j as f32, 4.5, 0.2, 0.2],
                    y - 0.3,
                    y + h,
                );
            }
            if s.near() {
                let z = 2.95;
                s.light(
                    [96, 122, 92],
                    Vec3::new(0.6, y, z),
                    Vec2::Y,
                    [1.1, 2.1],
                    false,
                );
                for x in [-3.6, 3.6] {
                    s.light(SHADE, Vec3::new(x, y + 0.9, z), Vec2::Y, [2., 1.3], false);
                }
                // This is the cold box. It hums.
                s.block([186, 190, 190], [4., -4.5, 1.2, 0.9], y + 0.1, y + 1.2);
            }
            s.block(
                tone(LEAF, -6),
                [0., 7.4, 10., 0.7],
                y - 0.3,
                y + 0.5 + 0.5 * grow,
            );
        });
    }
    // The club. It's the most important one, after the oil.
    s.block(c, [0., -14., 36., 12.], y - 0.5, y + 5.);
    s.block([196, 192, 180], [0., -14., 37.4, 13.4], y + 4.9, y + 5.6);
    s.block(tone(c, -4), [0., -15., 14., 11.], y + 5.5, y + 8.6);
    s.block([196, 192, 180], [0., -15., 15., 12.], y + 8.5, y + 9.1);
    s.block([216, 210, 196], [0., -6., 36., 4.6], y + 3.5, y + 3.9);
    for i in 0..11 {
        let x = -17.5 + 3.5 * i as f32;
        s.block(WHITE, [x, -4., 0.3, 0.3], y - 0.3, y + 3.6);
        if s.near() && i < 10 {
            let at = Vec3::new(x + 1.75, y + 0.2, -7.95);
            s.light([86, 112, 122], at, Vec2::Y, [2.2, 2.6], false);
        }
    }
    // The pool, which is where everybody actually is.
    s.block([232, 226, 208], [0., 10., 38., 18.], y - 0.5, y + 0.62);
    s.block([92, 190, 214], [0., 10., 30., 11.], y, y + 0.72);
    if s.near() {
        for i in 1..5 {
            s.block(
                [60, 132, 172],
                [0., 4.5 + 2.2 * i as f32, 28., 0.2],
                y,
                y + 0.76,
            );
        }
    }
    s.block(WHITE, [-16.6, 10., 1.4, 2.4], y, y + 4.);
    s.block([226, 222, 206], [-14.6, 10., 4.6, 0.7], y + 3.9, y + 4.15);
    for i in 0..10 {
        let p = Vec2::new(-16. + 3.5 * i as f32, 17.4);
        let cloth: Colour = [[206, 72, 62], [66, 126, 172], [232, 182, 72]][i % 3];
        if i % 2 == 0 {
            s.post(WHITE, p, &[(0.05, y + 0.5), (0.05, y + 2.8)], 5);
            s.post(cloth, p, &[(1.5, y + 2.4), (0., y + 3.1)], 8);
        } else {
            s.block(cloth, [p.x, p.y, 0.8, 1.9], y + 0.6, y + 1.);
        }
    }
    // A church with a little pointy hat.
    let q = Vec2::new(33., 22.);
    s.block(c, [q.x, q.y, 8., 15.], y - 0.5, y + 5.);
    s.placed(q, 0.5 * PI, |s| {
        s.ridged([178, 112, 84], [0., 0., 16., 9.], y + 4.9, 3.2)
    });
    s.block(c, [q.x, q.y + 9., 4., 4.], y - 0.5, y + 9.);
    s.hipped(
        [178, 112, 84],
        [q.x, q.y + 9., 4.6, 4.6],
        [y + 8.9, y + 13.],
    );
    s.light(
        OAK,
        Vec3::new(q.x, y, q.y + 11.05),
        Vec2::Y,
        [1.5, 2.6],
        true,
    );
    // And tennis, for getting hot again.
    let t = Vec2::new(-32., 22.);
    s.block([92, 132, 102], [t.x, t.y, 15., 26.], y - 0.5, y + 0.58);
    for k in [-1., 1.] {
        s.block(WHITE, [t.x + 5. * k, t.y, 0.2, 22.], y, y + 0.66);
        s.block(WHITE, [t.x, t.y + 11. * k, 10.2, 0.2], y, y + 0.66);
    }
    s.block([236, 236, 230], [t.x, t.y, 12., 0.1], y, y + 1.5);
    for i in 0..s.steps(54, 36, 16) {
        let a = 2.39996 * i as f32;
        let r = 0.44 + 0.4 * odd(i);
        let p = Vec2::new(half[0] * r * a.cos(), half[1] * r * a.sin());
        let h = (5. + 3. * odd(i + 5)) * (0.5 + 0.5 * grow);
        if i % 3 == 0 {
            palm(s, p, y, h);
        } else {
            bush(s, p, y, 0.8 * h, i);
        }
    }
    // The water tower. You can see it from anywhere, so you can't say you got lost.
    let w = Vec2::new(0., -58.);
    for k in 0..6 {
        let p = w + 3.6 * Vec2::from_angle(1.047 * k as f32);
        s.post([186, 190, 190], p, &[(0.3, y - 0.3), (0.3, y + 15.)], 6);
    }
    s.post(
        [216, 218, 214],
        w,
        &[(4.4, y + 14.9), (4.6, y + 19.6), (0.2, y + 21.6)],
        s.steps(20, 14, 10),
    );
    crowd(s, 24, [0., 14.8, 34., 3.], y + 0.6);
    crowd(s, 12, [0., 34., 60., 8.], y);
}

/// Herod's winter house. He had it built on both sides of a river, because then it's always the other side that's nice. In summer
/// the river goes away and it's just a big ditch in your house.
pub(super) fn winter(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [124., 112.];
    let bed = |x: f32| 6. + 4. * (0.04 * x).sin();
    let mound = Vec2::new(58., 58.);
    let high = |p: Vec2| {
        let side = ease(0.97, 0.78, (p / Vec2::from(half)).length());
        let up = 5.4 * ease(24., 11., (p - mound).length());
        LOW + side * (1.3 + 3.9 * ease(5., 10., (p.y - bed(p.x)).abs()) + up)
    };
    let y = LOW + 5.2;
    ground(s, half, [124, 112], high, |p, h, steep| {
        let d = (p.y - bed(p.x)).abs();
        let c = mix([222, 194, 148], [202, 172, 128], 0.5 + 0.9 * slow(p, 0.05));
        if d < 9. {
            let stones = mix([196, 184, 164], [166, 152, 134], 0.5 + 0.9 * slow(p, 0.3));
            let wet = ease(3.4, 2.4, d) * if now { 0.25 } else { 1. };
            return mix(mix(stones, [86, 136, 136], wet), c, ease(6., 9., d));
        }
        let c = mix(c, [184, 152, 112], ease(y + 1., y + 5., h));
        mix(c, [172, 138, 102], ease(0.6, 1.3, steep))
    });
    let c: Colour = if now {
        [196, 166, 128]
    } else {
        [236, 222, 192]
    };
    hall(s, c, y, now);
    garden(s, c, y, now);
    // The pool. He's supposed to have had his brother-in-law held under in one of these, so I just put my feet in.
    let p = Vec2::new(64., -22.);
    for k in [-1., 1.] {
        s.block(c, [p.x, p.y + 11. * k, 38., 2.], y - 1., y + 1.);
        s.block(c, [p.x + 18. * k, p.y, 2., 20.], y - 1., y + 1.05);
    }
    s.block(
        if now { [206, 180, 138] } else { [82, 162, 176] },
        [p.x, p.y, 34., 20.],
        y - 1.,
        y + 0.6,
    );
    belvedere(s, c, mound, y + 5.3, now);
    // His bridge.
    let x = 20.;
    if !now {
        for z in [-1., 1.] {
            s.block(c, [x, bed(x) + 4.6 * z, 5., 2.4], LOW, y + 0.3);
        }
        s.block(tone(c, -7), [x, bed(x), 5.6, 24.], y + 0.2, y + 0.9);
        for k in [-1., 1.] {
            s.block(c, [x + 2.6 * k, bed(x), 0.4, 24.], y + 0.8, y + 1.7);
        }
        crowd(s, 5, [x, bed(x), 3., 18.], y + 0.9);
    }
    bits(s, c, if now { 90 } else { 8 }, [0., -50., 140., 40.], y);
    crowd(s, if now { 7 } else { 30 }, [-10., -18., 90., 5.], y);
    for i in 0..s.steps(40, 28, 12) {
        let a = 2.39996 * i as f32;
        let p = Vec2::new(104. * a.cos(), 94. * a.sin()) * (0.82 + 0.1 * odd(i));
        let clear = (p.y - bed(p.x)).abs() > 13. && (p - mound).length() > 27.;
        if clear && (!now || i % 4 == 0) {
            palm(s, p, high(p), 7. + 3. * odd(i + 1));
        }
    }
    palm(s, Vec2::new(36., -52.), y, 18.);
}

const RED: Colour = [172, 72, 56];

/// The north side, where you got told things.
fn hall(s: &mut Site, c: Colour, y: f32, now: bool) {
    // The big room: nineteen by twenty-nine, with pillars round three sides, so whoever's talking has somewhere to walk.
    let q = Vec2::new(-44., -36.);
    if now {
        rooms(s, c, [q.x, q.y, 30., 21.], y, 1.3);
        rooms(s, c, [q.x + 35., q.y, 38., 23.], y, 1.2);
    } else {
        for k in [-1., 1.] {
            s.block(c, [q.x, q.y + 10.2 * k, 31., 1.4], y - 1., y + 8.);
            s.block(c, [q.x + 15. * k, q.y, 1.4, 19.], y - 1., y + 7.95);
        }
        s.block(RED, [q.x, q.y, 31.6, 22.4], y + 7.9, y + 8.5);
        s.hipped([186, 106, 78], [q.x, q.y, 33., 24.], [y + 8.4, y + 12.]);
        // Two courtyards, one for each mood.
        for i in 0..2 {
            let p = Vec2::new(q.x + 27. + 19. * i as f32, q.y);
            for k in [-1., 1.] {
                s.block(
                    tone(c, -4),
                    [p.x, p.y + 9.4 * k, 18.6, 3.6],
                    y - 1.,
                    y + 4.8,
                );
                s.block(
                    [186, 106, 78],
                    [p.x, p.y + 9. * k, 19., 5.],
                    y + 4.7,
                    y + 5.2,
                );
                for j in 0..5 {
                    let at = Vec2::new(p.x - 6.8 + 3.4 * j as f32, p.y + 6.8 * k);
                    column(s, [242, 232, 208], at, 0.34, y, y + 4., true);
                }
            }
            s.block(tone(c, -4), [p.x + 8.6, p.y, 1.6, 15.], y - 1., y + 4.7);
            for j in 0..3 {
                bush(s, Vec2::new(p.x - 4. + 4. * j as f32, p.y), y, 2.2, j);
            }
        }
    }
    for i in 0..16 {
        let p = q + match i {
            0..6 => Vec2::new(-11. + 4.4 * i as f32, -6.8),
            6..12 => Vec2::new(-11. + 4.4 * (i - 6) as f32, 6.8),
            _ => Vec2::new(-11., -4.1 + 2.7 * (i - 12) as f32),
        };
        if now && i % 2 == 0 {
            column(s, c, p, 0.5, y, y + 0.9 + 1.3 * odd(i), false);
        }
    }
    if !now {
        // You can see some of the pillars, through the doors on the river side.
        for i in 0..7 {
            let x = q.x - 12. + 4. * i as f32;
            column(
                s,
                [242, 232, 208],
                Vec2::new(x, q.y + 13.),
                0.5,
                y,
                y + 6.,
                true,
            );
            if s.near() {
                let at = Vec3::new(x + 2., y, q.y + 10.95);
                if i < 6 {
                    s.light(SHADE, at, Vec2::Y, [2.2, 4.8], false);
                }
            }
        }
        s.block(RED, [q.x, q.y + 12.6, 28., 3.6], y + 6.4, y + 7.);
    }
    // The bath, with a hat on.
    let b = Vec2::new(16., -66.);
    if now {
        s.ring(c, b, [4.4, 5.6], y - 0.5, y + 2.2);
    } else {
        let n = s.steps(20, 14, 10);
        s.post(c, b, &[(6., y - 1.), (6., y + 5.)], n);
        s.post(
            tone(c, -14),
            b,
            &[
                (6.3, y + 4.9),
                (5.6, y + 7.),
                (3.6, y + 8.8),
                (0.5, y + 9.7),
            ],
            n,
        );
    }
}

/// The south side, where you got away from it.
fn garden(s: &mut Site, c: Colour, y: f32, now: bool) {
    // Over the ditch: a garden in a hole, with a hundred pillars and a wall full of cupboards for statues.
    let g = Vec2::new(-36., 40.);
    let (l, w) = (92., 32.);
    for k in [-1., 1.] {
        let r = [g.x + 0.5 * l * k, g.y, 1.4, w - 1.4];
        if now {
            s.broken(c, r, y, 1.2);
        } else {
            s.block(c, r, y - 1., y + 4.6);
        }
        for i in 0..7 {
            let p = Vec2::new(g.x + (0.5 * l - 4.) * k, g.y - 12. + 4. * i as f32);
            if !now {
                column(s, [242, 232, 208], p, 0.4, y, y + 4., true);
            } else if i % 3 == 0 {
                column(s, c, p, 0.4, y, y + 1. + odd(i), false);
            }
        }
    }
    let back = g.y + 0.5 * w;
    for i in 0..24 {
        let x = g.x - 0.5 * l + l * (i as f32 + 0.5) / 24.;
        let mid = (8..16).contains(&i);
        if mid {
            continue;
        }
        if now {
            s.block(
                tone(c, (i * 7) % 15 - 7),
                [x, back, l / 24. + 0.02, 2.],
                y - 1.,
                y + 1.2 + odd(i as usize),
            );
        } else {
            s.block(c, [x, back, l / 24. + 0.02, 2.], y - 1., y + 5.);
            let at = Vec3::new(x, y + 0.9, back - 1.06);
            s.light(RED, at, Vec2::NEG_Y, [1.7, 3.], i % 2 == 0);
        }
    }
    // Steps in half a circle in the middle. They're not for sitting on. They've got flowerpots on.
    for k in 0..5 {
        let r = 15.2 - 1.9 * k as f32;
        let n = s.steps(14, 10, 6);
        for i in 0..n {
            let a = PI * (i as f32 + 0.5) / n as f32;
            let p = Vec2::new(g.x + r * a.cos(), back - 1. + r * a.sin());
            let top = y + if now { 0.6 } else { 0.8 } * (5 - k) as f32;
            s.placed(p, a + 0.5 * PI, |s| {
                s.block(
                    tone(c, 3 * k - 6),
                    [0., 0., 1.1 * PI * r / n as f32, 1.95],
                    y - 1.,
                    top,
                );
                if !now && s.near() {
                    s.post(
                        [186, 104, 74],
                        Vec2::ZERO,
                        &[(0.2, top - 0.1), (0.32, top + 0.5)],
                        6,
                    );
                    s.boulder(LEAF, Vec2::ZERO, top + 0.4, 0.4);
                }
            });
        }
    }
    for i in 0..if now { 0 } else { 33 } {
        let p = Vec2::new(
            g.x - 35. + 7. * (i % 11) as f32,
            g.y - 9. + 8. * (i / 11) as f32,
        );
        bush(s, p, y, 1.5 + odd(i), i);
    }
}

fn belvedere(s: &mut Site, c: Colour, mound: Vec2, g: f32, now: bool) {
    // The round room, up on its own hill so the breeze could find it.
    if now {
        s.block(tone(c, -8), [mound.x, mound.y, 16., 16.], g - 3., g + 0.7);
        s.ring(c, mound, [5.6, 7.2], g, g + 1.6);
    } else {
        s.block(c, [mound.x, mound.y, 17., 17.], g - 4., g + 1.);
        let n = s.steps(28, 18, 12);
        s.post(c, mound, &[(7.8, g), (7.8, g + 7.)], n);
        s.post(RED, mound, &[(8.2, g + 6.9), (8.2, g + 7.5)], n);
        s.post([186, 106, 78], mound, &[(8.6, g + 7.4), (0.2, g + 11.)], n);
        if s.near() {
            for i in 0..12 {
                let a = TAU * i as f32 / 12.;
                let d = Vec2::from_angle(a);
                let at = mound + 7.86 * d;
                s.light(SHADE, Vec3::new(at.x, g + 2.2, at.y), d, [1.5, 3.4], true);
            }
        }
    }
}

/// Saint John's by the Jordan. It looks like a castle and it's full of monks. In 1927 the ground shook and the top came off, so
/// they put it back on in concrete, because God can't shake concrete as easily.
pub(super) fn yahud(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [84., 78.];
    let y = LOW + 3.2;
    flat(s, half, 3.2, |p| {
        let c = mix([226, 206, 168], [206, 182, 142], 0.5 + 0.9 * slow(p, 0.06));
        mix(c, [150, 154, 98], 0.5 * ease(0.4, 0.9, slow(p, 0.1)))
    });
    let c: Colour = if now {
        [226, 206, 168]
    } else {
        [214, 188, 144]
    };
    let [l, w] = [37.7, 36.9];
    // Four sides round a yard.
    let h = 10.;
    for k in [-1., 1.] {
        s.block(c, [0., k * (0.5 * w - 4.), l, 8.], y - 1., y + h);
        s.block(
            tone(c, -4),
            [k * (0.5 * l - 4.), 0., 8., w - 16.],
            y - 1.,
            y + h - 0.05,
        );
    }
    s.block(tone(c, 6), [0., 0., l - 16., w - 16.], y - 1., y + 4.);
    for (a, b) in [
        ([-1., -1.], [1., -1.]),
        ([1., -1.], [1., 1.]),
        ([1., 1.], [-1., 1.]),
        ([-1., 1.], [-1., -1.]),
    ] {
        let e = Vec2::new(0.5 * l - 0.4, 0.5 * w - 0.4);
        s.merlons(
            tone(c, 5),
            [Vec2::from(a) * e, Vec2::from(b) * e],
            y + h - 0.05,
            2.1,
            [1.2, 1.1, 0.7],
        );
    }
    for (x, z) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
        let p = Vec2::new(0.5 * l * x, 0.5 * w * z);
        s.block(tone(c, -7), [p.x, p.y, 5.6, 5.6], y - 1., y + h + 1.4);
        s.block(tone(c, 3), [p.x, p.y, 6.2, 6.2], y + h + 1.3, y + h + 1.9);
    }
    // The church, sticking up at the back.
    let q = Vec2::new(0., -7.);
    s.block(tone(c, 4), [q.x, q.y, 17., 13.], y + 3., y + 13.);
    s.block(tone(c, -6), [q.x, q.y, 17.6, 13.6], y + 12.9, y + 13.5);
    let n = s.steps(24, 16, 12);
    s.post(c, q, &[(4.6, y + 13.), (4.6, y + 16.4)], n);
    let dome: Colour = if now {
        [214, 208, 192]
    } else {
        [196, 176, 142]
    };
    s.post(
        dome,
        q,
        &[
            (5., y + 16.3),
            (5., y + 16.8),
            (4.7, y + 18.4),
            (3.6, y + 20.1),
            (1.8, y + 21.2),
            (0.2, y + 21.6),
        ],
        n,
    );
    if !now {
        // It was all ribs, like a melon. I did not lick it. I did.
        for i in 0..12 {
            let d = Vec2::from_angle(TAU * i as f32 / 12.);
            for (a, b) in [
                ((4.95, 16.8), (4.6, 18.5)),
                ((4.6, 18.5), (3.4, 20.2)),
                ((3.4, 20.2), (1.5, 21.3)),
            ] {
                let at = |(r, h): (f32, f32)| Vec3::new(q.x + r * d.x, y + h, q.y + r * d.y);
                if s.near() {
                    s.beam(tone(dome, 12), at(a), at(b), 0.26);
                }
            }
        }
    }
    let gold: Colour = [222, 182, 92];
    s.block(gold, [q.x, q.y, 0.18, 0.18], y + 21.4, y + 24.4);
    s.block(gold, [q.x, q.y, 1.3, 0.18], y + 23.2, y + 23.4);
    // The bells.
    let t = Vec2::new(0., 0.5 * w - 2.6);
    let th = if now { 17. } else { 13.4 };
    s.block(tone(c, 3), [t.x, t.y, 5., 5.], y + h - 0.5, y + th - 3.4);
    for (u, v) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
        s.block(
            c,
            [t.x + 1.95 * u, t.y + 1.95 * v, 1.1, 1.1],
            y + th - 3.5,
            y + th,
        );
    }
    s.block(
        tone(c, -6),
        [t.x, t.y, 5.6, 5.6],
        y + th - 0.1,
        y + th + 0.5,
    );
    s.post(
        [176, 136, 72],
        t,
        &[(0.9, y + th - 2.6), (0.6, y + th - 1.4), (0.1, y + th - 1.)],
        8,
    );
    if s.near() {
        let z = 0.5 * w + 0.04;
        s.light([86, 62, 46], Vec3::new(0., y, z), Vec2::Y, [2.8, 4.2], true);
        for i in 0..5 {
            for v in [-1., 1.] {
                let x = v * (4.6 + 2.5 * i as f32);
                if i < 4 {
                    s.light(SHADE, Vec3::new(x, y + 6., z), Vec2::Y, [1., 1.9], true);
                }
                for k in [-1., 1.] {
                    let at = Vec3::new(k * (0.5 * l + 0.04), y + 6., 0.9 * x);
                    s.light(SHADE, at, Vec2::new(k, 0.), [1., 1.9], true);
                }
            }
        }
        for i in 0..8 {
            let d = Vec2::from_angle(TAU * (i as f32 + 0.5) / 8.);
            let at = q + 4.56 * d;
            s.light(SHADE, Vec3::new(at.x, y + 13.9, at.y), d, [0.8, 1.8], true);
        }
    }
    for k in 0..3 {
        s.block(
            tone(c, 9),
            [0., 0.5 * w + 2.7 - 0.9 * k as f32, 7., 1.],
            y - 0.5,
            y + 0.56 + 0.3 * k as f32,
        );
    }
    crowd(s, if now { 16 } else { 12 }, [0., 32., 46., 10.], y);
    if !now {
        let donkey = Beast {
            coat: [156, 142, 126],
            size: [1.2, 1., 0.5],
            horns: 0.,
        };
        for i in 0..6 {
            beast(
                s,
                donkey,
                Vec2::new(-24. + 4. * i as f32, 40. + 3. * odd(i)),
                0.3,
                y,
            );
        }
    }
    for i in 0..14 {
        let a = 2.39996 * i as f32 + 0.4;
        let p = Vec2::new(68. * a.cos(), 62. * a.sin()) * (0.72 + 0.2 * odd(i));
        if p.abs().max_element() > 27. && (p.y < 20. || p.x.abs() > 30.) {
            if i % 2 == 0 {
                palm(s, p, y, 6. + 3. * odd(i));
            } else {
                thorn(s, p, y, 3.6 + 2. * odd(i));
            }
        }
    }
}
