//! Three sultans, who all wanted something nice put up, and a lot of birds, who didn't.
use super::*;

/// Yildiz. He was scared of everybody, so he lived in the middle of a wood. He made his own furniture. This one's the Chalet, and it's where the guests went.
pub(super) fn yildiz(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [165., 150.];
    let pond = |p: Vec2| {
        ((p - Vec2::new(60., 46.)) / Vec2::new(62., 19. + 5. * (0.08 * p.x).sin())).length()
    };
    let high = |p: Vec2| {
        LOW + 8. - 2.6 * ease(1.3, 0.8, pond(p)) - 5. * ease(70., 150., p.y)
            + 1.6 * slow(p, 0.05) * ease(70., 100., p.length())
    };
    ground(s, half, [120, 110], high, |p, _, _| {
        let path = ((p.y + 2.).abs() - 9.).min((p.x + 84.).abs() - 4.);
        mix(
            [222, 206, 172],
            mix([86, 132, 70], [122, 152, 84], 0.5 + 0.9 * slow(p, 0.06)),
            ease(0., 2., path),
        )
    });
    let y = LOW + 8.;
    let c: Colour = [244, 236, 216];
    let wood: Colour = [172, 112, 72];
    // It's three houses stuck together. Every time the Kaiser came they had to make it longer.
    for (i, (x, w, d, h)) in [
        (-46., 34., 24., 10.),
        (-4., 48., 20., 11.5),
        (46., 46., 27., 13.),
    ]
    .into_iter()
    .enumerate()
    {
        let z = -32. + 2. * i as f32;
        s.block([196, 186, 170], [x, z, w + 1., d + 1.], y - 3., y + 1.2);
        s.block(tone(c, -4 * i as i32), [x, z, w, d], y + 1., y + h);
        for v in [y + 1.3, y + 6.] {
            s.block(wood, [x, z, w + 0.6, d + 0.6], v - 0.15, v + 0.25);
            for k in [-1., 1.] {
                let q = z + (0.5 * d + 0.1) * k;
                panes(
                    s,
                    [106, 72, 54],
                    [Vec2::new(x - 0.47 * w, q), Vec2::new(x + 0.47 * w, q)],
                    Vec2::Y * k,
                    (w / 4.) as usize,
                    v + 0.9,
                    [1.5, 2.6],
                );
            }
        }
        s.ridged(
            tone([146, 92, 74], 5 * i as i32),
            [x, z, w + 4., d + 4.],
            y + h - 0.1,
            5.4,
        );
        for k in 0..2 {
            let gx = x - 0.25 * w + 0.5 * w * k as f32;
            s.placed(Vec2::new(gx, z + 0.5 * d), 0.5 * PI, |s| {
                s.block(tone(c, 4), [-1., 0., 5., 8.], y + 1., y + h + 0.6);
                s.ridged(
                    tone([146, 92, 74], 9),
                    [-1., 0., 9., 10.4],
                    y + h + 0.5,
                    4.4,
                );
            });
            s.light(
                [106, 72, 54],
                Vec3::new(gx, y + h - 2.6, z + 0.5 * d + 3.6),
                Vec2::Y,
                [2.2, 3.],
                true,
            );
        }
    }
    s.block(tone(c, -7), [-24., -33., 8., 8.], y, y + 15.);
    s.taper(
        tone([146, 92, 74], -6),
        [-24., -33., 9.6, 9.6],
        y + 14.9,
        y + 22.6,
        [0.3, 0.3],
    );
    for i in 0..3 {
        let x = -46. + 46. * i as f32;
        s.block([206, 196, 178], [x, -12., 8., 7.], y - 1., y + 1.1);
        for k in [-1., 1.] {
            s.block(wood, [x + 3.4 * k, -10., 0.4, 0.4], y + 1., y + 5.2);
        }
        s.taper(
            tone(wood, -10),
            [x, -12.6, 9.4, 8.],
            y + 5.1,
            y + 6.6,
            [7., 5.],
        );
    }
    for i in 0..7 {
        s.post(
            [74, 132, 126],
            Vec2::new(18. + 14. * i as f32, 46.),
            &[(25., y - 4.), (25., y - 1.2)],
            s.steps(20, 14, 10),
        );
    }
    // A pond with an island with a tiny house on. That's for when even the wood's too busy.
    let p = Vec2::new(66., 46.);
    s.post(
        [112, 148, 82],
        p,
        &[(9., y - 3.), (7.6, y - 0.2), (6.6, y + 0.3)],
        12,
    );
    s.block([238, 228, 206], [p.x, p.y, 5.4, 4.6], y, y + 3.6);
    s.taper(
        [126, 142, 132],
        [p.x, p.y, 7.4, 6.4],
        y + 3.5,
        y + 6.2,
        [0.3, 0.3],
    );
    s.block([232, 222, 202], [66., 31., 2.2, 28.], y - 0.4, y + 0.3);
    for i in 0..7 {
        canoe_or_duck(
            s,
            Vec2::new(18. + 14. * i as f32, 38. + 14. * odd(i)),
            i,
            y - 1.2,
        );
    }
    for i in 0..s.steps(170, 110, 34) {
        let p =
            Vec2::from_angle(2.4 * i as f32) * Vec2::from(half) * (0.9 * (i as f32 / 170.).sqrt());
        let busy = p.x > -72. && p.x < 78. && p.y > -58. && p.y < 10.
            || p.y.abs() < 13.
            || (p.x + 84.).abs() < 7.
            || pond(p) < 1.2;
        if !busy {
            let g = high(p);
            if i % 3 == 0 {
                pine(s, p, g, [2.6, 13. + 6. * odd(i)], i);
            } else {
                bush(s, p, g - 0.2, 8. + 6. * odd(i), i);
            }
        }
    }
    let t = Vec2::new(-20., 62.);
    bush(s, t, high(t) - 0.2, 26., 1);
    for i in 0..if s.near() { 40 } else { 0 } {
        let p = Vec2::new(-60. + 3.2 * i as f32, 7.4 + 0.8 * (i % 2) as f32);
        s.boulder(
            [[226, 82, 92], [242, 206, 92], [236, 236, 228]][i % 3],
            p,
            y - 0.1,
            0.6,
        );
    }
    crowd(s, if now { 24 } else { 12 }, [0., -2., 120., 11.], y);
    if !now {
        for i in 0..6 {
            // Guards. He had thousands. They all stand very straight, and they've all got the same moustache.
            s.block(
                [52, 62, 92],
                [-54. + 20. * i as f32, -6.4, 0.5, 0.4],
                y,
                y + 1.6,
            );
            s.block(
                [186, 52, 46],
                [-54. + 20. * i as f32, -6.4, 0.36, 0.36],
                y + 1.6,
                y + 2.,
            );
        }
    }
}

/// It's a duck. I thought about a boat, and then I thought no.
fn canoe_or_duck(s: &mut Site, p: Vec2, i: usize, lo: f32) {
    bird(s, [240, 236, 226], p, 1.3 * i as f32, lo + 0.1, 0.);
}

/// Bayezid's hospital, in Edirne. There's a room with a fountain in and a band, and the band plays at you until you're better. I had a sore leg. I've got five others, but it was nice.
pub(super) fn bayezid(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [165., 135.];
    flat(s, half, 3., |p| {
        let yard = (p.x.abs() - 96.).max((p.y + 2.).abs() - 62.);
        mix(
            [214, 202, 176],
            mix([112, 148, 80], [152, 160, 100], 0.5 + 0.9 * slow(p, 0.06)),
            ease(0., 2., yard),
        )
    });
    let y = LOW + 3.;
    let c: Colour = [218, 206, 182];
    s.block(tone(c, 7), [0., 14., 62., 30.], y - 1., y + 0.62);
    let b = y + 0.62;
    s.block(c, [0., 14., 23.6, 23.6], b - 1., b + 18.);
    s.block(tone(c, 8), [0., 14., 24.2, 24.2], b + 17.9, b + 18.8);
    s.post(
        tone(c, 4),
        Vec2::new(0., 14.),
        &[(11.4, b + 18.7), (11.4, b + 20.6)],
        s.steps(18, 12, 8),
    );
    s.dome_on(LEAD, [0., 14.], b + 20.5, 10.9, 7.8);
    for k in [-1., 1.] {
        s.block(tone(c, -4), [20.6 * k, 14., 17.4, 20.], b - 1., b + 7.4);
        for i in 0..9 {
            s.dome_on(
                tone(LEAD, (i * 5) % 9 - 2),
                [(15.2 + 5.4 * (i % 3) as f32) * k, 8. + 6. * (i / 3) as f32],
                b + 7.3,
                2.5,
                1.9,
            );
        }
        for v in 0..3 {
            arches(
                s,
                SHADE,
                [Vec2::new(11.8 * k, 5.), Vec2::new(11.8 * k, 23.)],
                Vec2::X * k,
                4,
                b + 8.6 + 3. * v as f32,
                [1., 1.9],
            );
        }
        minaret(s, tone(c, 7), Vec2::new(29.4 * k, 4.), b, [1.7, 38.]);
    }
    arches(
        s,
        SHADE,
        [Vec2::new(-9., 2.2), Vec2::new(9., 2.2)],
        -Vec2::Y,
        5,
        b + 11.,
        [1.4, 3.],
    );
    court(s, c, [0., -14., 46., 31.], b, 5.4);
    s.post(MARBLE, Vec2::new(0., -14.), &[(2.6, y), (2.6, y + 1.3)], 10);
    for i in 0..8 {
        let d = Vec2::from_angle(TAU * i as f32 / 8.);
        s.post(
            MARBLE,
            Vec2::new(3.4 * d.x, -14. + 3.4 * d.y),
            &[(0.2, y), (0.2, y + 4.)],
            5,
        );
    }
    s.post(
        LEAD,
        Vec2::new(0., -14.),
        &[(4.4, y + 3.9), (0., y + 6.6)],
        8,
    );
    hospital(s, c, y, now);
    // The kitchens. It's soup. It's always soup, but it's free.
    for (x, z, w, d) in [
        (64., 20., 40., 15.),
        (64., -20., 40., 13.),
        (80., 0., 14., 26.),
    ] {
        s.block(tone(c, -7), [x, z, w, d], y - 1., y + 5.8);
        let (m, n) = ((w / 6.8) as i32, (d / 6.8) as i32);
        for i in 0..m * n {
            let p = [
                x - 0.5 * w + w * ((i % m) as f32 + 0.5) / m as f32,
                z - 0.5 * d + d * ((i / m) as f32 + 0.5) / n as f32,
            ];
            s.dome_on(tone(LEAD, (i * 5) % 9 - 3), p, y + 5.7, 2.9, 2.1);
        }
    }
    for i in 0..4 {
        s.block(
            tone(c, 4),
            [50. + 9. * i as f32, 20., 1.1, 1.1],
            y + 5.7,
            y + 10.6,
        );
    }
    arches(
        s,
        SHADE,
        [Vec2::new(45., -13.5), Vec2::new(83., -13.5)],
        Vec2::Y,
        7,
        y,
        [2.6, 3.8],
    );
    for i in 0..s.steps(110, 72, 22) {
        let p =
            Vec2::from_angle(2.4 * i as f32) * Vec2::from(half) * (0.9 * (i as f32 / 110.).sqrt());
        if p.x.abs() > 104. || (p.y + 2.).abs() > 68. {
            bush(s, p, y - 0.1, 5. + 5. * odd(i), i);
        }
    }
    bush(s, Vec2::new(-36., -44.), y - 0.1, 20., 1);
    bush(s, Vec2::new(30., -46.), y - 0.1, 17., 3);
    crowd(s, if now { 20 } else { 34 }, [0., -44., 60., 16.], y);
}

/// A yard with a walk round it, with little domes on.
fn court(s: &mut Site, c: Colour, [x, z, w, d]: [f32; 4], y: f32, h: f32) {
    for (i, r) in [
        [x, z - 0.5 * d + 2.6, w, 5.2],
        [x, z + 0.5 * d - 2.6, w, 5.2],
        [x - 0.5 * w + 2.6, z, 5.2, d - 10.4],
        [x + 0.5 * w - 2.6, z, 5.2, d - 10.4],
    ]
    .into_iter()
    .enumerate()
    {
        s.block(tone(c, 2 * i as i32 - 3), r, y + h - 1.4, y + h);
        let long = r[2] > r[3];
        let m = (r[2].max(r[3]) / 5.6) as i32;
        for k in 0..m {
            let t = (k as f32 + 0.5) / m as f32 - 0.5;
            let p = if long {
                [x + t * r[2], r[1]]
            } else {
                [r[0], z + t * r[3]]
            };
            s.dome_on(tone(LEAD, (k * 5) % 9 - 3), p, y + h - 0.1, 2.3, 1.6);
            let q = if long {
                Vec2::new(x + t * r[2] + 2.7, r[1] + if i == 0 { 2.3 } else { -2.3 })
            } else {
                Vec2::new(r[0] + if i == 2 { 2.3 } else { -2.3 }, z + t * r[3] + 2.5)
            };
            s.post(
                MARBLE,
                q,
                &[(0.3, y - 1.), (0.26, y + h - 1.3)],
                s.steps(7, 5, 4),
            );
        }
    }
    s.block(tone(c, -5), [x, z - 0.5 * d, w, 1.], y - 1., y + h + 0.4);
    for k in [-1., 1.] {
        s.block(
            tone(c, -7),
            [x + 0.5 * w * k, z, 1., d],
            y - 1.,
            y + h + 0.4,
        );
    }
    s.block(
        tone(c, 6),
        [x, z - 0.5 * d - 0.3, 6.4, 2.2],
        y - 1.,
        y + h + 3.,
    );
    s.light(
        SHADE,
        Vec3::new(x, y - 0.5, z - 0.5 * d - 1.46),
        -Vec2::Y,
        [2.8, 5.],
        true,
    );
}

/// The room with the fountain and the band, and the doctors' school next door.
fn hospital(s: &mut Site, c: Colour, y: f32, now: bool) {
    let p = Vec2::new(-62., 24.);
    let n = s.steps(12, 12, 6);
    s.block(tone(c, -6), [p.x, p.y, 30., 26.], y - 1., y + 5.4);
    s.post(tone(c, 3), p, &[(9., y), (9., y + 9.)], 6);
    s.dome_on(tone(LEAD, 4), [p.x, p.y], y + 8.9, 8.2, 5.8);
    s.post(MARBLE, p, &[(1.7, y + 14.2), (1.7, y + 16.4)], n);
    s.post(LEAD, p, &[(2.1, y + 16.3), (0., y + 18.)], n);
    for i in 0..10 {
        let d = Vec2::from_angle(TAU * (i as f32 + 0.5) / 10.) * Vec2::new(12.2, 10.4);
        s.dome_on(
            tone(LEAD, (i * 5) % 9 - 4),
            [p.x + d.x, p.y + d.y],
            y + 5.3,
            2.5,
            1.8,
        );
    }
    court(s, tone(c, -3), [-62., -3., 30., 26.], y + 0.1, 4.6);
    court(s, tone(c, -5), [-62., -38., 34., 32.], y + 0.1, 4.4);
    // They came out to practise. I'm the conductor. They don't know that.
    for i in 0..if now { 0 } else { 5 } {
        let q = Vec2::new(-68. + 3. * i as f32, -3.);
        s.block(
            [[162, 62, 56], [62, 102, 142], [212, 172, 82]][i % 3],
            [q.x, q.y, 0.9, 0.9],
            y,
            y + 1.1,
        );
        s.boulder([222, 178, 138], q, y + 1., 0.3);
        s.rod(
            [142, 92, 56],
            Vec3::new(q.x - 0.4, y + 0.9, q.y + 0.5),
            Vec3::new(q.x + 0.7, y + 1.3, q.y + 0.6),
            0.1,
        );
    }
}

/// Nuruosmaniye. The yard's shaped like a horseshoe. I asked if it was for luck and they said no, it's for baroque.
pub(super) fn nuruosmaniye(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [95., 95.];
    flat(s, half, 3., |p| {
        mix([206, 198, 184], [188, 180, 164], 0.5 + 0.9 * slow(p, 0.09))
    });
    let y = LOW + 3.;
    let c: Colour = [224, 216, 200];
    s.block(tone(c, -10), [0., 8., 46., 78.], y - 1., y + 3.2);
    let b = y + 3.2;
    s.block(c, [0., 20., 29., 29.], b - 1., b + 16.);
    s.block(tone(c, -4), [0., 36., 10., 7.], b - 1., b + 13.);
    s.dome_on(tone(LEAD, 5), [0., 36.], b + 12.9, 3.6, 2.6);
    // Four huge curvy arches hold up the dome. They wiggle at the ends. It's like somebody iced it.
    let n = s.steps(12, 8, 6);
    for (v, k) in [
        (Vec2::Y, 0.),
        (-Vec2::Y, 0.),
        (Vec2::X, 0.06),
        (-Vec2::X, 0.06),
    ] {
        let o = Vec2::new(0., 20.) + 14. * v;
        let t = Vec2::new(-v.y, v.x);
        for i in 0..n {
            let at = |i: usize| PI * i as f32 / n as f32;
            let (a, e) = (at(i), at(i + 1));
            let m = 0.5 * (a + e);
            let q = o + 13. * m.cos() * t;
            let w = 13. * (a.cos() - e.cos()).abs() + 0.1;
            let r = if v.x == 0. {
                [q.x, q.y, w, 1.8]
            } else {
                [q.x, q.y, 1.8, w]
            };
            s.block(
                tone(c, (i as i32 * 5) % 7 - 3),
                r,
                b + 15.8,
                b + 16. + 11.4 * m.sin() + k,
            );
        }
        for (i, w) in [(0, 6), (1, 5)] {
            arches(
                s,
                SHADE,
                [o + 0.94 * v - 10. * t, o + 0.94 * v + 10. * t],
                v,
                w,
                b + 17. + 4.2 * i as f32,
                [1.3, 3.2],
            );
        }
        arches(
            s,
            SHADE,
            [o + 0.5 * v - 12. * t, o + 0.5 * v + 12. * t],
            v,
            5,
            b + 4.,
            [1.9, 4.6],
        );
    }
    for (u, v) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
        let p = Vec2::new(14. * u, 20. + 14. * v);
        s.post(tone(c, 6), p, &[(2.3, b), (2.3, b + 23.)], 8);
        s.post(
            LEAD,
            p,
            &[(2.6, b + 22.9), (1.6, b + 25.), (0., b + 26.6)],
            8,
        );
    }
    let m = s.steps(24, 16, 9);
    s.post(
        tone(c, 5),
        Vec2::new(0., 20.),
        &[(13.2, b + 26.6), (13.2, b + 30.4)],
        m,
    );
    s.dome_on(LEAD, [0., 20.], b + 30.3, 12.8, 9.6);
    s.block([226, 196, 92], [0., 20., 0.4, 0.4], b + 39.5, b + 43.);
    for i in 0..if s.near() { 28 } else { 0 } {
        let d = Vec2::from_angle(TAU * i as f32 / 28.);
        s.light(
            SHADE,
            Vec3::new(13.16 * d.x, b + 27.4, 20. + 13.16 * d.y),
            d,
            [1., 2.2],
            true,
        );
    }
    // The horseshoe.
    let o = Vec2::new(0., 2.);
    s.arc(
        tone(c, -3),
        o,
        [17.6, 1.2],
        [PI, TAU],
        s.steps(22, 14, 9),
        [b - 3., b + 8.],
    );
    s.arc(
        tone(c, 4),
        o,
        [12.4, 5.4],
        [PI, TAU],
        s.steps(22, 14, 9),
        [b + 6.4, b + 7.6],
    );
    for i in 0..9 {
        let d = Vec2::from_angle(PI + PI * (i as f32 + 0.5) / 9.);
        s.dome_on(
            tone(LEAD, (i * 5) % 9 - 3),
            [o.x + 15.2 * d.x, o.y + 15.2 * d.y],
            b + 7.5,
            2.5,
            2.,
        );
        let d = Vec2::from_angle(PI + PI * i as f32 / 9.);
        s.post(
            MARBLE,
            o + 12.8 * d,
            &[(0.36, b - 0.1), (0.32, b + 6.5)],
            s.steps(8, 6, 4),
        );
        s.light(
            SHADE,
            Vec3::new(o.x + 18.84 * d.x, b + 2., o.y + 18.84 * d.y),
            d,
            [1.4, 3.4],
            true,
        );
    }
    s.block(tone(c, 7), [0., -17.4, 7., 3.4], y - 0.5, b + 10.6);
    s.light(SHADE, Vec3::new(0., b, -19.16), -Vec2::Y, [2.8, 6.], true);
    for i in 0..8 {
        s.block(
            tone(c, (i * 3) % 7),
            [0., -20. - 0.9 * i as f32, 10. + 0.6 * i as f32, 1.2],
            y - 1.,
            b - 0.36 * i as f32,
        );
    }
    for k in [-1., 1.] {
        minaret(s, tone(c, 8), Vec2::new(17.8 * k, 3.), b, [1.7, 52.]);
        for i in 0..4 {
            s.block(
                tone(c, -7),
                [34. * k, 4. + 9. * i as f32, 9., 8.],
                y - 1.,
                y + 6.6,
            );
            s.dome_on(
                tone(LEAD, 3 * i - 4),
                [34. * k, 4. + 9. * i as f32],
                y + 6.5,
                3.4,
                2.4,
            );
        }
    }
    bazaar(s, y, now);
    bush(s, Vec2::new(28., -30.), y - 0.1, 17., 1);
    bush(s, Vec2::new(-29., -26.), y - 0.1, 14., 3);
    crowd(s, if now { 44 } else { 30 }, [0., -40., 58., 18.], y);
}

/// The Grand Bazaar starts just there. It's got thousands of shops, and I've been in all of them, and I've never bought a thing.
fn bazaar(s: &mut Site, y: f32, now: bool) {
    for i in 0..44 {
        let p = Vec2::new(
            -82. + 14.2 * (i % 12) as f32,
            if i < 24 {
                -62. - 14. * (i / 12) as f32
            } else {
                61. + 14. * ((i - 24) / 12) as f32
            },
        );
        if !on(1.12 * p, [95., 95.]) {
            continue;
        }
        let c = tone([216, 196, 166], (i * 7) % 21 - 12);
        let h = if now { 7. + 4. * odd(i as usize) } else { 5. };
        s.block(c, [p.x, p.y, 13., 12.], y - 1., y + h);
        s.ridged(
            tone(TILE, (i * 5) % 17 - 9),
            [p.x, p.y, 14., 13.],
            y + h - 0.1,
            2.2,
        );
        if p.y < 0. {
            panes(
                s,
                [88, 72, 62],
                [Vec2::new(p.x - 6., p.y + 6.), Vec2::new(p.x + 6., p.y + 6.)],
                Vec2::Y,
                3,
                y + 0.3,
                [2.4, 2.8],
            );
            s.taper(
                [[196, 72, 62], [232, 206, 132], [72, 122, 142]][i as usize % 3],
                [p.x, p.y + 7.2, 11., 2.6],
                y + 3.3,
                y + 3.9,
                [11., 0.5],
            );
        }
    }
}

/// The Kizilirmak Delta. Three hundred and fifty-two sorts of bird, and every single one eats flies. I stayed on the buffalo.
pub(super) fn delta(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [300., 240.];
    let lake = |p: Vec2| {
        let a = ((p - Vec2::new(-90., 20.)) / Vec2::new(118., 66.)).length();
        let b = ((p - Vec2::new(70., -60.)) / Vec2::new(88., 42.)).length();
        a.min(b) + 0.3 * slow(p, 0.035)
    };
    let shore = |p: Vec2| 158. - 0.34 * p.x - p.y + 5. * (0.03 * p.x).sin();
    let high = |p: Vec2| {
        let dune = ease(6., 30., shore(p))
            * ease(78., 48., shore(p))
            * (0.6 + 0.5 * (0.07 * p.x + 0.02 * p.y).sin().abs());
        LOW + 2. * ease(-2., 8., shore(p))
            - 1.3 * ease(1.08, 0.9, lake(p)) * ease(60., 80., shore(p))
            + 7.4 * dune
    };
    ground(s, half, [150, 124], high, |p, _, _| {
        let d = shore(p);
        let marsh = mix([106, 142, 76], [156, 164, 88], 0.5 + 0.9 * slow(p, 0.035));
        let land = mix(
            mix([222, 204, 156], marsh, ease(46., 84., d)),
            [72, 124, 126],
            ease(1.04, 0.96, lake(p)) * ease(60., 80., d),
        );
        mix(sea(-0.5 * d), land, ease(-2., 3., d))
    });
    let y = LOW + 2.;
    // The flooded forest. The trees have got their feet in. They don't mind, they're ash.
    for i in 0..s.steps(190, 120, 32) {
        let p = Vec2::new(40. + 230. * odd(i), -196. + 176. * odd(i + 95));
        if on(1.06 * p, half) && lake(p) > 1.05 {
            bush(s, p, high(p) - 0.2, 8. + 7. * odd(i), i);
        }
    }
    let t = Vec2::new(120., -120.);
    bush(s, t, high(t) - 0.2, 21., 1);
    for i in 0..s.steps(460, 220, 0) {
        let a = 2.4 * i as f32;
        let r = 0.98 + 0.16 * odd(i + 3);
        let p = if i % 3 == 0 {
            Vec2::new(70., -60.) + Vec2::new(88., 42.) * r * Vec2::from_angle(a)
        } else {
            Vec2::new(-90., 20.) + Vec2::new(118., 66.) * r * Vec2::from_angle(a)
        };
        let g = high(p);
        if on(1.06 * p, half) && shore(p) > 70. {
            s.post(
                tone([146, 158, 82], (i as i32 * 7) % 25 - 12),
                p,
                &[(0.9, g - 0.3), (1.3, g + 1.5), (0., g + 3.)],
                4,
            );
        }
    }
    // Buffalo. They go in up to the nose and then they stop. It's the best idea anybody's had.
    let buff = Beast {
        coat: [66, 60, 62],
        size: [2.7, 1.5, 1.],
        horns: 0.7,
    };
    for i in 0..20 {
        let p = Vec2::new(-210. + 90. * odd(i), -110. + 60. * odd(i + 8));
        if lake(p) > 1.05 {
            beast(s, buff, p, 6.3 * odd(i + 2), high(p));
        }
    }
    for i in 0..9 {
        let p = Vec2::new(-150. + 46. * odd(i), -8. + 26. * odd(i + 4));
        s.boulder([62, 56, 58], p, LOW + 0.5, 0.9);
        s.boulder([72, 64, 64], p + Vec2::new(1.5, 0.3), LOW + 0.7, 0.45);
    }
    for i in 0..70 {
        let a = 2.4 * i as f32;
        let p = Vec2::new(-90., 20.)
            + Vec2::new(100., 54.) * (0.3 + 0.66 * odd(i)) * Vec2::from_angle(a);
        let (c, legs) = [
            ([246, 240, 232], 0.),
            ([176, 176, 182], 1.5),
            ([250, 246, 240], 1.3),
            ([92, 112, 82], 0.),
        ][i % 4];
        bird(s, c, p, a, LOW + 0.72, legs);
    }
    for i in 0..if now { 7 } else { 5 } {
        let p = Vec2::new(-30. + 26. * i as f32, 74. + 7. * odd(i));
        let g = high(p);
        if now {
            cottage(s, p, g, i);
        } else {
            hut(s, p, g, 2.6);
        }
    }
    if now {
        // A tower for looking at birds from. The birds have got a stork on top, looking back.
        let p = Vec2::new(14., 46.);
        let g = high(p);
        for (a, b) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
            s.beam(
                [142, 104, 72],
                Vec3::new(p.x + 2.6 * a, g - 0.5, p.y + 2.6 * b),
                Vec3::new(p.x + 1.8 * a, g + 9., p.y + 1.8 * b),
                0.4,
            );
        }
        s.block([166, 124, 86], [p.x, p.y, 5., 5.], g + 8.8, g + 10.);
        s.taper(
            [112, 88, 66],
            [p.x, p.y, 6., 6.],
            g + 12.4,
            g + 14.,
            [0.6, 0.6],
        );
        for k in [-1., 1.] {
            s.block(
                [142, 104, 72],
                [p.x + 2.2 * k, p.y, 0.3, 4.4],
                g + 9.9,
                g + 12.5,
            );
        }
        s.post([122, 98, 72], p, &[(0.9, g + 13.7), (1.3, g + 14.3)], 8);
        bird(s, [246, 242, 236], p, 0.6, g + 14.3, 1.3);
        crowd(s, 5, [p.x, p.y, 3.4, 3.4], g + 10.);
    } else {
        for i in 0..3 {
            canoe(
                s,
                Vec2::new(-120. + 34. * i as f32, 36.),
                0.7 * i as f32,
                LOW + 0.7,
            );
        }
    }
    crowd(s, 8, [20., 66., 90., 6.], y + 0.2);
}
