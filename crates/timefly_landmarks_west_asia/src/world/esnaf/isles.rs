//! Two islands and a memorial. You've got to get a boat to the islands. I didn't.
use super::*;

/// The Maiden's Castle. A king was told a snake would bite his daughter, so he put her on an island. Then somebody sent her a basket of grapes.
pub(super) fn korykos(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [150., 115.];
    let isle = [
        [-68., 2.],
        [-60., -30.],
        [-34., -50.],
        [-4., -46.],
        [42., -25.],
        [70., 2.],
        [58., 18.],
        [34., 27.],
        [12., 40.],
        [-34., 50.],
        [-58., 42.],
    ];
    let high = |p: Vec2| LOW + 3. * ease(-2., 9., inside(&isle, p) + 1.6 * slow(p, 0.2));
    ground(s, half, [116, 90], high, |p, _, _| {
        let d = inside(&isle, p);
        mix(
            sea(-d),
            mix([222, 200, 158], [196, 176, 136], 0.5 + 0.9 * slow(p, 0.12)),
            ease(-1., 2., d),
        )
    });
    let y = LOW + 3.;
    let c: Colour = [216, 192, 148];
    let ring = [
        [-56., 4.],
        [-50., -25.],
        [-30., -42.],
        [-4., -38.],
        [38., -19.],
        [58., 3.],
        [32., 18.],
        [10., 30.],
        [-34., 40.],
        [-52., 33.],
        [-56., 4.],
    ]
    .map(Vec2::from);
    if now {
        walls(s, c, &ring[1..8], [y - 4., y + 6.6], 15., &[0., 0., 2.]);
        walls(s, tone(c, -6), &ring[7..11], [y - 4., y + 2.2], 15., &[0.]);
    } else {
        walls(s, c, &ring, [y - 4., y + 8.4], 15., &[0., 0., 2.]);
    }
    for (i, q) in [0, 2, 4, 5, 7, 8].into_iter().enumerate() {
        let p = ring[q];
        let round = i % 2 == 1;
        let h = if now && q > 6 {
            6.
        } else {
            13.5 + 1.4 * odd(i)
        };
        let c = tone(c, 4 * i as i32 - 9);
        if round {
            s.post(c, p, &[(5.4, y - 4.), (5., y + h)], s.steps(14, 10, 7));
            s.post(
                tone(c, 7),
                p,
                &[(5.5, y + h - 0.1), (5.5, y + h + 1.)],
                s.steps(14, 10, 7),
            );
        } else {
            keep(s, c, [p.x, p.y, 9.4], y - 4., y + h);
        }
    }
    // Her tower. It's the tallest, so she could see the boat with the grapes.
    let t = ring[5] + Vec2::new(-7., 0.);
    keep(s, tone(c, 9), [t.x, t.y, 10.6], y - 3., y + 20.);
    s.block([176, 126, 82], [t.x, t.y, 0.3, 0.3], y + 19.5, y + 27.);
    s.block(
        [196, 46, 46],
        [t.x + 2.1, t.y, 4., 0.12],
        y + 24.2,
        y + 26.7,
    );
    for v in [-Vec2::X, Vec2::Y] {
        for k in 0..if s.near() { 2 } else { 0 } {
            let q = t + 5.36 * v;
            s.light(
                SHADE,
                Vec3::new(q.x, y + 9. + 5. * k as f32, q.y),
                v,
                [1.2, 2.2],
                true,
            );
        }
    }
    let a = ring[7];
    arches(
        s,
        SHADE,
        [a + Vec2::new(-32., 7.6), a + Vec2::new(-10., 3.2)],
        Vec2::new(0.22, 0.975),
        6,
        y + 0.4,
        [1.6, 2.8],
    );
    for (i, r) in [[-24., 2., 22., 12.], [18., 2., 16., 10.]]
        .into_iter()
        .enumerate()
    {
        if now {
            for k in [-0.5, 0.5] {
                s.broken(
                    tone(c, 4 * i as i32 - 3),
                    [r[0], r[1] + k * r[3], r[2], 1.],
                    y - 0.3,
                    2.2,
                );
            }
        } else {
            s.block(tone(c, 4 * i as i32 - 3), r, y - 1., y + 5.);
            s.ridged(
                tone(TILE, -8),
                [r[0], r[1], r[2] + 1., r[3] + 1.],
                y + 4.9,
                2.4,
            );
        }
    }
    if now {
        bits(s, c, 50, [-10., 6., 70., 26.], y);
    }
    for i in 0..if now { 6 } else { 3 } {
        let p = Vec2::from_angle(0.5 + 1.04 * i as f32) * Vec2::new(106., 80.);
        canoe(s, p, 1.1 * i as f32, LOW);
    }
    crowd(s, if now { 16 } else { 18 }, [0., 6., 60., 20.], y);
}

/// The church on Akdamar. There's pictures all over the outside, of lions and grapes and Jonah and a whale who's been drawn by somebody who'd never met one.
pub(super) fn akdamar(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [440., 400.];
    let o = Vec2::new(100., 150.);
    let isle = [
        [-322., 120.],
        [-300., 20.],
        [-272., -95.],
        [-196., -171.],
        [6., -268.],
        [108., -197.],
        [178., -215.],
        [108., -95.],
        [108., 6.],
        [259., 132.],
        [322., 271.],
        [44., 259.],
        [19., 158.],
        [-145., 120.],
    ];
    let high = |p: Vec2| {
        let d = inside(&isle, p) + 5. * slow(p, 0.03);
        let flat = ease(30., 52., (p - o).length());
        let hill = 62.
            * ease(20., 120., d + 0.25 * (-60. - p.x))
            * ease(60., -130., p.x)
            * (0.8 + 0.3 * slow(p, 0.03));
        let base = 9. * ease(-2., 26., d) + 6. * ease(20., 60., d) * flat;
        LOW + base + hill * flat
    };
    ground(s, half, [164, 150], high, |p, _, steep| {
        let d = inside(&isle, p) + 5. * slow(p, 0.03);
        mix(
            sea(-0.8 * d),
            mix(
                mix([202, 182, 136], [166, 162, 106], 0.5 + 0.9 * slow(p, 0.03)),
                [182, 164, 142],
                ease(0.5, 0.9, steep),
            ),
            ease(-3., 3., d),
        )
    });
    let y = high(o) + 0.62;
    let c: Colour = [196, 138, 106];
    s.block(tone(c, 12), [o.x, o.y, 34., 26.], y - 5., y);
    s.placed(o, 0.05, |s| church(s, c, y, now));
    for (i, (x, z, w, d)) in [
        (-6., -24., 30., 9.),
        (26., -18., 12., 16.),
        (-28., 10., 9., 22.),
    ]
    .into_iter()
    .enumerate()
    {
        let c = tone([186, 158, 130], 4 * i as i32 - 4);
        for k in [-0.5, 0.5] {
            if now {
                s.broken(c, [o.x + x, o.y + z + k * d, w, 1.1], y - 1.2, 1.9);
                s.broken(c, [o.x + x + k * w, o.y + z, 1.1, d], y - 1.2, 1.7);
            }
        }
        if !now {
            s.block(c, [o.x + x, o.y + z, w, d], y - 4., y + 4.4);
        }
    }
    if !now {
        // King Gagik's palace. It had gold on. Nobody's ever found a bit of it, and I've looked under everything.
        let q = o + Vec2::new(-78., -36.);
        let g = high(q);
        s.block(
            tone([206, 176, 142], 4),
            [q.x, q.y, 36., 30.],
            g - 6.,
            g + 11.,
        );
        s.post([222, 196, 156], q, &[(9., g + 10.9), (9., g + 15.)], 12);
        s.dome_on([222, 182, 86], [q.x, q.y], g + 14.9, 9., 6.);
        for k in [-1., 1.] {
            arches(
                s,
                SHADE,
                [q + Vec2::new(-16., 15. * k), q + Vec2::new(16., 15. * k)],
                Vec2::Y * k,
                5,
                g + 3.,
                [2., 4.4],
            );
        }
    }
    // Almond trees. In April they all go off at once. You can hear the bees from the shore.
    for i in 0..s.steps(150, 96, 26) {
        let p = o + Vec2::from_angle(2.4 * i as f32) * (34. + 150. * (i as f32 / 150.).sqrt());
        if inside(&isle, p) > 14. && (p - o).abs().max_element() > 40. {
            let (g, h) = (high(p), 3.6 + 2. * odd(i));
            s.block([122, 92, 74], [p.x, p.y, 0.4, 0.4], g - 0.5, g + 0.5 * h);
            s.boulder(
                tone([242, 206, 212], (i as i32 * 7) % 21 - 12),
                p,
                g + 0.35 * h,
                0.42 * h,
            );
        }
    }
    for i in 0..if now { 4 } else { 6 } {
        canoe(
            s,
            Vec2::new(190. + 22. * i as f32, -60. + 24. * odd(i)),
            0.4 * i as f32,
            LOW,
        );
    }
    crowd(
        s,
        if now { 24 } else { 20 },
        [o.x - 2., o.y + 11., 30., 5.],
        y,
    );
}

/// The church itself, with its middle on the spot and its back to the east.
fn church(s: &mut Site, c: Colour, y: f32, now: bool) {
    let roof: Colour = [162, 122, 98];
    for (i, r) in [[0., 0., 17., 6.4], [0., 0., 6.4, 15.], [0., 0., 11., 10.4]]
        .into_iter()
        .enumerate()
    {
        let h = [9.4, 9.4, 7.6][i];
        s.block(tone(c, 3 * i as i32 - 3), r, y - 1., y + h);
    }
    for (k, turn) in [(17.6, 0.), (15.6, 0.5 * PI)] {
        s.placed(Vec2::ZERO, turn, |s| {
            s.ridged(
                tone(roof, if turn > 0. { 7 } else { 0 }),
                [0., 0., k, 7.],
                y + 9.3,
                2.3,
            )
        });
    }
    for (a, b) in [(1., 1.), (-1., 1.), (-1., -1.), (1., -1.)] {
        s.post(
            tone(c, 7),
            Vec2::new(5.3 * a, 4.8 * b),
            &[(1.9, y - 0.8), (1.9, y + 8.), (0., y + 9.6)],
            8,
        );
    }
    let n = s.steps(16, 12, 8);
    s.post(tone(c, 6), Vec2::ZERO, &[(4., y + 9.), (4., y + 14.6)], n);
    s.post(
        tone(c, 14),
        Vec2::ZERO,
        &[(4.3, y + 14.5), (4.3, y + 15.)],
        n,
    );
    s.post(roof, Vec2::ZERO, &[(4.5, y + 14.9), (0., y + 20.4)], n);
    for i in 0..if s.near() { 8 } else { 0 } {
        let d = Vec2::from_angle(TAU * (i as f32 + 0.5) / 8.);
        s.light(
            SHADE,
            Vec3::new(3.98 * d.x, y + 11., 3.98 * d.y),
            d,
            [0.7, 2.2],
            true,
        );
    }
    // The pictures go round in rows, with a row of grapes on top.
    for (v, r, w) in [
        (Vec2::Y, 7.5, 3.),
        (-Vec2::Y, 7.5, 3.),
        (Vec2::X, 8.5, 3.),
        (-Vec2::X, 8.5, 3.),
    ] {
        let t = Vec2::new(-v.y, v.x);
        for k in 0..if s.near() { 5 } else { 0 } {
            let p = (r + 0.04) * v + t * (k as f32 - 2.) * 0.44 * w;
            let ink = tone(c, [34, 22, 40, 26, 36][k]);
            s.patch(
                ink,
                Vec3::new(p.x, y + 2.6 + 0.3 * (k % 2) as f32, p.y),
                v,
                [-0.42, 0.42],
                [0., 1.5],
            );
            s.patch(
                tone(c, 30 - 3 * k as i32),
                Vec3::new(p.x, y + 7., p.y),
                v,
                [-0.55, 0.55],
                [0., 0.5],
            );
        }
        let p = (r + 0.05) * v;
        s.light(SHADE, Vec3::new(p.x, y + 4.7, p.y), v, [0.6, 1.8], true);
        if v.x < 0. || v.y > 0. {
            s.light(SHADE, Vec3::new(p.x, y, p.y), v, [1.3, 2.3], true);
        }
    }
    if now {
        // Somebody stuck a bell tower on, about nine hundred years later. It's like a hat on a horse.
        s.block(tone(c, -14), [-1., 9.4, 4.4, 4.], y - 1., y + 8.);
        for (a, b) in [(1., 1.), (-1., 1.), (-1., -1.), (1., -1.)] {
            s.block(
                tone(c, -10),
                [-1. + 1.7 * a, 9.4 + 1.5 * b, 0.6, 0.6],
                y + 7.9,
                y + 11.,
            );
        }
        s.taper(
            tone(roof, -8),
            [-1., 9.4, 4.8, 4.4],
            y + 10.9,
            y + 13.6,
            [0.2, 0.2],
        );
        s.block(tone(c, -8), [-11.6, 0., 7., 10.], y - 1., y + 5.);
        s.ridged(tone(roof, -4), [-11.6, 0., 7.4, 10.4], y + 4.9, 1.6);
    }
}

/// The Martyrs' Memorial at Gallipoli. It's for about two hundred and fifty-three thousand soldiers. I don't fly through it. I go round.
pub(super) fn memorial(s: &mut Site) {
    let half = [190., 170.];
    let shore =
        |p: Vec2| 92. + 10. * (0.018 * p.x + 0.6).sin() - 0.1 * p.x + 3. * (0.07 * p.x).sin() - p.y;
    let high = |p: Vec2| {
        LOW + 3. * ease(-2., 3., shore(p))
            + 17. * ease(1., 30., shore(p))
            + 1.2 * slow(p, 0.05) * ease(70., 100., (p - Vec2::new(0., -10.)).length())
    };
    ground(s, half, [136, 122], high, |p, _, steep| {
        let d = shore(p);
        mix(
            sea(-d),
            mix(
                mix([126, 148, 88], [166, 160, 112], 0.5 + 0.9 * slow(p, 0.05)),
                [196, 172, 136],
                ease(0.35, 0.7, steep),
            ),
            ease(-2., 2., d),
        )
    });
    let y = LOW + 20.;
    let c: Colour = [222, 214, 200];
    s.block(tone(c, -12), [0., 0., 62., 54.], y - 4., y + 0.62);
    for i in 0..5 {
        let k = 1.3 * i as f32;
        s.block(
            tone(c, 3 * i - 9),
            [0., 0., 44. - k, 44. - k],
            y,
            y + 0.9 + 0.36 * i as f32,
        );
    }
    let b = y + 2.3;
    for (u, v) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
        s.block(
            tone(c, (2. * u + 3. * v) as i32),
            [8.75 * u, 8.75 * v, 7.5, 7.5],
            b - 1.,
            b + 35.,
        );
        if s.near() {
            for k in [-2.4, 0., 2.4] {
                s.block(
                    tone(c, -14),
                    [8.75 * u + k, 8.75 * v, 0.3, 7.64],
                    b,
                    b + 34.6,
                );
            }
        }
    }
    s.block(tone(c, 7), [0., 0., 26.4, 26.4], b + 34.9, b + 41.7 - 2.3);

    s.block([192, 46, 46], [0., 0., 9., 9.], b + 34.7, b + 34.95);
    // Flags by the path, and the stones with the names. There's a lot of stones. You have to read them slowly or it isn't fair.
    for i in 0..8 {
        let p = Vec2::new(36., -46. + 12. * i as f32);
        s.block([206, 208, 210], [p.x, p.y, 0.24, 0.24], y - 1., y + 12.);
        s.block(
            [202, 46, 46],
            [p.x + 1.7, p.y, 3.2, 0.12],
            y + 9.6,
            y + 11.8,
        );
    }
    s.block(tone(c, -8), [-92., 0., 74., 74.], y - 3., y + 0.6);
    for i in 0..s.steps(132, 132, 66) {
        let (a, r) = ((i % 12) as f32, (i / 12) as f32);
        let p = Vec2::new(-124. + 5.8 * a, -31. + 6.1 * r);
        s.block(
            tone([238, 236, 230], (i as i32 * 5) % 9 - 5),
            [p.x, p.y, 2.4, 0.5],
            y,
            y + 2.2,
        );
    }
    s.block(tone(c, -4), [0., -66., 9., 82.], y - 3., y + 0.6);
    for i in 0..s.steps(90, 60, 20) {
        let p =
            Vec2::from_angle(2.4 * i as f32) * Vec2::from(half) * (0.77 * (i as f32 / 90.).sqrt());
        let busy = p.x > -136. && p.x < 46. && p.y > -46. && p.y < 46. || p.x.abs() < 9.;
        if !busy && shore(p) > 34. {
            let (g, h) = (high(p), 9. + 5. * odd(i));
            s.post(
                tone([62, 96, 64], (i as i32 * 7) % 21 - 10),
                p,
                &[(0.5, g - 0.3), (0.26 * h, g + 0.4 * h), (0., g + h)],
                6,
            );
        }
    }
    crowd(s, 22, [0., -30., 40., 12.], y + 0.62);
}
