//! Water, and where it comes from, and what it does when nobody's looking.
use super::*;

/// Ivriz. There's a little king and a very big god with grapes on. The king's saying thank you for the water. He's been saying it for two thousand seven hundred years, so it must've been really nice.
pub(super) fn ivriz(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [70., 62.];
    let way = |_: f32| 1.;
    let high = |p: Vec2| {
        let face = p.y + 9. + 3. * slow(p, 0.12) * ease(5., 12., p.x.abs());
        LOW + 3.4 + 15. * ease(0.6, -3., face) + 9. * ease(-4., -34., p.y)
            - 2.9 * ease(5.4, 3., (p.x - way(p.y)).abs()) * ease(-7., -4., p.y)
            + 0.5 * slow(p, 0.08)
    };
    ground(s, half, [140, 124], high, |p, _, steep| {
        if p.y > -6. && (p.x - way(p.y)).abs() < 4. {
            return [82, 152, 156];
        }
        mix(
            mix([112, 146, 76], [156, 162, 92], 0.5 + 0.9 * slow(p, 0.07)),
            mix([186, 160, 128], [156, 132, 108], 0.5 + 0.9 * slow(p, 0.13)),
            ease(0.4, 0.9, steep),
        )
    });
    let y = LOW + 4.4;
    let rock: Colour = [182, 150, 118];
    s.block(rock, [0., -9., 13., 6.], LOW - 1., y + 10.6);
    let z = -6.;
    s.block(tone(rock, 12), [0., z, 7.4, 0.5], y - 0.2, y + 8.6);
    let c = if now { tone(rock, 36) } else { [232, 196, 142] };
    relief(s, c, [z + 0.25, y + 0.7]);
    for i in 0..16 {
        let a = Vec2::new(-26. + 52. * odd(i), -7. + 3.4 * odd(i + 20));
        if a.x.abs() > 8. {
            s.boulder(
                tone(rock, (i as i32 * 7) % 21 - 12),
                a,
                LOW + 2.6,
                1.3 + 1.5 * odd(i + 6),
            );
        }
    }
    // The water comes out at the bottom, all at once, and it's freezing. I put one foot in. I've got five warm ones.
    for i in 0..if s.near() { 9 } else { 0 } {
        let x = -3.2 + 0.9 * i as f32;
        s.block(
            [226, 240, 240],
            [x, -5.5, 0.6, 1.2],
            LOW,
            LOW + 1.5 + 0.5 * odd(i),
        );
    }
    if now {
        for v in [-1., 1.] {
            for i in 0..14 {
                let q = -4. + 3.6 * i as f32;
                let x = way(q) + 5.2 * v;
                s.block([206, 200, 188], [x, q, 0.9, 3.9], LOW + 1., LOW + 4.5);
            }
        }
        s.block(
            [142, 106, 76],
            [way(13.), 13., 13., 2.4],
            LOW + 4.5,
            LOW + 4.9,
        );
        for i in 0..8 {
            let p = Vec2::new(if i % 2 == 0 { -17. } else { 19. }, 2. + 5.6 * i as f32);
            let g = high(p);
            s.block([166, 122, 82], [p.x, p.y, 2.6, 1.3], g + 0.7, g + 0.9);
            s.block([126, 92, 66], [p.x, p.y, 0.3, 0.3], g - 0.3, g + 0.8);
            for k in [-1.3, 1.3] {
                s.block([146, 106, 74], [p.x, p.y + k, 2.6, 0.5], g - 0.3, g + 0.45);
            }
        }
        crowd(s, 16, [-16., 16., 8., 32.], high(Vec2::new(-16., 16.)));
    } else {
        for i in 0..6 {
            let p = Vec2::new(-11. + 4.4 * i as f32, 0.5);
            if (p.x - way(p.y)).abs() > 5.6 {
                let g = high(p);
                s.post(
                    [176, 112, 76],
                    p,
                    &[(0.3, g - 0.1), (0.5, g + 0.5), (0.25, g + 0.9)],
                    7,
                );
            }
        }
        for i in 0..5 {
            let p = Vec2::new(-22. - 2. * odd(i), 8. + 4. * i as f32);
            beast(s, SHEEP, p, 0.3 + odd(i), high(p));
        }
        crowd(s, 14, [-14., 6., 9., 12.], high(Vec2::new(-14., 6.)));
    }
    let q = Vec2::new(26., -24.);
    big(s, q, high(q), 15.);
    for i in 0..s.steps(70, 46, 16) {
        let p = Vec2::new(-62. + 124. * odd(i), -54. + 108. * odd(i + 90));
        let wet = (p.x - way(p.y)).abs() < 8. && p.y > -8.;
        if on(1.05 * p, half)
            && !wet
            && !(p.x.abs() < 11. && p.y < 6.)
            && !(p.y > -14. && p.y < -4.)
        {
            bush(s, p, high(p), 3.4 + 3.6 * odd(i), i);
        }
    }
}

/// The two of them. The god's got a hat with horns on, boots with curly toes, and his lunch.
fn relief(s: &mut Site, c: Colour, [z, y]: [f32; 2]) {
    let mut put = |c: Colour, x: [f32; 2], h: [f32; 2], out: f32| {
        s.block(
            c,
            [
                0.5 * (x[0] + x[1]),
                z + 0.5 * out - 0.05,
                x[1] - x[0],
                out + 0.1,
            ],
            y + h[0],
            y + h[1],
        );
    };
    let k = tone(c, -14);
    put(c, [-2.5, -2.05], [0.2, 2.6], 0.3);
    put(k, [-2., -1.4], [0.2, 2.5], 0.26);
    put(c, [-2.5, -1.9], [0., 0.35], 0.4);
    put(c, [-1.9, -1.1], [0., 0.3], 0.38);
    put(c, [-2.6, -1.2], [2.4, 4.7], 0.34);
    put(tone(c, -26), [-2.6, -1.2], [3.1, 3.4], 0.4);
    put(c, [-2.3, -1.5], [4.7, 5.9], 0.34);
    put(k, [-1.8, -1.4], [4.5, 5.3], 0.42);
    put(tone(c, -20), [-2.4, -1.4], [5.9, 6.3], 0.38);
    put(c, [-2.15, -1.65], [6.3, 7.1], 0.32);
    for x in [-2.5, -1.4] {
        put(c, [x, x + 0.2], [6., 6.5], 0.36);
    }
    put(c, [-1.2, 0.1], [4., 4.4], 0.34);
    put(k, [-3.1, -2.5], [3.1, 4.3], 0.3);
    for i in 0..4 {
        let x = -0.25 + 0.16 * i as f32;
        put(
            [206, 176, 92],
            [x, x + 0.08],
            [1.2, 5.1 - 0.2 * i as f32],
            0.3,
        );
    }
    for (a, b) in [(-0.9, 3.4), (-0.6, 3.1), (-0.75, 2.8), (-0.95, 3.0)] {
        put([122, 92, 112], [a, a + 0.28], [b, b + 0.3], 0.44);
    }
    // And this is the king. He's not small really. It's only that everybody is, next to a god.
    put(c, [1.35, 2.4], [0.1, 2.7], 0.3);
    put(tone(c, -26), [1.35, 2.4], [1.5, 1.66], 0.34);
    put(c, [1.5, 2.2], [2.7, 3.5], 0.3);
    put(k, [1.4, 1.75], [2.5, 3.], 0.36);
    put(tone(c, -20), [1.45, 2.3], [3.5, 3.9], 0.34);
    put(c, [0.95, 1.4], [2., 2.3], 0.3);
    put(c, [0.95, 1.15], [2.2, 3.2], 0.34);
    for i in 0..7 {
        let x = 0.1 + 0.24 * (i % 3) as f32;
        let h = 5.3 + 0.44 * (i / 3) as f32;
        put(tone(c, -20), [x, x + 0.14], [h, h + 0.26], 0.08);
    }
}

/// The Pisirici Kastel. It's a whole bathroom under the street. You go down some steps and there's a pool, and it's lovely and cool, and nobody up there knows you're in.
pub(super) fn kastel(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [62., 58.];
    let top = LOW + 8.6;
    let pit = |p: Vec2| (p.x.abs() - 12.).max((p.y - 1.).abs() - 9.);
    let high = |p: Vec2| {
        LOW + 1.
            + 7.6 * ease(0.1, 0.9, pit(p)) * ease(62., 44., p.x.abs()) * ease(58., 41., p.y.abs())
    };
    ground(s, half, [124, 116], high, |p, _, _| {
        mix([206, 190, 160], [186, 170, 140], 0.5 + 0.9 * slow(p, 0.09))
    });
    let c: Colour = if now {
        [206, 190, 158]
    } else {
        [222, 206, 172]
    };
    let y = LOW + 1.;
    for (r, k) in [
        ([0., -8.8, 26., 1.6], 0),
        ([0., 10.8, 26., 1.6], 1),
        ([-12.8, 1., 1.6, 21.], 2),
        ([12.8, 1., 1.6, 21.], 3),
    ] {
        s.block(tone(c, 4 * k - 8), r, y - 0.6, top + 0.5);
        s.block(
            tone(c, 12),
            [r[0], r[1], r[2] + 0.2, r[3] + 0.2],
            top + 0.4,
            top + 0.7,
        );
    }
    s.block(tone(c, -12), [0., 1., 24., 18.], y - 0.4, y + 0.1);
    // Seven metres down. I counted the steps and then I flew, and it's quicker.
    for i in 0..11 {
        let t = i as f32;
        s.block(
            tone(c, (i * 3) % 7 - 3),
            [-10.9 + 0.94 * t, 8.3, 1., 3.2],
            y - 0.2,
            top + 0.1 - 0.66 * (t + 1.),
        );
    }
    for (x, w, l) in [(-4.4, 8.4, 8.), (6.4, 7.2, 8.)] {
        s.block(tone(c, 8), [x, -2.6, w + 1.2, l + 1.2], y, y + 0.9);
        s.block([62, 142, 156], [x, -2.6, w, l], y + 0.5, y + 0.98);
    }
    for v in 0..4 {
        let x = -9.3 + 6.2 * v as f32;
        s.light(
            SHADE,
            Vec3::new(x, y + 1., -7.96),
            Vec2::Y,
            [3.6, 4.6],
            true,
        );
        s.light(
            [42, 92, 106],
            Vec3::new(x, y + 1., -7.9),
            Vec2::Y,
            [1.4, 1.4],
            true,
        );
    }
    for z in [-3.4, 2.8] {
        s.light(
            SHADE,
            Vec3::new(-11.96, y + 0.3, z),
            Vec2::X,
            [3., 4.4],
            true,
        );
        s.light(
            SHADE,
            Vec3::new(11.96, y + 0.3, z),
            -Vec2::X,
            [3., 4.4],
            true,
        );
    }
    for x in [-1.9, 2.1] {
        s.post(
            tone(c, 10),
            Vec2::new(x, 3.4),
            &[(0.7, y - 0.2), (0.62, top + 0.4)],
            s.steps(10, 8, 6),
        );
    }
    s.block(tone(c, 6), [0.1, -2.6, 1.6, 13.], top - 0.7, top + 0.5);
    // This bit's got a lid on. People say their prayers in there.
    s.block(tone(c, -4), [8.4, 7.2, 7., 5.6], y - 0.2, y + 4.6);
    s.light(SHADE, Vec3::new(8.4, y, 4.36), -Vec2::Y, [1.8, 3.4], true);
    for i in 0..s.steps(40, 40, 30) {
        let a = TAU * i as f32 / 40.;
        let p = Vec2::new(
            (34. + 5. * odd(i)) * a.cos(),
            (31. + 5. * odd(i + 7)) * a.sin(),
        );
        if p.y.abs() < 6. {
            continue;
        }
        if now {
            let h = 7. + 4. * odd(i);
            let ink = tone([212, 198, 172], (i as i32 * 7) % 23 - 12);
            s.block(ink, [p.x, p.y, 8.4, 7.6], top - 4., top + h);
            s.block(
                tone(ink, -18),
                [p.x, p.y, 8.8, 8.],
                top + h - 0.1,
                top + h + 0.6,
            );
            for (v, d) in [(Vec2::Y, 3.8), (-Vec2::Y, 3.8)] {
                for f in 0..2 {
                    let o = p + d * v;
                    panes(
                        s,
                        [82, 106, 126],
                        [o - 3.6 * Vec2::X, o + 3.6 * Vec2::X],
                        v,
                        3,
                        top + 1.2 + 3. * f as f32,
                        [1.1, 1.6],
                    );
                }
            }
        } else {
            let h = 3.6 + 1.2 * odd(i);
            let ink = tone([216, 196, 156], (i as i32 * 7) % 19 - 9);
            s.block(ink, [p.x, p.y, 8., 7.4], top - 4., top + h);
            s.block(
                tone(ink, 8),
                [p.x, p.y, 8.5, 7.9],
                top + h - 0.1,
                top + h + 0.5,
            );
            panes(
                s,
                SHADE,
                [p + Vec2::new(-3.4, 3.7), p + Vec2::new(3.4, 3.7)],
                Vec2::Y,
                2,
                top + 0.9,
                [0.9, 1.6],
            );
        }
    }
    if now {
        for v in [-12.1, 14.1] {
            for i in 0..9 {
                let x = -12. + 3. * i as f32;
                s.block([92, 98, 102], [x, v, 0.14, 0.14], top, top + 1.2);
            }
            s.block([92, 98, 102], [0., v, 24., 0.12], top + 1.1, top + 1.2);
        }
    }
    big(s, Vec2::new(19.5, -14.), top, 12.);
    crowd(s, if now { 7 } else { 12 }, [0., 4., 12., 2.4], y);
    crowd(s, if now { 18 } else { 14 }, [-19., 2., 7., 32.], top);
}

/// Basilica Therma. The Romans built a front for a puddle. It's a very hot puddle, and it's never once gone cold, and the front's still there.
pub(super) fn therma(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [66., 62.];
    flat(s, half, 3.6, |p| {
        mix([196, 184, 158], [172, 166, 132], 0.5 + 0.9 * slow(p, 0.08))
    });
    let y = LOW + 3.6;
    let c: Colour = if now {
        [206, 196, 178]
    } else {
        [236, 230, 216]
    };
    let water: Colour = [72, 158, 162];
    s.block(tone(c, -12), [0., 5., 37., 24.], y - 1., y + 0.8);
    s.block(tone(c, 4), [0., 6.4, 25.6, 15.1], y, y + 1.3);
    s.block(water, [0., 6.4, 23.3, 12.8], y + 0.9, y + 1.36);
    let z = -4.;
    s.block(tone(c, -10), [0., z - 3.6, 32., 7.6], y - 1., y + 1.3);
    s.block(water, [0., z - 4.2, 16., 4.], y + 1., y + 1.36);
    let b = y + 1.3;
    front(s, c, z, y, now);
    for k in [-1., 1.] {
        s.arc(
            tone(c, 2),
            Vec2::new(17.6 * k, 0.6),
            [2.6, 2.],
            [0., TAU],
            s.steps(16, 12, 8),
            [y, y + 1.5],
        );
        s.post(
            water,
            Vec2::new(17.6 * k, 0.6),
            &[(2.02, y), (2.02, y + 1.3)],
            s.steps(16, 12, 8),
        );
    }
    if now {
        s.broken(tone(c, -14), [0., z - 7.4, 30., 1.4], y, 3.2);
        for (i, x) in [-15.4, 15.4].into_iter().enumerate() {
            s.broken(tone(c, -10), [x, z - 4., 1.4, 7.], y, 3. + i as f32);
        }
    } else {
        s.block(tone(c, -6), [0., z - 8., 32., 1.4], y, b + 9.3);
        for x in [-15.6, 15.6] {
            s.block(tone(c, -3), [x, z - 4., 1.4, 7.6], y, b + 9.3);
        }
        s.ridged(TILE, [0., z - 4., 33.4, 10.4], b + 9.5, 3.4);
        for x in [-15.6, 15.6] {
            s.block(tone(c, -3), [x, 5.5, 1.4, 17.], y, y + 3.6);
        }
    }
    // It's forty-five degrees. That's tea. I had a look at people going in and they all make the same noise.
    for i in 0..if s.near() { 16 } else { 0 } {
        let p = Vec2::new(-10. + 20. * odd(i), 1.4 + 10. * odd(i + 30));
        s.boulder([216, 176, 146], p, y + 1.2, 0.2);
    }
    for i in 0..36 {
        let a = TAU * i as f32 / 36.;
        let p = Vec2::new(
            (40. + 5. * odd(i)) * a.cos(),
            (36. + 5. * odd(i + 9)) * a.sin(),
        );
        if on(1.02 * p, half) {
            cottage(s, p, y, i);
        }
    }
    big(s, Vec2::new(25., -15.), y, 17.);
    for i in 0..14 {
        let p = Vec2::new(-28. + 56. * odd(i), if i % 2 == 0 { -20. } else { 24. });
        bush(s, p, y, 3. + 2. * odd(i), i);
    }
    crowd(s, if now { 18 } else { 30 }, [0., 19., 40., 6.], y);
}

/// Two rows of arches, one on top of the other. They've got bulls on, and lions, and there's a snake, and he's the doctor.
fn front(s: &mut Site, c: Colour, z: f32, y: f32, now: bool) {
    let b = y + 1.3;
    let n = 9;
    for i in 0..=n {
        let x = -14.4 + 3.2 * i as f32;
        let all = !now || (1..n).contains(&i);
        s.block(
            tone(c, (i * 5) % 9 - 4),
            [x, z, 1.1, 1.5],
            b - 0.2,
            b + if all { 9.3 } else { 5. },
        );
        for f in 0..2 {
            s.post(
                tone(c, 9),
                Vec2::new(x, z + 1.),
                &[(0.34, b + 4.7 * f as f32), (0.28, b + 4. + 4.7 * f as f32)],
                s.steps(8, 6, 5),
            );
            if f == 1 && !all {
                continue;
            }
            s.block(
                tone(c, 14),
                [x, z + 1., 0.9, 0.9],
                b + 3.8 + 4.7 * f as f32,
                b + 4.3 + 4.7 * f as f32,
            );
        }
    }
    for i in 0..n {
        let x = -12.8 + 3.2 * i as f32;
        for f in 0..2 {
            if now && f == 1 && (i == 0 || i == n - 1) {
                continue;
            }
            let o = b + 4.7 * f as f32;
            let ink = tone(c, (i * 7 + f) % 9 - 6);
            for k in [-1., 1.] {
                s.block(ink, [x + 0.86 * k, z, 0.7, 1.4], o + 2.7, o + 4.3);
                s.block(ink, [x + 0.36 * k, z, 0.74, 1.4], o + 3.3, o + 4.3);
            }
            s.block(tone(c, 6), [x, z + 0.2, 3.3, 1.9], o + 4.2, o + 4.8);
            if s.near() {
                let m = [x, z + 1.24];
                match i % 3 {
                    0 => s.boulder(tone(c, -24), Vec2::from(m), o + 4.3, 0.26),
                    1 => s.block(tone(c, -26), [m[0], m[1], 0.9, 0.2], o + 4.36, o + 4.66),
                    _ => s.block(tone(c, -20), [m[0], m[1], 0.3, 0.24], o + 4.3, o + 4.74),
                }
            }
        }
    }
}

/// Ballica Cave. I've taken the front off so you can see in. The ones on the ceiling are called onions. They took three million years to grow and you can't even have them on a burger.
pub(super) fn ballica(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [120., 105.];
    let hole = |p: Vec2| ease(44., 38., p.x.abs()) * ease(-31., -26., p.y);
    let high = |p: Vec2| {
        let hill = 62. * ease(64., -70., p.y) * ease(128., 30., p.x.abs()) + 2.4 * slow(p, 0.05);
        LOW + 2.
            + mixf(
                hill,
                (3. + 4. * ease(30., -20., p.y)).min(hill.max(0.)),
                hole(p),
            )
    };
    ground(s, half, [130, 116], high, |p, _, steep| {
        let inside = hole(p) > 0.3 && p.y < 16.;
        if inside {
            return mix([186, 156, 122], [162, 128, 98], 0.5 + 0.9 * slow(p, 0.12));
        }
        mix(
            mix([112, 136, 76], [162, 156, 102], 0.5 + 0.9 * slow(p, 0.05)),
            [172, 160, 140],
            ease(0.7, 1.2, steep),
        )
    });
    let rock: Colour = [176, 152, 126];
    let roof = |p: Vec2| LOW + 34. + 4. * (0.09 * p.x).cos() - 0.1 * p.x.abs() - 0.16 * (p.y + 8.);
    // The lid. It's the whole hill, so it's quite a heavy lid.
    for i in 0..11 {
        for j in 0..4 {
            let p = Vec2::new(-40. + 8. * i as f32, -25. + 8. * j as f32);
            let k = 4 * i + j;
            let lo = roof(p) + 2.4 * odd(k);
            let up = 9. + 5. * odd(k + 50) - 1.6 * j as f32 + 9. * ease(44., 0., p.x.abs());
            s.block(
                tone(rock, (k as i32 * 7) % 15 - 9),
                [p.x, p.y, 8.1, 8.1],
                lo,
                lo + up,
            );
            s.block(
                tone([122, 142, 82], (k as i32 * 5) % 15 - 7),
                [p.x, p.y, 8.3, 8.3],
                lo + up - 0.1,
                lo + up + 0.8,
            );
        }
    }
    for k in [-1., 1.] {
        for j in 0..4 {
            let z = -25. + 8. * j as f32;
            s.taper(
                tone(rock, 4 * j - 9),
                [44. * k, z, 10., 8.1],
                LOW - 1.,
                LOW + 44. - 2. * j as f32,
                [7., 8.1],
            );
        }
    }
    s.block(tone(rock, -26), [0., -29.4, 88., 3.], LOW - 1., LOW + 40.);
    let spot = |i: usize| Vec2::new(-34. + 68. * odd(i), -24. + 24. * odd(i + 130));
    drips(s, &spot, &high, &roof);
    if now {
        walk(s, &high);
    }
    for i in 0..if s.near() { 22 } else { 0 } {
        let p = spot(i + 700);
        let y = roof(p) - 3. - 9. * odd(i);
        s.block([52, 44, 46], [p.x, p.y, 1., 0.16], y, y + 0.2);
        s.block([62, 52, 52], [p.x, p.y, 0.26, 0.4], y - 0.1, y + 0.26);
    }
    let q = Vec2::new(-4., -52.);
    big(s, q, high(q), 19.);
    for i in 0..s.steps(150, 90, 24) {
        let p = Vec2::new(-112. + 224. * odd(i), -96. + 186. * odd(i + 250));
        let clear = p.x.abs() < 52. && p.y > -38. && p.y < 40.;
        if on(1.03 * p, half) && !clear {
            if i % 3 == 0 {
                pine(s, p, high(p), [2.2, 7. + 5. * odd(i)], i);
            } else {
                bush(s, p, high(p), 3. + 3. * odd(i), i);
            }
        }
    }
    let g = Vec2::new(0., 26.);
    crowd(s, if now { 22 } else { 0 }, [g.x, g.y, 30., 8.], high(g));
}

fn mixf(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// The ones that hang down and the ones that stick up. Sometimes they meet in the middle. It takes ages and then they're stuck.
fn drips(
    s: &mut Site,
    spot: &impl Fn(usize) -> Vec2,
    high: &impl Fn(Vec2) -> f32,
    roof: &impl Fn(Vec2) -> f32,
) {
    let n = s.steps(8, 6, 5);
    for i in 0..s.steps(150, 90, 30) {
        let p = spot(i);
        let c = tone(
            [[226, 196, 156], [206, 162, 116], [236, 216, 186]][i % 3],
            (i as i32 * 7) % 15 - 7,
        );
        let up = roof(p) + 2.6;
        let lo = high(p) - 0.4;
        let r = 0.5 + 0.7 * odd(i + 3);
        match i % 5 {
            0 | 1 => s.post(c, p, &[(0.04, up - 6. - 7. * odd(i)), (r, up)], n),
            2 => {
                // An onion.
                let h = up - 5. - 4. * odd(i);
                s.post(
                    c,
                    p,
                    &[
                        (0., h - 0.9),
                        (0.7 + r, h + 0.5),
                        (0.5 * r, h + 2.),
                        (0.4, h + 2.6),
                        (0.6, up),
                    ],
                    n,
                );
            }
            3 => s.post(
                c,
                p,
                &[
                    (1.5 * r, lo),
                    (r, lo + 2. + 5. * odd(i)),
                    (0.1, lo + 4. + 8. * odd(i)),
                ],
                n,
            ),
            _ => {
                if i % 10 == 4 {
                    let m = 0.5 * (lo + up);
                    s.post(
                        c,
                        p,
                        &[(2.1 * r, lo), (r, m), (1.2 * r, m + 4.), (2.3 * r, up)],
                        n,
                    );
                } else {
                    s.post(c, p, &[(0.05, up - 9. - 6. * odd(i)), (0.8 * r, up)], n);
                }
            }
        }
    }
}

/// Somebody's put a path in, with lights, so that you don't tread on three million years.
fn walk(s: &mut Site, high: &impl Fn(Vec2) -> f32) {
    let at = [
        [-4., 22.],
        [-8., 6.],
        [-26., -4.],
        [-22., -18.],
        [0., -14.],
        [22., -19.],
        [30., -4.],
    ]
    .map(Vec2::from);
    for (i, w) in at.windows(2).enumerate() {
        let d = w[1] - w[0];
        let n = (d.length() / 4.).ceil() as usize;
        for k in 0..n {
            let p = w[0].lerp(w[1], (k as f32 + 0.5) / n as f32);
            let y = high(p) + 1.1;
            s.placed(p, d.to_angle(), |s| {
                let l = d.length() / n as f32 + 0.3;
                s.block([142, 112, 84], [0., 0., l, 2.2], y - 0.3, y);
                s.block([92, 84, 76], [0., 0., 0.3, 1.6], y - 2.6, y - 0.2);
                for v in [-1.05, 1.05] {
                    s.block([112, 106, 98], [0., v, l, 0.1], y + 0.9, y + 1.);
                    s.block([112, 106, 98], [0., v, 0.1, 0.1], y - 0.1, y + 1.);
                }
                s.block([255, 226, 142], [0., 1.3, 0.4, 0.4], y - 0.1, y + 0.3);
            });
            if (k + i) % 2 == 0 {
                crowd(s, 1, [p.x, p.y, 0.8, 0.8], y);
            }
        }
    }
}
