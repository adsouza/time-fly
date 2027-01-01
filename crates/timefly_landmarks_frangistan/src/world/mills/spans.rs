//! Two ways over a river, and one way of making sure that nobody else came over it.
use super::*;

/// Pontcysyllte: a canal that got to a valley and didn't see why it should stop.
pub(super) fn aqueduct(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let half = [176., 44.];
    let water = |x: f32| ease(17., 11., (x - 26.).abs());
    let high = |p: Vec2| {
        let bank = 35.6 * ease(20., 158., (p.x - 6.).abs()) + 2.4;
        let x = p.x - 0.12 * p.y;
        bank + 0.8 * wobble(p, 0.08, 0.1) * ease(4., 20., bank) - 4. * water(x)
    };
    s.land(
        half.into(),
        [s.steps(150, 90, 48), s.steps(40, 24, 12)],
        high,
        |p, steep| {
            if (p / Vec2::from(half)).length() > 1.2 {
                return None;
            }
            if water(p.x - 0.12 * p.y) > 0.6 {
                return Some(RIVER);
            }
            Some(mix(
                mix(
                    [92, 128, 66],
                    [122, 144, 78],
                    0.5 + 0.6 * wobble(p, 0.07, 0.06),
                ),
                WET,
                2. * steep - 0.9,
            ))
        },
    );
    // The water in the river, laid flat, because rivers insist.
    s.girder(
        RIVER,
        24.,
        Vec3::new(12., 0.5, 0.),
        Vec3::new(40., 0.5, 0.),
        [-1.6, -1.6],
    );
    let (gap, deck) = (16.16, 36.8);
    let building = phase == "building";
    let foot = |x: f32| {
        high(Vec2::new(x, 0.))
            .min(high(Vec2::new(x, 3.)))
            .min(high(Vec2::new(x, -3.)))
            - 1.5
    };
    for i in 0..18 {
        let x = -8.5 * gap + gap * i as f32;
        let lo = foot(x);
        let top = if building {
            lo + (deck - 3.4 - lo) * (0.35 + 0.65 * odd(i + 3))
        } else {
            deck - 2.6
        };
        if top - lo < 1. {
            continue;
        }
        // They're hollow from twenty metres up, to save on stone, and he didn't mention it to anybody.
        let n = s.steps(5, 3, 1);
        for k in 0..n {
            let [a, b] = [k, k + 1].map(|k| k as f32 / n as f32);
            let wide = 1. - 0.32 * a;
            s.block(
                tone(HONEY, -14),
                [x, 0., 3.6 * wide, 6.4 * wide],
                lo + (top - lo) * a,
                lo + (top - lo) * b,
            );
        }
        if building {
            if i % 3 == 0 && s.near() {
                for (dx, dz) in [(-3., -4.4), (3., -4.4), (-3., 4.4), (3., 4.4)] {
                    s.rod(
                        OAK,
                        Vec3::new(x + dx, lo, dz),
                        Vec3::new(x + dx, top + 2., dz),
                        0.12,
                    );
                }
                s.block(OAK, [x, 4.4, 7., 1.], top - 0.6, top - 0.4);
            }
            continue;
        }
        s.block(tone(HONEY, 6), [x, 0., 3., 5.], deck - 3., deck - 2.6);
    }
    if !building {
        let iron: Colour = [58, 62, 66];
        // Nineteen iron arches, and an iron bath on top, joined up with flannel. Real flannel, like a vest.
        for i in 0..19 {
            let mid = -9. * gap + gap * i as f32;
            let n = s.steps(8, 5, 3);
            let bow = |k: usize| {
                let t = 2. * k as f32 / n as f32 - 1.;
                Vec3::new(mid + 0.46 * gap * t, deck - 0.5 - 2.3 * t * t, 0.)
            };
            for z in [-1.7, 0., 1.7] {
                for k in 0..n {
                    s.beam(iron, bow(k) + Vec3::Z * z, bow(k + 1) + Vec3::Z * z, 0.16);
                }
            }
        }
        let long = 19. * gap;
        s.block(iron, [0., 0., long, 3.7], deck - 0.3, deck);
        for z in [-1.8, 1.8] {
            s.block(iron, [0., z, long, 0.12], deck, deck + 1.6);
        }
        s.block([72, 92, 88], [0., -0.6, long, 2.4], deck, deck + 1.44);
        // The path has got a railing. The other side has got fifteen centimetres.
        s.block(
            [132, 122, 104],
            [0., 1.2, long, 1.2],
            deck + 1.4,
            deck + 1.75,
        );
        if s.near() {
            for i in 0..=152 {
                let x = -0.5 * long + long * i as f32 / 152.;
                s.rod(
                    iron,
                    Vec3::new(x, deck + 1.7, 1.8),
                    Vec3::new(x, deck + 2.8, 1.8),
                    0.03,
                );
            }
        }
        s.beam(
            iron,
            Vec3::new(-0.5 * long, deck + 2.8, 1.8),
            Vec3::new(0.5 * long, deck + 2.8, 1.8),
            0.05,
        );
        let new = phase == "new";
        for (i, x) in [-62., 34.].into_iter().enumerate() {
            let c: Colour = if new {
                [72, 62, 54]
            } else {
                [[44, 92, 72], [152, 48, 44]][i]
            };
            let y = deck + 1.2;
            s.polygon(
                c,
                &[(-9., -1.), (8., -1.), (10., 0.), (8., 1.), (-9., 1.)]
                    .map(|(a, b)| Vec2::new(x + a, b * 0.95 - 0.6)),
                y,
                y + 0.9,
            );
            if new {
                s.block([48, 46, 48], [x + 1., -0.6, 12., 1.5], y + 0.9, y + 1.4);
                s.block(c, [x - 7., -0.6, 3., 1.6], y + 0.9, y + 2.);
            } else {
                s.block(tone(c, 16), [x - 0.6, -0.6, 14., 1.5], y + 0.9, y + 2.2);
                s.block(
                    [226, 214, 178],
                    [x - 0.6, -0.6, 14.2, 1.6],
                    y + 2.1,
                    y + 2.26,
                );
            }
            folk(s, &[(x - 8.6, -0.6)], y + 0.9);
        }
        if new {
            // The horse has got the path. He isn't looking down either.
            let y = deck + 1.75;
            s.block([112, 76, 52], [58., 1.2, 1.8, 0.6], y + 0.9, y + 1.6);
            s.block([112, 76, 52], [59.2, 1.2, 0.5, 0.35], y + 1.5, y + 2.3);
            for dx in [-0.7, 0.7] {
                s.block([92, 62, 44], [58. + dx, 1.2, 0.2, 0.5], y, y + 1.);
            }
        }
        folk(
            s,
            &[(-20., 1.2), (-18.6, 1.2), (70., 1.2), (96., 1.2)],
            deck + 1.75,
        );
    } else {
        for p in [(-40., 12.), (-38., 13.), (60., -10.), (64., -12.)] {
            folk(s, &[p], high(p.into()));
        }
    }
    for i in 0..s.steps(46, 34, 20) {
        let p = Vec2::new(
            -150. + 300. * odd(i),
            (14. + 24. * odd(i + 90)) * if i % 2 == 0 { 1. } else { -1. },
        );
        let y = high(p);
        if y < 3. || (p / Vec2::from(half)).length() > 0.98 {
            continue;
        }
        s.post([96, 78, 60], p, &[(0.3, y - 0.6), (0.24, y + 3.4)], 5);
        s.boulder(
            tone([72, 108, 58], (18. * odd(i + 5)) as i32),
            p,
            y + 3. + 2.6,
            3.2 + odd(i + 8),
        );
    }
}

/// The Iron Bridge: nobody had made one before, so they made it the way you'd make a cupboard.
pub(super) fn iron(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let red: Colour = [138, 58, 44];
    let paint = match phase {
        "grey" => [112, 124, 132],
        "building" => [84, 78, 76],
        _ => red,
    };
    let half = [62., 40.];
    let high = |p: Vec2| {
        let d = p.x.abs() + 1.5 * (0.09 * p.y).sin();
        let wall = if p.y.abs() < 5. { 0. } else { 1. };
        -2.6 + 6.4 * ease(14., 20., d)
            + 8.4 * ease(21., 40., d) * (0.4 + 0.6 * wall)
            + 9. * ease(40., 62., d) * wall
    };
    s.land(
        half.into(),
        [s.steps(90, 56, 30), s.steps(56, 34, 18)],
        high,
        |p, steep| {
            if high(p) < 0.2 {
                return Some(RIVER);
            }
            Some(mix(
                mix(
                    [98, 126, 68],
                    [124, 138, 82],
                    0.5 + 0.6 * wobble(p, 0.12, 0.1),
                ),
                GRIT,
                1.8 * steep - 0.8,
            ))
        },
    );
    s.block(RIVER, [0., 0., 32., 80.], -1.4, 0.2);
    let (r, spring, crown) = (15.3, 2.6, 18.6);
    for e in [-1., 1.] {
        // Something for it to lean on, and the way up to it.
        s.block(GRIT, [20. * e, 0., 9., 8.6], -2.5, 15.6);
        s.polygon(
            tone(GRIT, 8),
            &[(24., -4.), (52., -4.), (52., 4.), (24., 4.)].map(|(x, z)| Vec2::new(x * e, z)),
            0.,
            14.6,
        );
        s.block(tone(GRIT, 14), [15.4 * e, 0., 2., 8.8], -2., spring);
    }
    let n = s.steps(20, 14, 8);
    let ribs: &[f32] = if s.near() {
        &[-3., -1.5, 0., 1.5, 3.]
    } else {
        &[-3., 0., 3.]
    };
    let whole = phase != "building";
    for (i, &z) in ribs.iter().enumerate() {
        if !whole && i > 2 {
            continue;
        }
        let bow = |r: f32, t: f32| Vec3::new(-r * (PI * t).cos(), spring + r * (PI * t).sin(), z);
        let deck = |x: f32| crown - 0.075 * x.abs();
        for k in 0..n {
            let [a, b] = [k, k + 1].map(|k| k as f32 / n as f32);
            s.beam(paint, bow(r, a), bow(r, b), 0.17);
            // The outside two hoops run into the road and stop, as if somebody'd run out.
            for wide in [17., 18.8] {
                let [p, q] = [bow(wide, a), bow(wide, b)];
                if p.y < deck(p.x) - 0.5 && q.y < deck(q.x) - 0.5 && p.x.abs().max(q.x.abs()) < 18.6
                {
                    s.beam(paint, p, q, 0.12);
                }
            }
        }
        for k in [2, 3, 4, 6, 7, 8] {
            let t = k as f32 / 10.;
            s.beam(
                paint,
                bow(r, t),
                bow(if (3..8).contains(&k) { 16. } else { 18.4 }, t),
                0.09,
            );
        }
        for e in [-1., 1.] {
            s.beam(
                paint,
                Vec3::new(15.4 * e, spring, z),
                Vec3::new(15.4 * e, deck(15.4), z),
                0.16,
            );
            // A ring in each corner. It doesn't hold anything up. It's like putting a flower on a cupboard.
            let c = Vec3::new(12.7 * e, 15.2, z);
            for k in 0..10 {
                let [a, b] = [k, k + 1].map(|k| TAU * k as f32 / 10.);
                s.rod(
                    paint,
                    c + 1.35 * Vec3::new(a.cos(), a.sin(), 0.),
                    c + 1.35 * Vec3::new(b.cos(), b.sin(), 0.),
                    0.1,
                );
            }
        }
    }
    if whole {
        iron_deck(s, paint);
    } else {
        // How do you put up the first one? They had a boat, some rope, and a picture somebody lost until 1997.
        for x in [-9., 9.] {
            s.beam(
                OAK,
                Vec3::new(x, -1., -6.),
                Vec3::new(0.4 * x, 24., -2.),
                0.24,
            );
            s.beam(
                OAK,
                Vec3::new(x, -1., 7.),
                Vec3::new(0.4 * x, 24., 2.),
                0.24,
            );
        }
        s.beam(OAK, Vec3::new(-5., 24., 0.), Vec3::new(5., 24., 0.), 0.24);
        s.rod(DARK, Vec3::new(0., 24., 1.5), Vec3::new(0., 18., 1.5), 0.06);
    }
    // A trow, which is a boat that goes wherever the river was going anyway.
    if phase != "grey" && phase != "now" {
        let z = if whole { 24. } else { 14. };
        s.polygon(
            [92, 70, 52],
            &[(-2.6, -8.), (0., -10.), (2.6, -8.), (2.6, 8.), (-2.6, 8.)]
                .map(|(x, y)| Vec2::new(x - 3., y + z)),
            -0.2,
            1.7,
        );
        s.rod(
            OAK,
            Vec3::new(-3., 1.5, z - 2.),
            Vec3::new(-3., 12., z - 2.),
            0.16,
        );
        s.block([206, 192, 162], [-3., z - 1.7, 4.6, 0.2], 5., 11.);
    }
    iron_trees(s, &high);
}

fn iron_deck(s: &mut Site, paint: Colour) {
    for e in [-1., 1.] {
        s.girder(
            [118, 112, 104],
            7.6,
            Vec3::new(
                if e < 0. { -24. } else { 0. },
                if e < 0. { 16.6 } else { 18.6 },
                0.,
            ),
            Vec3::new(
                if e < 0. { 0. } else { 24. },
                if e < 0. { 18.6 } else { 16.6 },
                0.,
            ),
            if e < 0. { [16., 18.] } else { [18., 16.] },
        );
        s.block([118, 112, 104], [38. * e, 0., 29., 7.6], 14., 16.4);
    }
    let top = |x: f32| {
        if x.abs() < 24. {
            18.6 - 0.083 * x.abs()
        } else {
            16.4
        }
    };
    for z in [-3.7, 3.7] {
        let n = s.steps(96, 24, 8);
        for i in 0..=n {
            let x = -48. + 96. * i as f32 / n as f32;
            s.rod(
                paint,
                Vec3::new(x, top(x) - 0.2, z),
                Vec3::new(x, top(x) + 1.3, z),
                0.04,
            );
        }
        for [a, b] in [[-48., -24.], [-24., 0.], [0., 24.], [24., 48.]] {
            s.beam(
                paint,
                Vec3::new(a, top(a) + 1.3, z),
                Vec3::new(b, top(b) + 1.3, z),
                0.07,
            );
        }
    }
    // You had to pay to go over. Soldiers had to, and the king would have had to. There's a sign that says so.
    shed(s, [156, 84, 62], [34., -8.6, 8., 7.], 12.4, [2., 3.], 3.);
    chimney(s, [156, 84, 62], Vec2::new(31., -8.6), [18., 22.4]);
    folk(s, &[(2., 1.), (3.6, 0.4)], 18.5);
    folk(s, &[(32., 0.), (34., 1.4), (-38., -1.)], 16.42);
}

fn iron_trees(s: &mut Site, high: &dyn Fn(Vec2) -> f32) {
    for i in 0..16 {
        let e = if i % 2 == 0 { 1. } else { -1. };
        let p = Vec2::new(
            e * (34. + 22. * odd(i)),
            (12. + 24. * odd(i + 40)) * if i % 4 < 2 { 1. } else { -1. },
        );
        let y = high(p);
        s.post([96, 78, 60], p, &[(0.3, y - 0.6), (0.22, y + 3.)], 5);
        s.boulder([78, 108, 60], p, y + 5., 2.8);
    }
}

/// Conwy: eight towers and only one front door. King Edward had five years, and he'd had an argument.
pub(super) fn conwy(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let ruin = phase == "now";
    let building = phase == "building";
    // It was white once. It must have looked as if it had been iced.
    let c: Colour = if ruin || building {
        WET
    } else {
        [226, 222, 212]
    };
    let half = [74., 38.];
    let high = |p: Vec2| {
        let q = (p / Vec2::new(66., 31.)).abs();
        let q = (q.x.powi(4) + q.y.powi(4)).powf(0.25);
        0.7 + 5.6 * ease(1.12, 0.93, q)
            + 0.7 * wobble(p, 0.3, 0.26) * ease(1.15, 1.04, q) * ease(0.9, 1., q)
    };
    s.land(
        half.into(),
        [s.steps(96, 60, 32), s.steps(56, 34, 18)],
        high,
        |p, steep| {
            Some(mix(
                mix(
                    [112, 138, 76],
                    [132, 148, 88],
                    0.5 + 0.6 * wobble(p, 0.1, 0.12),
                ),
                [112, 108, 102],
                2.4 * steep - 0.6,
            ))
        },
    );
    let y = 6.32;
    let xs = [-46., -16., 14., 44.];
    let spots: Vec<_> = xs
        .iter()
        .flat_map(|&x| [(x, -17.), (x, 17.)])
        .map(Vec2::from)
        .collect();
    let grow = |i: usize| {
        if building {
            0.3 + 0.55 * odd(i + 2)
        } else {
            1.
        }
    };
    let wall = |s: &mut Site, a: Vec2, b: Vec2, i: usize| {
        let hi = y + 9.6 * grow(i);
        s.walling(c, [a, b], 3., [y - 3., hi]);
        if !building && s.near() {
            let v = 1.2 * (b - a).perp().normalize();
            s.merlons(
                c,
                [a + v, b + v],
                hi,
                if ruin { 4.4 } else { 2.6 },
                [1.5, 1.2, 0.6],
            );
        }
    };
    for k in 0..3 {
        wall(s, spots[2 * k], spots[2 * k + 2], k);
        wall(s, spots[2 * k + 1], spots[2 * k + 3], k + 4);
    }
    wall(s, spots[0], spots[1], 8);
    wall(s, spots[6], spots[7], 9);
    // Two halves. If you got into the first one, which you wouldn't, there was all of it to do again.
    wall(s, spots[4], spots[5], 10);
    let n = s.steps(20, 14, 9);
    for (i, &p) in spots.iter().enumerate() {
        let hi = y + 15. * grow(i);
        // The one where they pulled the front off, to stop anybody else having a go.
        let r = 5.8;
        s.post(c, p, &[(r + 0.7, y - 4.), (r, y + 1.), (r, hi)], n);
        if building {
            for k in 0..6 {
                let v = Vec2::from_angle(1.05 * k as f32) * (r + 1.2);
                s.rod(OAK, point(p + v, y - 1.), point(p + v, hi + 1.6), 0.1);
            }
            s.ring(OAK, p, [r + 0.3, r + 1.6], hi - 1., hi - 0.8);
            continue;
        }
        s.ring(c, p, [r - 1.4, r + 0.15], hi - 0.4, hi + 0.4);
        for k in 0..9 {
            if ruin && (k + i) % 4 == 0 {
                continue;
            }
            let v = Vec2::from_angle(TAU * k as f32 / 9.);
            s.placed(p + (r - 0.5) * v, -v.y.atan2(v.x), |s| {
                s.block(c, [0., 0., 0.8, 2.2], hi + 0.3, hi + 1.9)
            });
        }
        for k in 0..5 {
            let v = Vec2::from_angle(1.3 * k as f32 + i as f32);
            s.light(
                DARK,
                point(p + (r + 0.03) * v, y + 3. + 2. * k as f32),
                v,
                [0.35, 1.5],
                false,
            );
        }
        if i >= 4 {
            // The king's four have got a small one on top each, so that he could look at the view and nobody could look at him.
            let q = p + Vec2::new(-3., if i % 2 == 0 { 2.6 } else { -2.6 });
            s.post(c, q, &[(1.7, hi - 0.5), (1.7, hi + 5.6)], s.steps(12, 9, 6));
            s.ring(tone(c, 6), q, [1.1, 1.9], hi + 5.2, hi + 6.2);
        }
        if !ruin {
            s.post(LEAD, p, &[(r - 1.2, hi), (0., hi + 2.4)], n);
            s.rod(OAK, point(p, hi + 2.), point(p, hi + 7.), 0.08);
            s.block(
                [178, 48, 44],
                [p.x + 1.2, p.y, 2.2, 0.08],
                hi + 5.4,
                hi + 6.9,
            );
        }
    }
    // The great hall leans along the wall, bent, because the rock's bent.
    if !building {
        let plan = [-1., 11., 36., 7.];
        let hi = y + 5.6;
        if ruin {
            for z in [7.6, 14.4] {
                s.walling(
                    tone(c, 6),
                    [Vec2::new(-19., z), Vec2::new(17., z)],
                    1.,
                    [y - 1., hi],
                );
            }
            for x in [-12., 0., 11.] {
                s.walling(
                    tone(c, 6),
                    [Vec2::new(x, 7.6), Vec2::new(x, 14.4)],
                    0.9,
                    [y - 1., hi + 2.4],
                );
            }
        } else {
            s.block(c, plan, y - 1., hi);
            s.ridged(LEAD, [-1., 11., 36.6, 7.8], hi, 3.6);
        }
        for i in 0..6 {
            s.light(
                DARK,
                Vec3::new(-15. + 5.6 * i as f32, y + 1.4, 7.05),
                Vec2::NEG_Y,
                [1.3, 2.8],
                true,
            );
        }
    }
    // The front door, with a place to stand while people drop things on you.
    for z in [-8., 8.] {
        s.post(
            c,
            Vec2::new(-60., z),
            &[(2.8, y - 6.), (2.4, y + 5.2 * grow(3))],
            n,
        );
    }
    s.walling(
        c,
        [Vec2::new(-60., -8.), Vec2::new(-60., 8.)],
        1.4,
        [y - 5., y + 4. * grow(3)],
    );
    s.light(
        DARK,
        Vec3::new(-60.72, y - 4., 0.),
        Vec2::NEG_X,
        [2.6, 4.4],
        true,
    );
    s.light(DARK, Vec3::new(-47.52, y, 0.), Vec2::NEG_X, [2.6, 4.], true);
    folk(
        s,
        &[
            (-30., 0.),
            (-28., 1.4),
            (4., -4.),
            (6., -3.),
            (28., 2.),
            (30., 0.6),
        ],
        y,
    );
    if building {
        // Fifteen hundred people were sent here to do it, and nobody'd asked them either.
        for i in 0..7 {
            s.block(
                tone(WET, 12),
                [-34. + 7. * i as f32, -7., 2.4, 1.4],
                y - 0.2,
                y + 0.7 + 0.5 * (i % 2) as f32,
            );
        }
        folk(
            s,
            &[
                (-34., -4.6),
                (-26., -5.),
                (-12., -5.),
                (-6., -4.),
                (12., -5.),
            ],
            y,
        );
    }
}
